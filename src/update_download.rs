//! GitHub update asset discovery and fail-closed HTTPS download. This module
//! does not launch, install, or replace anything. The GitHub-hosted repository and HTTPS release API are the trust root.
//! On API HTTP 403/429 only, the same official stable release's manifest and
//! checksum file form a verified fallback. Neither is Authenticode or an
//! independent publisher signature. Malformed metadata fails closed.
use std::{fs::File, io::{Read, Seek, SeekFrom}, path::Path};
use serde_json::Value;
use sha2::{Digest, Sha256};
use crate::updates::{self, RepoSlug};

const MAX_META: usize = 512 * 1024;
const MAX_EXE: u64 = 32 * 1024 * 1024;
const MIN_EXE: u64 = 512;
const MAX_NOTES: usize = 8_000;
const REPO: &str = updates::REPO;
const API_HOST: &str = "api.github.com";
const GITHUB_HOST: &str = "github.com";

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Asset {
    pub tag: String,
    pub size: u64,
    pub sha256: [u8;32],
    pub notes: String,
}

// Auto-install only canonical three-component stable semver. The existing
// notification path can still open releases with other numeric versions.
fn stable_version(tag: &str, require_prefix: bool) -> Option<[u32;3]> {
    if tag.len() > 32 { return None; }
    let s = if require_prefix { tag.strip_prefix('v')? }
        else { tag.strip_prefix('v').unwrap_or(tag) };
    let mut parts = s.split('.');
    let mut out = [0;3];
    for n in &mut out {
        let p = parts.next()?;
        if p.is_empty() || !p.bytes().all(|b| b.is_ascii_digit())
            || (p.len() > 1 && p.starts_with('0')) { return None; }
        *n = p.parse().ok()?;
        if *n > 100_000 { return None; }
    }
    if parts.next().is_some() { None } else { Some(out) }
}
fn newer(tag: &str, installed: &str) -> bool {
    match (stable_version(tag, true), stable_version(installed, false)) {
        (Some(t),Some(i)) => t > i,
        _ => false,
    }
}
// The running executable's architecture is authoritative, not the OS CPU.
// An x64 app running under emulation must never be silently replaced by ARM64.
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
enum TargetArch { X64, Arm64 }
impl TargetArch {
    fn label(self)->&'static str {match self{Self::X64=>"x64",Self::Arm64=>"arm64"}}
    const fn machine(self)->u16 {match self{Self::X64=>0x8664,Self::Arm64=>0xaa64}}
}
#[cfg(target_arch="x86_64")]
const TARGET_ARCH:TargetArch=TargetArch::X64;
#[cfg(target_arch="aarch64")]
const TARGET_ARCH:TargetArch=TargetArch::Arm64;
#[cfg(not(any(target_arch="x86_64",target_arch="aarch64")))]
compile_error!("CatCursor supports only x64 and ARM64 targets");
pub(crate) const PE_MACHINE:u16=TARGET_ARCH.machine();
fn asset_name_for(tag:&str,arch:TargetArch)->String {format!("CatCursor-Rust-{tag}-Windows-{}.exe",arch.label())}
fn asset_name(tag:&str)->String {asset_name_for(tag,TARGET_ARCH)}
fn asset_path_for_repo(repo:RepoSlug,tag:&str,arch:TargetArch)->String{repo.asset(tag,&asset_name_for(tag,arch))}
fn asset_path_for(tag:&str,arch:TargetArch)->String {asset_path_for_repo(RepoSlug::Old,tag,arch)}
fn asset_url_for_repo(repo:RepoSlug,tag:&str,arch:TargetArch)->String{format!("https://{GITHUB_HOST}{}",asset_path_for_repo(repo,tag,arch))}
fn asset_url_for(tag:&str,arch:TargetArch)->String {asset_url_for_repo(RepoSlug::Old,tag,arch)}
fn asset_url(tag:&str)->String {asset_url_for(tag,TARGET_ARCH)}
fn api_path_for(repo:RepoSlug,tag:&str)->String{format!("/repos/{}/releases/tags/{tag}",repo.full())}
fn api_path(tag:&str)->String{api_path_for(RepoSlug::Old,tag)}
fn identity_path()->String{format!("/repositories/{}",updates::REPO_ID)}
fn numeric_release_path(tag:&str)->String{format!("{}/releases/tags/{tag}",identity_path())}
fn identity_from_metadata(bytes:&[u8])->Result<RepoSlug,String>{
    if bytes.len()>MAX_META{return Err("Official repository metadata exceeds safety limit".into())}
    let root:Value=serde_json::from_slice(bytes).map_err(|_|"Invalid official repository metadata")?;
    let repo=root.get("full_name").and_then(Value::as_str).and_then(RepoSlug::from_full).ok_or("Unknown official repository name")?;
    if root.get("id").and_then(Value::as_u64)!=updates::REPO_ID.parse::<u64>().ok()
        ||root.get("html_url").and_then(Value::as_str)!=Some(format!("https://github.com/{}",repo.full()).as_str())
        ||root.get("url").and_then(Value::as_str)!=Some(format!("https://api.github.com/repos/{}",repo.full()).as_str()){
        return Err("Official repository identity mismatch".into())
    }
    Ok(repo)
}
fn digest(s: &str) -> Option<[u8;32]> {
    let hex = s.strip_prefix("sha256:")?;
    if hex.len()!=64 || !hex.bytes().all(|b| matches!(b,b'0'..=b'9'|b'a'..=b'f')) { return None; }
    let mut out=[0;32];
    for (i,slot) in out.iter_mut().enumerate() { *slot=u8::from_str_radix(&hex[i*2..i*2+2],16).ok()?; }
    Some(out)
}
fn plain_notes(s: &str) -> String {
    // Never interpret markdown, links, HTML or directional/format controls.
    // TaskDialog can enable hyperlinks; callers must leave that feature off.
    let mut notes=String::new();
    for c in s.chars().filter(|c| {
        matches!(*c, '\n'|'\t') || (!c.is_control() && !matches!(*c, '\u{200b}'..='\u{200f}'|'\u{202a}'..='\u{202e}'|'\u{2060}'..='\u{206f}'|'\u{feff}'))
    }).take(MAX_NOTES) {
        notes.push(c);
    }
    notes
}
pub fn parse_release_metadata(bytes:&[u8],expected_tag:&str,installed:&str)->Result<Asset,String>{
    parse_release_metadata_for(bytes,expected_tag,installed,TARGET_ARCH)
}
// Offline fixture parser accepts either exact name, never a third path.
// Production requires the separately ID-verified canonical name.
fn parse_release_metadata_for(bytes:&[u8],expected_tag:&str,installed:&str,arch:TargetArch)->Result<Asset,String>{
    for repo in RepoSlug::BOTH{
        if let Ok(asset)=parse_release_metadata_for_repo(bytes,expected_tag,installed,arch,repo){return Ok(asset)}
    }
    Err("Invalid release metadata or unexpected official asset URL".into())
}
fn parse_release_metadata_for_repo(bytes:&[u8],expected_tag:&str,installed:&str,arch:TargetArch,repo:RepoSlug)->Result<Asset,String>{
    if bytes.len() > MAX_META || !newer(expected_tag,installed) {
        return Err("Invalid or non-newer release version".into());
    }
    let root: Value = serde_json::from_slice(bytes).map_err(|_| "Invalid GitHub release metadata")?;
    if root.get("tag_name").and_then(Value::as_str)!=Some(expected_tag)
        || root.get("draft").and_then(Value::as_bool)!=Some(false)
        || root.get("prerelease").and_then(Value::as_bool)!=Some(false) {
        return Err("Release is not the expected stable version".into());
    }
    if let Some(html)=root.get("html_url"){
        let exact=format!("https://github.com{}",repo.tag_path(expected_tag));
        if html.as_str()!=Some(exact.as_str()){return Err("Unexpected release page URL".into())}
    }
    let assets=root.get("assets").and_then(Value::as_array).ok_or("Missing release assets")?;
    let name=asset_name_for(expected_tag,arch);
    let url=asset_url_for_repo(repo,expected_tag,arch);
    let mut matches=assets.iter().filter(|a| a.get("name").and_then(Value::as_str)==Some(name.as_str()));
    let a=matches.next().ok_or_else(||format!("Official standalone {} EXE is unavailable",arch.label()))?;
    if matches.next().is_some() { return Err("Ambiguous release asset".into()); }
    if a.get("state").and_then(Value::as_str)!=Some("uploaded")
        || a.get("browser_download_url").and_then(Value::as_str)!=Some(url.as_str()) {
        return Err("Unexpected release asset URL or state".into());
    }
    let size=a.get("size").and_then(Value::as_u64).filter(|n| (MIN_EXE..=MAX_EXE).contains(n))
        .ok_or("Invalid release asset size")?;
    let sha256=a.get("digest").and_then(Value::as_str).and_then(digest)
        .ok_or("Official release SHA-256 is unavailable or malformed")?;
    let notes=plain_notes(root.get("body").and_then(Value::as_str).unwrap_or_default());
    Ok(Asset { tag: expected_tag.to_owned(), size, sha256, notes })
}


const MAX_SUMS:usize=64*1024;
fn manifest_path(tag:&str,name:&str)->String{RepoSlug::Old.asset(tag,name)}
fn latest_matches(selected:&str,actual:&str)->bool{stable_version(selected,true).is_some()&&selected==actual}
fn valid_commit(s:&str)->bool{s.len()==40&&s.bytes().all(|b|matches!(b,b'0'..=b'9'|b'a'..=b'f'))}
fn raw_sha256(s:&str)->Option<[u8;32]>{digest(&format!("sha256:{s}"))}
fn parse_manifest_for(bytes:&[u8],sums:&[u8],expected_tag:&str,installed:&str,arch:TargetArch)->Result<Asset,String>{
    if bytes.len()>MAX_META||sums.len()>MAX_SUMS||!newer(expected_tag,installed){return Err("Invalid official release manifest version or length".into());}
    let root:Value=serde_json::from_slice(bytes).map_err(|_|"Invalid official release manifest")?;
    if root.get("version").and_then(Value::as_str)!=expected_tag.strip_prefix('v')
       || !["source_commit","release_commit"].iter().all(|k|root.get(*k).and_then(Value::as_str).is_some_and(valid_commit)){
       return Err("Official manifest version or source identity mismatch".into());
    }
    let ar=root.get("architectures").and_then(|x|x.get(arch.label())).ok_or("Missing architecture in official release manifest")?;
    let machine=format!("0x{:04x}",arch.machine());
    if ar.get("pe_machine").and_then(Value::as_str)!=Some(machine.as_str()){return Err("Official manifest architecture mismatch".into());}
    let exe=ar.get("exe").ok_or("Missing standalone executable in official release manifest")?;
    let name=asset_name_for(expected_tag,arch);
    if exe.get("name").and_then(Value::as_str)!=Some(name.as_str()){return Err("Unexpected official manifest executable name".into());}
    let size=exe.get("bytes").and_then(Value::as_u64).filter(|n|(MIN_EXE..=MAX_EXE).contains(n)).ok_or("Invalid official manifest executable size")?;
    let sha256=exe.get("sha256").and_then(Value::as_str).and_then(raw_sha256).ok_or("Invalid official manifest executable SHA-256")?;
    // A second fixed, same-release HTTPS asset must agree. These are publisher
    // metadata on the official repository, not an independent digital signature.
    let text=std::str::from_utf8(sums).map_err(|_|"Invalid official checksum file")?;
    let mut names=std::collections::HashSet::new();let mut found=None;
    for line in text.lines(){
        let(hex,n)=line.split_once("  ").ok_or("Malformed official checksum line")?;
        let d=raw_sha256(hex).ok_or("Malformed official checksum SHA-256")?;
        if n.is_empty()||n.len()>200||n=="."||n==".."||!n.bytes().all(|b|b.is_ascii_alphanumeric()||matches!(b,b'.'|b'-'|b'_'))||!names.insert(n.to_ascii_lowercase()){
            return Err("Ambiguous or unsafe official checksum filename".into());
        }
        if n.eq_ignore_ascii_case(&name){if n!=name{return Err("Unexpected checksum filename casing".into());}found=Some(d);}
    }
    if found!=Some(sha256){return Err("Official manifest and checksum file disagree".into());}
    Ok(Asset{tag:expected_tag.to_owned(),size,sha256,notes:String::new()})
}

enum ApiReply{Body(Vec<u8>),VerifiedBody(RepoSlug,Vec<u8>),Restricted(u32)}
fn resolve_metadata<F>(reply:Result<ApiReply,String>,tag:&str,installed:&str,fallback:F)->Result<Asset,String>
where F:FnOnce()->Result<Asset,String>{
    if !newer(tag,installed){return Err("Invalid or non-newer release version".into());}
    match reply?{
        ApiReply::Body(bytes)=>parse_release_metadata(&bytes,tag,installed),
        ApiReply::VerifiedBody(repo,bytes)=>{
            // A real GitHub release response has a canonical html_url; its
            // exact slug/tag and selected asset URL must agree with the
            // repository identity validated before the API request.
            let root:Value=serde_json::from_slice(&bytes).map_err(|_|"Invalid GitHub release metadata")?;
            let exact=format!("https://github.com{}",repo.tag_path(tag));
            if root.get("html_url").and_then(Value::as_str)!=Some(exact.as_str()){return Err("Official release page identity mismatch".into())}
            parse_release_metadata_for_repo(&bytes,tag,installed,TARGET_ARCH,repo)
        },
        ApiReply::Restricted(code @ (403|429))=>fallback().map_err(|e|format!("Official GitHub API unavailable (HTTP {code}); official release fallback failed: {e}")),
        ApiReply::Restricted(code)=>Err(format!("Unexpected metadata response (HTTP {code})")),
    }
}

// Strict CDN redirect parser. No arbitrary authority, explicit ports,
// credentials, fragments, slash escapes or path traversal. The signed query
// is forwarded verbatim to the CDN only, never logged or shown in an error.
#[derive(Debug,PartialEq,Eq)]
struct Endpoint { host:String, path:String }
fn cdn_redirect(location:&str)->Option<Endpoint>{
    let (host,path)=updates::pinned_cdn_location(location)?;
    Some(Endpoint{host:host.to_owned(),path:path.to_owned()})
}

// API may redirect a repo ID endpoint to either exact named identity path,
// and a canonical named release request to that *same numeric repository*.
// A switch of named paths requires fresh identity authorization, not merely
// matching an allowlist. Never forward arbitrary Location strings.
#[derive(Debug,PartialEq,Eq)]
enum ApiTransport { Body(Vec<u8>), Restricted(u32), Redirect(String) }

fn identity_redirect(location:&str)->Option<RepoSlug>{
    let p=updates::trusted_path(location,API_HOST,1024)?;
    RepoSlug::from_full(p.strip_prefix("/repos/")?)
}

fn canonical_identity<F>(query:&mut F)->Result<Result<RepoSlug,u32>,String>
where F:FnMut(&str)->Result<ApiTransport,String>{
    let path=identity_path();
    match query(&path)?{
        ApiTransport::Body(bytes)=>Ok(Ok(identity_from_metadata(&bytes)?)),
        ApiTransport::Restricted(code @ (403|429))=>Ok(Err(code)),
        ApiTransport::Redirect(location)=>{
            let repo=identity_redirect(&location).ok_or("Untrusted official repository redirect")?;
            let named=format!("/repos/{}",repo.full());
            match query(&named)?{
                ApiTransport::Body(bytes) if identity_from_metadata(&bytes)?==repo=>Ok(Ok(repo)),
                ApiTransport::Restricted(code @ (403|429))=>Ok(Err(code)),
                _=>Err("Official repository identity redirect failed".into())
            }
        }
        _=>Err("Unexpected official repository response".into())
    }
}

fn canonical_metadata<F>(tag:&str,query:&mut F)->Result<ApiReply,String>
where F:FnMut(&str)->Result<ApiTransport,String>{
    let mut repo=match canonical_identity(query)?{Ok(repo)=>repo,Err(code)=>return Ok(ApiReply::Restricted(code))};
    let mut path=api_path_for(repo,tag);
    let mut visited=Vec::new();
    for _ in 0..3{
        if visited.iter().any(|p|p==&path){return Err("Official metadata redirect loop".into())}
        visited.push(path.clone());
        match query(&path)?{
            ApiTransport::Body(bytes)=>return Ok(ApiReply::VerifiedBody(repo,bytes)),
            ApiTransport::Restricted(code @ (403|429))=>return Ok(ApiReply::Restricted(code)),
            ApiTransport::Redirect(location)=>{
                let target=updates::trusted_path(&location,API_HOST,1024).ok_or("Untrusted official metadata redirect")?;
                if target==numeric_release_path(tag){
                    // Numeric identity is fixed. Recheck canonical name in
                    // case the repository was renamed during this request.
                    repo=match canonical_identity(query)?{Ok(repo)=>repo,Err(code)=>return Ok(ApiReply::Restricted(code))};
                    path=target.to_owned();
                }else{
                    let new=RepoSlug::New;
                    if repo!=RepoSlug::Old||target!=api_path_for(new,tag){return Err("Untrusted official metadata redirect".into())}
                    repo=match canonical_identity(query)?{Ok(r) if r==new=>r,Ok(_)=>return Err("Official migrated repository identity mismatch".into()),Err(code)=>return Ok(ApiReply::Restricted(code))};
                    path=target.to_owned();
                }
            }
            _=>return Err("Unexpected official metadata response".into())
        }
    }
    Err("Too many official metadata redirects".into())
}

// Inspect the downloaded PE without loading it. Check a complete DOS header,
// bounded e_lfanew, PE signature, executable matching COFF architecture and PE32+ optional
// header; an arbitrary DLL/data file with an MZ prefix must never pass.
fn verify_pe_for<R:Read+Seek>(r:&mut R,len:u64,machine:u16)->bool {
    fn word(b:&[u8],i:usize)->u16 { u16::from_le_bytes([b[i],b[i+1]]) }
    fn dword(b:&[u8],i:usize)->u32 { u32::from_le_bytes([b[i],b[i+1],b[i+2],b[i+3]]) }
    let mut dos=[0;64];
    if len<MIN_EXE || r.seek(SeekFrom::Start(0)).is_err() || r.read_exact(&mut dos).is_err() || &dos[..2]!=b"MZ" {return false;}
    let pos=u64::from(dword(&dos,0x3c));
    if pos<64 || pos.checked_add(24).map_or(true,|end|end>len) {return false;}
    let mut coff=[0;24];
    if r.seek(SeekFrom::Start(pos)).is_err() || r.read_exact(&mut coff).is_err()
        || &coff[..4]!=b"PE\0\0" || word(&coff,4)!=machine { return false; }
    let sections=u64::from(word(&coff,6));
    let opt=u64::from(word(&coff,20));
    let chars=word(&coff,22);
    if sections==0 || sections>96 || opt<112 || chars&0x0002==0 || chars&0x2000!=0
        || pos.checked_add(24+opt+sections*40).map_or(true,|end|end>len) { return false; }
    let mut magic=[0;2];
    r.read_exact(&mut magic).is_ok() && u16::from_le_bytes(magic)==0x20b
}

// Public for the installer to rehash a staged file independently, without
// loading it or trusting its extension. Caller must still protect the file
// against changes between verification and atomic replacement.
pub fn verify_downloaded_file(asset:&Asset,path:&Path)->Result<(),String> {
    if !(MIN_EXE..=MAX_EXE).contains(&asset.size) {return Err("Invalid release asset size".into());}
    let path_meta=std::fs::symlink_metadata(path).map_err(|_|"Cannot inspect staged update path")?;
    if !path_meta.is_file() || path_meta.file_type().is_symlink() {return Err("Invalid staged update file type".into());}
    #[cfg(windows)] {
        use std::os::windows::fs::MetadataExt;
        if path_meta.file_attributes()&0x400!=0 {return Err("Staged update is a reparse point".into());}
    }
    let mut f=File::open(path).map_err(|_| "Cannot open staged update")?;
    let meta=f.metadata().map_err(|_| "Cannot inspect staged update")?;
    if !meta.is_file() || meta.len()!=asset.size {return Err("Staged update size mismatch".into());}
    let mut count=0u64;
    let mut hash=Sha256::new();
    let mut buf=[0u8;65536];
    loop {
        let n=f.read(&mut buf).map_err(|_| "Cannot read staged update")?;
        if n==0 {break;}
        count=count.checked_add(n as u64).ok_or("Staged update size overflow")?;
        if count>asset.size {return Err("Staged update size mismatch".into());}
        hash.update(&buf[..n]);
    }
    let actual:[u8;32]=hash.finalize().into();
    if count!=asset.size || actual!=asset.sha256 {return Err("Staged update SHA-256 mismatch".into());}
    if !verify_pe_for(&mut f,count,PE_MACHINE) {return Err("Staged update architecture does not match the running Windows executable".into());}
    Ok(())
}

#[cfg(windows)]
mod win {
    use super::*;
    use std::{ffi::c_void,fs::{self,OpenOptions},io::Write,ptr::{null,null_mut},time::{Duration,Instant}};
    type H=*mut c_void;
    const ACCESS_AUTOMATIC_PROXY:u32=4;
    const FLAG_SECURE:u32=0x0080_0000;
    const OPTION_DISABLE_FEATURE:u32=63;
    const OPTION_REDIRECT_POLICY:u32=88;
    const DISABLE_COOKIES:u32=1;
    const DISABLE_REDIRECTS:u32=2;
    const DISABLE_AUTHENTICATION:u32=4;
    const QUERY_STATUS_CODE:u32=19;
    const QUERY_LOCATION:u32=33;
    const QUERY_FLAG_NUMBER:u32=0x2000_0000;
    const LOAD_LIBRARY_SEARCH_SYSTEM32:u32=0x0000_0800;
    #[link(name="kernel32")]
    extern "system" {
        fn GetSystemDirectoryW(path:*mut u16,size:u32)->u32;
        fn LoadLibraryExW(name:*const u16,file:H,flags:u32)->H;
        fn GetProcAddress(module:H,name:*const u8)->H;
        fn FreeLibrary(module:H)->i32;
    }
    type Open=unsafe extern "system" fn(*const u16,u32,*const u16,*const u16,u32)->H;
    type SetTimeouts=unsafe extern "system" fn(H,i32,i32,i32,i32)->i32;
    type Connect=unsafe extern "system" fn(H,*const u16,u16,u32)->H;
    type OpenRequest=unsafe extern "system" fn(H,*const u16,*const u16,*const u16,*const u16,*const *const u16,u32)->H;
    type SetOption=unsafe extern "system" fn(H,u32,*const c_void,u32)->i32;
    type SendRequest=unsafe extern "system" fn(H,*const u16,u32,*mut c_void,u32,u32,usize)->i32;
    type ReceiveResponse=unsafe extern "system" fn(H,*mut c_void)->i32;
    type QueryHeaders=unsafe extern "system" fn(H,u32,*const u16,*mut c_void,*mut u32,*mut u32)->i32;
    type ReadData=unsafe extern "system" fn(H,*mut c_void,u32,*mut u32)->i32;
    type CloseHandle=unsafe extern "system" fn(H)->i32;
    struct Module{handle:H,safe:std::cell::Cell<bool>}
    impl Drop for Module{fn drop(&mut self){if self.safe.get() && !self.handle.is_null(){unsafe{FreeLibrary(self.handle);}}}}
    struct Api{module:Module,open:Open,set_timeouts:SetTimeouts,connect:Connect,open_request:OpenRequest,set_option:SetOption,send_request:SendRequest,receive_response:ReceiveResponse,query_headers:QueryHeaders,read_data:ReadData,close_handle:CloseHandle}
    impl Api{
        fn load()->Result<Self,String>{
            let mut dir=[0u16;1024];
            let n=unsafe{GetSystemDirectoryW(dir.as_mut_ptr(),dir.len()as u32)}as usize;
            if n==0||n>=dir.len()||dir[..n].contains(&0){return Err("Cannot locate Windows system HTTP library".into());}
            let mut path=dir[..n].to_vec();
            if path.last()!=Some(&(b'\\' as u16)){path.push(b'\\' as u16);}
            path.extend("winhttp.dll".encode_utf16());path.push(0);
            let handle=unsafe{LoadLibraryExW(path.as_ptr(),null_mut(),LOAD_LIBRARY_SEARCH_SYSTEM32)};
            if handle.is_null(){return Err("Windows HTTP library unavailable".into());}
            let module=Module{handle,safe:std::cell::Cell::new(true)};
            macro_rules! proc{($name:literal,$ty:ty)=>{{
                let p=unsafe{GetProcAddress(module.handle,concat!($name,"\0").as_ptr())};
                if p.is_null(){return Err("Required Windows HTTP operation unavailable".into());}
                unsafe{std::mem::transmute::<H,$ty>(p)}
            }}}
            let open=proc!("WinHttpOpen",Open);let set_timeouts=proc!("WinHttpSetTimeouts",SetTimeouts);
            let connect=proc!("WinHttpConnect",Connect);let open_request=proc!("WinHttpOpenRequest",OpenRequest);
            let set_option=proc!("WinHttpSetOption",SetOption);let send_request=proc!("WinHttpSendRequest",SendRequest);
            let receive_response=proc!("WinHttpReceiveResponse",ReceiveResponse);let query_headers=proc!("WinHttpQueryHeaders",QueryHeaders);
            let read_data=proc!("WinHttpReadData",ReadData);let close_handle=proc!("WinHttpCloseHandle",CloseHandle);
            Ok(Self{module,open,set_timeouts,connect,open_request,set_option,send_request,receive_response,query_headers,read_data,close_handle})
        }
    }
    struct Internet<'a>{api:&'a Api,handle:H}
    impl<'a> Internet<'a>{
        fn from(api:&'a Api,h:H)->Result<Self,String>{if h.is_null(){Err("Cannot open HTTPS connection".into())}else{Ok(Self{api,handle:h})}}
        fn option(&self,kind:u32,value:u32)->bool{unsafe{(self.api.set_option)(self.handle,kind,(&value as*const u32).cast(),4)!=0}}
    }
    impl Drop for Internet<'_>{fn drop(&mut self){if unsafe{(self.api.close_handle)(self.handle)}==0{self.api.module.safe.set(false);}}}
    fn wide(s:&str)->Vec<u16>{s.encode_utf16().chain(Some(0)).collect()}
    struct Budget<'a>{active:&'a dyn Fn()->bool,start:Instant,limit:Duration}
    impl Budget<'_>{fn check(&self)->Result<(),String>{if !(self.active)(){Err("Update cancelled".into())}else if self.start.elapsed()>self.limit{Err("Update request timed out".into())}else{Ok(())}}}
    fn session(api:&Api)->Result<Internet<'_>,String>{
        let agent=wide("CatCursorRust");
        let s=Internet::from(api,unsafe{(api.open)(agent.as_ptr(),ACCESS_AUTOMATIC_PROXY,null(),null(),0)})?;
        if unsafe{(api.set_timeouts)(s.handle,5000,5000,5000,10000)}==0{return Err("Could not configure HTTPS timeouts".into());}
        Ok(s)
    }
    fn status(r:&Internet<'_>)->Result<u32,String>{
        let mut value=0u32;let mut len=4u32;
        if unsafe{(r.api.query_headers)(r.handle,QUERY_STATUS_CODE|QUERY_FLAG_NUMBER,null(),(&mut value as*mut u32).cast(),&mut len,null_mut())}==0||len!=4{return Err("Invalid HTTPS response".into());}
        Ok(value)
    }
    fn location_raw(r:&Internet<'_>)->Result<String,String>{
        let mut buffer=[0u16;8193];let mut bytes=(buffer.len()*2)as u32;
        if unsafe{(r.api.query_headers)(r.handle,QUERY_LOCATION,null(),buffer.as_mut_ptr().cast(),&mut bytes,null_mut())}==0||bytes%2!=0||bytes as usize>buffer.len()*2{return Err("Invalid release redirect".into());}
        let units=&buffer[..bytes as usize/2];let units=units.strip_suffix(&[0u16]).unwrap_or(units);
        if units.contains(&0){return Err("Invalid release redirect".into());}
        String::from_utf16(units).map_err(|_|"Invalid release redirect".into())
    }
    #[derive(Clone,Copy)] enum Mode{Api,Cdn,Probe}
    enum Response{Done,Redirect(Endpoint),ApiRedirect(String),Probe(u32,String),Restricted(u32)}
    // All network endpoints originate from fixed repo paths or validated CDN
    // redirects. Never attach credentials/cookies or follow OS redirects.
    fn request<F>(s:&Internet<'_>,ep:&Endpoint,headers:&str,mode:Mode,budget:&Budget<'_>,mut body:F)->Result<Response,String>
        where F:FnMut(&[u8])->Result<(),String> {
        budget.check()?;let api=s.api;
        if matches!(mode,Mode::Cdn)&&updates::pinned_cdn_location(&format!("https://{}{}",ep.host,ep.path)).is_none(){
            return Err("Unverified release CDN endpoint".into())
        }
        let server=wide(&ep.host);let connection=Internet::from(api,unsafe{(api.connect)(s.handle,server.as_ptr(),443,0)})?;
        budget.check()?;
        let verb=wide("GET");let path=wide(&ep.path);
        let r=Internet::from(api,unsafe{(api.open_request)(connection.handle,verb.as_ptr(),path.as_ptr(),null(),null(),null(),FLAG_SECURE)})?;
        if !r.option(OPTION_REDIRECT_POLICY,0)||!r.option(OPTION_DISABLE_FEATURE,DISABLE_COOKIES|DISABLE_REDIRECTS|DISABLE_AUTHENTICATION){return Err("Could not enforce secure HTTP request policy".into());}
        budget.check()?;let header=wide(headers);
        if unsafe{(api.send_request)(r.handle,header.as_ptr(),(header.len()-1)as u32,null_mut(),0,0,0)}==0{return Err("HTTPS request failed".into());}
        budget.check()?;
        if unsafe{(api.receive_response)(r.handle,null_mut())}==0{return Err("HTTPS response failed".into());}
        budget.check()?;let code=status(&r)?;
        if matches!(mode,Mode::Probe){
            let l=if updates::redirect_status(code){location_raw(&r)?}else{String::new()};
            return Ok(Response::Probe(code,l)); // header-only; never read source body
        }
        if matches!(mode,Mode::Api)&&matches!(code,403|429){return Ok(Response::Restricted(code));}
        if updates::redirect_status(code){
            match mode{
                Mode::Cdn=>return cdn_redirect(&location_raw(&r)?).map(Response::Redirect).ok_or_else(||"Untrusted release download redirect".into()),
                Mode::Api=>return Ok(Response::ApiRedirect(location_raw(&r)?)),
                Mode::Probe=>unreachable!()
            }
        }
        if code!=200{return Err(format!("Official GitHub request failed (HTTP {code})"));}
        let mut buffer=[0u8;65536];
        loop {
            budget.check()?;let mut n=0u32;
            if unsafe{(api.read_data)(r.handle,buffer.as_mut_ptr().cast(),buffer.len()as u32,&mut n)}==0||n as usize>buffer.len(){return Err("HTTPS download interrupted".into());}
            budget.check()?;if n==0{break;}body(&buffer[..n as usize])?;
        }
        Ok(Response::Done)
    }

    fn web_headers(s:&Internet<'_>,path:&str,budget:&Budget<'_>)->Option<(u32,String)>{
        let ep=Endpoint{host:GITHUB_HOST.to_owned(),path:path.to_owned()};
        match request(s,&ep,"Accept: text/html\r\nAccept-Encoding: identity\r\n",Mode::Probe,budget,|_|Err("Unexpected release probe body".into())).ok()?{
            Response::Probe(code,l)=>Some((code,l)),_=>None
        }
    }
    fn asset_endpoint(s:&Internet<'_>,repo:RepoSlug,tag:&str,name:&str,budget:&Budget<'_>)->Result<Endpoint,String>{
        let proof=updates::probe_official_asset(repo,tag,name,&mut |p|web_headers(s,p,budget));
        budget.check()?;
        proof.and_then(|(_,l)|cdn_redirect(&l)).ok_or_else(||"Official release asset repository identity could not be verified".into())
    }
    fn release_bytes(s:&Internet<'_>,repo:RepoSlug,tag:&str,name:&str,max:usize,budget:&Budget<'_>)->Result<Vec<u8>,String>{
        if !matches!(name,"build-manifest.json"|"SHA256SUMS.txt"){return Err("Unknown official metadata filename".into());}
        let mut ep=asset_endpoint(s,repo,tag,name,budget)?;
        let mut bytes=Vec::new();
        for hops in 0..=2{
            match request(s,&ep,"Accept: application/octet-stream\r\nAccept-Encoding: identity\r\n",Mode::Cdn,budget,|chunk|{
                if bytes.len().checked_add(chunk.len()).map_or(true,|n|n>max){return Err("Official release metadata exceeds safety limit".into());}
                bytes.extend_from_slice(chunk);Ok(())
            })?{
                Response::Redirect(next)=>{if hops==2||!bytes.is_empty(){return Err("Too many release metadata redirects".into());}ep=next;}
                Response::Done=>return Ok(bytes),
                _=>return Err("Unexpected official release metadata response".into())
            }
        }
        Err("Official release metadata did not finish".into())
    }
    fn manifest_fallback(s:&Internet<'_>,tag:&str,installed:&str,budget:&Budget<'_>)->Result<Asset,String>{
        // Latest must still be the selected tag, and its executable must
        // first prove the pinned numerical repo ID without downloading it.
        let latest=updates::resolve_latest(|p|web_headers(s,p,budget));
        budget.check()?;
        let release=latest.filter(|r|latest_matches(tag,r.tag())).ok_or("Official latest stable release no longer matches the selected version or repository identity")?;
        let repo=release.repo();
        let manifest=release_bytes(s,repo,tag,"build-manifest.json",MAX_META,budget)?;
        let sums=release_bytes(s,repo,tag,"SHA256SUMS.txt",MAX_SUMS,budget)?;
        budget.check()?;parse_manifest_for(&manifest,&sums,tag,installed,TARGET_ARCH)
    }
    fn api_query(s:&Internet<'_>,path:&str,budget:&Budget<'_>)->Result<ApiTransport,String>{
        let ep=Endpoint{host:API_HOST.to_owned(),path:path.to_owned()};
        let mut bytes=Vec::new();
        request(s,&ep,"Accept: application/vnd.github+json\r\nX-GitHub-Api-Version: 2022-11-28\r\nAccept-Encoding: identity\r\n",Mode::Api,budget,|chunk|{
            if bytes.len().checked_add(chunk.len()).map_or(true,|n|n>MAX_META){return Err("Release metadata exceeds safety limit".into());}
            bytes.extend_from_slice(chunk);Ok(())
        }).and_then(|r|match r{
            Response::Done=>Ok(ApiTransport::Body(bytes)),
            Response::Restricted(code)=>Ok(ApiTransport::Restricted(code)),
            Response::ApiRedirect(l)=>Ok(ApiTransport::Redirect(l)),
            _=>Err("Unexpected metadata redirect".into())
        })
    }
    pub(super) fn fetch_asset_for(tag:&str,installed:&str,active:&dyn Fn()->bool)->Result<Asset,String>{
        if !newer(tag,installed){return Err("Invalid or non-newer release version".into());}
        let budget=Budget{active,start:Instant::now(),limit:Duration::from_secs(40)};
        budget.check()?;let api=Api::load()?;let s=session(&api)?;
        let reply=canonical_metadata(tag,&mut |p|api_query(&s,p,&budget));
        budget.check()?;
        // Both the ID endpoint and the exact canonical release metadata are
        // checked above; independently prove the real asset CDN before using
        // the API-provided digest/size/notes. Bad 200/redirect/ID never falls
        // back to unauthenticated metadata.
        let repo=match &reply{Ok(ApiReply::VerifiedBody(repo,_))=>Some(*repo),_=>None};
        let asset=resolve_metadata(reply,tag,installed,||manifest_fallback(&s,tag,installed,&budget))?;
        if let Some(repo)=repo{let _=asset_endpoint(&s,repo,tag,&asset_name(tag),&budget)?;}
        Ok(asset)
    }
    #[cfg(test)]
    pub(super) fn qa_force_api_restriction(tag:&str,installed:&str,code:u32)->Result<Asset,String>{
        let budget=Budget{active:&||true,start:Instant::now(),limit:Duration::from_secs(40)};
        let api=Api::load()?;let s=session(&api)?;
        resolve_metadata(Ok(ApiReply::Restricted(code)),tag,installed,||manifest_fallback(&s,tag,installed,&budget))
    }
    pub(super) fn download_to_for(asset:&Asset,installed:&str,path:&Path,active:&dyn Fn()->bool,progress:&dyn Fn(u64,u64))->Result<(),String>{
        if !newer(&asset.tag,installed)||!(MIN_EXE..=MAX_EXE).contains(&asset.size){return Err("Invalid update asset".into());}
        let budget=Budget{active,start:Instant::now(),limit:Duration::from_secs(180)};
        budget.check()?;
        // Prevent clobbering even if the caller gave an existing path. Only
        // remove a file actually created by THIS call on a failure path.
        let mut file=OpenOptions::new().write(true).read(true).create_new(true).open(path).map_err(|_|"Cannot create update staging file")?;
        let result=(||{
            let api=Api::load()?;let s=session(&api)?;
            // Re-prove the same fixed repo ID in the actual download, even
            // if the old slug was reclaimed or the name changed since metadata.
            let name=asset_name(&asset.tag);
            let mut ep=match asset_endpoint(&s,RepoSlug::Old,&asset.tag,&name,&budget){
                Ok(v)=>v,Err(_)=>{budget.check()?;asset_endpoint(&s,RepoSlug::New,&asset.tag,&name,&budget)?}
            };
            let mut count=0u64;let mut hash=Sha256::new();progress(0,asset.size);
            for hops in 0..=2 {
                match request(&s,&ep,"Accept: application/octet-stream\r\nAccept-Encoding: identity\r\n",Mode::Cdn,&budget,|chunk|{
                    let next=count.checked_add(chunk.len()as u64).ok_or("Download size overflow")?;
                    if next>asset.size{return Err("Release download exceeds expected size".into());}
                    file.write_all(chunk).map_err(|_|"Cannot write update staging file")?;hash.update(chunk);count=next;progress(count,asset.size);Ok(())
                })? {
                    Response::Redirect(next)=>{if hops==2||count!=0{return Err("Too many release redirects".into());}ep=next;}
                    Response::Done=>{
                        budget.check()?;let actual:[u8;32]=hash.finalize().into();
                        if count!=asset.size||actual!=asset.sha256{return Err("Release download size or SHA-256 mismatch".into());}
                        if !verify_pe_for(&mut file,count,PE_MACHINE){return Err("Official asset architecture does not match the running Windows executable".into());}
                        file.sync_all().map_err(|_|"Cannot commit update staging file")?;
                        budget.check()?;return Ok(());
                    }
                    _=>return Err("Unexpected release download response".into())
                }
            }
            Err("Release download did not finish".into())
        })();
        drop(file);if result.is_err(){let _=fs::remove_file(path);}result
    }
}

#[cfg(windows)]
pub fn fetch_asset(tag:&str,active:&dyn Fn()->bool)->Result<Asset,String>{win::fetch_asset_for(tag,crate::updates::INSTALLED_VERSION,active)}
#[cfg(windows)]
pub fn download_to(asset:&Asset,path:&Path,active:&dyn Fn()->bool,progress:&dyn Fn(u64,u64))->Result<(),String>{win::download_to_for(asset,crate::updates::INSTALLED_VERSION,path,active,progress)}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    use std::{io::Cursor,sync::atomic::{AtomicU64,Ordering}};
    fn valid()->Value {json!({"tag_name":"v0.9.3","draft":false,"prerelease":false,"body":"notes\n\u{202e}safe\u{0000}","assets":[{"name":asset_name("v0.9.3"),"state":"uploaded","size":5056000,"digest":format!("sha256:{}","01".repeat(32)),"browser_download_url":asset_url("v0.9.3")} ]})}
    fn parse(j:&Value)->Result<Asset,String>{parse_release_metadata(&serde_json::to_vec(j).unwrap(),"v0.9.3","0.9.2")}
    #[test] fn exact_official_metadata_and_sanitized_notes(){let a=parse(&valid()).unwrap();assert_eq!(a.tag,"v0.9.3");assert_eq!(a.size,5056000);assert_eq!(a.sha256,[1;32]);assert_eq!(a.notes,"notes\nsafe");assert_eq!(api_path(&a.tag),"/repos/snowmanwa/CatCursor-Windows-rust/releases/tags/v0.9.3");}
    #[test] fn downgrade_malformed_versions_and_wrong_tag_are_rejected(){for invalid in ["v0.9.2","v0.9.1","v0.9.3-beta","v00.9.3","v0.9.3.1","v0.9.3?x","v0.9.3/../v1.0.0","V0.9.3","0.9.3","v100001.1.1"]{assert!(parse_release_metadata(b"{}",invalid,"0.9.2").is_err());}let mut v=valid();v["tag_name"]=json!("v0.9.4");assert!(parse(&v).is_err());}
    #[test] fn nonstable_and_ambiguous_assets_are_rejected(){for field in ["draft","prerelease"]{let mut v=valid();v[field]=json!(true);assert!(parse(&v).is_err());v[field]=Value::Null;assert!(parse(&v).is_err());}let mut v=valid();let a=v["assets"][0].clone();v["assets"].as_array_mut().unwrap().push(a);assert!(parse(&v).is_err());let mut v=valid();v["assets"][0]["state"]=json!("open");assert!(parse(&v).is_err());}
    #[test] fn malformed_digest_and_length_fail_closed(){for bad in ["", "sha256:1234", "sha1:0123456789", "sha256:zzzz"]{let mut v=valid();v["assets"][0]["digest"]=json!(bad);assert!(parse(&v).is_err());}let mut v=valid();v["assets"][0]["digest"]=Value::Null;assert!(parse(&v).is_err());for bad in [0,1,511,MAX_EXE+1]{let mut v=valid();v["assets"][0]["size"]=json!(bad);assert!(parse(&v).is_err());}let mut v=valid();v["assets"][0]["size"]=json!(-1);assert!(parse(&v).is_err());assert!(parse_release_metadata(&vec![b' ';MAX_META+1],"v0.9.3","0.9.2").is_err());}
    #[test] fn only_exact_official_asset_url(){for bad in ["http://github.com/foo", "https://github.com.example/x", "https://github.com/libook/CatCursor/releases/download/v0.9.3/CatCursor-Rust-v0.9.3-Windows-x64.exe"]{let mut v=valid();v["assets"][0]["browser_download_url"]=json!(bad);assert!(parse(&v).is_err());}}
    #[test] fn cdn_only_https_signed_redirects(){let suffix="/github-production-release-asset-2e65be/1516715242/ab12-3456?sv=2026&sig=A%2FB";let actual="https://release-assets.githubusercontent.com/github-production-release-asset/1516715242/a407a3c2-0850-4e1b-9e0d-8a2e36cd4625?sig=redacted";assert!(cdn_redirect(actual).is_some());for host in ["release-assets.githubusercontent.com","objects.githubusercontent.com"]{assert_eq!(cdn_redirect(&format!("https://{host}{suffix}")).unwrap(),Endpoint{host:host.into(),path:suffix.into()});}for url in ["https://evil.test/github-production-release-asset-2e65be/1516715242/abcd?x=1","https://objects.githubusercontent.com.evil.test/github-production-release-asset-2e65be/1516715242/abcd","https://user@objects.githubusercontent.com/github-production-release-asset-2e65be/1516715242/abcd","http://objects.githubusercontent.com/github-production-release-asset-2e65be/1516715242/abcd","https://objects.githubusercontent.com:443/github-production-release-asset-2e65be/1516715242/abcd","https://objects.githubusercontent.com/github-production-release-asset-2e65be/1516715242/../abcd","https://objects.githubusercontent.com/github-production-release-asset-2e65be/1516715242/%2f","https://objects.githubusercontent.com/github-production-release-asset-2e65be/1516715242/abcd#x","https://objects.githubusercontent.com/github-production-release-asset-2e65be/1516715242/abcd\r\nX: bad"]{assert!(cdn_redirect(url).is_none(),"{url}");}}

    fn manifest_fixture()->(Value,String){
        let tag="v0.9.4";let make=|arch:TargetArch,byte:&str,size:u64|json!({"pe_machine":format!("0x{:04x}",arch.machine()),"exe":{"name":asset_name_for(tag,arch),"sha256":byte.repeat(32),"bytes":size}});
        (json!({"version":"0.9.4","source_commit":"a".repeat(40),"release_commit":"b".repeat(40),"architectures":{"x64":make(TargetArch::X64,"86",5293568),"arm64":make(TargetArch::Arm64,"aa",4900352)}}),
         format!("{}  {}\n{}  {}\n{}  CatCursor-Rust-v0.9.4-Windows-x64-Setup.exe\n","86".repeat(32),asset_name_for(tag,TargetArch::X64),"aa".repeat(32),asset_name_for(tag,TargetArch::Arm64),"55".repeat(32)))
    }
    fn parse_manifest(j:&Value,s:&str,arch:TargetArch)->Result<Asset,String>{parse_manifest_for(&serde_json::to_vec(j).unwrap(),s.as_bytes(),"v0.9.4","0.9.3",arch)}
    fn identity_fixture(repo:RepoSlug,id:u64)->Vec<u8>{
        serde_json::to_vec(&json!({"id":id,"full_name":repo.full(),
            "html_url":format!("https://github.com/{}",repo.full()),
            "url":format!("https://api.github.com/repos/{}",repo.full())})).unwrap()
    }
    fn meta_fixture(repo:RepoSlug)->Vec<u8>{
        let mut v=valid();let tag="v0.9.3";
        v["html_url"]=json!(format!("https://github.com{}",repo.tag_path(tag)));
        v["assets"][0]["browser_download_url"]=json!(asset_url_for_repo(repo,tag,TARGET_ARCH));
        serde_json::to_vec(&v).unwrap()
    }
    #[test] fn stable_numeric_identity_before_and_after_rename(){
        for repo in RepoSlug::BOTH{
            let mut asked=Vec::new();
            let reply=canonical_metadata("v0.9.3",&mut |p|{asked.push(p.to_owned());
                if p==identity_path(){Ok(ApiTransport::Body(identity_fixture(repo,1516715242)))}
                else if p==api_path_for(repo,"v0.9.3"){Ok(ApiTransport::Body(meta_fixture(repo)))}
                else{panic!("unexpected metadata route")}
            });
            let asset=resolve_metadata(reply,"v0.9.3","0.9.2",||panic!("must not fall back")).unwrap();
            assert_eq!(asset.sha256,[1;32]);
            assert_eq!(asked,[identity_path(),api_path_for(repo,"v0.9.3")]);
        }
        for repo in RepoSlug::BOTH{
            let mut n=0;
            let reply=canonical_metadata("v0.9.3",&mut |_|{n+=1;Ok(ApiTransport::Body(identity_fixture(repo,123)))});
            assert!(reply.is_err());assert_eq!(n,1,"reused slug must not request release metadata");
        }
        let wrong=serde_json::to_vec(&json!({"id":1516715242u64,"full_name":"snowmanwa/AnotherRepo","html_url":"https://github.com/snowmanwa/AnotherRepo","url":"https://api.github.com/repos/snowmanwa/AnotherRepo"})).unwrap();
        assert!(identity_from_metadata(&wrong).is_err());
    }
    #[test] fn api_identity_and_metadata_redirects_are_bounded_and_revalidated(){
        let tag="v0.9.3";
        // A direct numeric redirect across the rename: recheck ID canonical name,
        // then read the exact same tag from the stable numeric endpoint.
        for redirect in [numeric_release_path(tag),api_path_for(RepoSlug::New,tag)]{
            let mut calls=0;
            let reply=canonical_metadata(tag,&mut |p|{
                calls+=1;match calls{
                    1=>{assert_eq!(p,identity_path());Ok(ApiTransport::Body(identity_fixture(RepoSlug::Old,1516715242)))},
                    2=>{assert_eq!(p,api_path_for(RepoSlug::Old,tag));Ok(ApiTransport::Redirect(format!("https://api.github.com{redirect}")))},
                    3=>{assert_eq!(p,identity_path());Ok(ApiTransport::Body(identity_fixture(RepoSlug::New,1516715242)))},
                    4=>{assert_eq!(p,redirect);Ok(ApiTransport::Body(meta_fixture(RepoSlug::New)))},
                    _=>panic!("unbounded route")
                }
            });
            assert_eq!(resolve_metadata(reply,tag,"0.9.2",||panic!("fallback")).unwrap().sha256,[1;32]);
            assert_eq!(calls,4);
        }
        for l in [
            "https://api.github.com.evil.test/repos/snowmanwa/ChasePaw/releases/tags/v0.9.3".into(),
            "http://api.github.com/repos/snowmanwa/ChasePaw/releases/tags/v0.9.3".into(),
            "/repositories/900001/releases/tags/v0.9.3".into(),
            numeric_release_path("v0.9.4"),
            format!("{}?x=1",numeric_release_path(tag)),
            format!("{}#frag",numeric_release_path(tag)),
            api_path_for(RepoSlug::Old,tag),
        ]{
            let mut n=0;
            let reply=canonical_metadata(tag,&mut |_|{n+=1;if n==1{Ok(ApiTransport::Body(identity_fixture(RepoSlug::Old,1516715242)))}else{Ok(ApiTransport::Redirect(l.clone()))}});
            assert!(reply.is_err());assert_eq!(n,2);
        }
        // A forged old->new redirection while the new name is wrong-ID.
        let mut n=0;let reply=canonical_metadata(tag,&mut |_|{n+=1;match n{
            1=>Ok(ApiTransport::Body(identity_fixture(RepoSlug::Old,1516715242))),
            2=>Ok(ApiTransport::Redirect(api_path_for(RepoSlug::New,tag))),
            3=>Ok(ApiTransport::Body(identity_fixture(RepoSlug::New,9123))),
            _=>panic!("followed unverified redirect"),
        }});
        assert!(reply.is_err());
        // Identity API named redirect permits only the two names and checks
        // the exact returned numeric ID, even if the slug was reused.
        for repo in RepoSlug::BOTH{
            let mut n=0;let result=canonical_identity(&mut |p|{n+=1;match n{
                1=>{assert_eq!(p,identity_path());Ok(ApiTransport::Redirect(format!("https://api.github.com/repos/{}",repo.full())))},
                2=>{assert_eq!(p,format!("/repos/{}",repo.full()));Ok(ApiTransport::Body(identity_fixture(repo,1516715242)))},
                _=>panic!("identity loop"),
            }});
            assert_eq!(result.unwrap(),Ok(repo));
        }
        let mut n=0;assert!(canonical_identity(&mut |_|{n+=1;Ok(ApiTransport::Redirect(format!("/repos/{}",RepoSlug::New.full())))}).is_err());assert_eq!(n,2);
    }
    #[test] fn verified_metadata_rejects_mixed_slug_and_only_api_restriction_can_fall_back(){
        let tag="v0.9.3";
        for repo in RepoSlug::BOTH{
            let other=if repo==RepoSlug::Old{RepoSlug::New}else{RepoSlug::Old};
            assert!(resolve_metadata(Ok(ApiReply::VerifiedBody(repo,meta_fixture(other))),tag,"0.9.2",||panic!("untrusted 200 fallback")).is_err());
            let mut metadata:Value=serde_json::from_slice(&meta_fixture(repo)).unwrap();
            metadata["assets"][0]["browser_download_url"]=json!(asset_url_for_repo(other,tag,TARGET_ARCH));
            assert!(resolve_metadata(Ok(ApiReply::VerifiedBody(repo,serde_json::to_vec(&metadata).unwrap())),tag,"0.9.2",||panic!("mixed slug fallback")).is_err());
        }
        for code in [403,429]{
            for restricted_at in [1,2]{
                let mut n=0;
                let result=canonical_metadata(tag,&mut |_|{n+=1;if n==restricted_at{
                    Ok(ApiTransport::Restricted(code))
                }else{Ok(ApiTransport::Body(identity_fixture(RepoSlug::New,1516715242)))}});
                assert!(matches!(result,Ok(ApiReply::Restricted(c)) if c==code));
            }
        }
        let mut n=0;assert!(canonical_metadata(tag,&mut |_|{n+=1;Ok(ApiTransport::Restricted(404))}).is_err());assert_eq!(n,1);
    }
    #[test] fn fallback_manifest_exact_per_architecture(){
        let(j,s)=manifest_fixture();
        let a=parse_manifest(&j,&s,TargetArch::X64).unwrap();assert_eq!((a.tag,a.size,a.sha256),("v0.9.4".to_owned(),5293568,[0x86;32]));
        let a=parse_manifest(&j,&s,TargetArch::Arm64).unwrap();assert_eq!((a.size,a.sha256),(4900352,[0xaa;32]));
        assert_eq!(manifest_path("v0.9.4","build-manifest.json"),"/snowmanwa/CatCursor-Windows-rust/releases/download/v0.9.4/build-manifest.json");
    }
    #[test] fn fallback_manifest_rejects_tampered_fields_and_downgrade(){
        let(j,s)=manifest_fixture();
        for (k,v) in [("version",json!("0.9.3")),("version",json!("v0.9.4")),("source_commit",json!("invalid")),("release_commit",json!(null))]{let mut bad=j.clone();bad[k]=v;assert!(parse_manifest(&bad,&s,TargetArch::X64).is_err());}
        let mut bad=j.clone();bad["architectures"]["x64"]["pe_machine"]=json!("0xaa64");assert!(parse_manifest(&bad,&s,TargetArch::X64).is_err());
        for (k,v) in [("name",json!("CatCursor-Rust-v0.9.4-Windows-x64-Setup.exe")),("name",json!("CatCursor-Rust-v0.9.4-Windows-arm64.exe")),("bytes",json!(511)),("bytes",json!(MAX_EXE+1)),("sha256",json!("00".repeat(32))),("sha256",json!("abc"))]{let mut bad=j.clone();bad["architectures"]["x64"]["exe"][k]=v;assert!(parse_manifest(&bad,&s,TargetArch::X64).is_err(),"{k}");}
        for tag in ["v0.9.3","v0.9.2","v0.9.4-beta","v0.9.4/../v1.0.0"]{assert!(parse_manifest_for(&serde_json::to_vec(&j).unwrap(),s.as_bytes(),tag,"0.9.3",TargetArch::X64).is_err());}
        assert!(parse_manifest_for(&serde_json::to_vec(&j).unwrap(),s.as_bytes(),"v0.9.4","0.9.4",TargetArch::X64).is_err());
        assert!(parse_manifest_for(&vec![0;MAX_META+1],s.as_bytes(),"v0.9.4","0.9.3",TargetArch::X64).is_err());
        assert!(parse_manifest_for(&serde_json::to_vec(&j).unwrap(),&vec![0;MAX_SUMS+1],"v0.9.4","0.9.3",TargetArch::X64).is_err());
    }
    #[test] fn fallback_checksum_rejects_missing_duplicate_alternate_case_and_path(){
        let(j,s)=manifest_fixture();let target=asset_name_for("v0.9.4",TargetArch::X64);let first=s.lines().next().unwrap();
        for bad in [format!("{s}{first}\n"),format!("{s}{}\n",first.to_ascii_lowercase()),s.replace(&target,&target.to_ascii_lowercase()),s.replace(&target,"../some.exe"),s.replace("  "," "),s.replace("  ","   "),s.replace(&"86".repeat(32),&"87".repeat(32)),s.lines().skip(1).collect::<Vec<_>>().join("\n")]{
            assert!(parse_manifest(&j,&bad,TargetArch::X64).is_err(),"bad checksum accepted");
        }
    }
    #[test]fn fallback_is_only_api_403_or_429_and_not_bad_200(){
        let good=||{let(j,s)=manifest_fixture();parse_manifest(&j,&s,TARGET_ARCH)};
        for code in [403,429]{assert!(resolve_metadata(Ok(ApiReply::Restricted(code)),"v0.9.4","0.9.3",good).is_ok());}
        let never=||panic!("unexpected fallback");
        for code in [404,500,200]{assert!(resolve_metadata(Ok(ApiReply::Restricted(code)),"v0.9.4","0.9.3",never).is_err());}
        assert!(resolve_metadata(Ok(ApiReply::Body(b"{}".to_vec())),"v0.9.4","0.9.3",never).is_err());
        assert!(resolve_metadata(Err("Update cancelled".into()),"v0.9.4","0.9.3",never).is_err());
        assert!(resolve_metadata(Ok(ApiReply::Restricted(403)),"v0.9.2","0.9.3",never).is_err());
        let a=parse(&valid()).unwrap();assert_eq!(resolve_metadata(Ok(ApiReply::Body(serde_json::to_vec(&valid()).unwrap())),"v0.9.3","0.9.2",never).unwrap(),a);
    }
    #[test]fn fallback_latest_and_cdn_reject_wrong_repo_or_tag(){
        for wrong in ["https://github.com/other/project/releases/tag/v0.9.4","https://github.com/snowmanwa/CatCursor-Windows-rust/releases/tag/v0.9.4-beta","https://evil.invalid/snowmanwa/CatCursor-Windows-rust/releases/tag/v0.9.4"]{assert!(crate::updates::release_from_redirect(302,wrong).is_none());}
        let a=crate::updates::release_from_redirect(302,"https://github.com/snowmanwa/CatCursor-Windows-rust/releases/tag/v0.9.3").unwrap();assert!(!latest_matches("v0.9.4",a.tag()));assert!(latest_matches("v0.9.4","v0.9.4"));assert!(!latest_matches("v0.9.4-beta","v0.9.4-beta"));
        assert!(cdn_redirect("https://release-assets.githubusercontent.com/github-production-release-asset/123456/ab12-3456?sig=test").is_none());
        assert!(cdn_redirect("https://release-assets.githubusercontent.com/github-production-release-asset/1516715242/ab12-3456?sig=test").is_some());
    }
    #[cfg(windows)]
    #[test]
    fn fallback_cancelled_prepare_never_opens_network(){
        assert_eq!(win::fetch_asset_for("v0.9.4","0.9.3",&||false).unwrap_err(),"Update cancelled");
    }
    #[cfg(windows)]
    #[test]
    #[ignore="explicit official v0.9.4 network test from isolated CI, no installation"]
    fn native_official_v094_manifest_fallback(){
        let want=if TARGET_ARCH==TargetArch::X64{("e0920e9dba58bc918936d0d04a7907358c9a8512f4271def333e8b3df6dcb2c6",5293568)}else{("a1d5b41206fb17aac59948d25de98aaf6bf91aa5bbef17db1107270dda468d89",4900352)};
        // Inject only HTTP classification in test-only adapter; the native
        // latest redirect, manifest/checksum parsing, download and PE/SHA are real.
        let a=win::qa_force_api_restriction("v0.9.4","0.9.3",403).expect("official 403 fallback failed");
        let b=win::qa_force_api_restriction("v0.9.4","0.9.3",429).expect("official 429 fallback failed");
        assert_eq!(a,b);assert_eq!(a.sha256,raw_sha256(want.0).unwrap());assert_eq!(a.size,want.1);
        let actual=win::fetch_asset_for("v0.9.4","0.9.3",&||true).expect("production metadata entry failed");
        assert_eq!((actual.tag,actual.size,actual.sha256),(a.tag.clone(),a.size,a.sha256));
        let scratch=std::env::temp_dir().join(format!("cc-fallback-test-{}-{}",std::process::id(),std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_nanos()));
        std::fs::create_dir(&scratch).unwrap();let path=scratch.join("official-v094.exe");
        let result=win::download_to_for(&a,"0.9.3",&path,&||true,&|_,_|{}).and_then(|_|verify_downloaded_file(&a,&path));
        let _=std::fs::remove_file(&path);let _=std::fs::remove_dir(&scratch);
        result.expect("official fallback download verification failed");
        println!("NATIVE_FALLBACK_EXACT: {} {} bytes sha256:{}; 403/429 fallback verified, no install",TARGET_ARCH.label(),want.1,want.0);
    }

    #[cfg(windows)]
    #[test]
    #[ignore="explicit official migration read-only network QA: no execution or installation"]
    fn native_repo_migration_current_official(){
        let tag="v1.2.0";let installed="1.1.0";
        let latest=updates::fetch_latest_now(&||true).expect("official latest identity proof failed");
        assert_eq!(latest.tag(),tag,"public latest changed during migration QA");
        let a=win::qa_force_api_restriction(tag,installed,403).expect("official 403 fallback failed");
        let b=win::qa_force_api_restriction(tag,installed,429).expect("official 429 fallback failed");
        let actual=win::fetch_asset_for(tag,installed,&||true).expect("official pinned canonical metadata failed");
        assert_eq!((a.tag.as_str(),a.size,a.sha256),(tag,b.size,b.sha256));
        assert_eq!((a.tag.as_str(),a.size,a.sha256),(actual.tag.as_str(),actual.size,actual.sha256));
        // Independently read the published release's asset digest and size
        // before this test was created; comparison is not self-referential.
        let want=if TARGET_ARCH==TargetArch::X64{("5d069520d5706a189d349ce7ea3905307a17c218748b5135b9bbe1d475fd6250",5645312)}
                 else{("993c3fb68eda6b7eb9d300866ff7374877bb46b19cc70c2f2e0dd5ea397a52f7",5202432)};
        assert_eq!((actual.sha256,actual.size),(raw_sha256(want.0).unwrap(),want.1));
        let scratch=std::env::temp_dir().join(format!("cc-migration-{}-{}",std::process::id(),std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_nanos()));
        std::fs::create_dir(&scratch).unwrap();let path=scratch.join("official.exe");
        let result=win::download_to_for(&actual,installed,&path,&||true,&|_,_|{}).and_then(|_|verify_downloaded_file(&actual,&path));
        let _=std::fs::remove_file(&path);let _=std::fs::remove_dir(&scratch);
        result.expect("official migration download failed");
        let hash=actual.sha256.iter().map(|b|format!("{b:02x}")).collect::<String>();
        println!("NATIVE_MIGRATION_EXACT: {} {} {} bytes sha256:{} canonical={} repository_id={} API+403+429",tag,TARGET_ARCH.label(),actual.size,hash,latest.repo().full(),updates::REPO_ID);
    }

    fn pe_for(machine:u16)->Vec<u8>{let mut b=vec![0u8;1024];b[0..2].copy_from_slice(b"MZ");b[0x3c..0x40].copy_from_slice(&128u32.to_le_bytes());let p=128;b[p..p+4].copy_from_slice(b"PE\0\0");b[p+4..p+6].copy_from_slice(&machine.to_le_bytes());b[p+6..p+8].copy_from_slice(&1u16.to_le_bytes());b[p+20..p+22].copy_from_slice(&240u16.to_le_bytes());b[p+22..p+24].copy_from_slice(&2u16.to_le_bytes());b[p+24..p+26].copy_from_slice(&0x20bu16.to_le_bytes());b}
    fn pe()->Vec<u8>{pe_for(PE_MACHINE)}
    #[test] fn separate_architecture_assets_fail_closed(){
      let tag="v0.9.3";let make=|arch:TargetArch,byte:&str|json!({"name":asset_name_for(tag,arch),"state":"uploaded","size":5056000,"digest":format!("sha256:{}",byte.repeat(32)),"browser_download_url":asset_url_for(tag,arch)});
      let mut v=valid();v["assets"]=json!([make(TargetArch::Arm64,"aa"),make(TargetArch::X64,"86"),{"name":"CatCursor-Rust-v0.9.3-Windows-arm64-Setup.exe"}]);
      let parse_for=|v:&Value,arch|parse_release_metadata_for(&serde_json::to_vec(v).unwrap(),tag,"0.9.2",arch);
      assert_eq!(parse_for(&v,TargetArch::Arm64).unwrap().sha256,[0xaa;32]);assert_eq!(parse_for(&v,TargetArch::X64).unwrap().sha256,[0x86;32]);
      v["assets"]=json!([make(TargetArch::X64,"86")]);assert!(parse_for(&v,TargetArch::Arm64).is_err());
      v["assets"]=json!([make(TargetArch::Arm64,"aa")]);assert!(parse_for(&v,TargetArch::X64).is_err());
      for arch in [TargetArch::X64,TargetArch::Arm64]{let b=pe_for(arch.machine());assert!(verify_pe_for(&mut Cursor::new(&b),b.len()as u64,arch.machine()));let wrong=if arch==TargetArch::X64{TargetArch::Arm64}else{TargetArch::X64};assert!(!verify_pe_for(&mut Cursor::new(&b),b.len()as u64,wrong.machine()));}
    }
    #[test] fn pe_validation_checks_architecture_dll_and_bounds(){let b=pe();assert!(verify_pe_for(&mut Cursor::new(&b),b.len()as u64,PE_MACHINE));for (at,value) in [(128,0),(132,0),(151,0x20),(152,0),(0x3c,0xff)]{let mut v=b.clone();v[at]=value;assert!(!verify_pe_for(&mut Cursor::new(&v),v.len()as u64,PE_MACHINE));}assert!(!verify_pe_for(&mut Cursor::new(&b[..130]),130,PE_MACHINE));}
    #[test] fn complete_sha_size_and_pe_are_checked_together(){static SEQ:AtomicU64=AtomicU64::new(0);let path=std::env::temp_dir().join(format!("cc-download-test-{}-{}",std::process::id(),SEQ.fetch_add(1,Ordering::Relaxed)));let bytes=pe();let mut a=Asset{tag:"v0.9.3".into(),size:bytes.len()as u64,sha256:Sha256::digest(&bytes).into(),notes:String::new()};std::fs::write(&path,&bytes).unwrap();assert!(verify_downloaded_file(&a,&path).is_ok());a.sha256[0]^=1;assert!(verify_downloaded_file(&a,&path).is_err());a.sha256[0]^=1;a.size+=1;assert!(verify_downloaded_file(&a,&path).is_err());let bad=vec![0u8;1024];a.size=bad.len()as u64;a.sha256=Sha256::digest(&bad).into();std::fs::write(&path,&bad).unwrap();assert!(verify_downloaded_file(&a,&path).is_err());std::fs::remove_file(path).unwrap();}
    #[cfg(windows)]
    #[test]
    fn cancelled_download_and_existing_staging_file_do_not_touch_network_or_clobber(){
        // The two error branches return before loading the HTTP DLL or
        // invoking any network API, even with a valid synthetic asset.
        let a=parse(&valid()).unwrap();
        let root=std::env::temp_dir().join(format!("cc-download-safety-{}-{}",std::process::id(),std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_nanos()));
        std::fs::create_dir(&root).unwrap();let cancelled=root.join("not-created.exe");let existing=root.join("existing.exe");
        let p=|_,_|panic!("no progress expected");
        assert_eq!(win::download_to_for(&a,"0.9.2",&cancelled,&||false,&p).unwrap_err(),"Update cancelled");assert!(!cancelled.exists());
        std::fs::write(&existing,b"do not overwrite").unwrap();
        assert_eq!(win::download_to_for(&a,"0.9.2",&existing,&||true,&p).unwrap_err(),"Cannot create update staging file");assert_eq!(std::fs::read(&existing).unwrap(),b"do not overwrite");
        std::fs::remove_file(existing).unwrap();std::fs::remove_dir(root).unwrap();
    }
    #[cfg(all(windows,target_arch="x86_64"))]
    #[test]
    #[ignore = "explicit network QA: reads existing official v0.9.1, downloads and hashes only; never executes or installs"]
    fn native_official_v091_download(){
        const HASH:&str="sha256:a5dca79cd850b55c89fd7ba395c99c2ae52d91cebf5b15331f757de572ec5719";
        fn classify(e:&str){
            if e.starts_with("Official GitHub request failed (HTTP 403)") || e.starts_with("Official GitHub request failed (HTTP 429)") || e.starts_with("Official GitHub request failed (HTTP 5") || matches!(e,"Cannot open HTTPS connection"|"HTTPS request failed"|"HTTPS response failed"|"HTTPS download interrupted"|"Update request timed out") {eprintln!("NATIVE_UPDATE_UNAVAILABLE: {e}");}
            else {eprintln!("NATIVE_UPDATE_REJECTED: {e}");}
        }
        let a=win::fetch_asset_for("v0.9.1","0.9.0",&||true).unwrap_or_else(|e|{classify(&e);panic!("native official metadata request did not complete")});
        assert_eq!(a.sha256,digest(HASH).unwrap(),"native official digest mismatch");
        assert_eq!(a.size,5_056_000,"native official release size mismatch");
        let scratch=std::env::temp_dir().join(format!("cc-native-download-{}-{}",std::process::id(),std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_nanos()));
        std::fs::create_dir(&scratch).unwrap();
        let path=scratch.join("official-v091.exe");
        let result=win::download_to_for(&a,"0.9.0",&path,&||true,&|_,_|{});
        if let Err(e)=result {let _=std::fs::remove_file(&path);let _=std::fs::remove_dir(&scratch);classify(&e);panic!("native official download did not complete");}
        let checked=verify_downloaded_file(&a,&path);
        std::fs::remove_file(&path).unwrap();std::fs::remove_dir(&scratch).unwrap();
        checked.unwrap();println!("NATIVE_UPDATE_EXACT: 5056000 bytes {HASH}");
    }

}
