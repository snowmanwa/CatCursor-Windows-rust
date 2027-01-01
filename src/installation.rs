//! Install-directory autostart port of libook/CatCursor-Windows bd5ee05:
//! installation.h / install_ui.cpp / ADR 0003. The fork retains its own
//! CatCursorPure identity, data directory and product name. No updater logic.
use std::{ffi::{OsStr,OsString,c_void},fs,io,path::{Path,PathBuf},os::windows::ffi::{OsStrExt,OsStringExt}};
use windows::{core::{Interface,PCWSTR,GUID,PWSTR},Win32::{
 Foundation::{HWND,HANDLE,BOOL},
 System::Com::{CoCreateInstance,CoTaskMemFree,IPersistFile,IBindCtx,CLSCTX_INPROC_SERVER,STGM_READ},
 UI::{Shell::{IFileOpenDialog,IShellItem,IShellLinkW,FileOpenDialog,ShellLink,SHCreateItemFromParsingName,SHGetKnownFolderPath,KNOWN_FOLDER_FLAG,FOLDERID_Startup,FOLDERID_UserProgramFiles,FOLDERID_LocalAppData,FOS_PICKFOLDERS,FOS_FORCEFILESYSTEM,FOS_PATHMUSTEXIST,SIGDN_FILESYSPATH,SLGP_RAWPATH},WindowsAndMessaging::{MessageBoxW,MB_YESNO,MB_DEFBUTTON2,MB_ICONQUESTION,IDYES}}
}};
const NAME:&str="CatCursorRust.exe";
// Stable PE identity: old v0.9.5 upgrade and rollback recognize this exact value.
const PRODUCT:&str="CatCursor Rust";
const BRAND:&str="ChasePaw";
const LINK:&str="CatCursorPure.lnk";
const LEGACY_RUN:&str="Software\\Microsoft\\Windows\\CurrentVersion\\Run";
const LEGACY_NAME:&str="CatCursorPure";
const STARTUP_ARG:&str="--startup";
const SETUP_UNINSTALL_KEY:&str="Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\CatCursor.Rust_is1";
type H=*mut c_void;
#[link(name="advapi32")]extern "system"{
 fn RegGetValueW(key:H,sub:*const u16,name:*const u16,flags:u32,kind:*mut u32,data:*mut c_void,bytes:*mut u32)->i32;
 fn RegDeleteKeyValueW(key:H,sub:*const u16,name:*const u16)->i32;
 fn RegOpenKeyExW(key:H,sub:*const u16,options:u32,access:u32,out:*mut H)->i32;
 fn RegSetValueExW(key:H,name:*const u16,reserved:u32,kind:u32,data:*const u8,bytes:u32)->i32;
 fn RegCloseKey(key:H)->i32;
}
#[link(name="version")]extern "system"{
 fn GetFileVersionInfoSizeW(path:*const u16,handle:*mut u32)->u32;
 fn GetFileVersionInfoW(path:*const u16,handle:u32,len:u32,data:*mut c_void)->i32;
 fn VerQueryValueW(data:*const c_void,sub:*const u16,out:*mut H,len:*mut u32)->i32;
}
#[link(name="kernel32")]extern "system"{
 fn CompareStringOrdinal(a:*const u16,alen:i32,b:*const u16,blen:i32,ignore_case:i32)->i32;
 fn CopyFileW(from:*const u16,to:*const u16,fail_if_exists:i32)->i32;
 fn MoveFileExW(from:*const u16,to:*const u16,flags:u32)->i32;
}
fn wide(s:impl AsRef<OsStr>)->Vec<u16>{s.as_ref().encode_wide().chain(Some(0)).collect()}
fn nul_trim(s:&[u16])->&[u16]{&s[..s.iter().position(|c|*c==0).unwrap_or(s.len())]}
fn hkcu()->H{0x80000001u32 as i32 as isize as H}
fn resolved(path:&Path)->PathBuf{fs::canonicalize(path).unwrap_or_else(|_|path.to_owned())}
fn ordinal_path_eq(a:&Path,b:&Path)->bool{
 let a=wide(a);let b=wide(b);
 unsafe{CompareStringOrdinal(a.as_ptr(),-1,b.as_ptr(),-1,1)==2}
}
fn same_path(a:&Path,b:&Path)->bool{
 !a.as_os_str().is_empty()&&!b.as_os_str().is_empty()&&ordinal_path_eq(&resolved(a),&resolved(b))
}
fn known_folder(id:&GUID)->Option<PathBuf>{unsafe{
 let p=SHGetKnownFolderPath(id,KNOWN_FOLDER_FLAG(0),HANDLE::default()).ok()?;
 path_from_com(p)
}}
unsafe fn path_from_com(p:PWSTR)->Option<PathBuf>{
 if p.is_null(){return None}
 let s=p.as_wide();let out=PathBuf::from(OsString::from_wide(s));
 CoTaskMemFree(Some(p.0.cast()));(!out.as_os_str().is_empty()).then_some(out)
}
fn storage_dir()->Option<PathBuf>{std::env::var_os("LOCALAPPDATA").filter(|v|!v.is_empty()).map(PathBuf::from).or_else(||known_folder(&FOLDERID_LocalAppData)).map(|p|p.join("CatCursorPure"))}
fn record_path()->Option<PathBuf>{Some(storage_dir()?.join("install.txt"))}
fn remembered()->Option<PathBuf>{
 let p=record_path()?;use std::io::Read;let mut text=String::new();fs::File::open(p).ok()?.take(131073).read_to_string(&mut text).ok()?;
 if text.len()>131072{return None}
 let first=text.lines().next()?;
 (!first.is_empty()&&!first.contains('\0')).then(||PathBuf::from(first))
}
fn remember(target:&Path)->Result<(),String>{
 let p=record_path().ok_or("LOCALAPPDATA unavailable")?;
 let target=target.to_str().ok_or("Install path is not valid Unicode")?;
 fs::create_dir_all(p.parent().ok_or("Missing record directory")?).map_err(|e|e.to_string())?;
 use std::{io::Write,sync::atomic::{AtomicU64,Ordering}};
 static SEQ:AtomicU64=AtomicU64::new(0);
 let mut last_error=None;
 for _ in 0..16{
  let tmp=p.with_extension(format!("tmp-{}-{}",std::process::id(),SEQ.fetch_add(1,Ordering::Relaxed)));
  let mut file=match fs::OpenOptions::new().write(true).create_new(true).open(&tmp){
   Ok(file)=>file,
   Err(e) if e.kind()==io::ErrorKind::AlreadyExists=>{last_error=Some(e);continue},
   Err(e)=>return Err(e.to_string())
  };
  // Clean only our uniquely reserved temporary file, not somebody else's.
  let result=(||{
   file.write_all(target.as_bytes()).map_err(|e|e.to_string())?;file.sync_all().map_err(|e|e.to_string())?;drop(file);
   if unsafe{MoveFileExW(wide(&tmp).as_ptr(),wide(&p).as_ptr(),0x1|0x8)}==0{return Err(io::Error::last_os_error().to_string())}
   Ok(())})();
  if result.is_err(){let _=fs::remove_file(&tmp);}return result
 }
 Err(last_error.map(|e|e.to_string()).unwrap_or("Could not reserve install record temporary file".into()))
}
fn temporary(path:&Path)->bool{
 let actual=resolved(path);
 let mut roots=vec![std::env::temp_dir()];
 if let Some(dir)=storage_dir().and_then(|d|d.parent().map(Path::to_owned)){roots.push(dir.join("Temp"));}
 roots.iter().any(|root|{let root=resolved(root);actual.ancestors().any(|ancestor|ordinal_path_eq(ancestor,&root))})
}
// VS_FIXEDFILEINFO uses 13 DWORDs. Query actual resource name/version;
// never recognize a foreign destination just because its name ends in .exe.
fn product_at(path:&Path)->Option<[u16;4]>{unsafe{
 let widepath=wide(path);let mut dummy=0;
 let size=GetFileVersionInfoSizeW(widepath.as_ptr(),&mut dummy);
 if size==0||size>4*1024*1024{return None}
 let mut data=vec![0u32;(size as usize+3)/4];
 if GetFileVersionInfoW(widepath.as_ptr(),0,size,data.as_mut_ptr().cast())==0{return None}
 let mut ptr:H=std::ptr::null_mut();let mut n=0;
 if VerQueryValueW(data.as_ptr().cast(),wide("\\").as_ptr(),&mut ptr,&mut n)==0||ptr.is_null()||n<52{return None}
 let fixed=std::slice::from_raw_parts(ptr.cast::<u32>(),13);
 if fixed[0]!=0xfeef04bd{return None}
 let version=[(fixed[2]>>16)as u16,fixed[2]as u16,(fixed[3]>>16)as u16,fixed[3]as u16];
 let mut lang=[0x0409u16,0x04b0u16];
 if VerQueryValueW(data.as_ptr().cast(),wide("\\VarFileInfo\\Translation").as_ptr(),&mut ptr,&mut n)!=0&&!ptr.is_null()&&n>=4{
   lang=[*ptr.cast::<u16>(),*ptr.cast::<u16>().add(1)];
 }
 let mut recognized=false;
 for key in [format!("\\StringFileInfo\\{:04x}{:04x}\\ProductName",lang[0],lang[1]),"\\StringFileInfo\\040904b0\\ProductName".to_string()]{
  if VerQueryValueW(data.as_ptr().cast(),wide(key).as_ptr(),&mut ptr,&mut n)!=0&&!ptr.is_null()&&n>0&&n<256{
   if String::from_utf16_lossy(nul_trim(std::slice::from_raw_parts(ptr.cast::<u16>(),n as usize)))==PRODUCT{recognized=true;break}
  }
 }
 recognized.then_some(version)
}}
fn shortcut_path()->Option<PathBuf>{Some(known_folder(&FOLDERID_Startup)?.join(LINK))}
fn load_link(path:&Path)->Option<(PathBuf,String)>{unsafe{
 let link:IShellLinkW=CoCreateInstance(&ShellLink,None,CLSCTX_INPROC_SERVER).ok()?;
 let file:IPersistFile=link.cast().ok()?;
 file.Load(PCWSTR(wide(path).as_ptr()),STGM_READ).ok()?;
 let mut target=vec![0u16;32768];let mut args=vec![0u16;1024];
 link.GetPath(&mut target,std::ptr::null_mut(),SLGP_RAWPATH.0 as u32).ok()?;
 link.GetArguments(&mut args).ok()?;
 let target=PathBuf::from(OsString::from_wide(nul_trim(&target)));
 (!target.as_os_str().is_empty()).then(||(target,String::from_utf16_lossy(nul_trim(&args))))
}}
fn shortcut_owned(path:&Path)->bool{load_link(path).is_some_and(|(target,args)|args==STARTUP_ARG&&product_at(&target).is_some())}
fn create_shortcut(path:&Path,target:&Path)->Result<(),String>{unsafe{
 if path.exists()&&!shortcut_owned(path){return Err("Startup shortcut already exists and does not belong to ChasePaw".into())}
 let link:IShellLinkW=CoCreateInstance(&ShellLink,None,CLSCTX_INPROC_SERVER).map_err(|e|e.to_string())?;
 link.SetPath(PCWSTR(wide(target).as_ptr())).map_err(|e|e.to_string())?;
 link.SetArguments(PCWSTR(wide(STARTUP_ARG).as_ptr())).map_err(|e|e.to_string())?;
 link.SetDescription(PCWSTR(wide(BRAND).as_ptr())).map_err(|e|e.to_string())?;
 link.SetWorkingDirectory(PCWSTR(wide(target.parent().ok_or("Missing install directory")?).as_ptr())).map_err(|e|e.to_string())?;
 let file:IPersistFile=link.cast().map_err(|e|e.to_string())?;
 file.Save(PCWSTR(wide(path).as_ptr()),BOOL(1)).map_err(|e|e.to_string())?;
 if !shortcut_owned(path){return Err("Could not verify startup shortcut target".into())}
 Ok(())
}}
// The per-user Setup installer records InstallLocation. Never copy a program
// or trust another target from that registry entry: use it only when the
// absolute path points at the running executable itself.
fn setup_location()->Option<PathBuf>{unsafe{
 let mut value=vec![0u16;32768];let mut size=(value.len()*2)as u32;
 if RegGetValueW(hkcu(),wide(SETUP_UNINSTALL_KEY).as_ptr(),wide("InstallLocation").as_ptr(),2|0x10000,std::ptr::null_mut(),value.as_mut_ptr().cast(),&mut size)!=0||size as usize>value.len()*2||size%2!=0{return None}
 let p=PathBuf::from(OsString::from_wide(nul_trim(&value[..size as usize/2])));
 p.is_absolute().then_some(p)
}}
fn setup_managed(exe:&Path)->bool{setup_location().is_some_and(|dir|same_path(&dir.join(NAME),exe))&&!temporary(exe)}
// An in-app EXE replacement is not a Setup transaction. Updating only the
// already-existing, owned uninstall display fields is safe after health; do
// not create install registrations for portable copies, rewrite install paths,
// change uninstall commands, shortcuts, or delete/replace licence files.
fn install_value(key:H,name:&str)->Option<String>{unsafe{
 let mut value=vec![0u16;32768];let mut size=(value.len()*2)as u32;
 if RegGetValueW(key,std::ptr::null(),wide(name).as_ptr(),2,std::ptr::null_mut(),value.as_mut_ptr().cast(),&mut size)!=0||size as usize>value.len()*2||size%2!=0{return None}
 String::from_utf16(nul_trim(&value[..size as usize/2])).ok()
}}
// A portable EXE does not have an uninstaller to certify. For the registered
// installation, however, a version string changed by the in-app updater is
// NOT evidence that its existing uninstaller knows how to recover pointers.
// Only the corresponding successful Setup transaction writes these markers.
// Read the existing HKCU64 key; never create, repair, or write it here.
fn verify_portable_theme_path(exe:&Path)->Result<(),String>{
 // An installed compatibility-named executable beside an Inno uninstaller
 // is not a verified portable copy merely because this account has no
 // corresponding registration (e.g. another user's installation).
 if !exe.file_name().and_then(OsStr::to_str).is_some_and(|n|n.eq_ignore_ascii_case(NAME)){return Ok(())}
 let parent=exe.parent().ok_or("Missing executable directory")?;
 for entry in fs::read_dir(parent).map_err(|_|"Could not verify the executable directory")?{
  let entry=entry.map_err(|_|"Could not verify the executable directory")?;
  let n=entry.file_name();let Some(n)=n.to_str()else{continue};let n=n.to_ascii_lowercase();
  if n.len()>=10&&n.starts_with("unins")&&n.ends_with(".exe")&&n[5..n.len()-4].bytes().all(|b|b.is_ascii_digit()){
   return Err("Uninstaller ownership is not verified".into());
  }
 }
 Ok(())
}
pub(crate) fn cursor_theme_available(exe:&Path)->Result<(),String>{
 struct Key(H);impl Drop for Key{fn drop(&mut self){unsafe{RegCloseKey(self.0);}}}
 let mut raw=std::ptr::null_mut();
 let result=unsafe{RegOpenKeyExW(hkcu(),wide(SETUP_UNINSTALL_KEY).as_ptr(),0,0x0001|0x0100,&mut raw)};
 if result==2{return verify_portable_theme_path(exe)} // no corresponding Setup registration
 if result!=0||raw.is_null(){return Err("Could not verify the installation registration".into())}
 let key=Key(raw);
 let location=install_value(key.0,"InstallLocation").map(PathBuf::from).filter(|p|p.is_absolute()).ok_or("Invalid installation registration")?;
 if !same_path(&location.join(NAME),exe){return verify_portable_theme_path(exe)} // another portable copy
 if !matches!(install_value(key.0,"DisplayName").as_deref(),Some("ChasePaw")){return Err("Installation identity is not verified".into())}
 let command=install_value(key.0,"UninstallString").ok_or("Missing uninstaller registration")?;
 let uninstall=PathBuf::from(command.strip_prefix('"').and_then(|s|s.strip_suffix('"')).unwrap_or(&command));
 let filename=uninstall.file_name().and_then(OsStr::to_str).ok_or("Invalid uninstaller registration")?.to_ascii_lowercase();
 if !uninstall.is_absolute()||!filename.starts_with("unins")||!filename.ends_with(".exe")||filename.len()<10||
    !filename[5..filename.len()-4].bytes().all(|b|b.is_ascii_digit())||!uninstall.is_file()||
    !uninstall.parent().is_some_and(|d|same_path(d,&location)){
  return Err("Uninstaller ownership is not verified".into())
 }
 let mut schema=0u32;let mut bytes=4u32;
 let rc=unsafe{RegGetValueW(key.0,std::ptr::null(),wide("ChasePawPointerRecoverySchema").as_ptr(),0x10,std::ptr::null_mut(),(&mut schema as *mut u32).cast(),&mut bytes)};
 if rc!=0||bytes!=4||schema!=1{return Err("Uninstaller does not support pointer recovery".into())}
 let owner=crate::cursor::current_user_sid()?;
 if install_value(key.0,"ChasePawPointerRecoveryOwner").as_deref()!=Some(owner.as_str()){return Err("The installation owner cannot be verified".into())}
 Ok(())
}
pub fn sync_installed_metadata(exe:&Path,tag:&str)->Result<bool,String>{
 let version=tag.strip_prefix('v').ok_or("Missing update version")?;
 let mut parts=[0u16;4];let v:Vec<_>=version.split('.').collect();
 if v.len()!=3{return Err("Invalid update version".into())}
 for(i,component)in v.into_iter().enumerate(){parts[i]=component.parse::<u16>().map_err(|_|"Invalid update version")?;}
 if product_at(exe)!=Some(parts)||!setup_managed(exe){return Ok(false)}
 struct Key(H);impl Drop for Key{fn drop(&mut self){unsafe{RegCloseKey(self.0);}}}
 let mut raw=std::ptr::null_mut();
 // Open an existing HKCU64 key; never create it.
 let result=unsafe{RegOpenKeyExW(hkcu(),wide(SETUP_UNINSTALL_KEY).as_ptr(),0,0x0001|0x0002|0x0100,&mut raw)};
 if result!=0||raw.is_null(){return Err(format!("Could not open owned installation metadata ({result})"))}
 let key=Key(raw);
 let Some(location)=install_value(key.0,"InstallLocation").map(PathBuf::from)else{return Ok(false)};
 let Some(name)=install_value(key.0,"DisplayName")else{return Ok(false)};
 if !location.is_absolute()||!same_path(&location.join(NAME),exe)||!matches!(name.as_str(),"CatCursor Rust"|"ChasePaw"){return Ok(false)}
 let Some(uninstall)=install_value(key.0,"UninstallString")else{return Ok(false)};
 // Inno's registration must name its own absolute uninstaller in that same
 // directory. Do not trust custom commands or another application's key.
 let uninstall=PathBuf::from(uninstall.strip_prefix('"').and_then(|s|s.strip_suffix('"')).unwrap_or(&uninstall));
 let Some(filename)=uninstall.file_name().and_then(OsStr::to_str)else{return Ok(false)};
 if !uninstall.is_absolute()||!filename.starts_with("unins")||!filename.ends_with(".exe")||!filename[5..filename.len()-4].bytes().all(|b|b.is_ascii_digit())||filename.len()<10||!uninstall.is_file()||!uninstall.parent().is_some_and(|d|same_path(d,&location)){return Ok(false)}
 for (field,value) in [("DisplayVersion",version),("DisplayName",BRAND)]{
    if install_value(key.0,field).as_deref()==Some(value){continue}
    let value=wide(value);let result=unsafe{RegSetValueExW(key.0,wide(field).as_ptr(),0,1,value.as_ptr().cast(),(value.len()*2)as u32)};
    if result!=0{return Err(format!("Could not update installation {field} ({result})"))}
 }
 Ok(true)
}
fn legacy_target()->Option<PathBuf>{unsafe{
 let mut value=vec![0u16;32768];let mut size=(value.len()*2)as u32;
 if RegGetValueW(hkcu(),wide(LEGACY_RUN).as_ptr(),wide(LEGACY_NAME).as_ptr(),2,std::ptr::null_mut(),value.as_mut_ptr().cast(),&mut size)!=0||size as usize>value.len()*2||size%2!=0{return None}
 let text=String::from_utf16_lossy(nul_trim(&value[..size as usize/2]));
 // Preserve an unrelated entry: exactly the historical Rust key and
 // quoted absolute executable plus --startup; require matching PE identity.
 let p=PathBuf::from(text.strip_prefix('"')?.strip_suffix("\" --startup")?);
 (p.is_absolute()&&product_at(&p).is_some()).then_some(p)
}}
fn remove_legacy()->Result<(),String>{
 if legacy_target().is_none(){return Ok(())}
 let r=unsafe{RegDeleteKeyValueW(hkcu(),wide(LEGACY_RUN).as_ptr(),wide(LEGACY_NAME).as_ptr())};
 if r!=0&&r!=2{return Err(format!("Legacy startup registry deletion error: {r}"))}
 Ok(())
}
pub fn startup_state()->bool{shortcut_path().is_some_and(|p|shortcut_owned(&p))||legacy_target().is_some()}
fn text<'a>(en:bool,zh:&'a str,english:&'a str)->&'a str{if en{english}else{zh}}
fn confirm(owner:HWND,msg:&str)->bool{unsafe{
 MessageBoxW(owner,PCWSTR(wide(msg).as_ptr()),PCWSTR(wide(BRAND).as_ptr()),MB_YESNO|MB_DEFBUTTON2|MB_ICONQUESTION)==IDYES
}}
fn choose_directory(owner:HWND,en:bool,suggested:&Path)->Result<Option<PathBuf>,String>{unsafe{
 let dialog:IFileOpenDialog=CoCreateInstance(&FileOpenDialog,None,CLSCTX_INPROC_SERVER).map_err(|e|e.to_string())?;
 let options=dialog.GetOptions().map_err(|e|e.to_string())?;
 dialog.SetOptions(options|FOS_PICKFOLDERS|FOS_FORCEFILESYSTEM|FOS_PATHMUSTEXIST).map_err(|e|e.to_string())?;
 dialog.SetTitle(PCWSTR(wide(text(en,"选择安装目录（程序会被复制到这里）","Choose install folder (the program will be copied here)")).as_ptr())).map_err(|e|e.to_string())?;
 if let Ok(start)=SHCreateItemFromParsingName::<_,_,IShellItem>(PCWSTR(wide(suggested).as_ptr()),None::<&IBindCtx>){let _=dialog.SetFolder(&start);}
 if let Err(e)=dialog.Show(owner){if e.code().0 as u32==0x800704c7{return Ok(None)}return Err(e.to_string())}
 let chosen=dialog.GetResult().map_err(|e|e.to_string())?;
 let p=chosen.GetDisplayName(SIGDN_FILESYSPATH).map_err(|e|e.to_string())?;
 let path=path_from_com(p).ok_or("Chosen folder has no filesystem path")?;
 if temporary(&path){return Err(text(en,"请选择一个长期使用的文件夹。","Please choose a long-term folder.").into())}
 Ok(Some(path))
}}
// Only explicit startup control actions reach this path. No automatic
// replacement on portable launch or downloaded updates (separate decision).
pub fn set_startup(on:bool,owner:HWND,en:bool)->Result<(),String>{
 let shortcut=shortcut_path().ok_or("Startup folder unavailable")?;
 if !on{
  if shortcut_owned(&shortcut){fs::remove_file(&shortcut).map_err(|e|e.to_string())?;}
  return remove_legacy()
 }
 if shortcut_owned(&shortcut){return Ok(())}
 if shortcut.exists(){return Err(text(en,"启动文件夹存在非本程序同名快捷方式。","Startup folder contains an unrelated shortcut with the same name.").into())}
 let exe=std::env::current_exe().map_err(|e|e.to_string())?;
 let self_version=product_at(&exe).ok_or("Current program is not a recognized ChasePaw version")?;
 if legacy_target().is_some()&&!confirm(owner,text(en,"检测到旧版注册表 Run 启动项。是否迁移到安装目录方式？\r\n迁移成功后旧启动项会被删除。","Migrate the legacy registry Run entry to the install-directory shortcut?\r\nThe old entry will be removed after successful migration.")){return Ok(())}
 let remembered=remembered();
 let suggestion=remembered.as_ref().and_then(|p|p.parent().map(Path::to_owned)).or_else(||known_folder(&FOLDERID_UserProgramFiles)).or_else(||exe.parent().map(Path::to_owned)).ok_or("No suggested install directory")?;
 let target=if setup_managed(&exe)||(remembered.as_ref().is_some_and(|r|same_path(r,&exe))&&!temporary(&exe)){exe.clone()}else{
  let Some(folder)=choose_directory(owner,en,&suggestion)? else{return Ok(())};
  let dest=folder.join(NAME);
  if same_path(&dest,&exe){exe.clone()}else{
   if dest.exists(){
    let existing=product_at(&dest).ok_or_else(||text(en,"文件夹已有非本程序同名文件，请选择其他位置。","That folder contains an unrelated executable with the same name. Choose another folder.").to_string())?;
    if existing>self_version{return Err(text(en,"该目录已有更新的 ChasePaw。","That folder already has a newer ChasePaw.").into())}
    if !confirm(owner,&format!("{} {}.{}.{}.{}\r\n{}",text(en,"目录中已有 ChasePaw 版本","Existing ChasePaw version"),existing[0],existing[1],existing[2],existing[3],text(en,"替换为当前版本？","Replace it with the current version?"))){return Ok(())}
   }
   let replace=dest.exists();
   if unsafe{CopyFileW(wide(&exe).as_ptr(),wide(&dest).as_ptr(),i32::from(!replace))}==0{return Err(io::Error::last_os_error().to_string())}
   dest
  }
 };
 remember(&target)?;create_shortcut(&shortcut,&target)?;remove_legacy()
}

#[cfg(test)]mod tests{
 use super::*;
 #[test]fn path_ordinal_and_temp(){let root=std::env::temp_dir();assert!(temporary(&root));assert!(same_path(&root,&root));assert!(!same_path(Path::new(""),&root));}
 #[test]fn product_resource_and_shortcut_roundtrip(){
  // Never touch actual Startup folder, user prefs or registry in automated QA.
  let root=std::env::temp_dir().join(format!("ccr-install-qa-{}",std::process::id()));fs::create_dir_all(&root).unwrap();
  let exe=std::env::current_exe().unwrap();let target=root.join(NAME);fs::copy(&exe,&target).unwrap();
  // Test binary resource is linked by build.rs (Windows native).
  assert!(product_at(&target).is_some());
  let init=unsafe{windows::Win32::System::Com::CoInitializeEx(None,windows::Win32::System::Com::COINIT_APARTMENTTHREADED)};
  assert!(init.is_ok()||init.0 as u32==0x80010106);
  let shortcut=root.join(LINK);create_shortcut(&shortcut,&target).unwrap();assert!(shortcut_owned(&shortcut));
  let (actual,args)=load_link(&shortcut).unwrap();assert!(same_path(&target,&actual));assert_eq!(args,STARTUP_ARG);
  fs::remove_file(&shortcut).unwrap();fs::write(&shortcut,b"foreign").unwrap();assert!(create_shortcut(&shortcut,&target).is_err());
  fs::remove_dir_all(root).unwrap();
  if init.is_ok(){unsafe{windows::Win32::System::Com::CoUninitialize()};}
 }
}
