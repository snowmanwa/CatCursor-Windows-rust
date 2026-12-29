//! Opt-in/out background update notifications for this Rust fork.
//! The only network operation is a bodyless HTTPS GET of the fixed GitHub
//! releases/latest endpoint. No redirects are followed, credentials/cookies
//! are disabled, no version, preferences, mouse or audio data is submitted.
//! No downloads, installation or execution. A validated release page opens
//! only after the user chooses that action in the UI thread.
use std::{
    fs::{self, File, OpenOptions},
    io::{self, Read, Write},
    path::{Path, PathBuf},
    sync::{Arc, Condvar, Mutex, MutexGuard, atomic::{AtomicU64, Ordering}},
    thread,
    time::{Duration, SystemTime, UNIX_EPOCH},
};

pub const REPO: &str = "snowmanwa/CatCursor-Windows-rust";
pub const RELEASE_LATEST: &str = "/snowmanwa/CatCursor-Windows-rust/releases/latest";
const TAG_PATH: &str = "/snowmanwa/CatCursor-Windows-rust/releases/tag/";
const TAG_URL: &str = "https://github.com/snowmanwa/CatCursor-Windows-rust/releases/tag/";
pub const INSTALLED_VERSION: &str = match option_env!("CARGO_PKG_VERSION") {
    Some(v) => v,
    None => "0.4.0", // Standalone source-test harness only.
};
pub const CHECK_SECS: u64 = 24 * 60 * 60;
const MAX_STATE: u64 = 4096;
const STATE_MAGIC: &str = "CCUPDATE1";

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord)]
pub struct Version([u32; 4]);
impl Version {
    /// Same numeric four-part comparison as upstream, with checked arithmetic.
    /// A suffix, path, empty component, whitespace, or oversized part is invalid.
    pub fn parse(s: &str) -> Option<Self> {
        if s.len() > 64 { return None; }
        let s = s.strip_prefix('v').or_else(|| s.strip_prefix('V')).unwrap_or(s);
        let mut out = [0; 4];
        let mut n = 0;
        for part in s.split('.') {
            if n == 4 || part.is_empty() || !part.bytes().all(|b| b.is_ascii_digit()) {
                return None;
            }
            let mut v = 0u32;
            for b in part.bytes() {
                v = v.checked_mul(10)?.checked_add((b-b'0') as u32)?;
                if v > 100_000 { return None; }
            }
            out[n] = v;
            n += 1;
        }
        (n > 0).then_some(Self(out))
    }
}
pub fn is_newer(installed: &str, tag: &str) -> bool {
    match (Version::parse(installed), Version::parse(tag)) {
        (Some(a), Some(b)) => b > a,
        _ => false,
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Release {
    tag: String,
    version: Version,
}
impl Release {
    fn from_tag(tag: &str) -> Option<Self> {
        let version = Version::parse(tag)?;
        Some(Self { tag: tag.to_owned(), version })
    }
    pub fn tag(&self) -> &str { &self.tag }
    pub fn url(&self) -> String { format!("{TAG_URL}{}", self.tag) }
    pub fn newer_than(&self, installed: Version) -> bool { self.version > installed }
}

/// GitHub's /releases/latest redirects to its latest published, non-prerelease
/// release. Accept only an exact numeric tag directly on our own repository.
/// The returned URL is regenerated, never copied from untrusted Location.
pub fn release_from_redirect(status: u32, location: &str) -> Option<Release> {
    if !matches!(status, 301 | 302 | 303 | 307 | 308) || location.len() > 1024 {
        return None;
    }
    // Header optional horizontal whitespace is safe; line controls are not.
    if location.bytes().any(|b| b < 0x20 && b != b'\t' || b == 0x7f) {
        return None;
    }
    let location = location.trim_matches([' ', '\t']);
    let tag = location.strip_prefix(TAG_URL).or_else(|| location.strip_prefix(TAG_PATH))?;
    Release::from_tag(tag)
}

fn now_secs() -> u64 {
    SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default().as_secs()
}
fn age(now: u64, at: Option<u64>) -> Option<u64> {
    now.checked_sub(at?)
}
#[derive(Clone, Debug, Default, PartialEq, Eq)]
struct Store {
    attempted: Option<u64>,
    verified: Option<u64>,
    latest: Option<Release>,
    last_ok: bool,
    notified: Option<Release>,
    notified_at: Option<u64>,
}
impl Store {
    fn due(&self, now: u64) -> bool {
        age(now, self.attempted).map_or(true, |d| d >= CHECK_SECS)
    }
    fn delay(&self, now: u64) -> Duration {
        Duration::from_secs(age(now, self.attempted).map_or(0, |d| CHECK_SECS.saturating_sub(d)))
    }
    fn notice_delay(&self, installed: Version, now:u64)->Option<Duration> {
        let r=self.latest.as_ref()?;
        if !self.last_ok || self.verified!=self.attempted || age(now,self.verified)? >= CHECK_SECS || !r.newer_than(installed) || self.notified.as_ref()?.version!=r.version { return None; }
        let elapsed=age(now,self.notified_at)?;
        (elapsed<CHECK_SECS).then_some(Duration::from_secs(CHECK_SECS.saturating_sub(elapsed)))
    }
    fn begin(&mut self, now: u64) {
        self.attempted = Some(now);
        // Keep previous verified metadata for audit, but do not notify based
        // on a previous/cancelled/failed check until a new success is known.
        self.last_ok = false;
    }
    fn complete(&mut self, attempted: u64, release: Option<Release>) {
        self.last_ok = release.is_some();
        if let Some(release) = release {
            self.verified = Some(attempted);
            self.latest = Some(release);
        }
    }
    fn candidate(&self, installed: Version, now: u64) -> Option<Release> {
        let r = self.latest.as_ref()?;
        if !self.last_ok || self.verified != self.attempted
            || age(now, self.verified)? >= CHECK_SECS || !r.newer_than(installed)
        {
            return None;
        }
        if self.notified.as_ref().map(|x| x.version) == Some(r.version)
            && age(now, self.notified_at).is_some_and(|d| d < CHECK_SECS)
        {
            return None;
        }
        Some(r.clone())
    }
    fn acknowledge(&mut self, r: &Release, now: u64) {
        self.notified = Some(r.clone());
        self.notified_at = Some(now);
    }
    fn serialize(&self) -> String {
        let mut out = format!("{STATE_MAGIC}\nlast_ok={}\n", u8::from(self.last_ok));
        if let Some(t) = self.attempted { out += &format!("attempted={t}\n"); }
        if let Some(t) = self.verified { out += &format!("verified={t}\n"); }
        if let Some(x) = &self.latest { out += &format!("latest={}\n", x.tag()); }
        if let Some(t) = self.notified_at { out += &format!("notified_at={t}\n"); }
        if let Some(x) = &self.notified { out += &format!("notified={}\n", x.tag()); }
        out
    }
    fn parse(s: &str) -> Option<Self> {
        if s.len() as u64 > MAX_STATE { return None; }
        let mut lines = s.lines();
        if lines.next()? != STATE_MAGIC { return None; }
        let mut out = Self::default();
        let mut seen = 0u8;
        for line in lines {
            let(k,v) = line.split_once('=')?;
            let bit = match k {
                "last_ok" => 1, "attempted" => 2, "verified" => 4,
                "latest" => 8, "notified_at" => 16, "notified" => 32,
                _ => return None,
            };
            if seen & bit != 0 { return None; }
            seen |= bit;
            match k {
                "last_ok" => out.last_ok = match v { "0"=>false, "1"=>true, _=>return None },
                "attempted" => out.attempted = Some(v.parse().ok()?),
                "verified" => out.verified = Some(v.parse().ok()?),
                "latest" => out.latest = Some(Release::from_tag(v)?),
                "notified_at" => out.notified_at = Some(v.parse().ok()?),
                "notified" => out.notified = Some(Release::from_tag(v)?),
                _ => unreachable!(),
            }
        }
        if seen & 1 == 0
            || out.verified.is_some() != out.latest.is_some()
            || out.notified.is_some() != out.notified_at.is_some()
            || out.verified.is_some() && out.attempted.is_none()
            || out.last_ok && (out.attempted.is_none() || out.attempted != out.verified)
        {
            return None;
        }
        Some(out)
    }
}
fn state_path() -> Option<PathBuf> {
    std::env::var_os("LOCALAPPDATA").filter(|p| !p.is_empty()).map(PathBuf::from)
        .map(|p| p.join("CatCursorPure").join("update-state-v1.txt"))
}
fn read_store(path: Option<&Path>) -> Store {
    let Some(p) = path else { return Store::default(); };
    let Ok(f) = File::open(p) else { return Store::default(); };
    let mut b = Vec::new();
    if f.take(MAX_STATE + 1).read_to_end(&mut b).is_err() || b.len() as u64 > MAX_STATE {
        return Store::default();
    }
    std::str::from_utf8(&b).ok().and_then(Store::parse).unwrap_or_default()
}
static TEMP_SEQ: AtomicU64 = AtomicU64::new(0);
fn save_store(path: Option<&Path>, store: &Store) -> io::Result<()> {
    let Some(path) = path else { return Ok(()); };
    let parent = path.parent().ok_or_else(|| io::Error::new(io::ErrorKind::InvalidInput, "missing directory"))?;
    fs::create_dir_all(parent)?;
    let text = store.serialize();
    // No existing unrelated file is ever opened for a staging write.
    for _ in 0..8 {
        let seq = TEMP_SEQ.fetch_add(1, Ordering::Relaxed);
        let tmp = parent.join(format!(".update-state-{}-{seq}.tmp", std::process::id()));
        let mut f = match OpenOptions::new().write(true).create_new(true).open(&tmp) {
            Ok(f) => f,
            Err(e) if e.kind() == io::ErrorKind::AlreadyExists => continue,
            Err(e) => return Err(e),
        };
        let result = (|| { f.write_all(text.as_bytes())?; f.sync_all()?; drop(f); fs::rename(&tmp, path) })();
        if result.is_err() { let _ = fs::remove_file(&tmp); }
        return result;
    }
    Err(io::Error::new(io::ErrorKind::AlreadyExists, "update state staging unavailable"))
}

type Fetch = dyn Fn(&dyn Fn() -> bool) -> Option<Release> + Send + Sync;
type Notify = dyn Fn() + Send + Sync;
struct State {
    enabled: bool,
    stop: bool,
    generation: u64,
    pending: Option<Release>,
    in_flight: bool,
    store: Store,
}
struct Shared {
    state: Mutex<State>,
    wake: Condvar,
    installed: Version,
    path: Option<PathBuf>,
}
fn lock(shared: &Shared) -> MutexGuard<'_, State> {
    shared.state.lock().unwrap_or_else(|e| e.into_inner())
}
fn persist(shared: &Shared, state: &State) {
    // A read-only/unavailable local directory is not a reason to interrupt
    // use of the desktop pet. In-memory throttle still prevents repeat notices.
    let _ = save_store(shared.path.as_deref(), &state.store);
}
fn current_job(shared: &Shared, generation: u64) -> bool {
    let s = lock(shared);
    s.enabled && !s.stop && s.generation == generation
}
fn queue_if_eligible(shared: &Shared, s: &mut State, notify: &Notify, now: u64) {
    if !s.stop && s.enabled && s.pending.is_none() {
        if let Some(r) = s.store.candidate(shared.installed, now) {
            s.pending = Some(r);
            // No UI/App pointer, allocation or other data in the notification.
            // Called under the lock so shutdown changes generation before
            // the real HWND can be destroyed.
            notify();
        }
    }
}
fn worker(shared: Arc<Shared>, fetch: Arc<Fetch>, notify: Arc<Notify>) {
    loop {
        let (generation, attempt) = {
            let mut s = lock(&shared);
            loop {
                if s.stop { return; }
                if !s.enabled {
                    s = shared.wake.wait(s).unwrap_or_else(|e| e.into_inner());
                    continue;
                }
                let now = now_secs();
                if s.store.due(now) {
                    s.pending = None; // expired result, never notify it after a failed recheck
                    s.store.begin(now);
                    s.in_flight = true;
                    persist(&shared, &s); // throttle even if the process exits during HTTP
                    break (s.generation, now);
                }
                queue_if_eligible(&shared, &mut s, &*notify, now);
                let mut wait = s.store.delay(now);
                if let Some(delay)=s.store.notice_delay(shared.installed,now) { wait=wait.min(delay); }
                let wait=wait.max(Duration::from_secs(1));
                s = shared.wake.wait_timeout(s, wait).unwrap_or_else(|e| e.into_inner()).0;
            }
        };
        let active = || current_job(&shared, generation);
        // Network runs completely outside the state lock and UI thread.
        let result = if active() {
            std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| fetch(&active))).unwrap_or(None)
        } else { None };
        let mut s = lock(&shared);
        s.in_flight = false;
        if s.stop { return; }
        if !s.enabled || s.generation != generation {
            // A disabled/cancelled worker cannot post or apply a stale result.
            continue;
        }
        s.store.complete(attempt, result);
        persist(&shared, &s);
        queue_if_eligible(&shared, &mut s, &*notify, now_secs());
    }
}

/// Owned by the UI thread. Wake messages carry no pointer; the UI pulls a
/// validated result only when not quiet/in a modal/benchmark. Disabling
/// prevents future requests and suppresses any response already in flight.
pub struct Checker {
    shared: Arc<Shared>,
    handle: Option<thread::JoinHandle<()>>,
}
impl Checker {
    fn spawn(
        enabled: bool,
        installed: Version,
        path: Option<PathBuf>,
        fetch: Arc<Fetch>,
        notify: Arc<Notify>,
    ) -> Self {
        let store = read_store(path.as_deref());
        let shared = Arc::new(Shared {
            state: Mutex::new(State {
                enabled, stop: false, generation: 0, pending: None, in_flight: false, store,
            }),
            wake: Condvar::new(), installed, path,
        });
        let worker_shared = shared.clone();
        let handle = thread::Builder::new().name("catcursor-update".into())
            .spawn(move || worker(worker_shared, fetch, notify)).ok();
        Self { shared, handle }
    }
    #[cfg(windows)]
    pub fn new(control: usize, enabled: bool) -> Self {
        let notify = move || {
            if control != 0 {
                unsafe {
                    crate::host::PostMessageW(control as crate::host::H, crate::pump::MSG_UPDATE, 0, 0);
                }
            }
        };
        Self::spawn(enabled, Version::parse(INSTALLED_VERSION).unwrap_or_default(),
            state_path(), Arc::new(win::fetch_latest), Arc::new(notify))
    }
    pub fn set_enabled(&self, enabled: bool) {
        let mut s = lock(&self.shared);
        if s.stop || s.enabled == enabled { return; }
        s.enabled = enabled;
        s.generation = s.generation.wrapping_add(1);
        s.pending = None;
        self.shared.wake.notify_all();
    }
    /// UI must call only when notifications may actually be displayed (quiet
    /// mode leaves this pending; disabling removes it). Acknowledging here
    /// prevents the same release being shown across restarts for 24h.
    pub fn take_notice(&self) -> Option<Release> {
        let mut s = lock(&self.shared);
        if !s.enabled || s.stop { s.pending = None; return None; }
        let p = s.pending.take()?;
        let now = now_secs();
        if s.store.candidate(self.shared.installed, now).as_ref() != Some(&p) {
            return None;
        }
        s.store.acknowledge(&p, now);
        persist(&self.shared, &s);
        Some(p)
    }
    /// Nonblocking: invalidate all work before Host HWND destruction. The
    /// bounded WinHTTP call may still unwind in its own thread, but it cannot
    /// post to a freed window or start another request.
    pub fn shutdown(&mut self) {
        let mut s = lock(&self.shared);
        s.stop = true;
        s.enabled = false;
        s.generation = s.generation.wrapping_add(1);
        s.pending = None;
        self.shared.wake.notify_all();
        // Joining a synchronous OS HTTP call would freeze Exit. A detached
        // owned thread has no App pointer and sees stop before any publication.
        self.handle.take();
    }
    #[cfg(test)]
    fn shutdown_join(&mut self) {
        let h = self.handle.take();
        self.shutdown();
        if let Some(h) = h { h.join().unwrap(); }
    }
}
impl Drop for Checker {
    fn drop(&mut self) { self.shutdown(); }
}

#[cfg(windows)]
mod win {
    use super::*;
    use std::ffi::c_void;
    use std::ptr::{null, null_mut};
    type H = *mut c_void;
    const ACCESS_AUTOMATIC_PROXY: u32 = 4;
    const INTERNET_DEFAULT_HTTPS_PORT: u16 = 443;
    const FLAG_SECURE: u32 = 0x0080_0000;
    const OPTION_DISABLE_FEATURE: u32 = 63;
    const OPTION_REDIRECT_POLICY: u32 = 88;
    const DISABLE_COOKIES: u32 = 1;
    const DISABLE_REDIRECTS: u32 = 2;
    const DISABLE_AUTHENTICATION: u32 = 4;
    const REDIRECT_POLICY_NEVER: u32 = 0;
    const QUERY_STATUS_CODE: u32 = 19;
    const QUERY_LOCATION: u32 = 33;
    const QUERY_FLAG_NUMBER: u32 = 0x2000_0000;

    #[link(name="winhttp")]
    extern "system" {
        fn WinHttpOpen(agent: *const u16, access: u32, proxy: *const u16, bypass: *const u16, flags: u32) -> H;
        fn WinHttpSetTimeouts(h: H, resolve: i32, connect: i32, send: i32, receive: i32) -> i32;
        fn WinHttpConnect(h: H, server: *const u16, port: u16, reserved: u32) -> H;
        fn WinHttpOpenRequest(h: H, verb: *const u16, path: *const u16, version: *const u16, referrer: *const u16, accept: *const *const u16, flags: u32) -> H;
        fn WinHttpSetOption(h: H, option: u32, buffer: *const c_void, len: u32) -> i32;
        fn WinHttpSendRequest(h: H, headers: *const u16, header_len: u32, body: *mut c_void, body_len: u32, total_len: u32, context: usize) -> i32;
        fn WinHttpReceiveResponse(h: H, reserved: *mut c_void) -> i32;
        fn WinHttpQueryHeaders(h: H, level: u32, name: *const u16, buffer: *mut c_void, len: *mut u32, index: *mut u32) -> i32;
        fn WinHttpCloseHandle(h: H) -> i32;
    }
    struct Internet(H);
    impl Internet {
        fn from(h: H) -> Option<Self> { (!h.is_null()).then(|| Self(h)) }
        fn option(&self, option: u32, value: u32) -> bool {
            unsafe { WinHttpSetOption(self.0, option, (&value as *const u32).cast(), 4) != 0 }
        }
    }
    impl Drop for Internet {
        fn drop(&mut self) { unsafe { WinHttpCloseHandle(self.0); } }
    }
    fn wide(s: &str) -> Vec<u16> { s.encode_utf16().chain(Some(0)).collect() }
    pub(super) fn fetch_latest(active: &dyn Fn() -> bool) -> Option<Release> {
        if !active() { return None; }
        let agent = wide("CatCursorRust");
        let session = Internet::from(unsafe { WinHttpOpen(agent.as_ptr(), ACCESS_AUTOMATIC_PROXY, null(), null(), 0) })?;
        if unsafe { WinHttpSetTimeouts(session.0, 5000, 5000, 5000, 10000) } == 0 || !active() {
            return None;
        }
        let server = wide("github.com");
        let connection = Internet::from(unsafe { WinHttpConnect(session.0, server.as_ptr(), INTERNET_DEFAULT_HTTPS_PORT, 0) })?;
        let verb = wide("GET");
        let path = wide(RELEASE_LATEST);
        let request = Internet::from(unsafe {
            WinHttpOpenRequest(connection.0, verb.as_ptr(), path.as_ptr(), null(), null(), null(), FLAG_SECURE)
        })?;
        // Fail closed if policy cannot be set. Do not permit redirect,
        // HTTP downgrade, authentication, cookies, or certificate bypass.
        if !request.option(OPTION_REDIRECT_POLICY, REDIRECT_POLICY_NEVER)
            || !request.option(OPTION_DISABLE_FEATURE, DISABLE_COOKIES | DISABLE_REDIRECTS | DISABLE_AUTHENTICATION)
            || !active()
        { return None; }
        let header = wide("Accept: text/html\r\n");
        if unsafe { WinHttpSendRequest(request.0, header.as_ptr(), (header.len()-1) as u32, null_mut(), 0, 0, 0) } == 0
            || !active()
            || unsafe { WinHttpReceiveResponse(request.0, null_mut()) } == 0
            || !active()
        { return None; }
        let mut status = 0u32;
        let mut length = 4u32;
        if unsafe {
            WinHttpQueryHeaders(request.0, QUERY_STATUS_CODE | QUERY_FLAG_NUMBER, null(),
                (&mut status as *mut u32).cast(), &mut length, null_mut())
        } == 0 || length != 4 || !matches!(status,301|302|303|307|308) {
            return None;
        }
        let mut buffer = [0u16;1024];
        let mut bytes = (buffer.len()*2) as u32;
        if unsafe {
            WinHttpQueryHeaders(request.0, QUERY_LOCATION, null(), buffer.as_mut_ptr().cast(), &mut bytes, null_mut())
        } == 0 || bytes % 2 != 0 || bytes as usize > buffer.len()*2 {
            return None;
        }
        let end = buffer.iter().position(|&c|c==0).unwrap_or(buffer.len());
        let location = String::from_utf16(&buffer[..end]).ok()?;
        // No response body is read. A successful request yields only safe tag metadata.
        release_from_redirect(status, &location)
    }

    #[link(name="user32")]
    extern "system" {
        fn MessageBoxW(owner: H, text: *const u16, title: *const u16, flags: u32) -> i32;
    }
    #[link(name="shell32")]
    extern "system" {
        fn ShellExecuteW(owner: H, operation: *const u16, target: *const u16, params: *const u16, directory: *const u16, show: i32) -> H;
    }
    use windows::{core::PCWSTR, Win32::{Foundation::HWND, UI::Controls::{TaskDialogIndirect, TASKDIALOGCONFIG, TASKDIALOG_BUTTON, TDF_ALLOW_DIALOG_CANCELLATION}}};
    pub(super) fn show_notice(owner: usize, english: bool, release: &Release) {
        let hwnd = owner as H;
        let (title, heading, content, open, later, fallback);
        if english {
            title = wide("CatCursor Rust");
            heading = wide("CatCursor Rust update available");
            content = wide(&format!("Installed version: {INSTALLED_VERSION}\nLatest stable version: {}\n\nDownload the Windows ZIP from the project's official GitHub release page. Nothing is downloaded or installed automatically.", release.tag()));
            open = wide("Open release page");
            later = wide("Remind me later");
            fallback = wide(&format!("Installed version: {INSTALLED_VERSION}\nLatest stable version: {}\n\nYes: open the official GitHub release page.\nNo: remind me later.", release.tag()));
        } else {
            title = wide("猫猫光标 Rust");
            heading = wide("猫猫光标 Rust 有新版本");
            content = wide(&format!("当前版本：{INSTALLED_VERSION}\n最新正式版：{}\n\n请前往项目的 GitHub 正式发布页下载 Windows 压缩包。程序不会自动下载或安装。", release.tag()));
            open = wide("打开发布页");
            later = wide("稍后提醒");
            fallback = wide(&format!("当前版本：{INSTALLED_VERSION}\n最新正式版：{}\n\n是：打开本项目的 GitHub 发布页。\n否：稍后提醒。", release.tag()));
        }
        let buttons = [
            TASKDIALOG_BUTTON { nButtonID: 1001, pszButtonText: PCWSTR(open.as_ptr()) },
            TASKDIALOG_BUTTON { nButtonID: 1002, pszButtonText: PCWSTR(later.as_ptr()) },
        ];
        let cfg = TASKDIALOGCONFIG {
            cbSize: std::mem::size_of::<TASKDIALOGCONFIG>() as u32,
            hwndParent: HWND(hwnd), dwFlags: TDF_ALLOW_DIALOG_CANCELLATION,
            pszWindowTitle: PCWSTR(title.as_ptr()), pszMainInstruction: PCWSTR(heading.as_ptr()),
            pszContent: PCWSTR(content.as_ptr()), cButtons: 2, pButtons: buttons.as_ptr(),
            nDefaultButton: 1002, ..Default::default()
        };
        let mut button = 0i32;
        let ok = unsafe { TaskDialogIndirect(&cfg, Some(&mut button), None, None) }.is_ok();
        let selected = if ok { button == 1001 } else {
            // Yes/no + information; default No. Never auto-open.
            unsafe { MessageBoxW(hwnd, fallback.as_ptr(), title.as_ptr(), 0x04 | 0x40 | 0x100) == 6 }
        };
        if selected {
            let url = release.url();
            if release_from_redirect(302, &url).as_ref() != Some(release) { return; }
            let url = wide(&url);
            let op = wide("open");
            unsafe { ShellExecuteW(hwnd, op.as_ptr(), url.as_ptr(), null(), null(), 1); }
        }
    }
}
#[cfg(windows)]
pub fn show_notice(owner: usize, english: bool, release: &Release) {
    if is_newer(INSTALLED_VERSION, release.tag()) {
        win::show_notice(owner, english, release);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::{atomic::{AtomicUsize, Ordering}, mpsc};
    fn release(tag: &str) -> Release { Release::from_tag(tag).unwrap() }
    fn version(tag: &str) -> Version { Version::parse(tag).unwrap() }
    fn temp(label: &str) -> PathBuf {
        std::env::temp_dir().join(format!("cc-update-test-{}-{label}-{}", std::process::id(), TEMP_SEQ.fetch_add(1, Ordering::Relaxed))).join("state.txt")
    }
    #[test]
    fn version_numeric_and_invalid() {
        assert!(is_newer("0.4.0", "v0.10.1"));
        assert!(is_newer("0.4", "V1.0.0"));
        assert!(!is_newer("0.4.0", "v0.4"));
        assert!(!is_newer("0.4.1", "v0.4.0"));
        for invalid in ["", "v", "-1", "1..2", "1.", "1.0.0.0.1", "1.0.0-beta", "1.0.0+2",
            " v1.0.0", "v1.0.0 ", "v9999999999999999999999", "100001", "1/2", "１.１"] {
            assert!(Version::parse(invalid).is_none(), "{invalid}");
        }
    }
    #[test]
    fn redirect_own_repo_stable_only() {
        let expected = release("v0.5.0");
        assert_eq!(release_from_redirect(302, &expected.url()), Some(expected.clone()));
        assert_eq!(release_from_redirect(301, &format!("{TAG_PATH}v0.5.0")), Some(expected.clone()));
        for bad in [
            "https://evil.example/snowmanwa/CatCursor-Windows-rust/releases/tag/v0.5.0",
            "http://github.com/snowmanwa/CatCursor-Windows-rust/releases/tag/v0.5.0",
            "https://github.com.evil.example/snowmanwa/CatCursor-Windows-rust/releases/tag/v0.5.0",
            "https://github.com/libook/CatCursor-Windows/releases/tag/v9.9.9",
            "https://github.com/snowmanwa/CatCursor-Windows-rust/releases/tag/v0.5.0-beta",
            "https://github.com/snowmanwa/CatCursor-Windows-rust/releases/tag/v0.5.0?evil=1",
            "https://github.com/snowmanwa/CatCursor-Windows-rust/releases/tag/v0.5.0#demo",
            "https://github.com/snowmanwa/CatCursor-Windows-rust/releases/tag/v0.5.0/extra",
            "https://github.com/snowmanwa/CatCursor-Windows-rust/releases/tag/v0.5.0\r\nX-Hijack: yes",
            "//github.com/snowmanwa/CatCursor-Windows-rust/releases/tag/v0.5.0",
            "/snowmanwa/CatCursor-Windows-rust/releases/tag/%760.5.0",
            "/snowmanwa/CatCursor-Windows-rust/releases/tag/../../other",
        ] { assert_eq!(release_from_redirect(302,bad),None,"{bad}"); }
        assert_eq!(release_from_redirect(200,&expected.url()),None);
        assert_eq!(release_from_redirect(304,&expected.url()),None);
        assert_eq!(release_from_redirect(302,&"x".repeat(1025)),None);
    }
    #[test]
    fn cache_throttle_success_failure_and_new_version() {
        let mut s=Store::default();
        let installed=version("0.4");
        assert!(s.due(100));
        s.begin(100); s.complete(100,Some(release("v0.5.0")));
        assert!(!s.due(100+CHECK_SECS-1));
        let r=s.candidate(installed,101).unwrap();
        s.acknowledge(&r,101);
        assert!(s.candidate(installed,102).is_none());
        // A new check exactly 24 hours after attempt can occur before
        // the 24h user-notification timestamp. Wake again at its deadline.
        s.begin(100+CHECK_SECS);s.complete(100+CHECK_SECS,Some(r.clone()));
        assert_eq!(s.notice_delay(installed,100+CHECK_SECS),Some(Duration::from_secs(1)));
        assert_eq!(s.candidate(installed,101+CHECK_SECS),Some(r.clone()));
        s.begin(100);s.complete(100,Some(r.clone()));
        assert_eq!(Store::parse(&s.serialize()),Some(s.clone()));
        assert!(s.due(100+CHECK_SECS));
        s.begin(100+CHECK_SECS);s.complete(100+CHECK_SECS,None);
        assert_eq!(s.latest,Some(r.clone()));
        assert!(s.candidate(installed,100+CHECK_SECS).is_none());
        assert!(s.due(99), "clock rollback must not postpone forever");
        s.begin(200+CHECK_SECS);s.complete(200+CHECK_SECS,Some(release("v0.6.0")));
        assert_eq!(s.candidate(installed,200+CHECK_SECS).unwrap().tag(),"v0.6.0");
    }
    #[test]
    fn malformed_or_oversized_cache_fails_closed() {
        assert!(Store::parse("bad").is_none());
        assert!(Store::parse("CCUPDATE1\nlast_ok=1\n").is_none());
        assert!(Store::parse("CCUPDATE1\nlast_ok=0\nlatest=v0.5\n").is_none());
        assert!(Store::parse("CCUPDATE1\nlast_ok=0\nlast_ok=1\n").is_none());
        assert!(Store::parse("CCUPDATE1\nlast_ok=0\nlatest=https://evil.example\n").is_none());
        assert!(Store::parse(&"x".repeat(MAX_STATE as usize+1)).is_none());
    }
    #[test]
    fn disabled_then_enabled_async_one_notice_and_restart() {
        let calls=Arc::new(AtomicUsize::new(0));
        let t=calls.clone();let (tx,rx)=mpsc::channel();
        let p=temp("restart");
        let f:Arc<Fetch>=Arc::new(move |active| { assert!(active());t.fetch_add(1,Ordering::SeqCst);Some(release("v0.5.0")) });
        let wake:Arc<Notify>=Arc::new(move || {tx.send(()).unwrap();});
        let mut c=Checker::spawn(false,version("0.4"),Some(p.clone()),f.clone(),wake.clone());
        thread::sleep(Duration::from_millis(30));
        assert_eq!(calls.load(Ordering::SeqCst),0);
        assert!(c.take_notice().is_none());
        c.set_enabled(true);rx.recv_timeout(Duration::from_secs(3)).unwrap();
        assert_eq!(calls.load(Ordering::SeqCst),1);
        assert_eq!(c.take_notice().unwrap().tag(),"v0.5.0");
        assert!(c.take_notice().is_none());
        c.set_enabled(false);c.set_enabled(true);
        thread::sleep(Duration::from_millis(30));
        assert!(c.take_notice().is_none());assert_eq!(calls.load(Ordering::SeqCst),1);
        c.shutdown_join();
        let mut c=Checker::spawn(true,version("0.4"),Some(p.clone()),f,wake);
        thread::sleep(Duration::from_millis(30));
        assert!(c.take_notice().is_none());assert_eq!(calls.load(Ordering::SeqCst),1);
        c.shutdown_join();
        let _=fs::remove_dir_all(p.parent().unwrap());
    }
    #[test]
    fn disabling_in_flight_discards_and_shutdown_wakes() {
        let (started_tx,started_rx)=mpsc::channel();
        let (finish_tx,finish_rx)=mpsc::channel();
        let finish_rx=Mutex::new(finish_rx);
        let (notice_tx,notice_rx)=mpsc::channel();
        let f:Arc<Fetch>=Arc::new(move |active|{
            assert!(active());started_tx.send(()).unwrap();
            finish_rx.lock().unwrap().recv_timeout(Duration::from_secs(3)).unwrap();
            assert!(!active());Some(release("v9.0"))
        });
        let mut c=Checker::spawn(true,version("0.4"),None,f,Arc::new(move || {notice_tx.send(()).unwrap();}));
        started_rx.recv_timeout(Duration::from_secs(3)).unwrap();
        c.set_enabled(false);finish_tx.send(()).unwrap();
        c.shutdown_join();
        assert!(c.take_notice().is_none());assert!(notice_rx.try_recv().is_err());
    }
    #[test]
    fn failed_check_is_quiet_and_cached_pending_can_wait_for_ui() {
        let (tx,rx)=mpsc::channel();
        let p=temp("failure");
        let f:Arc<Fetch>=Arc::new(move |_| {tx.send(()).unwrap();None});
        let wakes=Arc::new(AtomicUsize::new(0));let w=wakes.clone();
        let mut c=Checker::spawn(true,version("0.4"),Some(p.clone()),f,Arc::new(move || {w.fetch_add(1,Ordering::SeqCst);}));
        rx.recv_timeout(Duration::from_secs(3)).unwrap();
        c.shutdown_join();
        assert_eq!(wakes.load(Ordering::SeqCst),0);
        assert!(c.take_notice().is_none());
        assert!(!read_store(Some(&p)).last_ok);
        let mut st=Store::default();let now=now_secs();st.begin(now);st.complete(now,Some(release("v0.5")));
        save_store(Some(&p),&st).unwrap();
        let (tx,rx)=mpsc::channel();
        let mut c=Checker::spawn(true,version("0.4"),Some(p.clone()),Arc::new(|_|panic!("fresh cached result must not fetch")),
            Arc::new(move || {tx.send(()).unwrap();}));
        rx.recv_timeout(Duration::from_secs(3)).unwrap();
        // UI intentionally postpones take_notice while quiet.
        thread::sleep(Duration::from_millis(30));
        assert_eq!(c.take_notice().unwrap().tag(),"v0.5");
        assert!(c.take_notice().is_none());
        c.shutdown_join();
        let _=fs::remove_dir_all(p.parent().unwrap());
    }
}
