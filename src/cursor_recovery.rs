//! Native cursor recovery journal. No application of a theme writes
//! HKCU. Only an explicit, persisted RestoreOriginal choice authorizes writes
//! of the captured values. The fixed path, SID binding, DPAPI integrity and
//! fixed slots are independent of preferences, install paths and cursor assets.
use crate::host::{self,H};
use std::{
    ffi::OsString, fs, io::{Read,Write}, mem::size_of, os::windows::{ffi::{OsStrExt,OsStringExt},fs::{MetadataExt,OpenOptionsExt}},
    path::{Component,Path,PathBuf,Prefix}, ptr::{null,null_mut}, time::{SystemTime,UNIX_EPOCH},
    sync::atomic::{AtomicU64,Ordering}, collections::hash_map::RandomState, hash::BuildHasher,
};
const KEY:&str="Control Panel\\Cursors";
const ROLE_START:usize=3;
const NAMES:[&str;20]=["","Scheme Source","CursorBaseSize","Arrow","Help","AppStarting","Wait","Crosshair","IBeam","NWPen","No","SizeNS","SizeWE","SizeNWSE","SizeNESW","SizeAll","UpArrow","Hand","Pin","Person"];
const MAX_SLOT:usize=8192;
const MAX_PLAIN:usize=2*NAMES.len()*(MAX_SLOT+16)+512;
const MAX_RECORD:usize=MAX_PLAIN+65536;
const FILE_NAME:&str="cursor-theme-recovery-v2.bin";
const INNER:&[u8;8]=b"CPCRB002";
const OUTER:&[u8;8]=b"CPDPB002";
const ENTROPY:&[u8]=b"ChasePaw.CatCursorPure.CursorRecovery.v2";
const HKCU:H=0x80000001u32 as i32 as isize as H;
const WAIT_OBJECT_0:u32=0;const WAIT_ABANDONED:u32=0x80;const WAIT_TIMEOUT:u32=258;
const FILE_REPARSE:u32=0x400;
const PROCESS_QUERY_LIMITED:u32=0x1000;
const SYNCHRONIZE:u32=0x0010_0000;
#[repr(C)] struct FileTime{low:u32,high:u32}
#[repr(C)] struct Blob{len:u32,ptr:*mut u8}
#[repr(C)] struct Guid{data1:u32,data2:u16,data3:u16,data4:[u8;8]}
const LOCAL_APPDATA:Guid=Guid{data1:0xf1b32785,data2:0x6fba,data3:0x4fcf,data4:[0x9d,0x55,0x7b,0x8e,0x7f,0x15,0x70,0x91]};
#[repr(C)] struct SidAndAttributes{sid:H,attributes:u32}
#[repr(C)] struct TokenUser{user:SidAndAttributes}
#[link(name="kernel32")]extern "system"{
 fn GetCurrentProcess()->H;fn GetCurrentProcessId()->u32;fn GetProcessId(h:H)->u32;
 fn GetCurrentThreadId()->u32;fn GetLastError()->u32;fn CloseHandle(h:H)->i32;
 fn GetProcessTimes(h:H,created:*mut FileTime,exited:*mut FileTime,kernel:*mut FileTime,user:*mut FileTime)->i32;
 fn ProcessIdToSessionId(pid:u32,session:*mut u32)->i32;
 fn OpenProcess(access:u32,inherit:i32,pid:u32)->H;
 fn CreateMutexW(sec:H,owner:i32,name:*const u16)->H;
 fn WaitForSingleObject(h:H,ms:u32)->u32;fn ReleaseMutex(h:H)->i32;
 fn MoveFileExW(src:*const u16,dst:*const u16,flags:u32)->i32;
 fn LocalFree(h:H)->H;fn GetDriveTypeW(path:*const u16)->u32;
 fn ExpandEnvironmentStringsW(src:*const u16,dst:*mut u16,n:u32)->u32;
}
#[link(name="advapi32")]extern "system"{
 fn OpenProcessToken(p:H,access:u32,t:*mut H)->i32;
 fn GetTokenInformation(t:H,class:i32,data:H,len:u32,needed:*mut u32)->i32;
 fn IsValidSid(s:H)->i32;fn GetLengthSid(s:H)->u32;
 fn RegOpenKeyExW(key:H,name:*const u16,options:u32,access:u32,out:*mut H)->i32;
 fn RegCloseKey(key:H)->i32;
 fn RegQueryValueExW(key:H,name:*const u16,reserved:*mut u32,kind:*mut u32,data:*mut u8,len:*mut u32)->i32;
 fn RegSetValueExW(key:H,name:*const u16,reserved:u32,kind:u32,data:*const u8,len:u32)->i32;
 fn RegDeleteValueW(key:H,name:*const u16)->i32;fn RegFlushKey(key:H)->i32;
}
#[link(name="crypt32")]extern "system"{
 fn CryptProtectData(data:*mut Blob,description:*const u16,entropy:*mut Blob,reserved:H,prompt:H,flags:u32,out:*mut Blob)->i32;
 fn CryptUnprotectData(data:*mut Blob,description:*mut *mut u16,entropy:*mut Blob,reserved:H,prompt:H,flags:u32,out:*mut Blob)->i32;
}
#[link(name="shell32")]extern "system"{fn SHGetKnownFolderPath(id:*const Guid,flags:u32,token:H,path:*mut *mut u16)->i32;}
#[link(name="ole32")]extern "system"{fn CoTaskMemFree(p:H);}
#[link(name="user32")]extern "system"{
 fn GetProcessWindowStation()->H;fn GetThreadDesktop(thread:u32)->H;
 fn OpenInputDesktop(flags:u32,inherit:i32,access:u32)->H;fn CloseDesktop(h:H)->i32;
 fn GetUserObjectInformationW(h:H,index:i32,data:H,len:u32,needed:*mut u32)->i32;
}
struct Handle(H);
impl Drop for Handle{fn drop(&mut self){if !self.0.is_null(){unsafe{CloseHandle(self.0);}}}}
struct RegKey(H);impl Drop for RegKey{fn drop(&mut self){unsafe{RegCloseKey(self.0);}}}
fn wide_path(p:&Path)->Vec<u16>{p.as_os_str().encode_wide().chain(Some(0)).collect()}
fn label(i:usize)->&'static str{if i==0{"(scheme name)"}else{NAMES[i]}}
fn fail(s:&str)->String{host::err(s)}

#[derive(Clone,Debug,PartialEq,Eq)]
enum Slot{Absent,Present{kind:u32,raw:Vec<u8>}}
#[derive(Clone,Debug,PartialEq,Eq)]
struct Snapshot(Vec<Slot>);
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub(crate) struct Owner{pid:u32,created:u64,session:u32}
#[derive(Clone,Debug,PartialEq,Eq)]
enum Phase{Captured,Conflict,RestoreIntent(Snapshot),RecoveredNeedsConfirm}
#[derive(Clone,Debug,PartialEq,Eq)]
struct Journal{sid:Vec<u8>,owner:Owner,saved:Snapshot,phase:Phase}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub(crate) enum RestoreChoice{KeepCurrent,RestoreOriginal}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub(crate) enum Outcome{NoRecord,Cleared,RecoveredNeedsConfirm,Conflict}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub(crate) enum Purpose{Normal,Interrupted,Explicit,Uninstall}
#[derive(Clone,Copy)]
pub(crate) enum Actor{App,Startup,Guard(Owner),External}

fn current_sid()->Result<Vec<u8>,String>{unsafe{
 let mut token=null_mut();if OpenProcessToken(GetCurrentProcess(),8,&mut token)==0||token.is_null(){return Err(fail("open cursor recovery user token"))}
 let token=Handle(token);let mut needed=0;GetTokenInformation(token.0,1,null_mut(),0,&mut needed);
 if (needed as usize)<size_of::<TokenUser>()||needed>4096{return Err("invalid cursor recovery SID buffer".into())}
 let mut aligned=vec![0usize;(needed as usize+size_of::<usize>()-1)/size_of::<usize>()];
 if GetTokenInformation(token.0,1,aligned.as_mut_ptr().cast(),needed,&mut needed)==0{return Err(fail("cursor recovery user token"))}
 let sid=(*(aligned.as_ptr() as *const TokenUser)).user.sid;
 if sid.is_null()||IsValidSid(sid)==0{return Err("invalid cursor recovery SID".into())}
 let len=GetLengthSid(sid) as usize;if !(8..=68).contains(&len){return Err("cursor recovery SID length".into())}
 let bytes=std::slice::from_raw_parts(sid.cast::<u8>(),len).to_vec();sid_string(&bytes)?;Ok(bytes)
}}
fn sid_string(raw:&[u8])->Result<String,String>{
 if raw.len()<8||raw[0]!=1||raw[1]>15||raw.len()!=8+4*raw[1] as usize{return Err("invalid SID in cursor recovery".into())}
 let authority=raw[2..8].iter().fold(0u64,|a,&b|(a<<8)|u64::from(b));
 let mut text=format!("S-1-{authority}");
 for b in raw[8..].chunks_exact(4){text.push_str(&format!("-{}",u32::from_le_bytes(b.try_into().unwrap())))}
 Ok(text)
}
pub(crate) fn current_user_sid()->Result<String,String>{sid_string(&current_sid()?)}
fn owner_for(h:H,pid:u32)->Result<Owner,String>{unsafe{
 let mut a=FileTime{low:0,high:0};let mut b=FileTime{low:0,high:0};let mut c=FileTime{low:0,high:0};let mut d=FileTime{low:0,high:0};
 if pid==0||GetProcessTimes(h,&mut a,&mut b,&mut c,&mut d)==0{return Err(fail("cursor recovery process identity"))}
 let mut session=0;if ProcessIdToSessionId(pid,&mut session)==0{return Err(fail("cursor recovery session identity"))}
 Ok(Owner{pid,created:u64::from(a.low)|(u64::from(a.high)<<32),session})
}}
fn current_owner()->Result<Owner,String>{unsafe{owner_for(GetCurrentProcess(),GetCurrentProcessId())}}
pub(crate) fn guard_parent_owner(parent:H)->Result<Owner,String>{unsafe{owner_for(parent,GetProcessId(parent))}}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
enum Liveness{Alive,Dead,Unknown}
fn owner_liveness(owner:Owner)->Liveness{unsafe{
 let h=OpenProcess(PROCESS_QUERY_LIMITED|SYNCHRONIZE,0,owner.pid);
 if h.is_null(){return if GetLastError()==87{Liveness::Dead}else{Liveness::Unknown}}
 let h=Handle(h);match WaitForSingleObject(h.0,0){WAIT_OBJECT_0=>Liveness::Dead,WAIT_TIMEOUT=>match owner_for(h.0,owner.pid){Ok(o) if o==owner=>Liveness::Alive,Ok(_)=>Liveness::Dead,Err(_)=>Liveness::Unknown},_=>Liveness::Unknown}
}}
fn actor_allowed(owner:Owner,me:Owner,actor:Actor,live:Liveness,allow_cross_session:bool)->Result<(),String>{
 if let Actor::Guard(parent)=actor{
  if parent==owner&&owner.session==me.session{return Ok(())}
  return Err("recovery guard does not own this cursor journal".into())
 }
 if matches!(actor,Actor::App)&&owner==me{return Ok(())}
 match live{Liveness::Alive=>return Err("another live process owns the cursor recovery record".into()),Liveness::Unknown=>return Err("cursor recovery process identity cannot be verified".into()),Liveness::Dead=>{}}
 if owner.session!=me.session&&!allow_cross_session{return Err("cursor recovery belongs to another Windows session; explicit recovery choice required".into())}
 Ok(())
}
fn authorized(j:&Journal,sid:&[u8],me:Owner,actor:Actor,allow_cross_session:bool)->Result<(),String>{
 if j.sid!=sid{return Err("cursor recovery belongs to another Windows account".into())}
 let live=if matches!(actor,Actor::Guard(_))||(matches!(actor,Actor::App)&&j.owner==me){Liveness::Unknown}else{owner_liveness(j.owner)};
 actor_allowed(j.owner,me,actor,live,allow_cross_session)
}
struct JournalGate(Handle);
impl JournalGate{fn enter(sid:&[u8])->Result<Self,String>{unsafe{
 let key=host::wide(&format!("Global\\ChasePaw.CursorThemeJournal.v2.{}",sid_string(sid)?));
 let h=CreateMutexW(null_mut(),0,key.as_ptr());if h.is_null(){return Err(fail("cursor recovery journal lock"))}let h=Handle(h);
 if !matches!(WaitForSingleObject(h.0,5000),WAIT_OBJECT_0|WAIT_ABANDONED){return Err("cursor recovery journal is busy".into())}
 Ok(Self(h))
}}}
impl Drop for JournalGate{fn drop(&mut self){unsafe{ReleaseMutex(self.0.0);}}}

fn object_named(h:H,expected:&str)->bool{unsafe{
 if h.is_null(){return false}let mut name=[0u16;64];let mut required=0;
 if GetUserObjectInformationW(h,2,name.as_mut_ptr().cast(),(name.len()*2) as u32,&mut required)==0{return false}
 let n=name.iter().position(|&u|u==0).unwrap_or(name.len());String::from_utf16_lossy(&name[..n]).eq_ignore_ascii_case(expected)
}}
pub(crate) fn interactive_default_desktop()->bool{unsafe{
 if !object_named(GetProcessWindowStation(),"WinSta0")||!object_named(GetThreadDesktop(GetCurrentThreadId()),"Default"){return false}
 let desktop=OpenInputDesktop(0,0,1);if desktop.is_null(){return false}
 let ok=object_named(desktop,"Default");CloseDesktop(desktop);ok
}}

// Only a fixed local drive absolute path, with each existing path component
// checked for reparse points. No directory enumeration, file contents,
// symlink target, relative path, network/UNC/device/ADS or arbitrary writes.
fn ordinary_local(path:&Path,want_dir:bool)->Result<(),String>{
 let mut parts=path.components();
 let Some(Component::Prefix(prefix))=parts.next()else{return Err("not an ordinary local drive path".into())};
 let Prefix::Disk(_) = prefix.kind()else{return Err("not an ordinary local drive path".into())};
 let Some(Component::RootDir)=parts.next()else{return Err("not an absolute local path".into())};
 let mut cur=PathBuf::from(prefix.as_os_str());cur.push("\\");
 if unsafe{GetDriveTypeW(wide_path(&cur).as_ptr())}!=3{return Err("not a fixed local drive".into())}
 let mut parts=parts.peekable();
 if parts.peek().is_none(){return if want_dir{Ok(())}else{Err("cursor path is a directory".into())}}
 while let Some(component)=parts.next(){
   let Component::Normal(name)=component else{return Err("unsupported cursor path component".into())};
   if name.encode_wide().any(|c|c==b':' as u16||c==0){return Err("unsupported cursor alternate stream".into())}
   cur.push(name);
   let meta=fs::symlink_metadata(&cur).map_err(|_|"cursor path is unavailable".to_string())?;
   if meta.file_attributes()&FILE_REPARSE!=0||meta.file_type().is_symlink(){return Err("cursor path includes a reparse point".into())}
   let dir=parts.peek().is_some()||want_dir;
   if (dir&&!meta.is_dir())||(!dir&&!meta.is_file()){return Err("cursor path has unexpected file type".into())}
 }
 Ok(())
}
fn local_appdata()->Result<PathBuf,String>{unsafe{
 let mut data:*mut u16=null_mut();let hr=SHGetKnownFolderPath(&LOCAL_APPDATA,0,null_mut(),&mut data);
 if hr<0||data.is_null(){if !data.is_null(){CoTaskMemFree(data.cast());}return Err("cannot locate Windows LocalAppData".into())}
 let mut n=0;while n<32768&&*data.add(n)!=0{n+=1}
 let p:Result<PathBuf,String>=if n==32768{Err("invalid LocalAppData path".into())}else{Ok(PathBuf::from(OsString::from_wide(std::slice::from_raw_parts(data,n))))};
 CoTaskMemFree(data.cast());let p=p?;ordinary_local(&p,true)?;Ok(p)
}}
fn journal_path(create:bool)->Result<PathBuf,String>{
 let p=local_appdata()?.join("CatCursorPure");
 match fs::symlink_metadata(&p){
  Ok(_)=>ordinary_local(&p,true)?,
  Err(e) if e.kind()==std::io::ErrorKind::NotFound=>if create{match fs::create_dir(&p){Ok(())=>{},Err(e) if e.kind()==std::io::ErrorKind::AlreadyExists=>{},Err(e)=>return Err(format!("create cursor recovery folder: {e}"))}ordinary_local(&p,true)?;},
  Err(e)=>return Err(format!("inspect cursor recovery folder: {e}")),
 }
 Ok(p.join(FILE_NAME))
}
fn open_registry(write:bool)->Result<RegKey,String>{unsafe{
 let mut out=null_mut();let r=RegOpenKeyExW(HKCU,host::wide(KEY).as_ptr(),0,if write{3}else{1},&mut out);
 if r!=0||out.is_null(){return Err(format!("cannot open current user's cursor scheme ({r})"))}Ok(RegKey(out))
}}
fn text_value(raw:&[u8])->Result<Vec<u16>,String>{
 if raw.len()<2||raw.len()%2!=0||raw.len()>MAX_SLOT{return Err("invalid cursor string byte length".into())}
 let units=raw.chunks_exact(2).map(|b|u16::from_le_bytes([b[0],b[1]])).collect::<Vec<_>>();
 let Some(end)=units.iter().position(|&u|u==0)else{return Err("cursor string lacks terminator".into())};
 if units[end..].iter().any(|&u|u!=0)||String::from_utf16(&units[..end]).is_err(){return Err("malformed cursor string".into())}
 Ok(units[..end].to_vec())
}
fn validate_slot(i:usize,v:&Slot)->Result<(),String>{
 let Slot::Present{kind,raw}=v else{return Ok(())};
 if raw.len()>MAX_SLOT{return Err("cursor setting exceeds safe backup limit".into())}
 match *kind{
  1|2 if i!=2=>{text_value(raw)?;Ok(())},
  4 if (i==1||i==2)&&raw.len()==4=>Ok(()),
  _=>Err(format!("unsupported cursor setting type in {}",label(i))),
 }
}
fn query(key:&RegKey,i:usize)->Result<Slot,String>{unsafe{
 let name=host::wide(NAMES[i]);let mut kind=0u32;let mut len=0u32;
 let r=RegQueryValueExW(key.0,name.as_ptr(),null_mut(),&mut kind,null_mut(),&mut len);
 if r==2{return Ok(Slot::Absent)}if r!=0{return Err(format!("read cursor setting {} ({r})",label(i)))}
 if len as usize>MAX_SLOT{return Err(format!("cursor setting {} too large",label(i)))}
 let mut raw=vec![0u8;len as usize];let mut got=len;let mut actual=kind;
 let r=RegQueryValueExW(key.0,name.as_ptr(),null_mut(),&mut actual,raw.as_mut_ptr(),&mut got);
 if r!=0||got!=len||actual!=kind{return Err(format!("cursor setting {} changed during capture",label(i)))}
 let v=Slot::Present{kind,raw};validate_slot(i,&v)?;Ok(v)
}}
fn capture_once()->Result<Snapshot,String>{let key=open_registry(false)?;let mut values=Vec::with_capacity(NAMES.len());for i in 0..NAMES.len(){values.push(query(&key,i)?)}Ok(Snapshot(values))}
fn capture()->Result<Snapshot,String>{
 let a=capture_once()?;let b=capture_once()?;if a!=b{return Err("Windows cursor scheme changed during capture; retry".into())}Ok(a)
}
fn expanded(kind:u32,u:&[u16])->Result<PathBuf,String>{
 if kind==1{return Ok(PathBuf::from(OsString::from_wide(u)))}
 let input=u.iter().copied().chain(Some(0)).collect::<Vec<_>>();
 let needed=unsafe{ExpandEnvironmentStringsW(input.as_ptr(),null_mut(),0)};
 if needed==0||needed>32768{return Err("cursor path expansion is unavailable or too long".into())}
 let mut out=vec![0u16;needed as usize];let got=unsafe{ExpandEnvironmentStringsW(input.as_ptr(),out.as_mut_ptr(),needed)};
 if got!=needed||out.last()!=Some(&0)||out[..out.len()-1].contains(&0){return Err("cursor path expansion is unstable".into())}
 Ok(PathBuf::from(OsString::from_wide(&out[..out.len()-1])))
}
fn verify_paths(s:&Snapshot)->Result<(),String>{
 for i in ROLE_START..NAMES.len(){
  if let Slot::Present{kind,raw}=&s.0[i]{
   let units=text_value(raw)?;
   if units.is_empty(){continue} // built-in role
   let path=expanded(*kind,&units).map_err(|_|format!("cannot verify existing file for {}",label(i)))?;
   ordinary_local(&path,false).map_err(|e|format!("cannot verify existing file for {}: {e}",label(i)))?;
  }
 }
 Ok(())
}
fn put_u32(v:&mut Vec<u8>,n:u32){v.extend(n.to_le_bytes())}
fn put_u64(v:&mut Vec<u8>,n:u64){v.extend(n.to_le_bytes())}
fn serialize_snapshot(v:&mut Vec<u8>,s:&Snapshot)->Result<(),String>{
 if s.0.len()!=NAMES.len(){return Err("wrong cursor recovery slot count".into())}
 for(i,slot)in s.0.iter().enumerate(){validate_slot(i,slot)?;match slot{
   Slot::Absent=>{v.push(0)},
   Slot::Present{kind,raw}=>{v.push(1);put_u32(v,*kind);put_u32(v,raw.len() as u32);v.extend(raw)}
 }}Ok(())
}
fn serialize(j:&Journal)->Result<Vec<u8>,String>{
 sid_string(&j.sid)?;if j.owner.pid==0||j.owner.created==0{return Err("invalid cursor recovery owner".into())}
 let mut v=Vec::new();v.extend(INNER);v.push(match &j.phase{Phase::Captured=>0,Phase::Conflict=>1,Phase::RestoreIntent(_)=>2,Phase::RecoveredNeedsConfirm=>3});
 put_u32(&mut v,j.sid.len() as u32);v.extend(&j.sid);
 put_u32(&mut v,j.owner.pid);put_u64(&mut v,j.owner.created);put_u32(&mut v,j.owner.session);
 serialize_snapshot(&mut v,&j.saved)?;
 if let Phase::RestoreIntent(observed)=&j.phase{serialize_snapshot(&mut v,observed)?}
 if v.len()>MAX_PLAIN{return Err("cursor recovery record too large".into())}Ok(v)
}
struct Reader<'a>{v:&'a[u8],at:usize}
impl<'a> Reader<'a>{
 fn take(&mut self,n:usize)->Result<&'a[u8],String>{let end=self.at.checked_add(n).ok_or("cursor recovery offset overflow")?;let b=self.v.get(self.at..end).ok_or("truncated cursor recovery record")?;self.at=end;Ok(b)}
 fn byte(&mut self)->Result<u8,String>{Ok(self.take(1)?[0])}
 fn u32(&mut self)->Result<u32,String>{Ok(u32::from_le_bytes(self.take(4)?.try_into().unwrap()))}
 fn u64(&mut self)->Result<u64,String>{Ok(u64::from_le_bytes(self.take(8)?.try_into().unwrap()))}
 fn snapshot(&mut self)->Result<Snapshot,String>{
  let mut s=Vec::with_capacity(NAMES.len());for i in 0..NAMES.len(){
   let slot=match self.byte()?{
    0=>Slot::Absent,1=>{let kind=self.u32()?;let len=self.u32()? as usize;if len>MAX_SLOT{return Err("oversized cursor recovery slot".into())}Slot::Present{kind,raw:self.take(len)?.to_vec()}},
    _=>return Err("invalid cursor recovery slot tag".into()),
   };validate_slot(i,&slot)?;s.push(slot);
  }Ok(Snapshot(s))
 }
}
fn parse(v:&[u8])->Result<Journal,String>{
 if v.len()>MAX_PLAIN{return Err("oversized cursor recovery record".into())}
 let mut r=Reader{v,at:0};if r.take(8)?!=INNER{return Err("unknown cursor recovery schema".into())}
 let phase=r.byte()?;let n=r.u32()? as usize;if !(8..=68).contains(&n){return Err("invalid record SID length".into())}
 let sid=r.take(n)?.to_vec();sid_string(&sid)?;
 let owner=Owner{pid:r.u32()?,created:r.u64()?,session:r.u32()?};if owner.pid==0||owner.created==0{return Err("invalid record process".into())}
 let saved=r.snapshot()?;let phase=match phase{0=>Phase::Captured,1=>Phase::Conflict,2=>Phase::RestoreIntent(r.snapshot()?),3=>Phase::RecoveredNeedsConfirm,_=>return Err("unknown cursor recovery phase".into())};
 if r.at!=v.len(){return Err("trailing cursor recovery bytes".into())}Ok(Journal{sid,owner,saved,phase})
}
fn protect(input:&[u8],encrypt:bool)->Result<Vec<u8>,String>{unsafe{
 let mut input=Blob{len:input.len() as u32,ptr:input.as_ptr() as *mut u8};
 let mut extra=Blob{len:ENTROPY.len() as u32,ptr:ENTROPY.as_ptr() as *mut u8};
 let mut out=Blob{len:0,ptr:null_mut()};
 let ok=if encrypt{CryptProtectData(&mut input,host::wide("ChasePaw cursor recovery").as_ptr(),&mut extra,null_mut(),null_mut(),1,&mut out)}
 else{CryptUnprotectData(&mut input,null_mut(),&mut extra,null_mut(),null_mut(),1,&mut out)};
 if ok==0||out.ptr.is_null(){if !out.ptr.is_null(){LocalFree(out.ptr.cast());}return Err(fail("cursor recovery user protection"))}
 let max=if encrypt{MAX_RECORD}else{MAX_PLAIN};
 let result=if out.len as usize>max{Err("protected cursor recovery size limit".into())}else{Ok(std::slice::from_raw_parts(out.ptr,out.len as usize).to_vec())};
 LocalFree(out.ptr.cast());result
}}
fn load(path:&Path,sid:&[u8])->Result<Option<Journal>,String>{
 match fs::symlink_metadata(path){Ok(_)=>{},Err(e) if e.kind()==std::io::ErrorKind::NotFound=>return Ok(None),Err(e)=>return Err(format!("inspect cursor recovery record: {e}"))}
 ordinary_local(path,false)?;
 let mut f=fs::OpenOptions::new().read(true).share_mode(1).custom_flags(0x00200000).open(path).map_err(|e|format!("open cursor recovery record: {e}"))?;
 let m=f.metadata().map_err(|e|e.to_string())?;
 if !m.is_file()||m.file_attributes()&FILE_REPARSE!=0||m.len()>MAX_RECORD as u64{return Err("unsafe cursor recovery record".into())}
 let mut v=Vec::new();(&mut f).take(MAX_RECORD as u64+1).read_to_end(&mut v).map_err(|e|e.to_string())?;
 if v.len()<=8||v.len()>MAX_RECORD||&v[..8]!=OUTER{return Err("invalid protected cursor recovery file".into())}
 let j=parse(&protect(&v[8..],false)?)?;
 if j.sid!=sid{return Err("cursor recovery record belongs to another account".into())}Ok(Some(j))
}
static TEMP_SEQ:AtomicU64=AtomicU64::new(0);
fn store(path:&Path,j:&Journal,previous:Option<&Journal>)->Result<(),String>{
 let old=load(path,&j.sid)?;if old.as_ref()!=previous{return Err("cursor recovery record changed; retry".into())}
 let dir=path.parent().ok_or("missing cursor recovery folder")?;ordinary_local(dir,true)?;
 let bytes=protect(&serialize(j)?,true)?;
 if bytes.len()+OUTER.len()>MAX_RECORD{return Err("protected cursor recovery exceeds limit".into())}
 let seq=TEMP_SEQ.fetch_add(1,Ordering::Relaxed);let stamp=SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default().as_nanos();
 let nonce=RandomState::new().hash_one((stamp,seq,std::process::id()));
 let tmp=dir.join(format!(".cursor-recovery-{nonce:016x}.tmp"));
 let mut f=fs::OpenOptions::new().write(true).create_new(true).share_mode(0).open(&tmp).map_err(|e|format!("create cursor recovery journal: {e}"))?;
 let result=(||{
  f.write_all(OUTER).and_then(|_|f.write_all(&bytes)).and_then(|_|f.sync_all()).map_err(|e|format!("durable cursor recovery write: {e}"))?;
  drop(f);ordinary_local(dir,true)?;ordinary_local(&tmp,false)?;
  if load(path,&j.sid)?.as_ref()!=previous{return Err("cursor recovery record changed before commit".into())}
  if unsafe{MoveFileExW(wide_path(&tmp).as_ptr(),wide_path(path).as_ptr(),8|if previous.is_some(){1}else{0})}==0{return Err(fail("atomic cursor recovery commit"))}
  if load(path,&j.sid)?.as_ref()!=Some(j){return Err("cursor recovery commit could not be verified".into())}
  Ok(())
 })();
 if result.is_err(){let _=fs::remove_file(&tmp);}result
}
fn erase(path:&Path,j:&Journal)->Result<(),String>{
 if load(path,&j.sid)?.as_ref()!=Some(j){return Err("cursor recovery record changed before cleanup".into())}
 fs::remove_file(path).map_err(|e|format!("could not clear verified cursor recovery record: {e}"))
}

// Corrupt/failed backup must never authorize a registry write. The ordinary
// scheme can still be reloaded, after validating the current registered paths,
// to remove a possibly still-visible temporary theme. The journal stays.
pub(crate) fn restore_current_unverified()->Result<(),String>{let current=capture()?;reload_exact(&current)}
pub(crate) fn journal_matches_owner(owner:Owner)->Result<bool,String>{
 let sid=current_sid()?;let _gate=JournalGate::enter(&sid)?;let path=journal_path(false)?;
 Ok(load(&path,&sid)?.is_some_and(|j|j.owner==owner))
}
pub(crate) fn owned_by_current()->Result<bool,String>{journal_matches_owner(current_owner()?)}
pub(crate) fn pending()->Result<bool,String>{
 let sid=current_sid()?;let _gate=JournalGate::enter(&sid)?;
 let p=journal_path(false)?;Ok(load(&p,&sid)?.is_some())
}
// Backup must be durable before the first native cursor replacement.
pub(crate) fn begin()->Result<(),String>{
 if !interactive_default_desktop(){return Err("Windows input desktop is not available for cursor themes".into())}
 let sid=current_sid()?;let _gate=JournalGate::enter(&sid)?;let owner=current_owner()?;
 let path=journal_path(true)?;if load(&path,&sid)?.is_some(){return Err("a prior cursor recovery record has not been acknowledged".into())}
 let saved=capture()?;verify_paths(&saved)?;
 let j=Journal{sid,owner,saved,phase:Phase::Captured};store(&path,&j,None)?;
 // Check the snapshot again before allowing the caller to arm/replace.
 if !interactive_default_desktop(){return Err("Windows input desktop changed before theme installation; recovery retained".into())}
 if capture()?!=j.saved{
  let mut next=j.clone();next.phase=Phase::Conflict;store(&path,&next,Some(&j))?;
  return Err("Windows cursor scheme changed before installation; recovery retained".into())
 }
 Ok(())
}
pub(crate) fn verify_unchanged()->Result<(),String>{
 let sid=current_sid()?;let _gate=JournalGate::enter(&sid)?;let path=journal_path(false)?;
 let j=load(&path,&sid)?.ok_or("cursor theme backup disappeared")?;authorized(&j,&sid,current_owner()?,Actor::App,false)?;
 if j.phase!=Phase::Captured||capture()?!=j.saved{return Err("Windows cursor scheme changed during installation".into())}
 verify_paths(&j.saved)
}
fn reload_exact(expected:&Snapshot)->Result<(),String>{
 if capture()?!=*expected{return Err("Windows cursor scheme changed before restoration".into())}
 verify_paths(expected)?;
 if !interactive_default_desktop(){return Err("Windows input desktop unavailable; cursor recovery retained".into())}
 if !crate::cursor::restore_scheme(){return Err("Windows could not reload the cursor scheme".into())}
 if capture()?!=*expected{return Err("Windows cursor scheme changed during restoration".into())}
 verify_paths(expected)
}
fn can_resume(current:&Snapshot,saved:&Snapshot,observed:&Snapshot)->bool{
 current.0.iter().zip(&saved.0).zip(&observed.0).all(|((c,s),o)|c==s||c==o)
}
fn write_original(saved:&Snapshot,observed:&Snapshot)->Result<(),String>{
 verify_paths(saved)?;
 let now=capture()?;if !can_resume(&now,saved,observed){return Err("Windows cursor settings changed after the restore choice".into())}
 if now==*saved{return Ok(())}
 let key=open_registry(true)?;
 for i in 0..NAMES.len(){
  if !interactive_default_desktop(){return Err("input desktop changed during explicit cursor restoration".into())}
  let current=query(&key,i)?;
  if current==saved.0[i]{continue}
  if current!=observed.0[i]{return Err(format!("Windows changed cursor setting {} during restoration",label(i)))}
  let name=host::wide(NAMES[i]);
  let result=unsafe{match &saved.0[i]{
   Slot::Absent=>RegDeleteValueW(key.0,name.as_ptr()),
   Slot::Present{kind,raw}=>RegSetValueExW(key.0,name.as_ptr(),0,*kind,raw.as_ptr(),raw.len() as u32)
  }};
  if result!=0&&!(result==2&&matches!(&saved.0[i],Slot::Absent)){return Err(format!("could not restore cursor setting {} ({result})",label(i)))}
  if query(&key,i)?!=saved.0[i]{return Err(format!("cursor setting {} did not restore exactly",label(i)))}
 }
 if unsafe{RegFlushKey(key.0)}!=0{return Err("could not flush restored cursor settings".into())}
 if capture()?!=*saved{return Err("cursor settings changed during explicit restoration".into())}Ok(())
}
fn complete(path:&Path,j:&Journal,purpose:Purpose)->Result<Outcome,String>{
 if matches!(purpose,Purpose::Interrupted|Purpose::Explicit){
  let mut next=j.clone();next.phase=Phase::RecoveredNeedsConfirm;
  if j.phase!=next.phase{store(path,&next,Some(j))?;}
  Ok(Outcome::RecoveredNeedsConfirm)
 }else{erase(path,j)?;Ok(Outcome::Cleared)}
}
// No caller can supply a path/registry key/value name. An explicit choice is
// the only way to enter RestoreIntent. An interrupted intent may resume only
// while every current value is either its previously observed or saved value.
pub(crate) fn recover(actor:Actor,purpose:Purpose,choice:Option<RestoreChoice>)->Result<Outcome,String>{
 let sid=current_sid()?;let _gate=JournalGate::enter(&sid)?;let me=current_owner()?;let path=journal_path(false)?;
 let Some(mut j)=load(&path,&sid)? else{return Ok(Outcome::NoRecord)};
 // Cross-session recovery has no automatic registry writes, even with a dead
 // owner. A verified recovery tombstone may be acknowledged; a live/unknown
 // owner remains blocked. An explicit App choice claims ownership first.
 authorized(&j,&sid,me,actor,true)?;
 if j.phase==Phase::RecoveredNeedsConfirm{
  return if purpose==Purpose::Uninstall{erase(&path,&j)?;Ok(Outcome::Cleared)}else{Ok(Outcome::RecoveredNeedsConfirm)}
 }
 if j.owner.session!=me.session{return Ok(Outcome::Conflict)}
 if choice.is_some()&&j.owner!=me{return Err("explicit cursor recovery must first claim the inactive journal".into())}
 if !interactive_default_desktop(){return Err("input desktop unavailable; cursor recovery retained".into())}
 let current=capture()?;
 if choice==Some(RestoreChoice::KeepCurrent){
  reload_exact(&current)?;return complete(&path,&j,Purpose::Explicit);
 }
 if choice==Some(RestoreChoice::RestoreOriginal){
  verify_paths(&j.saved)?;
  if current!=j.saved{let mut next=j.clone();next.phase=Phase::RestoreIntent(current.clone());store(&path,&next,Some(&j))?;j=next;}
  else{reload_exact(&j.saved)?;return complete(&path,&j,Purpose::Explicit)}
 }
 if let Phase::RestoreIntent(observed)=&j.phase{
  if can_resume(&current,&j.saved,observed){
   write_original(&j.saved,observed)?;reload_exact(&j.saved)?;return complete(&path,&j,if purpose==Purpose::Uninstall{purpose}else{Purpose::Explicit})
  }
  // The prior explicit selection did not authorize overwriting a newer
  // third-party change. Preserve original S0, require a fresh choice.
  let mut next=j.clone();next.phase=Phase::Conflict;store(&path,&next,Some(&j))?;j=next;
 }
 if j.phase==Phase::Conflict||current!=j.saved{
  if j.phase!=Phase::Conflict{let mut next=j.clone();next.phase=Phase::Conflict;store(&path,&next,Some(&j))?;}
  // Reload the currently selected Windows scheme, never overwrite it.
  // A failed/unsafe reload does not clear the recovery journal.
  reload_exact(&current)?;
  return Ok(Outcome::Conflict)
 }
 reload_exact(&j.saved)?;complete(&path,&j,purpose)
}
// Explicit user confirmation can safely take over a dead same-SID owner,
// including a previous login/session. Rebind the journal to this process
// before any registry change so the new crash guard can finish an authorized
// new intent. Clearing an old intent here requires a new persisted choice
// before any writes. The old desktop is never claimed restored.
pub(crate) fn claim_explicit()->Result<bool,String>{
 let sid=current_sid()?;let _gate=JournalGate::enter(&sid)?;let me=current_owner()?;let path=journal_path(false)?;
 let Some(j)=load(&path,&sid)?else{return Ok(false)};
 authorized(&j,&sid,me,Actor::App,true)?;
 if j.phase==Phase::RecoveredNeedsConfirm{return Ok(false)}
 if !interactive_default_desktop(){return Err("input desktop unavailable; cursor recovery retained".into())}
 let mut next=j.clone();next.owner=me;
 if matches!(next.phase,Phase::RestoreIntent(_))||j.owner.session!=me.session{next.phase=Phase::Conflict;}
 if next!=j{store(&path,&next,Some(&j))?}
 Ok(true)
}
// A same-session retry of a previously persisted explicit original-scheme
// choice can attach the current process's guard before resuming writes.
pub(crate) fn claim_interrupted_intent()->Result<bool,String>{
 let sid=current_sid()?;let _gate=JournalGate::enter(&sid)?;let me=current_owner()?;let path=journal_path(false)?;
 let Some(j)=load(&path,&sid)?else{return Ok(false)};
 if !matches!(&j.phase,Phase::RestoreIntent(_)){return Ok(false)}
 authorized(&j,&sid,me,Actor::App,false)?;
 if !interactive_default_desktop(){return Err("input desktop unavailable; cursor recovery retained".into())}
 let mut next=j.clone();next.owner=me;if next!=j{store(&path,&next,Some(&j))?}Ok(true)
}
pub(crate) fn ack_recovered()->Result<(),String>{
 let sid=current_sid()?;let _gate=JournalGate::enter(&sid)?;let me=current_owner()?;let path=journal_path(false)?;
 let Some(j)=load(&path,&sid)?else{return Ok(())};
 authorized(&j,&sid,me,Actor::App,true)?;
 if j.phase!=Phase::RecoveredNeedsConfirm{return Err("cursor recovery has not completed; keep the backup".into())}
 erase(&path,&j)
}

#[cfg(test)]
mod tests{
 use super::*;
 fn fixture()->Journal{
  let mut a=vec![Slot::Absent;NAMES.len()];a[0]=Slot::Present{kind:1,raw:vec![b'A',0,0,0]};a[1]=Slot::Present{kind:4,raw:vec![2,0,0,0]};a[3]=Slot::Present{kind:2,raw:vec![0,0]};
  Journal{sid:vec![1,1,0,0,0,0,0,5,21,0,0,0],owner:Owner{pid:77,created:123456,session:1},saved:Snapshot(a),phase:Phase::Captured}
 }
 #[test]fn cursor_recovery_schema_exact_dpapi_and_negative(){
  let mut j=fixture();let captured=serialize(&j).unwrap();assert_eq!(parse(&captured).unwrap(),j);
  for phase in [Phase::Conflict,Phase::RestoreIntent(j.saved.clone()),Phase::RecoveredNeedsConfirm]{
   j.phase=phase;let bytes=serialize(&j).unwrap();assert_eq!(parse(&bytes).unwrap(),j);
   let encrypted=protect(&bytes,true).unwrap();assert_eq!(protect(&encrypted,false).unwrap(),bytes);
   for n in 0..bytes.len(){assert!(parse(&bytes[..n]).is_err(),"accepted truncation {n}")}
   let mut extra=bytes.clone();extra.push(0);assert!(parse(&extra).is_err());
   let mut bad=bytes.clone();bad[8]=255;assert!(parse(&bad).is_err());
   let mut damaged=encrypted;let i=damaged.len()/2;damaged[i]^=1;assert!(protect(&damaged,false).is_err());
  }
  let mut bad=j.clone();bad.saved.0[3]=Slot::Present{kind:1,raw:vec![b'X',0]};assert!(serialize(&bad).is_err());
  bad=j.clone();bad.saved.0[4]=Slot::Present{kind:4,raw:vec![1,0,0,0]};assert!(serialize(&bad).is_err());
  bad=j.clone();bad.sid=vec![1,2,3];assert!(serialize(&bad).is_err());
  assert!(ordinary_local(Path::new("relative.cur"),false).is_err());
  assert!(ordinary_local(Path::new("\\\\server\\share\\external.cur"),false).is_err());
  assert!(ordinary_local(Path::new("\\\\?\\C:\\Windows\\test.cur"),false).is_err());
 }
 #[test]fn cursor_recovery_atomic_disk_dpapi_fixture(){
  struct Cleanup(PathBuf);impl Drop for Cleanup{fn drop(&mut self){let _=fs::remove_dir_all(&self.0);}}
  let dir=std::env::temp_dir().join(format!("chasepaw-journal-fixture-{}-{}",std::process::id(),TEMP_SEQ.fetch_add(1,Ordering::Relaxed)));
  fs::create_dir(&dir).unwrap();let _cleanup=Cleanup(dir.clone());let path=dir.join(FILE_NAME);let mut j=fixture();j.sid=current_sid().unwrap();j.owner=current_owner().unwrap();
  store(&path,&j,None).unwrap();assert_eq!(load(&path,&j.sid).unwrap(),Some(j.clone()));
  let mut next=j.clone();next.phase=Phase::RecoveredNeedsConfirm;assert!(store(&path,&next,None).is_err());store(&path,&next,Some(&j)).unwrap();assert_eq!(load(&path,&j.sid).unwrap(),Some(next.clone()));
  assert!(erase(&path,&j).is_err());erase(&path,&next).unwrap();assert!(load(&path,&j.sid).unwrap().is_none());
  fs::write(&path,b"malformed").unwrap();assert!(load(&path,&j.sid).is_err());assert!(path.exists());
 }
 #[test]fn cursor_recovery_intent_only_known_values(){
  let j=fixture();let mut observed=j.saved.clone();observed.0[3]=Slot::Present{kind:1,raw:vec![0,0]};
  let mut partially=observed.clone();partially.0[3]=j.saved.0[3].clone();assert!(can_resume(&observed,&j.saved,&observed));assert!(can_resume(&partially,&j.saved,&observed));
  partially.0[4]=Slot::Present{kind:1,raw:vec![b'Z',0,0,0]};assert!(!can_resume(&partially,&j.saved,&observed));
  assert_eq!(NAMES.len(),20);assert_eq!(NAMES[ROLE_START],"Arrow");assert_eq!(sid_string(&j.sid).unwrap(),"S-1-5-21");
  let mut other=j.clone();other.owner.session=2;
  assert!(actor_allowed(other.owner,j.owner,Actor::Startup,Liveness::Dead,false).is_err());
  assert!(actor_allowed(other.owner,j.owner,Actor::App,Liveness::Dead,true).is_ok());
  assert!(actor_allowed(other.owner,j.owner,Actor::App,Liveness::Alive,true).is_err());
  assert!(actor_allowed(other.owner,j.owner,Actor::App,Liveness::Unknown,true).is_err());
  assert!(actor_allowed(other.owner,j.owner,Actor::Guard(other.owner),Liveness::Dead,true).is_err());
  assert!(authorized(&j,&[1,0,0,0,0,0,0,5],j.owner,Actor::App,true).is_err());
 }
}
