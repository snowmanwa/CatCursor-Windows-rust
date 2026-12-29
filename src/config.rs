use std::{env,fs::{self,File,OpenOptions},io::{self,Read,Write},path::{Path,PathBuf},sync::atomic::{AtomicU64,Ordering}};
pub const COAT_KEYS:[&str;12]=["black","orange","calico","golden","panda","maodie","dog","pug","dachshund","retriever","hamster","rabbit"];
pub const COAT_ZH:[&str;12]=["黑猫","橘猫","三花猫","金渐层","熊喵喵","耄耋","小狗","巴哥犬","腊肠犬","金毛","金丝熊","灰兔"];
pub const COAT_EN:[&str;12]=["Black Cat","Orange Cat","Calico Cat","Golden Shaded Cat","Panda Cat","Maodie","Brown Dog","Pug","Dachshund","Golden Retriever","Golden Hamster","Gray Rabbit"];
#[derive(Debug,Clone,Copy,PartialEq,Eq)] #[repr(u8)]
pub enum PointerMode { Laser=0,System=1,SystemDot=2 }
impl PointerMode {pub fn from_index(v:i32)->Self{match v{0=>Self::Laser,2=>Self::SystemDot,_=>Self::System}}}
#[derive(Debug,Clone,Copy,PartialEq,Eq)] #[repr(u8)]
pub enum RateMode{Auto=0,Fps60=1,Fps30=2}
impl RateMode{pub fn from_index(v:i32)->Self{match v{1=>Self::Fps60,2=>Self::Fps30,_=>Self::Auto}} pub fn key(self)->&'static str{match self{Self::Auto=>"auto",Self::Fps60=>"60",Self::Fps30=>"30"}}}
#[derive(Debug,Clone,Copy,PartialEq,Eq)]
pub struct Settings {pub coat:u8,pub size:u16,pub opacity:u8,pub pointer:PointerMode,pub shapes:bool,pub sounds:bool,pub baked:bool,pub updates:bool,pub english:bool,pub rate:RateMode,pub auto_quiet:bool}
impl Default for Settings{fn default()->Self{Self{coat:0,size:78,opacity:100,pointer:PointerMode::System,shapes:true,sounds:true,baked:false,updates:true,english:false,rate:RateMode::Auto,auto_quiet:true}}}
fn flag(s:&str)->Option<bool>{s.parse::<i32>().ok().map(|v|v!=0)}
fn useful_size(s:&str)->Option<u16>{s.parse::<u16>().ok().filter(|v|matches!(v,55|78|116))}
pub fn appdata_dir()->io::Result<PathBuf>{env::var_os("LOCALAPPDATA").filter(|v|!v.is_empty()).map(PathBuf::from).ok_or_else(||io::Error::new(io::ErrorKind::NotFound,"LOCALAPPDATA unavailable"))}
pub fn preference_path()->io::Result<PathBuf>{Ok(appdata_dir()?.join("CatCursorPure").join("preferences.txt"))}
pub fn legacy_path()->io::Result<PathBuf>{Ok(appdata_dir()?.join("CatCursorRust").join("preferences.txt"))}
const MAX_CONFIG:u64=64*1024;
fn read_small(path:&Path)->io::Result<String>{let f=File::open(path)?;let mut bytes=Vec::new();f.take(MAX_CONFIG+1).read_to_end(&mut bytes)?;if bytes.len() as u64>MAX_CONFIG{return Err(io::Error::new(io::ErrorKind::InvalidData,"preferences file exceeds 64 KiB"))};String::from_utf8(bytes).map_err(|_|io::Error::new(io::ErrorKind::InvalidData,"preferences not UTF-8"))}
static TEMP_SEQ:AtomicU64=AtomicU64::new(0);
impl Settings {
pub fn parse(text:&str)->Self{let mut s=Self::default();let mut t=text.trim_start_matches('\u{feff}').split_whitespace().peekable();
 if t.peek().is_some_and(|v|!v.contains('=')){if let Some(key)=t.next(){if let Some(i)=COAT_KEYS.iter().position(|v|*v==key){s.coat=i as u8;}}}
 if t.peek().is_some_and(|v|!v.contains('=')){if let Some(v)=t.next().and_then(useful_size){s.size=v;}}
 if t.peek().is_some_and(|v|!v.contains('=')){if let Some(v)=t.next().and_then(flag){s.shapes=v;}}
 let mut explicit_baked=None;let mut legacy_baked=false;let mut explicit_rate=false;
 for option in t{if let Some((key,v))=option.split_once('='){match key{
  "fps"=>legacy_baked=v=="30", "rate"=>{s.rate=match v{"30"=>RateMode::Fps30,"60"=>RateMode::Fps60,_=>RateMode::Auto};explicit_rate=true;}, "autoquiet"=>{if let Some(b)=flag(v){s.auto_quiet=b}}, "baked"=>{if let Some(b)=flag(v){explicit_baked=Some(b)}},"sounds"=>{if let Some(b)=flag(v){s.sounds=b}}, "opacity"=>{if let Ok(n)=v.parse::<i32>(){s.opacity=n.clamp(10,100) as u8}}, "pointer"=>{if let Ok(n)=v.parse::<i32>(){s.pointer=PointerMode::from_index(n)}},"updates"=>{s.updates=flag(v).unwrap_or(false)},"language"=>{if v=="en"||v=="zh-Hans"{s.english=v=="en"}}, _=>{}
 }}}
 s.baked=explicit_baked.unwrap_or(legacy_baked);if legacy_baked&&!explicit_rate{s.rate=RateMode::Fps60;}s
}
pub fn serialize(&self)->String{let coat=COAT_KEYS.get(usize::from(self.coat)).unwrap_or(&COAT_KEYS[0]);let size=if matches!(self.size,55|78|116){self.size}else{78};format!("{}\n{}\n{}\nfps=60\nsounds={}\nopacity={}\npointer={}\nbaked={}\nupdates={}\nupdates_schema=1\nlanguage={}\nrate={}\nautoquiet={}\n",coat,size,u8::from(self.shapes),u8::from(self.sounds),self.opacity.clamp(10,100),self.pointer as u8,u8::from(self.baked),u8::from(self.updates),if self.english{"en"}else{"zh-Hans"},self.rate.key(),u8::from(self.auto_quiet))}
pub fn load()->io::Result<Self>{let new=preference_path()?;let old=legacy_path()?;let fallback=appdata_dir()?.join("CatCursor").join("preferences.txt");Self::load_from_paths(&new,if old.exists(){&old}else{&fallback})}
pub fn load_from_paths(new:&Path,legacy:&Path)->io::Result<Self>{
 let has_update_schema=|t:&str|t.split_whitespace().any(|v|v.starts_with("updates_schema="));
 // Old Rust builds forcibly disabled updates and did not offer a usable switch.
 // Adopt original default once, only for our own unmarked prefs, and commit
 // the marker before allowing the first request. If that fails, fail closed.
 let migrate_own=|mut s:Self,t:&str|{if !has_update_schema(t){s.updates=true;if s.save_to(new).is_err(){s.updates=false;}}s};
 match read_small(new){
  Ok(t)=>Ok(migrate_own(Self::parse(&t),&t)),
  Err(e) if e.kind()==io::ErrorKind::NotFound=>match read_small(legacy){
   Ok(t)=>{let mut s=Self::parse(&t);if s.pointer==PointerMode::Laser{s.pointer=PointerMode::System;}
    // Never overwrite the real upstream CatCursor legacy preference record;
    // an explicit upstream updates=0 is respected, not reset.
    let own=legacy.parent().and_then(Path::file_name).and_then(|n|n.to_str()).is_some_and(|n|n.eq_ignore_ascii_case("CatCursorRust"));
    if own{Ok(migrate_own(s,&t))}else{Ok(s)}
   },
   Err(e) if e.kind()==io::ErrorKind::NotFound=>Ok(Self::default()),Err(e)=>Err(e)},
  Err(e)=>Err(e)
 }
}
pub fn save(&self)->io::Result<()>{self.save_to(&preference_path()?)}
pub fn save_to(&self,path:&Path)->io::Result<()>{let parent=path.parent().filter(|p|!p.as_os_str().is_empty()).ok_or_else(||io::Error::new(io::ErrorKind::InvalidInput,"missing preferences directory"))?;fs::create_dir_all(parent)?;let bytes=self.serialize();
 for _ in 0..16 {let n=TEMP_SEQ.fetch_add(1,Ordering::Relaxed);let tmp=parent.join(format!(".preferences-{}-{}.tmp",std::process::id(),n));let mut f=match OpenOptions::new().write(true).create_new(true).open(&tmp){Ok(f)=>f,Err(e) if e.kind()==io::ErrorKind::AlreadyExists=>continue,Err(e)=>return Err(e)};let result=(||{f.write_all(bytes.as_bytes())?;f.sync_all()?;drop(f);fs::rename(&tmp,path)})();if result.is_err(){let _=fs::remove_file(&tmp);}return result;}
 Err(io::Error::new(io::ErrorKind::AlreadyExists,"could not reserve temporary preferences file"))
}
}
#[cfg(test)] mod tests {use super::*;
#[test] fn defaults(){assert_eq!(Settings::parse(""),Settings::default());}
#[test] fn old_format(){let s=Settings::parse("orange\r\n116\r\n0\r\nfps=30\r\n");assert_eq!((s.coat,s.size,s.shapes,s.baked),(1,116,false,true));}
#[test] fn v15_round_trip(){let s=Settings::parse("rabbit\n55\n1\nfps=30\nbaked=0\nsounds=0\nopacity=6\npointer=2\nupdates=0\nlanguage=en\n");assert_eq!((s.coat,s.size,s.opacity,s.pointer,s.baked,s.sounds,s.updates,s.english),(11,55,10,PointerMode::SystemDot,false,false,false,true));assert_eq!(Settings::parse(&s.serialize()),s);}
#[test] fn v16_migration_and_independent_choices(){let s=Settings::parse("black\n78\n1\nfps=30\n");assert_eq!((s.baked,s.rate,s.auto_quiet),(true,RateMode::Fps60,true));let s=Settings::parse("black\n78\n1\nfps=30\nbaked=0\nrate=30\nautoquiet=0\n");assert_eq!((s.baked,s.rate,s.auto_quiet),(false,RateMode::Fps30,false));assert_eq!(Settings::parse(&s.serialize()),s);let s=Settings::parse("fps=60\nbaked=1\nrate=auto\n");assert_eq!((s.baked,s.rate),(true,RateMode::Auto));}
#[test] fn malformed_safe(){let s=Settings::parse("other\n-3\nq\nopacity=999\npointer=-22\nunknown=x\n");assert_eq!((s.coat,s.size,s.opacity,s.pointer),(0,78,100,PointerMode::System));}
#[test] fn legacy_read_only(){let root=env::temp_dir().join(format!("ccr-settings-test-{}-{}",std::process::id(),TEMP_SEQ.fetch_add(1,Ordering::Relaxed)));fs::create_dir_all(&root).unwrap();let a=root.join("old.txt");let b=root.join("new").join("preferences.txt");let old=b"pug\n55\n1\nfps=30\n";fs::write(&a,old).unwrap();let mut s=Settings::load_from_paths(&b,&a).unwrap();assert_eq!(s.coat,7);assert!(!b.exists());s.opacity=42;s.save_to(&b).unwrap();assert_eq!(fs::read(&a).unwrap(),old);assert_eq!(Settings::load_from_paths(&b,&a).unwrap(),s);s.opacity=75;s.save_to(&b).unwrap();assert_eq!(Settings::load_from_paths(&b,&a).unwrap().opacity,75);fs::remove_dir_all(root).unwrap();}
}

#[cfg(test)]mod update_migration_tests{use super::*;
 #[test]fn own_forced_off_is_migrated_once_original_off_preserved(){
  let root=env::temp_dir().join(format!("ccr-update-migration-{}-{}",std::process::id(),TEMP_SEQ.fetch_add(1,Ordering::Relaxed)));
  let current=root.join("CatCursorPure").join("preferences.txt");let own=root.join("CatCursorRust").join("preferences.txt");let original=root.join("CatCursor").join("preferences.txt");
  for p in [&current,&own,&original]{fs::create_dir_all(p.parent().unwrap()).unwrap();}
  let old="black\n78\n1\nupdates=0\n";
  fs::write(&current,old).unwrap();
  let mut s=Settings::load_from_paths(&current,&original).unwrap();assert!(s.updates);assert!(fs::read_to_string(&current).unwrap().contains("updates_schema=1"));
  s.updates=false;s.save_to(&current).unwrap();assert!(!Settings::load_from_paths(&current,&original).unwrap().updates);
  fs::remove_file(&current).unwrap();fs::write(&original,old).unwrap();let s=Settings::load_from_paths(&current,&original).unwrap();assert!(!s.updates);assert!(!current.exists());assert_eq!(fs::read_to_string(&original).unwrap(),old);
  fs::write(&own,old).unwrap();let s=Settings::load_from_paths(&current,&own).unwrap();assert!(s.updates);assert!(fs::read_to_string(&current).unwrap().contains("updates_schema=1"));assert_eq!(fs::read_to_string(&own).unwrap(),old);
  fs::remove_dir_all(root).unwrap();
 }
}
