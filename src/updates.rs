//! Opt-in/out background update notifications for this Rust fork.
//! Bodyless HTTPS GETs of fixed GitHub latest/asset endpoints only. A bounded
//! old-name-to-new-name redirect is allowed; a pinned GitHub release CDN
//! repository ID must prove identity before notifying. No OS redirects,
//! credentials/cookies, version/preferences, mouse or audio data are submitted.
//! This checker does not download or install anything. The separate,
//! user-initiated update UI handles metadata, download and safe installation.
use std::{
    fs::{self, File, OpenOptions},
    io::{self, Read, Write},
    path::{Path, PathBuf},
    sync::{Arc, Condvar, Mutex, MutexGuard, atomic::{AtomicU64, Ordering}},
    thread,
    time::{Duration, SystemTime, UNIX_EPOCH},
};

pub const REPO: &str = "snowmanwa/CatCursor-Windows-rust";
pub const NEW_REPO: &str = "snowmanwa/ChasePaw";
pub(crate) const REPO_ID: &str = "1516715242";
pub const RELEASE_LATEST: &str = "/snowmanwa/CatCursor-Windows-rust/releases/latest";
const NEW_LATEST: &str = "/snowmanwa/ChasePaw/releases/latest";
const TAG_PATH: &str = "/snowmanwa/CatCursor-Windows-rust/releases/tag/";
const TAG_URL: &str = "https://github.com/snowmanwa/CatCursor-Windows-rust/releases/tag/";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum RepoSlug { Old, New }
impl RepoSlug {
    pub(crate) const BOTH: [Self;2] = [Self::Old, Self::New];
    pub(crate) fn full(self) -> &'static str { match self { Self::Old=>REPO, Self::New=>NEW_REPO } }
    pub(crate) fn from_full(s:&str)->Option<Self>{match s{REPO=>Some(Self::Old),NEW_REPO=>Some(Self::New),_=>None}}
    pub(crate) fn latest(self)->&'static str{match self{Self::Old=>RELEASE_LATEST,Self::New=>NEW_LATEST}}
    pub(crate) fn asset(self,tag:&str,name:&str)->String{format!("/{}/releases/download/{tag}/{name}",self.full())}
    pub(crate) fn tag_path(self,tag:&str)->String{format!("/{}/releases/tag/{tag}",self.full())}
    fn bit(self)->u8{match self{Self::Old=>1,Self::New=>2}}
    fn may_move(self,to:Self)->bool{self==Self::Old&&to==Self::New}
}
pub const INSTALLED_VERSION: &str = match option_env!("CARGO_PKG_VERSION") {
    Some(v) => v,
    None => "0.9.0", // Standalone source-test harness only.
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
    repo: RepoSlug,
}
impl Release {
    // The existing disk state deliberately remains tag-only. Its slug is not
    // identity evidence: the update UI must resolve a fresh verified release.
    fn from_tag(tag: &str) -> Option<Self> { Self::from_repo_tag(RepoSlug::Old,tag) }
    fn from_repo_tag(repo:RepoSlug,tag:&str)->Option<Self>{
        let version=Version::parse(tag)?;
        Some(Self{tag:tag.to_owned(),version,repo})
    }
    pub fn tag(&self) -> &str { &self.tag }
    pub(crate) fn repo(&self)->RepoSlug{self.repo}
    pub fn url(&self) -> String { format!("https://github.com{}", self.repo.tag_path(&self.tag)) }
    pub fn newer_than(&self, installed: Version) -> bool { self.version > installed }
}

// Accept only the fixed HTTPS origin or an absolute path on that origin.
pub(crate) fn redirect_status(status:u32)->bool{matches!(status,301|302|303|307|308)}
pub(crate) fn trusted_path<'a>(location:&'a str,host:&str,max:usize)->Option<&'a str>{
    if location.len()>max||location.bytes().any(|b|b<0x20&&b!=b'\t'||b==0x7f){return None}
    let l=location.trim_matches([' ','\t']);
    let p=if let Some(t)=l.strip_prefix("https://"){
        let (authority,_)=t.split_once('/')?;
        if authority!=host{return None}
        &t[authority.len()..]
    }else{l};
    if !p.starts_with('/')||p.starts_with("//")||p.contains(['?','#','%','\\'])
       ||!p.bytes().all(|b|(0x21..=0x7e).contains(&b)){return None}
    Some(p)
}

/// Syntax only. Network callers must prove the matching repository ID, not
/// trust a slug merely because it matches one of the two allowed names.
pub fn release_from_redirect(status:u32,location:&str)->Option<Release>{
    if !redirect_status(status){return None}
    let path=trusted_path(location,"github.com",1024)?;
    for repo in RepoSlug::BOTH{
        let prefix=format!("/{}/releases/tag/",repo.full());
        if let Some(tag)=path.strip_prefix(&prefix){return Release::from_repo_tag(repo,tag)}
    }
    None
}

// Strict CDN parser shared by the checker and downloader. Do not open a
// GitHub release asset body until its server-provided signed CDN path has the
// original repository number. Only the existing two GitHub CDN hosts are valid.
pub(crate) fn pinned_cdn_location(location:&str)->Option<(&str,&str)> {
    if location.is_empty() || location.len() > 8192
        || !location.bytes().all(|b| (0x21..=0x7e).contains(&b))
        || location.contains(['#','\\']) { return None; }
    let tail=location.strip_prefix("https://")?;
    let slash=tail.find('/')?;
    let host=&tail[..slash];
    if !matches!(host, "release-assets.githubusercontent.com"|"objects.githubusercontent.com") { return None; }
    let full=&tail[slash..];
    let path=full.split_once('?').map_or(full,|(p,_)| p);
    let mut segments=path.strip_prefix('/')?.split('/');
    let kind=segments.next()?;
    // GitHub currently emits both the unsuffixed and regional/bucket-suffixed
    // release-asset routes. The unsuffixed route is verified on the existing
    // official v0.9.1 EXE (2026-12-31, GET returned 302).
    if kind!="github-production-release-asset" {
        let suffix=kind.strip_prefix("github-production-release-asset-")?;
        if suffix.is_empty() || suffix.len()>64 || !suffix.bytes().all(|b| b.is_ascii_alphanumeric()) {return None;}
    }
    let repo=segments.next()?;
    let blob=segments.next()?;
    if repo!=REPO_ID
        || blob.is_empty() || blob.len()>128 || !blob.bytes().all(|b| b.is_ascii_hexdigit() || b==b'-')
        || segments.next().is_some() { return None; }
    Some((host,full))
}


// A source path may only change its repository slug *once*, old -> new.
// The selected release tag and exact requested filename must never change.
pub(crate) fn probe_official_asset<F>(mut repo:RepoSlug,tag:&str,name:&str,query:&mut F)->Option<(RepoSlug,String)>
where F:FnMut(&str)->Option<(u32,String)> {
    if Version::parse(tag).is_none()||name.is_empty()||name.len()>200||name=="."||name==".."
       ||!name.bytes().all(|b|b.is_ascii_alphanumeric()||matches!(b,b'.'|b'-'|b'_')){return None}
    for _ in 0..2{
        let (status,location)=query(&repo.asset(tag,name))?;
        if !redirect_status(status){return None}
        if pinned_cdn_location(&location).is_some(){return Some((repo,location))}
        let path=trusted_path(&location,"github.com",1024)?;
        if repo.may_move(RepoSlug::New)&&path==RepoSlug::New.asset(tag,name){repo=RepoSlug::New;}
        else{return None}
    }
    None
}

fn probe_name(tag:&str)->String {
    // The updater must find the official executable for its own running
    // architecture, including x64 under ARM64 emulation.
    let arch=if cfg!(target_arch="aarch64"){"arm64"}else{"x64"};
    format!("CatCursor-Rust-{tag}-Windows-{arch}.exe")
}

/// The exact latest chain is bounded to the two compiled names. If an old
/// name is reused or no longer resolves, independently try the other allowed
/// name; never follow an arbitrary Location. A wrong CDN ID cannot notify.
pub(crate) fn resolve_latest<F>(mut query:F)->Option<Release>
where F:FnMut(&str)->Option<(u32,String)> {
    let mut visited=0u8;
    for initial in RepoSlug::BOTH{
        let mut repo=initial;
        for _ in 0..2{
            if visited&repo.bit()!=0{break}
            visited|=repo.bit();
            let Some((status,location))=query(repo.latest())else{break};
            if !redirect_status(status){break}
            if let Some(r)=release_from_redirect(status,&location){
                if r.repo!=repo&&!repo.may_move(r.repo){break}
                // Direct old->new/tag is also a valid migration response.
                // Probe in the final slug; do not trust a spoofed tag alone.
                if let Some((proved,_))=probe_official_asset(r.repo,r.tag(),&probe_name(r.tag()),&mut query){
                    return Release::from_repo_tag(proved,r.tag());
                }
                break
            }
            let Some(path)=trusted_path(&location,"github.com",1024)else{break};
            if repo.may_move(RepoSlug::New)&&path==RepoSlug::New.latest(){repo=RepoSlug::New;}
            else{break}
        }
    }
    None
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

    // The updater is optional. Do not map WINHTTP.dll in every main and
    // recovery process via PE imports. Only a due, enabled fetch opens it.
    // Resolve an absolute system-directory path and prohibit DLL-search
    // fallback (including cwd, app directory and PATH).
    const LOAD_LIBRARY_SEARCH_SYSTEM32: u32 = 0x0000_0800;
    #[link(name="kernel32")]
    extern "system" {
        fn GetSystemDirectoryW(path: *mut u16, size: u32) -> u32;
        fn LoadLibraryExW(name: *const u16, file: H, flags: u32) -> H;
        fn GetProcAddress(module: H, name: *const u8) -> H;
        fn FreeLibrary(module: H) -> i32;
    }
    type Open = unsafe extern "system" fn(*const u16, u32, *const u16, *const u16, u32) -> H;
    type SetTimeouts = unsafe extern "system" fn(H, i32, i32, i32, i32) -> i32;
    type Connect = unsafe extern "system" fn(H, *const u16, u16, u32) -> H;
    type OpenRequest = unsafe extern "system" fn(H, *const u16, *const u16, *const u16, *const u16, *const *const u16, u32) -> H;
    type SetOption = unsafe extern "system" fn(H, u32, *const c_void, u32) -> i32;
    type SendRequest = unsafe extern "system" fn(H, *const u16, u32, *mut c_void, u32, u32, usize) -> i32;
    type ReceiveResponse = unsafe extern "system" fn(H, *mut c_void) -> i32;
    type QueryHeaders = unsafe extern "system" fn(H, u32, *const u16, *mut c_void, *mut u32, *mut u32) -> i32;
    type CloseHandle = unsafe extern "system" fn(H) -> i32;

    #[cfg(test)]
    thread_local! {
        // Thread-local: independent unit tests may run simultaneously, and
        // Windows itself may load other copies/references to WinHTTP.
        static LOAD_ATTEMPTS: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
        static SUCCESSFUL_UNLOADS: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
    }

    fn system_winhttp_path() -> Option<Vec<u16>> {
        let mut dir = [0u16; 1024];
        let n = unsafe { GetSystemDirectoryW(dir.as_mut_ptr(), dir.len() as u32) } as usize;
        if n == 0 || n >= dir.len() || dir[..n].contains(&0) { return None; }
        let mut filename = dir[..n].to_vec();
        if filename.last() != Some(&(b'\\' as u16)) { filename.push(b'\\' as u16); }
        filename.extend("winhttp.dll".encode_utf16());
        filename.push(0);
        Some(filename)
    }

    struct Module { handle:H, can_unload:std::cell::Cell<bool> }
    impl Module {
        fn new(handle:H)->Self { Self {handle,can_unload:std::cell::Cell::new(true)} }
    }
    impl Drop for Module {
        fn drop(&mut self) {
            // If an abnormal close failed, retain the module reference rather
            // than unloading while a native object might still need its code.
            if self.can_unload.get() && !self.handle.is_null() {
                let ok = unsafe { FreeLibrary(self.handle) };
                #[cfg(test)] { if ok != 0 { SUCCESSFUL_UNLOADS.with(|v| v.set(v.get() + 1)); } }
                #[cfg(not(test))] { let _ = ok; }
            }
        }
    }
    // Function table and its native module are confined to the fetch thread.
    // All function pointers are resolved before making any WinHTTP call.
    struct Api {
        _module: Module,
        open: Open,
        set_timeouts: SetTimeouts,
        connect: Connect,
        open_request: OpenRequest,
        set_option: SetOption,
        send_request: SendRequest,
        receive_response: ReceiveResponse,
        query_headers: QueryHeaders,
        close_handle: CloseHandle,
    }
    impl Api {
        fn load() -> Option<Self> {
            let filename = system_winhttp_path()?;
            #[cfg(test)] LOAD_ATTEMPTS.with(|v| v.set(v.get() + 1));
            let h = unsafe { LoadLibraryExW(filename.as_ptr(), null_mut(), LOAD_LIBRARY_SEARCH_SYSTEM32) };
            if h.is_null() { return None; }
            let module = Module::new(h);
            macro_rules! proc {
                ($name:literal, $ty:ty) => {{
                    let p = unsafe { GetProcAddress(module.handle, concat!($name, "\0").as_ptr()) };
                    if p.is_null() { return None; }
                    // Win64 and Win32 GetProcAddress return a function pointer
                    // of pointer size. The target type has its exact WINAPI ABI.
                    unsafe { std::mem::transmute::<H, $ty>(p) }
                }};
            }
            // Resolve to locals before moving the owning Module into Api.
            let open = proc!("WinHttpOpen", Open);
            let set_timeouts = proc!("WinHttpSetTimeouts", SetTimeouts);
            let connect = proc!("WinHttpConnect", Connect);
            let open_request = proc!("WinHttpOpenRequest", OpenRequest);
            let set_option = proc!("WinHttpSetOption", SetOption);
            let send_request = proc!("WinHttpSendRequest", SendRequest);
            let receive_response = proc!("WinHttpReceiveResponse", ReceiveResponse);
            let query_headers = proc!("WinHttpQueryHeaders", QueryHeaders);
            let close_handle = proc!("WinHttpCloseHandle", CloseHandle);
            Some(Self { _module: module, open, set_timeouts, connect, open_request,
                set_option, send_request, receive_response, query_headers, close_handle })
        }
    }
    // Borrowing the Api makes unloading before handle closure impossible,
    // including every early return. Request, connection, session are locals
    // created in that order, so dropping them runs in reverse order.
    struct Internet<'a> { handle: H, api: &'a Api }
    impl<'a> Internet<'a> {
        fn from(api: &'a Api, h: H) -> Option<Self> {
            (!h.is_null()).then(|| Self { handle: h, api })
        }
        fn option(&self, option: u32, value: u32) -> bool {
            unsafe { (self.api.set_option)(self.handle, option, (&value as *const u32).cast(), 4) != 0 }
        }
    }
    impl Drop for Internet<'_> {
        fn drop(&mut self) {
            if unsafe { (self.api.close_handle)(self.handle) } == 0 {
                self.api._module.can_unload.set(false);
            }
        }
    }
    fn wide(s: &str) -> Vec<u16> { s.encode_utf16().chain(Some(0)).collect() }
    pub(super) fn fetch_latest(active: &dyn Fn() -> bool) -> Option<Release> {
        if !active() { return None; }
        let api = Api::load()?;
        if !active() { return None; }
        fetch_with(&api, active)
    }
    fn fetch_with(api: &Api, active: &dyn Fn() -> bool) -> Option<Release> {
        if !active() { return None; }
        let agent = wide("CatCursorRust");
        let session = Internet::from(api, unsafe { (api.open)(agent.as_ptr(), ACCESS_AUTOMATIC_PROXY, null(), null(), 0) })?;
        if unsafe { (api.set_timeouts)(session.handle, 5000,5000,5000,10000) } == 0 || !active(){return None}
        let start=std::time::Instant::now();
        let allowed=||active()&&start.elapsed()<=Duration::from_secs(40);
        // resolve_latest uses only the known GitHub origin and exact paths.
        // Probe the CDN Location header without fetching the executable/body.
        resolve_latest(|path|query_redirect(&session,path,&allowed))
    }

    fn query_redirect(session:&Internet<'_>,path:&str,active:&dyn Fn()->bool)->Option<(u32,String)> {
        if !active(){return None}
        let api=session.api;
        let server=wide("github.com");
        let connection=Internet::from(api,unsafe{(api.connect)(session.handle,server.as_ptr(),INTERNET_DEFAULT_HTTPS_PORT,0)})?;
        if !active(){return None}
        let verb=wide("GET");
        let path=wide(path);
        let request=Internet::from(api,unsafe{(api.open_request)(connection.handle,verb.as_ptr(),path.as_ptr(),null(),null(),null(),FLAG_SECURE)})?;
        if !request.option(OPTION_REDIRECT_POLICY,REDIRECT_POLICY_NEVER)
            ||!request.option(OPTION_DISABLE_FEATURE,DISABLE_COOKIES|DISABLE_REDIRECTS|DISABLE_AUTHENTICATION)
            ||!active(){return None}
        let header=wide("Accept: text/html\r\n");
        if unsafe{(api.send_request)(request.handle,header.as_ptr(),(header.len()-1)as u32,null_mut(),0,0,0)}==0
            ||!active()||unsafe{(api.receive_response)(request.handle,null_mut())}==0||!active(){return None}
        let mut status=0u32;let mut length=4u32;
        if unsafe{(api.query_headers)(request.handle,QUERY_STATUS_CODE|QUERY_FLAG_NUMBER,null(),(&mut status as*mut u32).cast(),&mut length,null_mut())}==0||length!=4{return None}
        if !redirect_status(status){return Some((status,String::new()))}
        let mut buffer=[0u16;8193];let mut bytes=(buffer.len()*2)as u32;
        if unsafe{(api.query_headers)(request.handle,QUERY_LOCATION,null(),buffer.as_mut_ptr().cast(),&mut bytes,null_mut())}==0||bytes%2!=0||bytes as usize>buffer.len()*2{return None}
        let units=&buffer[..bytes as usize/2];let units=units.strip_suffix(&[0u16]).unwrap_or(units);
        if units.is_empty()||units.contains(&0)||!active(){return None}
        Some((status,String::from_utf16(units).ok()?))
    }

    #[cfg(test)]
    mod dynamic_tests {
        use super::*;
        use std::cell::RefCell;

        #[derive(Debug, PartialEq, Eq)]
        enum Call {
            Open(String,u32,bool,u32),
            Timeouts(usize,[i32;4]),
            Connect(usize,String,u16,u32),
            Request(usize,String,String,bool,u32),
            Option(usize,u32,u32),
            Send(usize,String,u32,bool,u32,u32,usize),
            Receive(usize,bool),
            Query(usize,u32),
            Close(usize),
        }
        struct Trace {
            calls: Vec<Call>, status:u32, location:Vec<u16>, asset_request:bool, asset_location:Vec<u16>,
            bad_option:Option<u32>, bad_close:Option<usize>, cancel_on_receive:bool, active:bool,
        }
        impl Default for Trace {
            fn default()->Self{Self{calls:Vec::new(),status:302,
                location:format!("{TAG_URL}v99999.1.0").encode_utf16().collect(),
                asset_request:false,asset_location:"https://release-assets.githubusercontent.com/github-production-release-asset/1516715242/abcd?sig=fixture".encode_utf16().collect(),
                bad_option:None,bad_close:None,cancel_on_receive:false,active:true}}
        }
        thread_local! { static TRACE: RefCell<Trace> = RefCell::new(Trace::default()); }
        fn reset(){TRACE.with(|t|*t.borrow_mut()=Trace::default());}
        fn calls()->Vec<Call>{TRACE.with(|t|std::mem::take(&mut t.borrow_mut().calls))}
        fn active()->bool{TRACE.with(|t|t.borrow().active)}
        unsafe fn read_wide(p:*const u16)->String{
            if p.is_null(){return String::new()}
            let mut n=0;while n<4096 && *p.add(n)!=0{n+=1;}
            String::from_utf16_lossy(std::slice::from_raw_parts(p,n))
        }
        unsafe extern "system" fn m_open(agent:*const u16,access:u32,proxy:*const u16,bypass:*const u16,flags:u32)->H{
            TRACE.with(|t|t.borrow_mut().calls.push(Call::Open(read_wide(agent),access,proxy.is_null()&&bypass.is_null(),flags)));1usize as H
        }
        unsafe extern "system" fn m_timeouts(h:H,r:i32,c:i32,s:i32,v:i32)->i32{
            TRACE.with(|t|t.borrow_mut().calls.push(Call::Timeouts(h as usize,[r,c,s,v])));1
        }
        unsafe extern "system" fn m_connect(h:H,server:*const u16,port:u16,reserved:u32)->H{
            TRACE.with(|t|t.borrow_mut().calls.push(Call::Connect(h as usize,read_wide(server),port,reserved)));2usize as H
        }
        unsafe extern "system" fn m_request(h:H,verb:*const u16,path:*const u16,version:*const u16,referrer:*const u16,accept:*const *const u16,flags:u32)->H{
            TRACE.with(|t|{let mut t=t.borrow_mut();let path=read_wide(path);t.asset_request=path.contains("/releases/download/");t.calls.push(Call::Request(h as usize,read_wide(verb),path,version.is_null()&&referrer.is_null()&&accept.is_null(),flags));});3usize as H
        }
        unsafe extern "system" fn m_option(h:H,option:u32,p:*const c_void,len:u32)->i32{
            if p.is_null()||len!=4{return 0}
            TRACE.with(|t|{let mut t=t.borrow_mut();t.calls.push(Call::Option(h as usize,option,p.cast::<u32>().read_unaligned()));if t.bad_option==Some(option){0}else{1}})
        }
        unsafe extern "system" fn m_send(h:H,header:*const u16,len:u32,body:*mut c_void,body_len:u32,total:u32,ctx:usize)->i32{
            TRACE.with(|t|t.borrow_mut().calls.push(Call::Send(h as usize,read_wide(header),len,body.is_null(),body_len,total,ctx)));1
        }
        unsafe extern "system" fn m_receive(h:H,reserved:*mut c_void)->i32{
            TRACE.with(|t|{let mut t=t.borrow_mut();t.calls.push(Call::Receive(h as usize,reserved.is_null()));if t.cancel_on_receive{t.active=false;}});1
        }
        unsafe extern "system" fn m_query(h:H,level:u32,_name:*const u16,buf:*mut c_void,len:*mut u32,_index:*mut u32)->i32{
            if buf.is_null()||len.is_null(){return 0}
            TRACE.with(|t|{let mut t=t.borrow_mut();t.calls.push(Call::Query(h as usize,level));
                match level{
                    n if n == (QUERY_STATUS_CODE|QUERY_FLAG_NUMBER)=>{
                        if *len<4{return 0}buf.cast::<u32>().write_unaligned(t.status);*len=4;1
                    },
                    QUERY_LOCATION=>{
                        let location=if t.asset_request{&t.asset_location}else{&t.location};
                        let bytes=location.len()*2;
                        if bytes+2>*len as usize{return 0}
                        std::ptr::copy_nonoverlapping(location.as_ptr(),buf.cast::<u16>(),location.len());
                        *buf.cast::<u16>().add(location.len())=0;*len=bytes as u32;1
                    },
                    _=>0,
                }
            })
        }
        unsafe extern "system" fn m_close(h:H)->i32{
            TRACE.with(|t|{let mut t=t.borrow_mut();t.calls.push(Call::Close(h as usize));if t.bad_close==Some(h as usize){0}else{1}})
        }
        fn mock()->Api{Api{_module:Module::new(null_mut()),open:m_open,set_timeouts:m_timeouts,connect:m_connect,
            open_request:m_request,set_option:m_option,send_request:m_send,receive_response:m_receive,
            query_headers:m_query,close_handle:m_close}}
        fn closed(c:&[Call]){assert!(c.ends_with(&[Call::Close(3),Call::Close(2),Call::Close(1)]));}

        #[test]
        fn inactive_does_not_map_winhttp(){
            let before=LOAD_ATTEMPTS.with(std::cell::Cell::get);
            assert!(fetch_latest(&||false).is_none());
            assert_eq!(LOAD_ATTEMPTS.with(std::cell::Cell::get),before);
        }
        #[test]
        fn actual_system_exports_resolve_and_unload_without_network(){
            let p=system_winhttp_path().expect("system directory");
            assert!(String::from_utf16_lossy(&p[..p.len()-1]).to_ascii_lowercase().ends_with("\\winhttp.dll"));
            let before=LOAD_ATTEMPTS.with(std::cell::Cell::get);
            let before_free=SUCCESSFUL_UNLOADS.with(std::cell::Cell::get);
            let a=Api::load().expect("all nine required WinHTTP exports");
            assert!(!a._module.handle.is_null());
            // Deliberately do NOT invoke WinHttpOpen/Connect/SendRequest.
            drop(a);
            assert_eq!(LOAD_ATTEMPTS.with(std::cell::Cell::get),before+1);
            assert_eq!(SUCCESSFUL_UNLOADS.with(std::cell::Cell::get),before_free+1);
        }
        #[test]
        fn actual_transport_function_uses_fixed_secure_endpoint_and_reverse_raii(){
            reset();let api=mock();
            assert_eq!(fetch_with(&api,&active).unwrap().tag(),"v99999.1.0");
            let c=calls();closed(&c);
            assert_eq!(c,vec![
                Call::Open("CatCursorRust".into(),4,true,0),
                Call::Timeouts(1,[5000,5000,5000,10000]),
                Call::Connect(1,"github.com".into(),443,0),
                Call::Request(2,"GET".into(),RELEASE_LATEST.into(),true,FLAG_SECURE),
                Call::Option(3,OPTION_REDIRECT_POLICY,REDIRECT_POLICY_NEVER),
                Call::Option(3,OPTION_DISABLE_FEATURE,DISABLE_COOKIES|DISABLE_REDIRECTS|DISABLE_AUTHENTICATION),
                Call::Send(3,"Accept: text/html\r\n".into(),19,true,0,0,0),
                Call::Receive(3,true),
                Call::Query(3,QUERY_STATUS_CODE|QUERY_FLAG_NUMBER),
                Call::Query(3,QUERY_LOCATION),
                Call::Close(3),Call::Close(2),
                Call::Connect(1,"github.com".into(),443,0),
                Call::Request(2,"GET".into(),RepoSlug::Old.asset("v99999.1.0",&probe_name("v99999.1.0")),true,FLAG_SECURE),
                Call::Option(3,OPTION_REDIRECT_POLICY,REDIRECT_POLICY_NEVER),
                Call::Option(3,OPTION_DISABLE_FEATURE,DISABLE_COOKIES|DISABLE_REDIRECTS|DISABLE_AUTHENTICATION),
                Call::Send(3,"Accept: text/html\r\n".into(),19,true,0,0,0),
                Call::Receive(3,true),Call::Query(3,QUERY_STATUS_CODE|QUERY_FLAG_NUMBER),Call::Query(3,QUERY_LOCATION),
                Call::Close(3),Call::Close(2),Call::Close(1),
            ]);
        }
        #[test]
        fn close_failure_keeps_module_reference_alive(){
            reset();TRACE.with(|t|t.borrow_mut().bad_close=Some(3));
            let api=mock();let _=fetch_with(&api,&active);closed(&calls());
            assert!(!api._module.can_unload.get());
        }
        #[test]
        fn unsafe_policy_cancel_or_redirect_close_without_notification(){
            let api=mock();
            for opt in [OPTION_REDIRECT_POLICY,OPTION_DISABLE_FEATURE]{
                reset();TRACE.with(|t|t.borrow_mut().bad_option=Some(opt));
                assert!(fetch_with(&api,&active).is_none());
                let c=calls();closed(&c);assert!(!c.iter().any(|v|matches!(v,Call::Send(..))));
            }
            reset();TRACE.with(|t|t.borrow_mut().cancel_on_receive=true);
            assert!(fetch_with(&api,&active).is_none());
            let c=calls();closed(&c);assert!(!c.iter().any(|v|matches!(v,Call::Query(..))));
            for location in [
                "http://github.com/snowmanwa/CatCursor-Windows-rust/releases/tag/v99999.1.0",
                "https://github.com.example/snowmanwa/CatCursor-Windows-rust/releases/tag/v99999.1.0",
                "https://github.com/libook/CatCursor-Windows/releases/tag/v99999.1.0",
                "https://github.com/snowmanwa/CatCursor-Windows-rust/releases/tag/v99999.1.0-beta",
                "https://github.com/snowmanwa/CatCursor-Windows-rust/releases/tag/v99999.1.0\0extra",
            ]{
                reset();TRACE.with(|t|t.borrow_mut().location=location.encode_utf16().collect());
                assert!(fetch_with(&api,&active).is_none(),"{location:?}");
                closed(&calls());
            }
            reset();TRACE.with(|t|t.borrow_mut().status=200);
            assert!(fetch_with(&api,&active).is_none());closed(&calls());
        }
    }

}

#[cfg(windows)]
pub fn fetch_latest_now(active: &dyn Fn() -> bool) -> Option<Release> {
    win::fetch_latest(active)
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
    fn migrated_latest_routes_and_identity_proof() {
        let tag="v1.3.1";
        let name=probe_name(tag);
        let old_asset=RepoSlug::Old.asset(tag,&name);
        let new_asset=RepoSlug::New.asset(tag,&name);
        let old_tag=RepoSlug::Old.tag_path(tag);
        let new_tag=RepoSlug::New.tag_path(tag);
        let good="https://release-assets.githubusercontent.com/github-production-release-asset/1516715242/abcde?sig=fixture";
        let evil=good.replace(REPO_ID,"900001");
        let routes=|table:Vec<(String,u32,String)>|{
            let mut asked=Vec::new();
            let r=resolve_latest(|p|{
                asked.push(p.to_owned());
                table.iter().find(|(path,_,_)|path==p).map(|(_,status,l)|(*status,l.clone()))
            });
            (r,asked)
        };
        let (r,asked)=routes(vec![(RELEASE_LATEST.into(),302,old_tag.clone()),(old_asset.clone(),302,good.into())]);
        assert_eq!(r.unwrap().repo(),RepoSlug::Old);assert_eq!(asked,[RELEASE_LATEST.to_owned(),old_asset.clone()]);
        let (r,asked)=routes(vec![(RELEASE_LATEST.into(),301,format!("https://github.com{NEW_LATEST}")),(NEW_LATEST.into(),302,new_tag.clone()),(new_asset.clone(),302,good.into())]);
        assert_eq!(r.unwrap().url(),format!("https://github.com{new_tag}"));
        assert_eq!(asked,[RELEASE_LATEST.to_owned(),NEW_LATEST.to_owned(),new_asset.clone()]);
        // GitHub may send old/latest directly to the new numeric release tag.
        let (r,_)=routes(vec![(RELEASE_LATEST.into(),302,new_tag.clone()),(new_asset.clone(),302,good.into())]);
        assert_eq!(r.unwrap().repo(),RepoSlug::New);
        // A reused old slug is not identity evidence, even with a valid tag.
        let (r,asked)=routes(vec![(RELEASE_LATEST.into(),302,old_tag.clone()),(old_asset.clone(),302,evil.clone()),(NEW_LATEST.into(),302,new_tag.clone()),(new_asset.clone(),302,good.into())]);
        assert_eq!(r.unwrap().repo(),RepoSlug::New);assert_eq!(asked.len(),4);
        for loc in [evil.clone(),"https://github.com.evil.invalid/snowmanwa/ChasePaw/releases/latest".into(),new_asset.replace(tag,"v9.0.0"),format!("{new_asset}?inject=1"),format!("https://github.com{new_asset}/extra")]{
            let (r,_)=routes(vec![(RELEASE_LATEST.into(),302,old_tag.clone()),(old_asset.clone(),302,loc),(NEW_LATEST.into(),404,String::new())]);
            assert!(r.is_none());
        }
        // Both names now point to the wrong numeric ID.
        assert!(routes(vec![(RELEASE_LATEST.into(),302,old_tag.clone()),(old_asset,302,evil.clone()),(NEW_LATEST.into(),302,new_tag),(new_asset,302,evil)]).0.is_none());
        // Self-loop / backwards rename is never followed.
        let (r,asked)=routes(vec![(RELEASE_LATEST.into(),301,NEW_LATEST.into()),(NEW_LATEST.into(),301,RELEASE_LATEST.into())]);
        assert!(r.is_none());assert_eq!(asked.len(),2);
    }
    #[test]
    fn migration_asset_probe_never_reads_a_direct_body_or_wrong_path(){
        let tag="v1.3.1";let name=probe_name(tag);let new=RepoSlug::New.asset(tag,&name);
        let mut n=0;
        let result=probe_official_asset(RepoSlug::Old,tag,&name,&mut |p|{n+=1;match n{
            1=>Some((301,new.clone())),2=>{assert_eq!(p,new);Some((302,"https://objects.githubusercontent.com/github-production-release-asset/1516715242/abc?sig=x".into()))},_=>panic!("unbounded")
        }});
        assert_eq!(result.unwrap().0,RepoSlug::New);assert_eq!(n,2);
        for (status,l) in [(200,String::new()),(302,RepoSlug::Old.asset(tag,&name)),(302,new.replace(tag,"v1.3.2")),(302,new.replace(&name,"other.exe")),(302,"http://objects.githubusercontent.com/github-production-release-asset/1516715242/abc".into())]{
            assert!(probe_official_asset(RepoSlug::Old,tag,&name,&mut |_|Some((status,l.clone()))).is_none());
        }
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
