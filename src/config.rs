use std::{env,fs::{self,File,OpenOptions},io::{self,Read,Write},path::{Path,PathBuf},sync::atomic::{AtomicU64,Ordering}};
pub const COAT_COUNT:usize=15;
pub const COAT_KEYS:[&str;COAT_COUNT]=["black","orange","calico","golden","panda","maodie","dog","pug","dachshund","retriever","hamster","rabbit","silver","devon","longhair"];
pub const COAT_ZH:[&str;COAT_COUNT]=["黑猫","橘猫","三花猫","金渐层","熊喵喵","耄耋","小狗","巴哥犬","腊肠犬","金毛","金丝熊","灰兔","银渐层","三花德文","蓝灰英长"];
pub const COAT_EN:[&str;COAT_COUNT]=["Black Cat","Orange Cat","Calico Cat","Golden Shaded Cat","Panda Cat","Maodie","Brown Dog","Pug","Dachshund","Golden Retriever","Golden Hamster","Gray Rabbit","Silver Shaded Cat","Devon Rex Calico","Blue-Gray British Longhair"];
#[derive(Debug,Clone,Copy,PartialEq,Eq)] #[repr(u8)]
pub enum PointerMode { Laser=0,System=1,SystemDot=2 }
impl PointerMode {pub fn from_index(v:i32)->Self{match v{0=>Self::Laser,2=>Self::SystemDot,_=>Self::System}}}
#[derive(Debug,Clone,Copy,PartialEq,Eq)] #[repr(u8)]
pub enum RateMode{Auto=0,Fps60=1,Fps30=2}
impl RateMode{pub fn from_index(v:i32)->Self{match v{1=>Self::Fps60,2=>Self::Fps30,_=>Self::Auto}} pub fn key(self)->&'static str{match self{Self::Auto=>"auto",Self::Fps60=>"60",Self::Fps30=>"30"}}}
#[derive(Debug,Clone,Copy,PartialEq,Eq)]
pub struct Settings {pub coat:u8,pub size:u16,pub opacity:u8,pub pointer:PointerMode,pub shapes:bool,pub sounds:bool,pub baked:bool,pub updates:bool,pub english:bool,pub rate:RateMode,pub auto_quiet:bool,pub tight_follow:bool,pub tight_sit:bool,pub tight_prone:bool,pub tight_wake:bool,pub tight_rest:bool,pub tight_dizzy:bool,pub tight_board:bool,pub enhanced_interaction:bool,pub cursor_theme:bool,pub pause_hotkey:bool,pub hide_capture:bool,pub cat_wand:bool,pub pawprints:bool,pub advanced_text_avoidance:bool,pub contextual_drag:bool,pub cache_on_demand:bool}
impl Default for Settings{fn default()->Self{Self{coat:0,size:78,opacity:100,pointer:PointerMode::System,shapes:true,sounds:true,baked:false,updates:true,english:false,rate:RateMode::Auto,auto_quiet:true,tight_follow:false,tight_sit:true,tight_prone:true,tight_wake:true,tight_rest:false,tight_dizzy:false,tight_board:false,enhanced_interaction:false,cursor_theme:false,pause_hotkey:false,hide_capture:false,cat_wand:false,pawprints:false,advanced_text_avoidance:false,contextual_drag:false,cache_on_demand:false}}}
fn flag(s:&str)->Option<bool>{s.parse::<i32>().ok().map(|v|v!=0)}
fn useful_size(s:&str)->Option<u16>{s.parse::<u16>().ok().filter(|v|matches!(v,55|78|116))}
pub fn appdata_dir()->io::Result<PathBuf>{env::var_os("LOCALAPPDATA").filter(|v|!v.is_empty()).map(PathBuf::from).ok_or_else(||io::Error::new(io::ErrorKind::NotFound,"LOCALAPPDATA unavailable"))}
pub fn preference_path()->io::Result<PathBuf>{Ok(appdata_dir()?.join("CatCursorPure").join("preferences.txt"))}
pub fn legacy_path()->io::Result<PathBuf>{Ok(appdata_dir()?.join("CatCursorRust").join("preferences.txt"))}
const MAX_CONFIG:u64=64*1024;
fn read_small(path:&Path)->io::Result<String>{let f=File::open(path)?;let mut bytes=Vec::new();f.take(MAX_CONFIG+1).read_to_end(&mut bytes)?;if bytes.len() as u64>MAX_CONFIG{return Err(io::Error::new(io::ErrorKind::InvalidData,"preferences file exceeds 64 KiB"))};String::from_utf8(bytes).map_err(|_|io::Error::new(io::ErrorKind::InvalidData,"preferences not UTF-8"))}
static TEMP_SEQ:AtomicU64=AtomicU64::new(0);
impl Settings {
// The modern dialog sends a bounded full Settings payload for historical
// message compatibility. Only preference fields belong to its Apply draft.
// Coat, size, opacity, pointer and opt-in cursor theme are independent and must
// never be rolled back by an older queued Apply message.
pub fn with_preferences_from(self,draft:Self)->Self{
 Self{coat:self.coat,size:self.size,opacity:self.opacity,pointer:self.pointer,cursor_theme:self.cursor_theme,..draft}
}
// libook bd5ee05 supportsRestCycle: only the five new-rest-cycle coats.
pub fn tight_available(&self)->bool{matches!(self.coat,0|1|12|13|14)}
pub fn tight_follow_enabled(&self)->bool{self.tight_available()&&self.tight_follow}
pub fn tight_options(&self)->[bool;7]{[self.tight_follow,self.tight_sit,self.tight_prone,self.tight_wake,self.tight_rest,self.tight_dizzy,self.tight_board]}
pub fn set_tight_option(&mut self,i:usize,on:bool){match i{0=>self.tight_follow=on,1=>self.tight_sit=on,2=>self.tight_prone=on,3=>self.tight_wake=on,4=>self.tight_rest=on,5=>self.tight_dizzy=on,6=>self.tight_board=on,_=>{}}}
/// New options are independently opt-in; baked wins over instant cache if both
/// are present in an older/manual configuration. A UI mode selection clears
/// the other cache option explicitly.
// Bit/option index 4 is reserved for the deferred action research. No key is read or written.
pub const FUN_KEYS:[&'static str;8]=["chasepaw_pause_hotkey","chasepaw_hide_capture","chasepaw_cat_wand","chasepaw_pawprints","","chasepaw_advanced_text_avoidance","chasepaw_contextual_drag","chasepaw_cache_on_demand"];
pub fn fun_options(&self)->[bool;8]{[self.pause_hotkey,self.hide_capture,self.cat_wand,self.pawprints,false,self.advanced_text_avoidance,self.contextual_drag,self.cache_on_demand]}
pub fn set_fun_option(&mut self,i:usize,on:bool){match i{0=>self.pause_hotkey=on,1=>self.hide_capture=on,2=>self.cat_wand=on,3=>self.pawprints=on,5=>self.advanced_text_avoidance=on,6=>self.contextual_drag=on,7=>self.cache_on_demand=on,_=>{}}}
pub fn disable_extras(&mut self){for i in 0..8{self.set_fun_option(i,false);}}
pub fn cache_mode(&self)->u8{if self.baked{1}else if self.cache_on_demand{2}else{0}}
pub fn set_cache_mode(&mut self,mode:u8){if mode<=2{self.baked=mode==1;self.cache_on_demand=mode==2;}}
pub fn parse(text:&str)->Self{let mut s=Self::default();let mut t=text.trim_start_matches('\u{feff}').split_whitespace().peekable();
 if t.peek().is_some_and(|v|!v.contains('=')){if let Some(key)=t.next(){if let Some(i)=COAT_KEYS.iter().position(|v|*v==key){s.coat=i as u8;}}}
 if t.peek().is_some_and(|v|!v.contains('=')){if let Some(v)=t.next().and_then(useful_size){s.size=v;}}
 if t.peek().is_some_and(|v|!v.contains('=')){if let Some(v)=t.next().and_then(flag){s.shapes=v;}}
 let mut explicit_baked=None;let mut legacy_baked=false;let mut explicit_rate=false;let mut cursor_theme_count=0u8;let mut cursor_theme=false;let mut extra_values=[false;8];let mut extra_counts=[0u8;8];
 for option in t{if let Some((key,v))=option.split_once('='){match key{
  "fps"=>legacy_baked=v=="30", "rate"=>{s.rate=match v{"30"=>RateMode::Fps30,"60"=>RateMode::Fps60,_=>RateMode::Auto};explicit_rate=true;}, "autoquiet"=>{if let Some(b)=flag(v){s.auto_quiet=b}}, "baked"=>{if let Some(b)=flag(v){explicit_baked=Some(b)}},"sounds"=>{if let Some(b)=flag(v){s.sounds=b}}, "opacity"=>{if let Ok(n)=v.parse::<i32>(){s.opacity=n.clamp(10,100) as u8}}, "pointer"=>{if let Ok(n)=v.parse::<i32>(){s.pointer=PointerMode::from_index(n)}},"updates"=>{s.updates=flag(v).unwrap_or(false)},"language"=>{if v=="en"||v=="zh-Hans"{s.english=v=="en"}}, "tightfollow"=>{if let Some(b)=flag(v){s.tight_follow=b}}, "tightsit"=>{if let Some(b)=flag(v){s.tight_sit=b}}, "tightprone"=>{if let Some(b)=flag(v){s.tight_prone=b}}, "tightwake"=>{if let Some(b)=flag(v){s.tight_wake=b}}, "tightrest"=>{if let Some(b)=flag(v){s.tight_rest=b}}, "tightdizzy"=>{if let Some(b)=flag(v){s.tight_dizzy=b}}, "tightboard"=>{if let Some(b)=flag(v){s.tight_board=b}}, "enhanced_interaction"=>{if matches!(v,"0"|"1"){s.enhanced_interaction=v=="1";}}, "chasepaw_cursor_theme"=>{cursor_theme_count=cursor_theme_count.saturating_add(1);cursor_theme=v=="1";}, _=>{if let Some(i)=Self::FUN_KEYS.iter().position(|k|!k.is_empty()&&*k==key){extra_counts[i]=extra_counts[i].saturating_add(1);extra_values[i]=v=="1";}}
 }}}
 s.cursor_theme=cursor_theme_count==1&&cursor_theme;for i in 0..8{s.set_fun_option(i,extra_counts[i]==1&&extra_values[i]);}s.baked=explicit_baked.unwrap_or(legacy_baked);if legacy_baked&&!explicit_rate{s.rate=RateMode::Fps60;}s
}
pub fn serialize(&self)->String{let coat=COAT_KEYS.get(usize::from(self.coat)).unwrap_or(&COAT_KEYS[0]);let size=if matches!(self.size,55|78|116){self.size}else{78};let mut result=format!("{}\n{}\n{}\nfps=60\nsounds={}\nopacity={}\npointer={}\nbaked={}\nupdates={}\nupdates_schema=1\nlanguage={}\nrate={}\nautoquiet={}\ntightfollow={}\ntightsit={}\ntightprone={}\ntightwake={}\ntightrest={}\ntightdizzy={}\ntightboard={}\nenhanced_interaction={}\nchasepaw_cursor_theme={}\n",coat,size,u8::from(self.shapes),u8::from(self.sounds),self.opacity.clamp(10,100),self.pointer as u8,u8::from(self.baked),u8::from(self.updates),if self.english{"en"}else{"zh-Hans"},self.rate.key(),u8::from(self.auto_quiet),u8::from(self.tight_follow),u8::from(self.tight_sit),u8::from(self.tight_prone),u8::from(self.tight_wake),u8::from(self.tight_rest),u8::from(self.tight_dizzy),u8::from(self.tight_board),u8::from(self.enhanced_interaction),u8::from(self.cursor_theme));for (key,value) in Self::FUN_KEYS.into_iter().zip(self.fun_options()){if !key.is_empty(){result.push_str(&format!("{key}={}\n",u8::from(value)));}}result}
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
   Ok(t)=>{let mut s=Self::parse(&t);s.cursor_theme=false;s.disable_extras();if s.pointer==PointerMode::Laser{s.pointer=PointerMode::System;}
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
#[test] fn v18_tight_defaults_and_migration(){
 let old=Settings::parse("black\n78\n1\nfps=60\nupdates=0\n");
 assert_eq!(old.tight_options(),[false,true,true,true,false,false,false]);
 for (i,key) in COAT_KEYS.iter().enumerate(){
  let s=Settings::parse(&format!("{key}\n55\n1\ntightfollow=1\ntightsit=0\ntightprone=0\ntightwake=0\ntightrest=1\ntightdizzy=1\ntightboard=1\n"));
  assert_eq!(s.coat,i as u8);assert_eq!(s.tight_options(),[true,false,false,false,true,true,true]);
  assert_eq!(s.tight_follow_enabled(),matches!(i,0|1|12|13|14));assert_eq!(Settings::parse(&s.serialize()),s);
 }
}
#[test] fn preference_apply_preserves_every_live_field(){
 let mut live=Settings::default();live.coat=14;live.size=116;live.opacity=27;live.pointer=PointerMode::SystemDot;
 let mut stale=Settings::default();stale.shapes=false;stale.sounds=false;stale.baked=true;stale.updates=false;stale.english=true;stale.rate=RateMode::Fps30;stale.auto_quiet=false;
 for (i,v) in [true,false,false,false,true,true,true].into_iter().enumerate(){stale.set_tight_option(i,v);}
 let merged=live.with_preferences_from(stale);
 assert_eq!((merged.coat,merged.size,merged.opacity,merged.pointer),(14,116,27,PointerMode::SystemDot));
 assert_eq!((merged.shapes,merged.sounds,merged.baked,merged.updates,merged.english,merged.rate,merged.auto_quiet),(false,false,true,false,true,RateMode::Fps30,false));
 assert_eq!(merged.tight_options(),stale.tight_options());
 assert_eq!(merged.with_preferences_from(stale),merged);
 assert_eq!(Settings::parse(&merged.serialize()),merged);
}
#[test] fn enhanced_interaction_backward_compatible(){let mut old=Settings::parse("black\n78\n1\n");assert!(!old.enhanced_interaction);old.enhanced_interaction=true;assert_eq!(Settings::parse(&old.serialize()),old);assert!(!Settings::parse("enhanced_interaction=999").enhanced_interaction);assert!(Settings::default().with_preferences_from(old).enhanced_interaction);}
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

#[cfg(test)]mod persistence_failure_tests{
 use super::*;
 #[test]fn actual_write_failure_preserves_obstruction_and_allows_same_value_retry(){
  let root=env::temp_dir().join(format!("chasepaw-save-retry-{}-{}",std::process::id(),TEMP_SEQ.fetch_add(1,Ordering::Relaxed)));
  fs::create_dir(&root).unwrap();
  let blocked=root.join("settings");let path=blocked.join("preferences.txt");
  fs::write(&blocked,b"existing file").unwrap();
  let mut s=Settings::default();s.opacity=37;s.english=true;
  assert!(s.save_to(&path).is_err());
  assert_eq!(fs::read(&blocked).unwrap(),b"existing file");
  fs::remove_file(&blocked).unwrap();
  s.save_to(&path).unwrap();
  assert_eq!(Settings::parse(&read_small(&path).unwrap()),s);
  assert_eq!(fs::read_dir(&blocked).unwrap().count(),1);
  fs::remove_dir_all(root).unwrap();
 }
}

#[cfg(test)]mod cursor_theme_config_tests{
 use super::*;
 #[test]fn theme_opt_in_strict_and_pointer_modes_unchanged(){
  assert!(!Settings::default().cursor_theme);
  for (raw,mode) in [(0,PointerMode::Laser),(1,PointerMode::System),(2,PointerMode::SystemDot),(3,PointerMode::System)]{
   let mut s=Settings::parse(&format!("pointer={raw}"));assert_eq!(s.pointer,mode);assert!(!s.cursor_theme);
   s.cursor_theme=true;assert_eq!(Settings::parse(&s.serialize()),s);
   assert!(s.with_preferences_from(Settings::default()).cursor_theme);
   assert!(!Settings::default().with_preferences_from(s).cursor_theme);
  }
  for value in ["0","01","-1","true","999","", "1\nchasepaw_cursor_theme=0","1\nchasepaw_cursor_theme=1"]{
   assert!(!Settings::parse(&format!("chasepaw_cursor_theme={value}")).cursor_theme);
  }
  assert!(Settings::parse("chasepaw_cursor_theme=1").cursor_theme);
 }
 #[test]fn canonical_preferences_can_opt_in_but_legacy_migration_never_can(){
  let root=env::temp_dir().join(format!("chasepaw-theme-config-{}-{}",std::process::id(),TEMP_SEQ.fetch_add(1,Ordering::Relaxed)));
  let new=root.join("CatCursorPure").join("preferences.txt");let old=root.join("CatCursorRust").join("preferences.txt");
  fs::create_dir_all(old.parent().unwrap()).unwrap();
  let text=b"black\n78\n1\npointer=2\nupdates_schema=1\nchasepaw_cursor_theme=1\n";
  fs::write(&old,text).unwrap();let mut s=Settings::load_from_paths(&new,&old).unwrap();
  assert!(!s.cursor_theme);assert_eq!(s.pointer,PointerMode::SystemDot);assert_eq!(fs::read(&old).unwrap(),text);
  s.cursor_theme=true;s.save_to(&new).unwrap();assert_eq!(Settings::load_from_paths(&new,&old).unwrap(),s);
  fs::remove_dir_all(root).unwrap();
 }
}

#[cfg(test)]mod v14_preferences_tests{
 use super::*;
 #[test]fn opt_ins_are_strict_independent_and_roundtrip(){
  let old=Settings::parse("black\n78\n1\n");assert_eq!(old.fun_options(),[false;8]);let mut deferred=Settings::parse("chasepaw_fun_actions=1");deferred.set_fun_option(4,true);assert!(!deferred.fun_options()[4]);assert!(!deferred.serialize().contains("chasepaw_fun_actions"));
  for i in [0,1,2,3,5,6,7]{let mut s=old;s.set_fun_option(i,true);assert_eq!(Settings::parse(&s.serialize()),s);assert_eq!(old.with_preferences_from(s).fun_options(),s.fun_options());let key=Settings::FUN_KEYS[i];for malformed in ["0","true","01","-1",""]{assert!(!Settings::parse(&format!("{key}={malformed}")).fun_options()[i]);}assert!(!Settings::parse(&format!("{key}=1\n{key}=1")).fun_options()[i]);}
 }
 #[test]fn explicit_cache_selection_and_old_baked_priority(){
  let mut s=Settings::default();s.baked=true;s.cache_on_demand=true;assert_eq!(s.cache_mode(),1);
  for i in 0..=2{s.set_cache_mode(i);assert_eq!(s.cache_mode(),i);assert!(!(s.baked&&s.cache_on_demand));}
  s.disable_extras();assert_eq!(s.cache_mode(),0);
 }
}
