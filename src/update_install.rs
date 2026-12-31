//! Same-user, same-volume updater. Only the current executable may be replaced.
//! No elevation, shell, external updater service, or arbitrary destination path.
//! A short-lived verified copy of this executable waits for its real parent to
//! exit, then atomically replaces the original with a separately verified PE.
//! A named event acknowledges initialization of the new executable; failure
//! within the bounded startup window restores the byte-identical old backup.
#![cfg(windows)]

use sha2::{Digest, Sha256};
use serde_json::{json, Value};
use std::{ffi::{c_void, OsStr}, fs::{self, File, OpenOptions}, io::{self, Read, Seek, SeekFrom, Write},
    os::windows::ffi::OsStrExt, os::windows::fs::MetadataExt, path::{Component, Path, PathBuf, Prefix},
    process::{Child, Command}, ptr::{null, null_mut}, thread, time::{Duration, Instant}};

type H = *mut c_void;
const STAGE_PREFIX: &str = ".catcursor-update-";
const APPLY: &str = "--cc-update-apply";
const HEALTH: &str = "--cc-update-health";
const RECOVER: &str = "--cc-update-recover";
const RESTORE_MISSING: &str = "--cc-update-restore-missing";
const UPDATE_MUTEX: &str = "Local\\CatCursorRust.Update.Transaction";
const SETUP_MUTEX: &str = "Local\\CatCursorRust.Setup.Transaction";
const INSTANCE_MUTEX: &str = "Local\\CatCursor.Windows";
const MAX_EXE: u64 = 32 * 1024 * 1024;
const MAX_PLAN: u64 = 4096;
const REPARSE: u32 = 0x400;
const SYNCHRONIZE: u32 = 0x0010_0000;
const PROCESS_QUERY_LIMITED_INFORMATION: u32 = 0x1000;
const EVENT_MODIFY_STATE: u32 = 2;
const WAIT_OBJECT_0: u32 = 0;
const WAIT_TIMEOUT: u32 = 258;
const ERROR_ALREADY_EXISTS: u32 = 183;
const TOKEN_QUERY: u32 = 8;
const TOKEN_USER: u32 = 1;
const TOKEN_ELEVATION: u32 = 20;
const MOVEFILE_WRITE_THROUGH: u32 = 8;
const INSTALL_WAIT: Duration = Duration::from_secs(30);
const READY_WAIT: Duration = Duration::from_secs(15);
const HEALTH_WAIT: Duration = Duration::from_secs(30);
const HEALTH_GRACE: Duration = Duration::from_secs(3);

#[repr(C)] struct SecurityAttributes { length: u32, descriptor: H, inherit: i32 }
#[repr(C)] #[derive(Default)] struct FileTime { low: u32, high: u32 }
#[repr(C)] struct TokenUser { sid: H, attributes: u32 }
#[link(name="kernel32")] extern "system" {
    fn GetCurrentProcess() -> H;
    fn GetLastError() -> u32;
    fn SetLastError(code:u32);
    fn CloseHandle(h: H) -> i32;
    fn LocalFree(h: H) -> H;
    fn CreateDirectoryW(path: *const u16, sec: *const SecurityAttributes) -> i32;
    fn GetVolumeInformationW(root:*const u16, name:*mut u16, name_len:u32, serial:*mut u32, max_component:*mut u32, flags:*mut u32, fs_name:*mut u16, fs_name_len:u32)->i32;
    fn OpenProcess(access: u32, inherit: i32, pid: u32) -> H;
    fn QueryFullProcessImageNameW(h: H, flags: u32, buf: *mut u16, len: *mut u32) -> i32;
    fn GetProcessTimes(h: H, created: *mut FileTime, exit: *mut FileTime, kernel: *mut FileTime, user: *mut FileTime) -> i32;
    fn CreateMutexW(sec:*const SecurityAttributes,owner:i32,name:*const u16)->H;
    fn OpenMutexW(access:u32,inherit:i32,name:*const u16)->H;
    fn CreateEventW(sec: *const SecurityAttributes, manual: i32, initial: i32, name: *const u16) -> H;
    fn OpenEventW(access: u32, inherit: i32, name: *const u16) -> H;
    fn SetEvent(h: H) -> i32;
    fn WaitForSingleObject(h: H, timeout: u32) -> u32;
    fn ReplaceFileW(replaced: *const u16, replacement: *const u16, backup: *const u16, flags: u32, exclude: H, reserved: H) -> i32;
    fn MoveFileExW(existing: *const u16, new: *const u16, flags: u32) -> i32;
}
#[link(name="advapi32")] extern "system" {
    fn OpenProcessToken(process: H, access: u32, token: *mut H) -> i32;
    fn GetTokenInformation(token: H, class: u32, buf: H, len: u32, out: *mut u32) -> i32;
    fn ConvertSidToStringSidW(sid: H, out: *mut *mut u16) -> i32;
    fn ConvertStringSecurityDescriptorToSecurityDescriptorW(s: *const u16, revision: u32, out: *mut H, len: *mut u32) -> i32;
    // Windows RtlGenRandom (system CSPRNG; this DLL is already a dependency).
    fn SystemFunction036(buf: H, len: u32) -> u8;
}
#[link(name="user32")] extern "system" {
    fn MessageBoxW(owner: H, text: *const u16, title: *const u16, flags: u32) -> i32;
}

fn error(what: &str) -> String { format!("{what}: {}", io::Error::last_os_error()) }
fn ioerr(what: &str, e: io::Error) -> String { format!("{what}: {e}") }
fn wide(s: &OsStr) -> Vec<u16> { s.encode_wide().chain(Some(0)).collect() }
fn wide_str(s: &str) -> Vec<u16> { s.encode_utf16().chain(Some(0)).collect() }
fn wpath(p: &Path) -> Vec<u16> { wide(p.as_os_str()) }
fn hex(bytes: &[u8]) -> String { bytes.iter().map(|b| format!("{b:02x}")).collect() }
fn canonical_hex(s: &str, chars: usize) -> bool { s.len()==chars && s.bytes().all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b)) }
fn parse_sha(s: &str) -> Option<[u8;32]> {
    if !canonical_hex(s,64) {return None}
    let mut out=[0;32]; for (i,x) in out.iter_mut().enumerate(){*x=u8::from_str_radix(&s[i*2..i*2+2],16).ok()?;} Some(out)
}
fn nonce() -> Result<String,String> {
    let mut b=[0u8;16]; if unsafe{SystemFunction036(b.as_mut_ptr().cast(),16)}==0 {return Err("System CSPRNG unavailable".into())}
    Ok(hex(&b))
}
struct Handle(H);
impl Handle {fn new(h:H, what:&str)->Result<Self,String>{if h.is_null()||h as isize == -1 {Err(error(what))}else{Ok(Self(h))}}}
impl Drop for Handle {fn drop(&mut self){unsafe{CloseHandle(self.0);}}}
struct Local(H); impl Drop for Local {fn drop(&mut self){unsafe{LocalFree(self.0);}}}
fn token()->Result<Handle,String>{let mut h=null_mut();if unsafe{OpenProcessToken(GetCurrentProcess(),TOKEN_QUERY,&mut h)}==0{return Err(error("Open update token"))}Handle::new(h,"Update token")}
fn elevated()->Result<bool,String>{let t=token()?;let(mut e,mut len)=(0u32,0u32);if unsafe{GetTokenInformation(t.0,TOKEN_ELEVATION,(&mut e as *mut u32).cast(),4,&mut len)}==0||len!=4{return Err(error("Read token elevation"))}Ok(e!=0)}
fn ensure_non_elevated()->Result<(),String>{if elevated()?{Err("Automatic update is unavailable while running as administrator. Restart normally or download manually from GitHub.".into())}else{Ok(())}}
fn private_security()->Result<(Local,SecurityAttributes),String>{
    let t=token()?;let mut len=0u32;unsafe{GetTokenInformation(t.0,TOKEN_USER,null_mut(),0,&mut len);}
    if len==0||len>65536{return Err("Invalid token user size".into())}
    // TokenUser contains a pointer and therefore requires pointer alignment.
    let mut data=vec![0usize;(len as usize + std::mem::size_of::<usize>()-1)/std::mem::size_of::<usize>()];
    if unsafe{GetTokenInformation(t.0,TOKEN_USER,data.as_mut_ptr().cast(),len,&mut len)}==0{return Err(error("Read update token user"))}
    let u=unsafe{&*data.as_ptr().cast::<TokenUser>()};let mut sid=null_mut();
    if unsafe{ConvertSidToStringSidW(u.sid,&mut sid)}==0||sid.is_null(){return Err(error("Convert update SID"))}
    let _sid=Local(sid.cast());let mut n=0usize;while n<256&&unsafe{*sid.add(n)}!=0{n+=1;}if n==256{return Err("Oversize SID".into())}
    let sid_str=String::from_utf16(unsafe{std::slice::from_raw_parts(sid,n)}).map_err(|_|"Invalid SID".to_string())?;
    if !sid_str.starts_with("S-1-")||!sid_str[2..].bytes().all(|b| b.is_ascii_digit()||b==b'-'){return Err("Invalid SID syntax".into())}
    // Protected DACL: current token user and SYSTEM only, inherited by files.
    let s=wide_str(&format!("D:P(A;OICI;FA;;;{sid_str})(A;OICI;FA;;;SY)"));let mut d=null_mut();
    if unsafe{ConvertStringSecurityDescriptorToSecurityDescriptorW(s.as_ptr(),1,&mut d,null_mut())}==0||d.is_null(){return Err(error("Create private update ACL"))}
    let sec=SecurityAttributes{length:std::mem::size_of::<SecurityAttributes>() as u32,descriptor:d,inherit:0};Ok((Local(d),sec))
}
// The named mutex is an existence gate, never an owned/thread-affine lock.
// Stage can transfer its HANDLE from the download worker to the app thread.
struct UpdateGate{_handle:Handle}
unsafe impl Send for UpdateGate {}
fn mutex_present(name:&str)->Result<bool,String>{
    let name=wide_str(name);
    let raw=unsafe{SetLastError(0);OpenMutexW(SYNCHRONIZE,0,name.as_ptr())};
    let last=unsafe{GetLastError()};
    if raw.is_null(){return if last==2{Ok(false)}else{Err(format!("Cannot inspect update/Setup mutex (Windows error {last})"))}}
    let _h=Handle::new(raw,"Inspect update mutex")?;Ok(true)
}
fn setup_clear()->Result<(),String>{if mutex_present(SETUP_MUTEX)?{Err("Setup or uninstall is in progress. Retry after it finishes.".into())}else{Ok(())}}
fn new_gate()->Result<UpdateGate,String>{
    setup_clear()?;let (_d,sec)=private_security()?;let name=wide_str(UPDATE_MUTEX);
    let raw=unsafe{SetLastError(0);CreateMutexW(&sec,0,name.as_ptr())};let last=unsafe{GetLastError()};
    let h=Handle::new(raw,"Create update transaction gate")?;
    if last==ERROR_ALREADY_EXISTS{return Err("Another update is already in progress.".into())}
    setup_clear()?;Ok(UpdateGate{_handle:h})
}
fn joined_gate()->Result<UpdateGate,String>{
    let n=wide_str(UPDATE_MUTEX);
    let h=Handle::new(unsafe{OpenMutexW(SYNCHRONIZE,0,n.as_ptr())},"Open live update transaction gate")?;
    Ok(UpdateGate{_handle:h})
}
fn hold_instance()->Result<Handle,String>{
    let n=wide_str(INSTANCE_MUTEX);
    Handle::new(unsafe{OpenMutexW(SYNCHRONIZE,0,n.as_ptr())},"Hold original instance across update")
}
/// Check before AND after acquiring Single. Existing Setup sees the legacy
/// Single mutex; new Setup also holds its own gate while modifying files.
pub fn startup_gate(verified_health:bool)->Result<(),String>{
    setup_clear()?;
    if !verified_health&&mutex_present(UPDATE_MUTEX)?{return Err("ChasePaw is updating; wait for it to restart.".into())}Ok(())
}
fn regular(p:&Path)->Result<fs::Metadata,String>{let m=fs::symlink_metadata(p).map_err(|e|ioerr("Read update file metadata",e))?;if !m.is_file()||m.file_attributes()&REPARSE!=0{return Err("Update file must be a regular, non-reparse file".into())}Ok(m)}
fn directory(p:&Path)->Result<(),String>{let m=fs::symlink_metadata(p).map_err(|e|ioerr("Read update directory metadata",e))?;if !m.is_dir()||m.file_attributes()&REPARSE!=0{return Err("Update directory must not be a reparse point".into())}Ok(())}
fn local_absolute(p:&Path)->bool{
    matches!(p.components().next(),Some(Component::Prefix(x)) if matches!(x.kind(),Prefix::Disk(_)|Prefix::VerbatimDisk(_)))&&p.is_absolute()
}
fn check_volume_acl(p:&Path)->Result<(),String>{
    let Some(Component::Prefix(prefix))=p.components().next()else{return Err("Missing local drive".into())};
    let drive=match prefix.kind(){Prefix::Disk(d)|Prefix::VerbatimDisk(d)=>d,_=>return Err("Automatic update requires a local drive".into())};
    let root=[u16::from(drive),b':' as u16,b'\\' as u16,0];let mut flags=0u32;
    if unsafe{GetVolumeInformationW(root.as_ptr(),null_mut(),0,null_mut(),null_mut(),&mut flags,null_mut(),0)}==0{return Err(error("Check private update volume"))}
    if flags&8==0{return Err("This volume does not support persistent ACLs; update manually from the official release".into())}Ok(())
}
fn check_ancestors(p:&Path)->Result<(),String>{
    if !local_absolute(p){return Err("Automatic update supports a local drive path only".into())}
    for a in p.ancestors(){if !a.is_absolute(){break}directory(a)?;}Ok(())
}
fn validate_path(p:&Path)->Result<PathBuf,String>{
    regular(p)?;check_ancestors(p.parent().ok_or("Executable has no parent directory")?)?;
    let c=fs::canonicalize(p).map_err(|e|ioerr("Canonicalize update executable",e))?;
    if !local_absolute(&c){return Err("Executable must be on a local drive".into())}
    regular(&c)?;check_ancestors(c.parent().ok_or("Executable has no parent directory")?)?;Ok(c)
}
fn safe_basename(s:&str)->bool{
    if s.len()<5||s.encode_utf16().count()>240||!s.to_ascii_lowercase().ends_with(".exe")||s.ends_with(['.',' '])||s.starts_with(' ')||s.chars().any(|c|c.is_control()||"<>:\"/\\|?*".contains(c)){return false}
    if Path::new(s).components().count()!=1||!matches!(Path::new(s).components().next(),Some(Component::Normal(_))){return false}
    let first=s.split('.').next().unwrap_or("").trim_end_matches(' ').to_ascii_uppercase();
    if matches!(first.as_str(),"CON"|"PRN"|"AUX"|"NUL"|"CLOCK$"|"CONIN$"|"CONOUT$"){return false}
    if let Some(t)=first.strip_prefix("COM").or_else(||first.strip_prefix("LPT")){if matches!(t,"1"|"2"|"3"|"4"|"5"|"6"|"7"|"8"|"9"|"¹"|"²"|"³"){return false}}
    true
}
#[derive(Clone,Copy,Debug,Eq,PartialEq)] struct Fingerprint {size:u64,sha:[u8;32]}
fn exe_fingerprint(p:&Path)->Result<Fingerprint,String>{
    let m=regular(p)?;let size=m.len();if !(128..=MAX_EXE).contains(&size){return Err("Executable length out of range".into())}
    let mut f=File::open(p).map_err(|e|ioerr("Open update executable",e))?;
    let mut dos=[0u8;64];f.read_exact(&mut dos).map_err(|e|ioerr("Read PE DOS header",e))?;
    if &dos[..2]!=b"MZ"{return Err("Update is not a PE executable".into())}
    let off=u32::from_le_bytes(dos[60..64].try_into().unwrap()) as u64;
    if off<64||off>1024*1024||off.checked_add(26).map_or(true,|o|o>size){return Err("PE header offset out of range".into())}
    f.seek(SeekFrom::Start(off)).map_err(|e|ioerr("Seek PE header",e))?;let mut pe=[0u8;26];f.read_exact(&mut pe).map_err(|e|ioerr("Read PE header",e))?;
    let char_flags=u16::from_le_bytes([pe[22],pe[23]]);let opt_len=u16::from_le_bytes([pe[20],pe[21]]) as u64;
    if &pe[..4]!=b"PE\0\0"||u16::from_le_bytes([pe[4],pe[5]])!=crate::update_download::PE_MACHINE||u16::from_le_bytes([pe[24],pe[25]])!=0x20b||char_flags&2==0||char_flags&0x2000!=0||opt_len<2||off+24+opt_len>size{return Err("Expected a Windows executable matching the running architecture".into())}
    f.seek(SeekFrom::Start(0)).map_err(|e|ioerr("Rewind update executable",e))?;let mut hash=Sha256::new();let mut count=0u64;let mut b=[0u8;65536];
    loop{let n=f.read(&mut b).map_err(|e|ioerr("Hash executable",e))?;if n==0{break}count+=n as u64;if count>size{return Err("Executable changed while hashing".into())}hash.update(&b[..n]);}
    if count!=size{return Err("Incomplete executable".into())}Ok(Fingerprint{size,sha:hash.finalize().into()})
}
fn check_fp(p:&Path,f:Fingerprint)->Result<(),String>{if exe_fingerprint(p)?!=f{Err("Executable SHA-256 or length does not match the verified update plan".into())}else{Ok(())}}
fn write_new(p:&Path,b:&[u8])->Result<(),String>{let mut f=OpenOptions::new().write(true).create_new(true).open(p).map_err(|e|ioerr("Create update metadata",e))?;f.write_all(b).and_then(|_|f.sync_all()).map_err(|e|ioerr("Write durable update metadata",e))}
fn read_bounded(p:&Path,max:u64)->Result<Vec<u8>,String>{if regular(p)?.len()>max{return Err("Oversized update metadata".into())}let mut b=Vec::new();File::open(p).map_err(|e|ioerr("Open update metadata",e))?.take(max+1).read_to_end(&mut b).map_err(|e|ioerr("Read update metadata",e))?;if b.len() as u64>max{return Err("Oversized update metadata".into())}Ok(b)}
fn copy_new(from:&Path,to:&Path,f:Fingerprint)->Result<(),String>{check_fp(from,f)?;let mut src=File::open(from).map_err(|e|ioerr("Open helper source",e))?;let mut dst=OpenOptions::new().create_new(true).write(true).open(to).map_err(|e|ioerr("Create verified helper",e))?;let n=io::copy(&mut src,&mut dst).map_err(|e|ioerr("Copy helper",e))?;if n!=f.size{return Err("Helper copy length mismatch".into())}dst.sync_all().map_err(|e|ioerr("Sync helper",e))?;drop(dst);check_fp(to,f)}
fn created(h:H)->Result<u64,String>{let(mut c,mut e,mut k,mut u)=(FileTime::default(),FileTime::default(),FileTime::default(),FileTime::default());if unsafe{GetProcessTimes(h,&mut c,&mut e,&mut k,&mut u)}==0{return Err(error("Read process creation time"))}Ok((u64::from(c.high)<<32)|u64::from(c.low))}
fn process_path(h:H)->Result<PathBuf,String>{use std::os::windows::ffi::OsStringExt;let mut b=vec![0u16;32768];let mut n=b.len() as u32;if unsafe{QueryFullProcessImageNameW(h,0,b.as_mut_ptr(),&mut n)}==0||n==0||n as usize>=b.len(){return Err(error("Read parent executable identity"))}validate_path(Path::new(&std::ffi::OsString::from_wide(&b[..n as usize])))}
fn event_name(nonce:&str,role:&str)->Vec<u16>{wide_str(&format!("Local\\CatCursorRust.Update.{role}.{nonce}"))}
fn create_event(n:&str,role:&str)->Result<Handle,String>{let name=event_name(n,role);let (_d,sec)=private_security()?;let raw=unsafe{SetLastError(0);CreateEventW(&sec,1,0,name.as_ptr())};let last=unsafe{GetLastError()};let h=Handle::new(raw,"Create update event")?;if last==ERROR_ALREADY_EXISTS{return Err("Update event already exists".into())}Ok(h)}
fn open_event(n:&str,role:&str,access:u32)->Result<Handle,String>{let name=event_name(n,role);Handle::new(unsafe{OpenEventW(access,0,name.as_ptr())},"Open update event")}
fn set(h:&Handle)->Result<(),String>{if unsafe{SetEvent(h.0)}==0{Err(error("Signal update event"))}else{Ok(())}}
fn wait(h:&Handle,ms:u32)->Result<bool,String>{match unsafe{WaitForSingleObject(h.0,ms)}{WAIT_OBJECT_0=>Ok(true),WAIT_TIMEOUT=>Ok(false),_=>Err(error("Wait on update event/process"))}}
fn numeric_tag(t:&str)->bool{let Some(v)=t.strip_prefix('v')else{return false};let a:Vec<_>=v.split('.').collect();a.len()==3&&a.iter().all(|p|!p.is_empty()&&p.len()<=6&&p.bytes().all(|b|b.is_ascii_digit())&&(p.len()==1||!p.starts_with('0'))&&p.parse::<u32>().is_ok_and(|v|v<=100000))}
fn valid_tag(t:&str)->bool{numeric_tag(t)&&crate::updates::is_newer(env!("CARGO_PKG_VERSION"),t)}

#[derive(Clone,Debug)] struct Plan{nonce:String,tag:String,name:String,parent_pid:u32,parent_created:u64,old:Fingerprint,new:Fingerprint}
impl Plan{
    fn bytes(&self)->Vec<u8>{serde_json::to_vec(&json!({"format":"CCUPDATE2","nonce":self.nonce,"tag":self.tag,"name":self.name,"parent_pid":self.parent_pid,"parent_created":self.parent_created,"old_size":self.old.size,"old_sha":hex(&self.old.sha),"new_size":self.new.size,"new_sha":hex(&self.new.sha)})).expect("serialize fixed update plan")}
    fn parse(bytes:&[u8])->Result<Self,String>{Self::parse_inner(bytes,true)}
    fn parse_inner(bytes:&[u8],require_newer:bool)->Result<Self,String>{
        if bytes.len() as u64>MAX_PLAN{return Err("Oversized update plan".into())}let v:Value=serde_json::from_slice(bytes).map_err(|_|"Invalid update plan JSON")?;let o=v.as_object().ok_or("Update plan must be an object")?;
        if o.len()!=10||v.get("format").and_then(Value::as_str)!=Some("CCUPDATE2"){return Err("Unsupported update plan".into())}
        let s=|k:&str|->Result<String,String>{v.get(k).and_then(Value::as_str).map(str::to_owned).ok_or_else(||format!("Missing plan {k}"))};
        let n=|k:&str|->Result<u64,String>{v.get(k).and_then(Value::as_u64).ok_or_else(||format!("Missing plan {k}"))};
        let fp=|size:&str,sha:&str|->Result<Fingerprint,String>{let size=n(size)?;let sha=parse_sha(&s(sha)?).ok_or("Malformed SHA-256")?;if !(128..=MAX_EXE).contains(&size){return Err("Update size out of range".into())}Ok(Fingerprint{size,sha})};
        let p=Self{nonce:s("nonce")?,tag:s("tag")?,name:s("name")?,parent_pid:u32::try_from(n("parent_pid")?).map_err(|_|"Invalid parent PID")?,parent_created:n("parent_created")?,old:fp("old_size","old_sha")?,new:fp("new_size","new_sha")?};
        if !canonical_hex(&p.nonce,32)||!numeric_tag(&p.tag)||(require_newer&&!valid_tag(&p.tag))||!safe_basename(&p.name)||p.parent_pid==0||p.parent_created==0||p.old.sha==p.new.sha||p.bytes()!=bytes{return Err("Invalid/noncanonical update plan".into())}Ok(p)
    }
}
// The only staging path creation is next to the canonical current executable.
// No user-supplied absolute destination path is accepted by the helper.
pub struct Stage{dir:PathBuf,candidate:PathBuf,target:PathBuf,nonce:String,original:Fingerprint,handed_off:bool,_gate:UpdateGate}
impl Stage{
    pub fn new()->Result<Self,String>{
        install_policy()?;let gate=new_gate()?;
        let target=validate_path(&std::env::current_exe().map_err(|e|ioerr("Current executable",e))?)?;
        let name=target.file_name().and_then(OsStr::to_str).filter(|n|safe_basename(n)).ok_or("Unsupported executable filename")?;
        if name.eq_ignore_ascii_case("helper.exe")&&target.parent().and_then(Path::file_name).and_then(OsStr::to_str).is_some_and(|n|n.starts_with(STAGE_PREFIX)){return Err("A staged helper cannot initiate an update".into())}
        if regular(&target)?.permissions().readonly(){return Err("Application executable is read-only; update manually".into())}
        check_volume_acl(&target)?;let original=exe_fingerprint(&target)?;let parent=target.parent().ok_or("Executable directory unavailable")?;
        let (_descriptor,sec)=private_security()?;
        for _ in 0..4{let nonce=nonce()?;let dir=parent.join(format!("{STAGE_PREFIX}{nonce}"));let w=wpath(&dir);
            if unsafe{CreateDirectoryW(w.as_ptr(),&sec)}==0{if unsafe{GetLastError()}==ERROR_ALREADY_EXISTS{continue;}return Err(error("Cannot create private same-volume update stage; use manual download"))}
            let candidate=dir.join("candidate.exe");let stage=Self{dir,candidate,target:target.clone(),nonce,original,handed_off:false,_gate:gate};directory(&stage.dir)?;return Ok(stage);
        }Err("Could not allocate unique update directory".into())
    }
    pub fn candidate(&self)->&Path{&self.candidate}
    pub fn launch(mut self,tag:&str,size:u64,sha256:[u8;32])->Result<(),String>{
        install_policy()?;if !valid_tag(tag){return Err("Update version must be a newer numeric stable tag".into())}
        check_ancestors(&self.dir)?;let new=Fingerprint{size,sha:sha256};if new.sha==self.original.sha{return Err("Candidate equals the installed executable".into())}check_fp(&self.candidate,new)?;check_fp(&self.target,self.original)?;
        let name=self.target.file_name().and_then(OsStr::to_str).filter(|s|safe_basename(s)).ok_or("Invalid target filename")?.to_owned();
        let helper=self.dir.join("helper.exe");copy_new(&self.target,&helper,self.original)?;
        let plan=Plan{nonce:self.nonce.clone(),tag:tag.into(),name,parent_pid:std::process::id(),parent_created:created(unsafe{GetCurrentProcess()})?,old:self.original,new};
        let bytes=plan.bytes();let digest=hex(&Sha256::digest(&bytes));write_new(&self.dir.join("plan.json"),&bytes)?;write_phase(&self.dir,&digest,"prepared")?;
        let ready=create_event(&self.nonce,"Ready")?;let commit=create_event(&self.nonce,"Commit")?;
        let mut child=spawn_helper(&helper,&digest)?;
        // The old app may quit immediately after launch returns. Do not return
        // success until the helper has opened/validated/held the old PID handle.
        let end=Instant::now()+READY_WAIT;
        let result=(||{loop{if child.try_wait().map_err(|e|ioerr("Poll helper",e))?.is_some(){return Err("Update helper exited before handoff".into())}if wait(&ready,100)?{break}if Instant::now()>=end{return Err("Update helper readiness timed out".into())}}set(&commit)})();
        if let Err(e)=result{let _=child.kill();let _=child.wait();return Err(e)}
        self.handed_off=true;Ok(())
    }
}
impl Drop for Stage{fn drop(&mut self){if !self.handed_off{for f in ["candidate.exe","helper.exe","plan.json","phase-prepared.txt"]{let _=fs::remove_file(self.dir.join(f));}let _=fs::remove_dir(&self.dir);}}}

fn spawn_helper(p:&Path,digest:&str)->Result<Child,String>{
    #[cfg(test)] if fixture_enabled(){return Command::new(p).args(["--exact","update_install::tests::fixture_helper","--ignored","--nocapture"]).env("CC_TEST_PLAN_SHA",digest).spawn().map_err(|e|ioerr("Start test update helper",e));}
    Command::new(p).args([APPLY,digest]).spawn().map_err(|e|ioerr("Start verified update helper",e))
}
fn spawn_new(p:&Path,n:&str)->Result<Child,String>{
    #[cfg(test)] if fixture_enabled(){return Command::new(p).args(["--exact","update_install::tests::fixture_new","--ignored","--nocapture"]).env("CC_TEST_HEALTH_NONCE",n).spawn().map_err(|e|ioerr("Start test updated application",e));}
    Command::new(p).args([HEALTH,n]).spawn().map_err(|e|ioerr("Restart updated application",e))
}
fn spawn_old(p:&Path)->Result<(),String>{
    #[cfg(test)] if fixture_enabled(){return Command::new(p).args(["--exact","update_install::tests::fixture_old","--ignored","--nocapture"]).spawn().map(|_|()).map_err(|e|ioerr("Restart test original application",e));}
    Command::new(p).spawn().map(|_|()).map_err(|e|ioerr("Restart original application",e))
}
fn replace(target:&Path,new:&Path,backup:Option<&Path>)->Result<(),String>{let a=wpath(target);let b=wpath(new);let c=backup.map(wpath);if unsafe{ReplaceFileW(a.as_ptr(),b.as_ptr(),c.as_ref().map_or(null(),|x|x.as_ptr()),0,null_mut(),null_mut())}==0{Err(error("Atomically replace application executable"))}else{Ok(())}}
fn move_missing(from:&Path,to:&Path)->Result<(),String>{let a=wpath(from);let b=wpath(to);if unsafe{MoveFileExW(a.as_ptr(),b.as_ptr(),MOVEFILE_WRITE_THROUGH)}==0{Err(error("Restore missing application"))}else{Ok(())}}
fn exists(p:&Path)->Result<bool,String>{match fs::symlink_metadata(p){Ok(_)=>Ok(true),Err(e) if e.kind()==io::ErrorKind::NotFound=>Ok(false),Err(e)=>Err(ioerr("Check update path",e))}}
fn restore_old(target:&Path,backup:&Path,p:&Plan)->Result<(),String>{
    // Never overwrite a path which changed to unrelated bytes. If the old
    // target is already intact, no recovery is needed; otherwise require the
    // exact backup and a missing or exact-new target.
    for i in 0..40{
        if check_fp(target,p.old).is_ok(){return Ok(())}
        check_fp(backup,p.old)?;
        let result=if exists(target)?{check_fp(target,p.new)?;replace(target,backup,None)}else{move_missing(backup,target)};
        if check_fp(target,p.old).is_ok(){return Ok(())}
        if i==39{return result.and_then(|_|Err("Rollback fingerprint mismatch; exact backup retained".into()))}
        thread::sleep(Duration::from_millis(250));
    }unreachable!()
}
fn install_verified(target:&Path,dir:&Path,p:&Plan)->Result<(),String>{
    let candidate=dir.join("candidate.exe");let backup=dir.join("backup.exe");check_ancestors(dir)?;check_fp(&candidate,p.new)?;check_fp(target,p.old)?;
    if exists(&backup)?{return Err("Unexpected existing update backup".into())}
    for i in 0..40{
        let result=replace(target,&candidate,Some(&backup));
        if check_fp(target,p.new).is_ok()&&check_fp(&backup,p.old).is_ok()&&!exists(&candidate)?{return Ok(())}
        // ReplaceFileW has documented partial-failure cases. Continue only
        // while every original input is still exactly intact and no backup
        // was created. Otherwise attempt exact rollback and stop.
        if !exists(&backup)?&&check_fp(target,p.old).is_ok()&&check_fp(&candidate,p.new).is_ok(){if i<39{thread::sleep(Duration::from_millis(250));continue}return result.and_then(|_|Err("Replacement did not commit".into()))}
        let r=restore_old(target,&backup,p);return Err(format!("Replacement did not commit cleanly; rollback: {}",r.err().unwrap_or_else(||"original restored".into())));
    }unreachable!()
}
fn health_wait(mut c:Child,h:&Handle)->Result<(),(String,bool)>{
    let outcome=(||{let end=Instant::now()+HEALTH_WAIT;loop{if c.try_wait().map_err(|e|ioerr("Poll updated application",e))?.is_some(){return Err("Updated application exited before startup confirmation".into())}if wait(h,100)?{break}if Instant::now()>=end{return Err("Updated application startup confirmation timed out".into())}}
        let grace=Instant::now()+HEALTH_GRACE;while Instant::now()<grace{if c.try_wait().map_err(|e|ioerr("Poll updated application",e))?.is_some(){return Err("Updated application exited during startup health grace".into())}thread::sleep(Duration::from_millis(100));}Ok(())})();
    if outcome.is_err(){// Kill only this exact Child handle; never a process name/PID search.
        let _=c.kill();let end=Instant::now()+Duration::from_secs(5);loop{match c.try_wait(){Ok(Some(_))=>break,Ok(None)=>{},Err(e)=>return Err((ioerr("Wait for failed child",e),false))}if Instant::now()>=end{return Err(("Failed update child did not exit; exact backup retained".into(),false))}thread::sleep(Duration::from_millis(100));}
    }outcome.map_err(|e|(e,true))
}
// Append-only, individually durable phase records. Fingerprints remain the
// source of truth for crashes between filesystem mutation and the next record.
const PHASES:[&str;5]=["prepared","committed","replaced","healthy","rollback"];
fn phase_path(dir:&Path,phase:&str)->PathBuf{dir.join(format!("phase-{phase}.txt"))}
fn phase_bytes(phase:&str,digest:&str)->Vec<u8>{format!("{phase}\n{digest}\n").into_bytes()}
fn has_phase(dir:&Path,digest:&str,phase:&str)->bool{
    PHASES.contains(&phase)&&read_bounded(&phase_path(dir,phase),128).ok().as_deref()==Some(phase_bytes(phase,digest).as_slice())
}
fn write_phase(dir:&Path,digest:&str,phase:&str)->Result<(),String>{
    if !PHASES.contains(&phase){return Err("Unknown update phase".into())}
    if has_phase(dir,digest,phase){return Ok(())}
    write_new(&phase_path(dir,phase),&phase_bytes(phase,digest))
}
fn mark(dir:&Path,digest:&str,result:&str)->Result<(),String>{
    let bytes=format!("{result}\n{digest}\n");if read_bounded(&dir.join("done.txt"),128).ok().as_deref()==Some(bytes.as_bytes()){return Ok(())}
    write_new(&dir.join("done.txt"),bytes.as_bytes())
}
fn committed(target:&Path,dir:&Path,p:&Plan,digest:&str,gate:UpdateGate,instance:Handle)->Result<(),String>{
    // A health event cannot be forged via path arguments and does not exist
    // until after the parent has committed. New app must explicitly signal it.
    let health=create_event(&p.nonce,"Health");let backup=dir.join("backup.exe");
    let launch=(||{let h=health?;setup_clear()?;check_ancestors(dir)?;check_fp(&dir.join("helper.exe"),p.old)?;check_fp(target,p.old)?;check_fp(&dir.join("candidate.exe"),p.new)?;write_phase(dir,digest,"committed")?;install_verified(target,dir,p)?;write_phase(dir,digest,"replaced")?;
        #[cfg(test)] if fixture_enabled()&&std::env::var("CCUPDATE_TEST_CASE").ok().as_deref()==Some("interrupted"){std::process::exit(77);}
        Ok::<_,String>((spawn_new(target,&p.nonce)?,h))})();
    let outcome=match launch{Ok((child,h))=>health_wait(child,&h),Err(e)=>Err((e,true))};
    if let Err((e,stopped))=outcome{
        if !stopped{return Err(format!("{e}. Not replacing a still-running child. The original backup is retained at {}.",backup.display()))}
        // If replacement was never attempted/failed before changing the
        // original, this verification succeeds without touching the backup.
        let recovery=restore_old(target,&backup,p);
        if recovery.is_ok(){let _=write_phase(dir,digest,"rollback").and_then(|_|mark(dir,digest,"rollback"));drop(instance);drop(gate);let restarted=spawn_old(target);return Err(format!("{e}. Original application restored. {}",restarted.err().unwrap_or_else(||"Original application restarted.".into())))}
        return Err(format!("{e}. Automatic rollback could not safely finish: {}. The original backup, if present, is retained at {}. Use the official download or restore the verified backup manually.",recovery.unwrap_err(),backup.display()))
    }
    write_phase(dir,digest,"healthy")?;mark(dir,digest,"success")?;
    let _=crate::installation::sync_installed_metadata(target,&p.tag);
    Ok(())
}
fn run_helper(digest:&str)->Result<(),String>{
    install_policy()?;
    let helper=validate_path(&std::env::current_exe().map_err(|e|ioerr("Helper executable identity",e))?)?;
    check_volume_acl(&helper)?;if helper.file_name()!=Some(OsStr::new("helper.exe")){return Err("Update helper must run from its private stage".into())}
    let dir=helper.parent().ok_or("Helper stage unavailable")?;let stage=dir.file_name().and_then(OsStr::to_str).and_then(|n|n.strip_prefix(STAGE_PREFIX)).filter(|n|canonical_hex(n,32)).ok_or("Invalid helper stage")?;
    let bytes=read_bounded(&dir.join("plan.json"),MAX_PLAN)?;if hex(&Sha256::digest(&bytes))!=digest{return Err("Update plan SHA-256 mismatch".into())}let p=Plan::parse(&bytes)?;
    if p.nonce!=stage{return Err("Stage nonce mismatch".into())}
    let target=dir.parent().ok_or("Update destination unavailable")?.join(&p.name);let target=validate_path(&target)?;
    check_fp(&helper,p.old)?;check_fp(&target,p.old)?;check_fp(&dir.join("candidate.exe"),p.new)?;
    // Hold a kernel handle to the exact original process now, while it is
    // still alive; PID reuse cannot redirect this wait after the handshake.
    let parent=Handle::new(unsafe{OpenProcess(SYNCHRONIZE|PROCESS_QUERY_LIMITED_INFORMATION,0,p.parent_pid)},"Open update parent")?;
    if wait(&parent,0)?||created(parent.0)?!=p.parent_created||process_path(parent.0)?!=target{return Err("Update parent identity mismatch".into())}
    // Open both gates while the old app still holds them. The original Single
    // mutex stays present through the replacement, including for legacy Setup.
    let gate=joined_gate()?;let instance=hold_instance()?;
    let ready=open_event(&p.nonce,"Ready",EVENT_MODIFY_STATE)?;let commit=open_event(&p.nonce,"Commit",SYNCHRONIZE)?;
    set(&ready)?;if !wait(&commit,READY_WAIT.as_millis() as u32)?{return Err("Update parent did not commit handoff".into())}
    if !wait(&parent,INSTALL_WAIT.as_millis() as u32)?{return Err("Original application did not exit; update was not applied".into())}
    // Re-verify after the parent's lifetime ended and before mutation.
    committed(&target,dir,&p,digest,gate,instance)
}
fn stage_plan(dir:&Path)->Result<(Plan,String),String>{
    let n=dir.file_name().and_then(OsStr::to_str).and_then(|s|s.strip_prefix(STAGE_PREFIX)).filter(|s|canonical_hex(s,32)).ok_or("Invalid update stage name")?;
    check_ancestors(dir)?;
    let bytes=read_bounded(&dir.join("plan.json"),MAX_PLAN)?;let p=Plan::parse_inner(&bytes,false)?;
    if p.nonce!=n{return Err("Stage nonce mismatch".into())}
    Ok((p,hex(&Sha256::digest(&bytes))))
}
/// Legacy v1.0.0 helpers have no phase record/transaction gate but still have a
/// genuine private Health event, a canonical plan, exact same-arch candidate
/// installed at the expected target, and the verified original helper/backup.
pub struct HealthHandoff{pub reuse_instance:bool,_claim:Handle}
fn claim_health(n:&str)->Result<Handle,String>{
    let (_d,sec)=private_security()?;let name=wide_str(&format!("Local\\CatCursorRust.Update.HealthChild.{n}"));
    let raw=unsafe{SetLastError(0);CreateMutexW(&sec,0,name.as_ptr())};let last=unsafe{GetLastError()};
    let h=Handle::new(raw,"Claim verified health startup")?;
    if last==ERROR_ALREADY_EXISTS{return Err("Another health instance was already created".into())}Ok(h)
}
pub fn validate_health(n:&str)->Result<HealthHandoff,String>{
    let exe=std::env::current_exe().map_err(|e|ioerr("Health startup executable",e))?;
    validate_health_target(n,&exe,env!("CARGO_PKG_VERSION"))
}
fn validate_health_target(n:&str,exe:&Path,version:&str)->Result<HealthHandoff,String>{
    if !canonical_hex(n,32){return Err("Invalid update startup nonce".into())}
    let target=validate_path(exe)?;
    let dir=target.parent().ok_or("Health startup directory unavailable")?.join(format!("{STAGE_PREFIX}{n}"));
    let(p,digest)=stage_plan(&dir)?;
    if p.name!=target.file_name().and_then(OsStr::to_str).unwrap_or("")||p.tag.strip_prefix('v')!=Some(version){return Err("Health startup target/version mismatch".into())}
    check_fp(&target,p.new)?;check_fp(&dir.join("helper.exe"),p.old)?;check_fp(&dir.join("backup.exe"),p.old)?;
    let _event=open_event(n,"Health",EVENT_MODIFY_STATE)?;
    if has_phase(&dir,&digest,"committed") {
        if !has_phase(&dir,&digest,"replaced")||!mutex_present(UPDATE_MUTEX)?||!mutex_present(INSTANCE_MUTEX)?{return Err("Incomplete update health handoff".into())}
        Ok(HealthHandoff{reuse_instance:true,_claim:claim_health(n)?})
    } else {
        // An old updater could not have joined these gates. Never use this
        // compatibility path for a new updater or a competing transaction.
        if exists(&phase_path(&dir,"prepared"))?||mutex_present(UPDATE_MUTEX)?{return Err("Unverified update health handoff".into())}
        Ok(HealthHandoff{reuse_instance:false,_claim:claim_health(n)?})
    }
}
fn recovery_helper_path(dir:&Path)->PathBuf{dir.join("recovery.exe")}
fn start_recovery(target:&Path,dir:&Path,p:&Plan,digest:&str)->Result<(),String>{
    install_policy()?;let gate=new_gate()?;check_fp(target,p.new)?;check_fp(&dir.join("helper.exe"),p.old)?;check_fp(&dir.join("backup.exe"),p.old)?;
    let recovery=recovery_helper_path(dir);
    if exists(&recovery)?{check_fp(&recovery,p.new)?;}else{copy_new(target,&recovery,p.new)?;}
    let ready=create_event(&p.nonce,"RecoveryReady")?;let commit=create_event(&p.nonce,"RecoveryCommit")?;
    let parent=std::process::id().to_string();let c=created(unsafe{GetCurrentProcess()})?.to_string();
    let mut child={
        #[cfg(test)] {if fixture_enabled(){Command::new(&recovery).args(["--exact","update_install::tests::fixture_recovery_helper","--ignored","--nocapture"]).env("CC_TEST_PLAN_SHA",digest).env("CC_TEST_RECOVERY_PARENT",&parent).env("CC_TEST_RECOVERY_CREATED",&c).spawn()}else{Command::new(&recovery).args([RECOVER,digest,&parent,&c]).spawn()}}
        #[cfg(not(test))] {Command::new(&recovery).args([RECOVER,digest,&parent,&c]).spawn()}
    }.map_err(|e|ioerr("Start verified update recovery",e))?;
    let end=Instant::now()+READY_WAIT;
    let result=(||{loop{if child.try_wait().map_err(|e|ioerr("Poll recovery helper",e))?.is_some(){return Err("Recovery helper exited before handoff".into())}if wait(&ready,100)?{break}if Instant::now()>=end{return Err("Recovery helper readiness timed out".into())}}set(&commit)})();
    if let Err(e)=result{let _=child.kill();let _=child.wait();return Err(e)}
    drop(gate);Ok(())
}
fn run_recovery(digest:&str,pid:u32,when:u64)->Result<(),String>{
    install_policy()?;
    let me=validate_path(&std::env::current_exe().map_err(|e|ioerr("Recovery helper identity",e))?)?;
    if me.file_name()!=Some(OsStr::new("recovery.exe")){return Err("Recovery helper must run from the verified stage".into())}
    let dir=me.parent().ok_or("Recovery stage unavailable")?;let(p,actual)=stage_plan(dir)?;
    if actual!=digest||exists(&dir.join("done.txt"))?||has_phase(dir,digest,"healthy"){return Err("Recovery plan is not pending".into())}
    let target=validate_path(&dir.parent().ok_or("Recovery destination unavailable")?.join(&p.name))?;
    check_fp(&me,p.new)?;check_fp(&target,p.new)?;check_fp(&dir.join("helper.exe"),p.old)?;check_fp(&dir.join("backup.exe"),p.old)?;
    let gate=joined_gate()?;let instance=hold_instance()?;
    let parent=Handle::new(unsafe{OpenProcess(SYNCHRONIZE|PROCESS_QUERY_LIMITED_INFORMATION,0,pid)},"Open recovery parent")?;
    if wait(&parent,0)?||created(parent.0)?!=when||process_path(parent.0)?!=target{return Err("Recovery parent identity mismatch".into())}
    let ready=open_event(&p.nonce,"RecoveryReady",EVENT_MODIFY_STATE)?;let commit=open_event(&p.nonce,"RecoveryCommit",SYNCHRONIZE)?;
    set(&ready)?;if !wait(&commit,READY_WAIT.as_millis()as u32)?{return Err("Recovery parent did not commit".into())}
    if !wait(&parent,INSTALL_WAIT.as_millis()as u32)?{return Err("Recovery parent did not exit".into())}
    setup_clear()?;check_ancestors(dir)?;restore_old(&target,&dir.join("backup.exe"),&p)?;
    let completion=write_phase(dir,digest,"rollback").and_then(|_|mark(dir,digest,"rollback"));
    drop(instance);drop(gate);spawn_old(&target)?;completion
}
#[derive(Clone,Copy,Debug,Eq,PartialEq)]
enum Pending{Ignore,OldIntact,HealthyNew,RollbackNew,Unsafe}
fn pending_action(target:Option<Fingerprint>,backup:Option<Fingerprint>,p:&Plan,healthy:bool,done:bool)->Pending{
    if done{return Pending::Ignore}
    if target==Some(p.old){return if backup.is_none()||backup==Some(p.old){Pending::OldIntact}else{Pending::Unsafe}}
    if target==Some(p.new)&&backup==Some(p.old){return if healthy{Pending::HealthyNew}else{Pending::RollbackNew}}
    Pending::Unsafe
}
/// Ordinary startup can repair an interrupted update (including legacy v1.0
/// stages) before opening a UI or changing cursor settings. Never replace the
/// running target directly: launch a fingerprint-matched recovery helper,
/// authenticate the exact parent PID/creation time, then return to let it exit.
pub fn recover_interrupted()->Result<bool,String>{
    if install_policy().is_err(){return Ok(false)}
    let target=match std::env::current_exe().ok().and_then(|e|validate_path(&e).ok()){Some(t)=>t,None=>return Ok(false)};
    let Some(parent)=target.parent()else{return Ok(false)};let Some(name)=target.file_name().and_then(OsStr::to_str)else{return Ok(false)};
    let Ok(entries)=fs::read_dir(parent)else{return Ok(false)};
    let mut current=None;
    for e in entries.take(4096).flatten(){
        let dir=e.path();let Ok((p,digest))=stage_plan(&dir)else{continue};
        if p.name!=name||check_fp(&dir.join("helper.exe"),p.old).is_err(){continue}
        let current=match current{Some(f)=>f,None=>{let f=exe_fingerprint(&target)?;current=Some(f);f}};
        if current!=p.old&&current!=p.new{continue}
        let done=read_bounded(&dir.join("done.txt"),128).ok();
        let completed=done.as_deref()==Some(format!("success\n{digest}\n").as_bytes())||done.as_deref()==Some(format!("rollback\n{digest}\n").as_bytes());
        if completed{continue}
        if exists(&dir.join("done.txt"))?{return Err(format!("Incomplete update marker; verified backup retained in {}. Please recover manually.",dir.display()))}
        let backup_path=dir.join("backup.exe");
        let backup=if exists(&backup_path)?{Some(exe_fingerprint(&backup_path)?)}else{None};
        match pending_action(Some(current),backup,&p,has_phase(&dir,&digest,"healthy"),false){
            Pending::Ignore=>{},
            Pending::OldIntact=>{write_phase(&dir,&digest,"rollback")?;mark(&dir,&digest,"rollback")?;},
            Pending::HealthyNew=>{mark(&dir,&digest,"success")?;},
            Pending::RollbackNew=>{start_recovery(&target,&dir,&p,&digest)?;return Ok(true)},
            Pending::Unsafe=>return Err(format!("Interrupted update cannot be safely repaired. Existing files retained in {}.",dir.display()))
        }
    }
    Ok(false)
}
// Explicit emergency entrypoint when Windows interrupted replacement and
// the original launcher path is absent. It cannot replace ANY existing file
// or act on a completed transaction. No network, privilege, or arbitrary path.
fn restore_missing()->Result<(),String>{
    install_policy()?;let helper=validate_path(&std::env::current_exe().map_err(|e|ioerr("Recovery helper",e))?)?;
    if helper.file_name()!=Some(OsStr::new("helper.exe")){return Err("Run this command from the retained private update helper only".into())}
    let dir=helper.parent().ok_or("Recovery stage unavailable")?;let(p,digest)=stage_plan(dir)?;
    if exists(&dir.join("done.txt"))?||has_phase(dir,&digest,"healthy"){return Err("Completed update cannot use missing-file recovery".into())}
    let target=dir.parent().ok_or("Recovery target directory unavailable")?.join(&p.name);check_ancestors(dir)?;
    if exists(&target)?{return Err("Target already exists; refusing to overwrite".into())}
    check_fp(&helper,p.old)?;let backup=dir.join("backup.exe");check_fp(&backup,p.old)?;
    let gate=new_gate()?;let instance=crate::cursor::Single::get(false,false)?;setup_clear()?;
    if exists(&target)?{return Err("Target appeared; refusing to overwrite".into())}
    check_fp(&backup,p.old)?;move_missing(&backup,&target)?;check_fp(&target,p.old)?;
    let completion=write_phase(dir,&digest,"rollback").and_then(|_|mark(dir,&digest,"rollback"));drop(instance);drop(gate);spawn_old(&target)?;completion
}
/// Main must dispatch this before normal application/guard initialization.
pub fn helper_entry(args:&[String])->Option<i32>{
    if args.first().map(String::as_str)==Some(RESTORE_MISSING){
        if args.len()!=1{return Some(2)}return Some(match restore_missing(){Ok(())=>0,Err(e)=>{notify_error(&e);1}})
    }
    if args.first().map(String::as_str)==Some(RECOVER){
        if args.len()!=4||!canonical_hex(&args[1],64){return Some(2)}
        let (Ok(pid),Ok(when))=(args[2].parse::<u32>(),args[3].parse::<u64>())else{return Some(2)};
        return Some(match run_recovery(&args[1],pid,when){Ok(())=>0,Err(e)=>{notify_error(&e);1}})
    }
    if args.first().map(String::as_str)!=Some(APPLY){return None}
    if args.len()!=2||!canonical_hex(&args[1],64){return Some(2)}
    Some(match run_helper(&args[1]){Ok(())=>0,Err(e)=>{notify_error(&e);1}})
}
pub fn health_arg(args:&[String])->Option<String>{if args.len()==2&&args[0]==HEALTH&&canonical_hex(&args[1],32){Some(args[1].clone())}else{None}}
pub fn signal_health(nonce:&str){if canonical_hex(nonce,32){if let Ok(e)=open_event(nonce,"Health",EVENT_MODIFY_STATE){if set(&e).is_ok(){
    #[cfg(not(test))] {let n=nonce.to_owned();let _=thread::Builder::new().name("chasepaw-update-posthealth".into()).spawn(move||finish_health_metadata(&n));}
}}}}
#[cfg(not(test))]
fn finish_health_metadata(nonce:&str){
    let Ok(target)=std::env::current_exe().map_err(|e|ioerr("Health target",e)).and_then(|e|validate_path(&e))else{return};
    let Some(parent)=target.parent()else{return};let dir=parent.join(format!("{STAGE_PREFIX}{nonce}"));let Ok((p,digest))=stage_plan(&dir)else{return};
    let end=Instant::now()+HEALTH_WAIT;
    while Instant::now()<end{
        let done=read_bounded(&dir.join("done.txt"),128).ok();
        if done.as_deref()==Some(format!("success\n{digest}\n").as_bytes()){
            if check_fp(&target,p.new).is_ok(){let _=crate::installation::sync_installed_metadata(&target,&p.tag);}return
        }
        if done.is_some(){return}thread::sleep(Duration::from_millis(500));
    }
}
fn notify_error(msg:&str){#[cfg(test)] if fixture_enabled(){eprintln!("{msg}");return;}let title=wide_str("ChasePaw · 更新 / Update");let text=wide_str(&format!("更新未正常完成。请保留原版或使用官方发布页。\nUpdate did not complete normally.\n\n{msg}"));unsafe{MessageBoxW(null_mut(),text.as_ptr(),title.as_ptr(),0x10|0x00040000);}}
fn install_policy()->Result<(),String>{
    #[cfg(test)] if fixture_enabled(){return Ok(())} // Only the test harness, never a release binary.
    ensure_non_elevated()
}
/// Remove only completed transactions next time the user starts normally.
/// No recursion: unexpected files or invalid fingerprints cause retention.
/// Interrupted transactions without a verified completion marker are retained.
pub fn cleanup_finished(){if install_policy().is_err(){return}if let Ok(exe)=std::env::current_exe(){if let Ok(target)=validate_path(&exe){cleanup_for(&target);let _=crate::installation::sync_installed_metadata(&target,&format!("v{}",env!("CARGO_PKG_VERSION")));}}}
fn cleanup_for(target:&Path){
    let Some(parent)=target.parent()else{return};let Some(name)=target.file_name().and_then(OsStr::to_str)else{return};let Ok(entries)=fs::read_dir(parent)else{return};
    for e in entries.take(512).flatten(){let dir=e.path();let Some(n)=dir.file_name().and_then(OsStr::to_str).and_then(|s|s.strip_prefix(STAGE_PREFIX)).filter(|s|canonical_hex(s,32))else{continue};
        if directory(&dir).is_err(){continue}let Ok(bytes)=read_bounded(&dir.join("plan.json"),MAX_PLAN)else{continue};
        // During a successful update the new installed version equals the plan
        // tag; Plan::parse normally requires newer. Cleanup needs its separate
        // invariant (canonical plan + exact target/helper + done marker).
        let Ok(p)=parse_completed(&bytes)else{continue};if p.nonce!=n||p.name!=name{continue}
        let digest=hex(&Sha256::digest(&bytes));let Ok(done)=read_bounded(&dir.join("done.txt"),128)else{continue};
        let expected=if done==format!("success\n{digest}\n").as_bytes(){p.new}else if done==format!("rollback\n{digest}\n").as_bytes(){p.old}else{continue};
        if check_fp(target,expected).is_err()||check_fp(&dir.join("helper.exe"),p.old).is_err(){continue}
        let Ok(list)=fs::read_dir(&dir)else{continue};let mut safe=true;for x in list{let Ok(x)=x else{safe=false;break};let path=x.path();let Some(file)=path.file_name().and_then(OsStr::to_str)else{safe=false;break};let phase=PHASES.iter().find(|phase|file==format!("phase-{phase}.txt"));if (!matches!(file,"helper.exe"|"candidate.exe"|"backup.exe"|"recovery.exe"|"plan.json"|"done.txt")&&phase.is_none())||regular(&path).is_err(){safe=false;break}if matches!(file,"candidate.exe"|"recovery.exe")&&check_fp(&path,p.new).is_err()||file=="backup.exe"&&check_fp(&path,p.old).is_err()||phase.is_some_and(|phase|!has_phase(&dir,&digest,phase)){safe=false;break}}
        if !safe{continue}
        // First remove the now-stopped helper. If still locked, leave all
        // provenance and the backup for a later normal startup.
        if exists(&dir.join("recovery.exe")).unwrap_or(true)&&fs::remove_file(dir.join("recovery.exe")).is_err(){continue}
        if fs::remove_file(dir.join("helper.exe")).is_err(){continue}for f in ["candidate.exe","backup.exe","done.txt","plan.json"]{let _=fs::remove_file(dir.join(f));}for phase in PHASES{let _=fs::remove_file(phase_path(&dir,phase));}let _=fs::remove_dir(&dir);
    }
}
fn parse_completed(bytes:&[u8])->Result<Plan,String>{Plan::parse_inner(bytes,false)}

// Test-only fixtures are actual PE copies and native child processes. The
// explicit root marker and current-exe confinement are checked before allowing
// fixtures on an elevated Windows CI runner. No production code can invoke
// these branches; normal install_policy always checks token elevation.
#[cfg(test)] fn fixture_enabled()->bool{
    let Some(root)=std::env::var_os("CCUPDATE_TEST_ROOT").map(PathBuf::from)else{return false};
    let Ok(root)=fs::canonicalize(root)else{return false};let Ok(temp)=fs::canonicalize(std::env::temp_dir())else{return false};
    if root.parent()!=Some(temp.as_path())||!root.file_name().and_then(OsStr::to_str).and_then(|s|s.strip_prefix("cc-update-test-")).is_some_and(|s|canonical_hex(s,32)){return false}
    if read_bounded(&root.join("fixture.txt"),64).ok().as_deref()!=Some(b"CatCursor Rust update native test\n"){return false}
    if !matches!(std::env::var("CCUPDATE_TEST_CASE").ok().as_deref(),Some("success"|"rollback"|"interrupted")){return false}
    let Ok(exe)=std::env::current_exe().and_then(fs::canonicalize)else{return false};exe.starts_with(&root)
}
#[cfg(test)] mod tests{
    use super::*;
    fn temp(label:&str)->PathBuf{let n=nonce().unwrap();let root=std::env::temp_dir().join(format!("cc-update-test-{n}"));fs::create_dir(&root).unwrap();eprintln!("Native update test {label}: {}",root.display());fs::canonicalize(root).unwrap()}
    fn append(p:&Path){let mut f=OpenOptions::new().append(true).open(p).unwrap();f.write_all(b"CatCursor native test PE overlay\n").unwrap();f.sync_all().unwrap();}
    fn plan(old:Fingerprint,new:Fingerprint)->Plan{Plan{nonce:"0123456789abcdef0123456789abcdef".into(),tag:"v99999.1.0".into(),name:"cat-fixture.exe".into(),parent_pid:std::process::id(),parent_created:created(unsafe{GetCurrentProcess()}).unwrap(),old,new}}
    #[test] fn gates_cover_app_setup_and_helper_handoff(){
        let original=crate::cursor::Single::get(false,false).unwrap();
        let stage=new_gate().unwrap();assert!(startup_gate(false).is_err());assert!(new_gate().is_err());
        let helper=joined_gate().unwrap();let legacy=hold_instance().unwrap();drop(original);drop(stage);
        assert!(crate::cursor::Single::get(false,false).is_err());assert!(startup_gate(false).is_err());
        let child=crate::cursor::Single::join_verified_update().unwrap();drop(legacy);drop(helper);
        assert!(startup_gate(false).is_ok());assert!(crate::cursor::Single::get(false,false).is_err());drop(child);
        let name=wide_str(SETUP_MUTEX);let h=Handle::new(unsafe{CreateMutexW(null(),0,name.as_ptr())},"Fixture Setup gate").unwrap();
        assert!(startup_gate(false).is_err());assert!(new_gate().is_err());drop(h);
        assert!(startup_gate(false).is_ok());
    }
    #[test] fn old_and_new_health_handoff_requires_real_stage_and_event(){
        let root=temp("health contract");let n=nonce().unwrap();let dir=root.join(format!("{STAGE_PREFIX}{n}"));fs::create_dir(&dir).unwrap();
        let target=root.join("cat-fixture.exe");let old=dir.join("backup.exe");let helper=dir.join("helper.exe");
        fs::copy(std::env::current_exe().unwrap(),&old).unwrap();fs::copy(&old,&helper).unwrap();fs::copy(&old,&target).unwrap();append(&target);
        let mut p=plan(exe_fingerprint(&old).unwrap(),exe_fingerprint(&target).unwrap());p.nonce=n.clone();let bytes=p.bytes();let digest=hex(&Sha256::digest(&bytes));write_new(&dir.join("plan.json"),&bytes).unwrap();
        assert!(validate_health_target(&n,&target,"99999.1.0").is_err());let event=create_event(&n,"Health").unwrap();
        assert!(validate_health_target(&n,&target,"1.0.0").is_err());
        let legacy=validate_health_target(&n,&target,"99999.1.0").unwrap();assert!(!legacy.reuse_instance);
        assert!(validate_health_target(&n,&target,"99999.1.0").is_err());drop(legacy);
        write_phase(&dir,&digest,"prepared").unwrap();assert!(validate_health_target(&n,&target,"99999.1.0").is_err());
        write_phase(&dir,&digest,"committed").unwrap();write_phase(&dir,&digest,"replaced").unwrap();
        assert!(validate_health_target(&n,&target,"99999.1.0").is_err());
        let single=crate::cursor::Single::get(false,false).unwrap();let gate=new_gate().unwrap();
        let modern=validate_health_target(&n,&target,"99999.1.0").unwrap();assert!(modern.reuse_instance);
        drop(modern);drop(gate);drop(single);drop(event);fs::remove_dir_all(root).unwrap();
    }
    #[test] fn pending_state_fingerprints_and_journal_fail_closed(){
        let old=Fingerprint{size:1024,sha:[1;32]};let next=Fingerprint{size:2048,sha:[2;32]};let other=Fingerprint{size:1024,sha:[9;32]};let p=plan(old,next);
        assert_eq!(pending_action(Some(old),None,&p,false,false),Pending::OldIntact);
        assert_eq!(pending_action(Some(next),Some(old),&p,false,false),Pending::RollbackNew);
        assert_eq!(pending_action(Some(next),Some(old),&p,true,false),Pending::HealthyNew);
        assert_eq!(pending_action(Some(other),Some(old),&p,false,false),Pending::Unsafe);
        assert_eq!(pending_action(Some(next),Some(other),&p,false,false),Pending::Unsafe);
        assert_eq!(pending_action(None,Some(old),&p,false,false),Pending::Unsafe);
        assert_eq!(pending_action(Some(old),Some(old),&p,false,true),Pending::Ignore);
        let root=temp("journal");let digest=hex(&Sha256::digest(p.bytes()));write_phase(&root,&digest,"prepared").unwrap();
        assert!(has_phase(&root,&digest,"prepared"));assert!(write_phase(&root,&digest,"prepared").is_ok());assert!(write_phase(&root,&digest,"foreign").is_err());
        fs::write(phase_path(&root,"replaced"),b"torn record").unwrap();assert!(!has_phase(&root,&digest,"replaced"));assert!(write_phase(&root,&digest,"replaced").is_err());fs::remove_dir_all(root).unwrap();
    }
    #[test] fn strict_plan_and_nonce(){
        let a=Fingerprint{size:1024,sha:[1;32]};let b=Fingerprint{size:2048,sha:[2;32]};let p=plan(a,b);assert_eq!(Plan::parse(&p.bytes()).unwrap().bytes(),p.bytes());
        for invalid in ["../evil.exe","C:foo.exe","\\\\server\\foo.exe","xx.exe:ads","CON.exe","COM1.exe","a.exe ","LPT¹.exe","hello?.exe"]{assert!(!safe_basename(invalid),"{invalid}");let mut x=p.clone();x.name=invalid.into();assert!(Plan::parse(&x.bytes()).is_err())}
        for valid in ["CatCursorRust.exe","猫猫光标.exe","Laptop.exe","comet.exe"]{assert!(safe_basename(valid),"{valid}")}
        for t in ["v0.0.1","v1.0.0-beta","v01.0.0","evil/v99999.1.0","v1.0.0+bad"]{let mut x=p.clone();x.tag=t.into();assert!(Plan::parse(&x.bytes()).is_err(),"{t}")}
        assert!(health_arg(&[HEALTH.into(),p.nonce.clone()]).is_some());assert!(health_arg(&[HEALTH.into(),"a".repeat(31)]).is_none());assert!(health_arg(&[HEALTH.into(),p.nonce.to_uppercase()]).is_none());assert!(health_arg(&[HEALTH.into(),p.nonce.clone(),"extra".into()]).is_none());
        let mut x=p.clone();x.old.sha=x.new.sha;assert!(Plan::parse(&x.bytes()).is_err());assert_eq!(helper_entry(&[APPLY.into(),"bad".into()]),Some(2));assert_eq!(helper_entry(&["--guard".into()]),None);assert_ne!(nonce().unwrap(),nonce().unwrap());
        if elevated().unwrap(){assert!(ensure_non_elevated().is_err())}else{assert!(ensure_non_elevated().is_ok())}
    }
    #[test] fn installer_rejects_other_architecture(){
        let root=temp("reject wrong PE architecture");let target=root.join("wrong.exe");
        let mut bytes=fs::read(std::env::current_exe().unwrap()).unwrap();
        let off=u32::from_le_bytes(bytes[60..64].try_into().unwrap())as usize;
        let wrong:u16=if crate::update_download::PE_MACHINE==0x8664{0xaa64}else{0x8664};
        bytes[off+4..off+6].copy_from_slice(&wrong.to_le_bytes());fs::write(&target,&bytes).unwrap();
        assert!(exe_fingerprint(&target).is_err());fs::remove_dir_all(root).unwrap();
    }
    #[test] fn verified_replace_and_restore(){
        let root=temp("ReplaceFileW exact rollback");let target=root.join("cat-fixture.exe");let stage=root.join("stage");fs::create_dir(&stage).unwrap();
        fs::copy(std::env::current_exe().unwrap(),&target).unwrap();let candidate=stage.join("candidate.exe");fs::copy(&target,&candidate).unwrap();append(&candidate);
        let original=exe_fingerprint(&target).unwrap();let next=exe_fingerprint(&candidate).unwrap();assert_ne!(original,next);let p=plan(original,next);
        // A malformed candidate hash never changes the installed executable.
        let mut bad=p.clone();bad.new.sha[0]^=1;assert!(install_verified(&target,&stage,&bad).is_err());assert_eq!(exe_fingerprint(&target).unwrap(),original);
        install_verified(&target,&stage,&p).unwrap();assert_eq!(exe_fingerprint(&target).unwrap(),next);let backup=stage.join("backup.exe");assert_eq!(exe_fingerprint(&backup).unwrap(),original);
        restore_old(&target,&backup,&p).unwrap();assert_eq!(exe_fingerprint(&target).unwrap(),original);
        fs::remove_dir_all(root).unwrap();
    }
    fn fixture_root()->PathBuf{assert!(fixture_enabled());PathBuf::from(std::env::var_os("CCUPDATE_TEST_ROOT").unwrap())}
    #[test]#[ignore = "child fixture invoked by native updater test only"]fn fixture_parent(){let _root=fixture_root();let _single=crate::cursor::Single::get(false,false).unwrap();let stage=Stage::new().unwrap();let p=stage.candidate().to_owned();fs::copy(std::env::current_exe().unwrap(),&p).unwrap();append(&p);let f=exe_fingerprint(&p).unwrap();stage.launch("v99999.1.0",f.size,f.sha).unwrap()}
    #[test]#[ignore = "child fixture invoked by native updater test only"]fn fixture_helper(){let root=fixture_root();let digest=std::env::var("CC_TEST_PLAN_SHA").unwrap();let code=helper_entry(&[APPLY.into(),digest]).unwrap();fs::write(root.join("helper-result.txt"),code.to_string()).unwrap();assert_eq!(code,if std::env::var("CCUPDATE_TEST_CASE").unwrap()=="success"{0}else{1});}
    #[test]#[ignore = "child fixture invoked by native updater test only"]fn fixture_new(){let root=fixture_root();if std::env::var("CCUPDATE_TEST_CASE").unwrap()=="success"{let n=std::env::var("CC_TEST_HEALTH_NONCE").unwrap();signal_health(&n);fs::write(root.join("new-ready.txt"),b"1").unwrap();thread::sleep(HEALTH_GRACE+Duration::from_secs(1));fs::write(root.join("new-exited.txt"),b"1").unwrap();}}
    #[test]#[ignore = "child fixture invoked by native updater test only"]fn fixture_old(){let root=fixture_root();fs::write(root.join("old-restarted.txt"),b"1").unwrap();}
    #[test]#[ignore = "child fixture invoked by interruption test only"]fn fixture_recovery_parent(){let _root=fixture_root();let _single=crate::cursor::Single::get(false,false).unwrap();assert!(recover_interrupted().unwrap());}
    #[test]#[ignore = "child fixture invoked by interruption test only"]fn fixture_recovery_helper(){let root=fixture_root();let digest=std::env::var("CC_TEST_PLAN_SHA").unwrap();let parent=std::env::var("CC_TEST_RECOVERY_PARENT").unwrap().parse().unwrap();let when=std::env::var("CC_TEST_RECOVERY_CREATED").unwrap().parse().unwrap();run_recovery(&digest,parent,when).unwrap();fs::write(root.join("recovery-result.txt"),b"rollback").unwrap();}
    #[test]fn interrupted_helper_restores_exact_original_on_next_start(){
        let root=temp("interrupted helper");fs::write(root.join("fixture.txt"),b"CatCursor Rust update native test\n").unwrap();let target=root.join("cat-fixture.exe");fs::copy(std::env::current_exe().unwrap(),&target).unwrap();let old=exe_fingerprint(&target).unwrap();
        let mut next_bytes=fs::read(&target).unwrap();next_bytes.extend_from_slice(b"CatCursor native test PE overlay\n");let next=Fingerprint{size:next_bytes.len()as u64,sha:Sha256::digest(&next_bytes).into()};
        let launch=|test:&str|Command::new(&target).args(["--exact",test,"--ignored","--nocapture"]).env("CCUPDATE_TEST_ROOT",&root).env("CCUPDATE_TEST_CASE","interrupted").spawn().unwrap();
        let mut parent=launch("update_install::tests::fixture_parent");let end=Instant::now()+Duration::from_secs(45);
        loop{if let Some(status)=parent.try_wait().unwrap(){assert!(status.success());break}assert!(Instant::now()<end);thread::sleep(Duration::from_millis(100))}
        while mutex_present(UPDATE_MUTEX).unwrap()||exe_fingerprint(&target).ok()!=Some(next){assert!(Instant::now()<end,"Update helper did not reach injected interruption");thread::sleep(Duration::from_millis(100))}
        let dir=fs::read_dir(&root).unwrap().flatten().find(|e|e.file_name().to_string_lossy().starts_with(STAGE_PREFIX)).unwrap().path();
        let(p,digest)=stage_plan(&dir).unwrap();assert!(has_phase(&dir,&digest,"replaced"));assert!(!exists(&dir.join("done.txt")).unwrap());assert_eq!(exe_fingerprint(&dir.join("backup.exe")).unwrap(),old);assert_eq!(p.new,next);
        let mut recovery=launch("update_install::tests::fixture_recovery_parent");let end=Instant::now()+Duration::from_secs(45);
        loop{if let Some(status)=recovery.try_wait().unwrap(){assert!(status.success());break}assert!(Instant::now()<end);thread::sleep(Duration::from_millis(100))}
        wait_for_file(&root.join("recovery-result.txt"));wait_for_file(&root.join("old-restarted.txt"));assert_eq!(exe_fingerprint(&target).unwrap(),old);
        for _ in 0..40{cleanup_for(&target);if !dir.exists(){break}thread::sleep(Duration::from_millis(100))}assert!(!dir.exists());for _ in 0..20{if fs::remove_dir_all(&root).is_ok(){break}thread::sleep(Duration::from_millis(100))}assert!(!root.exists());
    }
    fn wait_for_file(p:&Path){let end=Instant::now()+Duration::from_secs(45);while !p.exists(){assert!(Instant::now()<end,"Missing fixture marker: {}",p.display());thread::sleep(Duration::from_millis(100));}}
    #[test] fn real_helper_health_and_rollback(){
        for case in ["success","rollback"]{
            let root=temp(case);fs::write(root.join("fixture.txt"),b"CatCursor Rust update native test\n").unwrap();let target=root.join("cat-fixture.exe");fs::copy(std::env::current_exe().unwrap(),&target).unwrap();let old=exe_fingerprint(&target).unwrap();let mut bytes=fs::read(&target).unwrap();bytes.extend_from_slice(b"CatCursor native test PE overlay\n");let next=Fingerprint{size:bytes.len() as u64,sha:Sha256::digest(&bytes).into()};
            let mut child=Command::new(&target).args(["--exact","update_install::tests::fixture_parent","--ignored","--nocapture"]).env("CCUPDATE_TEST_ROOT",&root).env("CCUPDATE_TEST_CASE",case).spawn().unwrap();
            let end=Instant::now()+Duration::from_secs(45);loop{if let Some(status)=child.try_wait().unwrap(){assert!(status.success(),"Fixture parent failed: {status}");break}if Instant::now()>=end{let _=child.kill();let _=child.wait();panic!("Fixture parent timed out")}thread::sleep(Duration::from_millis(100));}
            wait_for_file(&root.join("helper-result.txt"));let code=fs::read_to_string(root.join("helper-result.txt")).unwrap();assert_eq!(code,if case=="success"{"0"}else{"1"});
            if case=="success"{wait_for_file(&root.join("new-ready.txt"));wait_for_file(&root.join("new-exited.txt"));assert_eq!(exe_fingerprint(&target).unwrap(),next)}else{wait_for_file(&root.join("old-restarted.txt"));assert_eq!(exe_fingerprint(&target).unwrap(),old)}
            // The helper's test harness is done; normal startup cleanup is
            // intentionally conservative about a still-mapped helper image.
            for _ in 0..40{cleanup_for(&target);if !fs::read_dir(&root).unwrap().flatten().any(|e|e.file_name().to_string_lossy().starts_with(STAGE_PREFIX)){break}thread::sleep(Duration::from_millis(100));}
            assert!(!fs::read_dir(&root).unwrap().flatten().any(|e|e.file_name().to_string_lossy().starts_with(STAGE_PREFIX)),"Completed fixture stage should be removed");
            for _ in 0..20{if fs::remove_dir_all(&root).is_ok(){break}thread::sleep(Duration::from_millis(100));}assert!(!root.exists());
        }
    }
}
