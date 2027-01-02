#[cfg(all(test,windows))] #[test] fn formal_action_settings_to_pet_window(){
 crate::initialize_asset_runtime().unwrap();
 let old=std::env::var_os("LOCALAPPDATA");let tmp=std::env::temp_dir().join(format!("chasepaw-optin-{}-{}",std::process::id(),std::thread::current().name().unwrap_or("qa").len()));std::fs::create_dir_all(&tmp).unwrap();std::env::set_var("LOCALAPPDATA",&tmp);
 let mut app=App::new(Mode::Bench,StartupRecovery{state:ThemeRecoveryState::Off,recovered_interrupted:false,detail:None}).unwrap();
 assert!(!app.settings.fun_actions&&!app.settings.cursor_theme);
 let sc=crate::pet::screen((128,128));let p=((sc.left+sc.right)/2,(sc.top+sc.bottom)/2);let mut timeline=0.;
 for k in [0u8,1]{
  if k>0{assert!(app.apply_live(SettingAction::Coat(k as _)));}
  let mut draft=app.settings;draft.fun_actions=true;app.event(Event::Settings(modern_settings::APPLY_MODERN,modern_settings::encode_apply(&draft)));assert!(app.settings.fun_actions);
  assert_eq!(app.settings.coat,k);let mut planned=false;let mut saw_safe=false;app.mode=Mode::Normal;
  for i in 0..240{let t=timeline+i as f64/60.;app.prepare_fun(p,t);app.pet.render(p,t,1./60.).unwrap();let safe=app.pet.fun_text_safe();saw_safe|=safe;
   if let Some(a)=app.pet.qa_active_action(){assert_eq!(a,crate::fun_pose::Action::Groom);assert!(host::is_visible(app.host.cat));planned=true;break;}
  }
  app.mode=Mode::Bench;
  if !planned{assert!(!saw_safe,"Ordinary pointer is safe but inactivity did not enter production groom planner");assert!(app.pet.request_fun_action_at(crate::fun_pose::Action::Groom,timeline+4.05,p),"guarded session still needs functioning actual Pet path");app.pet.render(p,timeline+4.10,1./60.).unwrap();assert!(app.pet.qa_active_action().is_some());}
  let button=if primary_swap(){InputEvent::RightDown}else{InputEvent::LeftDown};let release=if primary_swap(){InputEvent::RightUp}else{InputEvent::LeftUp};app.event(Event::Input(button,p,timeline+4.20));assert!(app.pet.qa_active_action().is_none());app.event(Event::Input(release,p,timeline+4.30));
  let mut off=app.settings;off.fun_actions=false;app.event(Event::Settings(modern_settings::APPLY_MODERN,modern_settings::encode_apply(&off)));assert!(!app.settings.fun_actions);assert!(!app.pet.request_fun_action_at(crate::fun_pose::Action::Groom,timeline+4.4,p));
  println!("FORMAL_SETTINGS_TO_PET coat={k} pointer_safe={saw_safe} production_planner_started={planned} native_pet_present=true event_click_cancel=true explicit_disable=true");
  timeline+=8.;app.pet.reset();app.fun_planner.reset();app.fun_screen=None;
 }drop(app);if let Some(v)=old{std::env::set_var("LOCALAPPDATA",v)}else{std::env::remove_var("LOCALAPPDATA")}let _=std::fs::remove_dir_all(tmp);
}