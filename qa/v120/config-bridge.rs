//! Independent frozen v1.1 reader vs v1.2 settings bridge, no real user data.
#[path="../src/config.rs"] mod new;
#[path="../qa/v120/frozen-v110-config.rs"] mod old;
use std::{fs,path::PathBuf};
fn main(){
 let out=PathBuf::from(std::env::args_os().nth(1).expect("exclusive output dir"));
 fs::create_dir(&out).unwrap();
 let canonical=out.join("canonical/preferences.txt");let legacy=out.join("legacy/preferences.txt");
 fs::create_dir_all(canonical.parent().unwrap()).unwrap();fs::create_dir_all(legacy.parent().unwrap()).unwrap();
 let mut passed=Vec::new();
 for mode in [0u8,1,2]{
  for coat in [0usize,7,14]{
   let mut s=old::Settings::default();s.coat=coat as u8;s.size=116;s.opacity=63;s.pointer=old::PointerMode::from_index(mode as i32);s.sounds=false;s.baked=false;s.updates=false;s.english=true;s.rate=old::RateMode::Fps30;s.auto_quiet=false;s.enhanced_interaction=true;s.tight_follow=true;s.tight_rest=true;
   let text=s.serialize();fs::write(&canonical,&text).unwrap();
   let a=new::Settings::load_from_paths(&canonical,&legacy).unwrap();
   assert_eq!(a.pointer as u8,mode);
   let serialized=a.serialize();assert_eq!(old::Settings::parse(&serialized),s,"old roundtrip fields changed mode={mode} coat={coat}");
   assert_eq!(fs::read_to_string(&canonical).unwrap(),text,"old canonical read unexpectedly rewrote");
   passed.push(format!("old canonical pointer {mode} coat {coat}"));
  }
 }
 let mut t=new::Settings::default();t.pointer=new::PointerMode::Theme;t.sounds=false;t.updates=false;t.opacity=42;t.size=55;t.coat=12;
 t.save_to(&canonical).unwrap();let serialized=fs::read_to_string(&canonical).unwrap();assert_eq!(serialized.lines().filter(|x|*x=="pointer_theme_schema=1").count(),1);
 assert_eq!(new::Settings::load_from_paths(&canonical,&legacy).unwrap(),t);
 let a=old::Settings::load_from_paths(&canonical,&legacy).unwrap();assert_eq!(a.pointer,old::PointerMode::System);
 assert_eq!((a.coat,a.size,a.opacity,a.updates,a.sounds),(12,55,42,false,false));assert_eq!(fs::read_to_string(&canonical).unwrap(),serialized);
 passed.push("persist Theme; frozen actual v1.1 reader reopens as System, same other fields".into());
 let old_fixture="black\n78\n1\npointer=3\nupdates=0\nupdates_schema=1\nrate=60\n";
 for marker in ["","pointer_theme_schema=0\n","pointer_theme_schema=bogus\n","pointer_theme_schema=1\npointer_theme_schema=1\n"]{
  let text=format!("{old_fixture}{marker}");fs::write(&canonical,&text).unwrap();
  let a=new::Settings::load_from_paths(&canonical,&legacy).unwrap();assert_eq!(a.pointer,new::PointerMode::System);
  assert_eq!(fs::read_to_string(&canonical).unwrap(),text,"legacy bad configuration overwritten");
  passed.push(format!("unmarked/invalid/duplicate pointer3 rejected: {marker:?}"));
 }
 fs::remove_file(&canonical).unwrap();let text=format!("{old_fixture}pointer_theme_schema=1\n");fs::write(&legacy,&text).unwrap();
 assert_eq!(new::Settings::load_from_paths(&canonical,&legacy).unwrap().pointer,new::PointerMode::System);
 assert!(!canonical.exists());assert_eq!(fs::read_to_string(&legacy).unwrap(),text);
 passed.push("legacy path Theme=3 cannot bootstrap global cursor; source untouched".into());
 fs::write(out.join("summary.json"),serde_json::to_vec_pretty(&serde_json::json!({"passed":&passed,"cases":passed.len(),"source_old":"36855635bcf6e6b7f01f72284f3665f3058bf215","physical_windows_tested":false})).unwrap()).unwrap();
 println!("QA_V120_CONFIG_BRIDGE {} cases",passed.len());
}
