// Temporary QA instrumentation only. Do not ship or push to main.
#[cfg(windows)]
mod coat_bake_lifecycle_probe {
 use super::*;
 use std::{io::{Read, Write}, mem::{self,size_of}, time::Instant, path::{Path,PathBuf}, collections::BTreeMap};
 use sha2::{Digest,Sha256};
 #[repr(C)]struct Counters {cb:u32,faults:u32,peak_ws:usize,ws:usize,peak_paged:usize,paged:usize,peak_nonpaged:usize,nonpaged:usize,pagefile:usize,peak_pagefile:usize,private:usize}
 #[link(name="psapi")]extern "system"{fn GetProcessMemoryInfo(h:H,c:*mut Counters,n:u32)->i32;}
 #[link(name="kernel32")]extern "system"{fn GetCurrentProcess()->H;}
 #[link(name="user32")]extern "system"{
  fn GetGuiResources(h:H,flags:u32)->u32;fn GetDpiForWindow(w:H)->u32;
  fn IsWindow(w:H)->i32;fn IsWindowVisible(w:H)->i32;fn SendMessageW(w:H,m:u32,wp:usize,lp:isize)->isize;
 }
 #[link(name="dwmapi")]extern "system"{fn DwmGetWindowAttribute(w:H,attr:u32,val:*mut i32,n:u32)->i32;}
 const COATS:[u8;4]=[0,1,0,1];
 type FileStamp=(u64,u64,u32,String);
 fn stamp(path:&Path)->Result<FileStamp,String>{
  let mut f=std::fs::File::open(path).map_err(|e|e.to_string())?;
  let m=f.metadata().map_err(|e|e.to_string())?;
  let t=m.modified().map_err(|e|e.to_string())?.duration_since(std::time::UNIX_EPOCH).map_err(|e|e.to_string())?;
  let mut h=Sha256::new();let mut buf=[0u8;65536];
  loop{let n=f.read(&mut buf).map_err(|e|e.to_string())?;if n==0{break}h.update(&buf[..n]);}
  Ok((m.len(),t.as_secs(),t.subsec_nanos(),format!("{:x}",h.finalize())))
 }
 pub(super) struct Probe{
  csv:std::fs::File,files:std::fs::File,root:PathBuf,known:BTreeMap<PathBuf,FileStamp>,
  stage:u8,cycle:usize,clock:Instant,changed:Instant,last_sample:Instant,hwnd:H,dpi:u32,active:bool,dwm:i32,dwm_hr:i32,
  scale:u64,before:[u64;6],
 }
 impl Probe{
  pub(super) fn new()->Result<Self,String>{
   let path=PathBuf::from(std::env::var_os("CHASEPAW_MICA_QA_CSV").ok_or("missing isolated QA path")?);
   let mut csv=std::fs::File::create(&path).map_err(|e|e.to_string())?;
   let mut files=std::fs::File::create(path.with_file_name("file-stamps.csv")).map_err(|e|e.to_string())?;
   writeln!(csv,"pid,cycle,destination,phase,t_seconds,seconds_since_transition,private_bytes,working_set_bytes,gdi_handles,user_handles,settings_open,hwnd_alive,actual_dpi,backdrop_active_when_open,dwm_attr38_hr,dwm_attr38_when_open,app_coat,bake_coat,bake_scale_bits,bake_state,bake_done,bake_total,disk_mode,disk_ready,disk_frames,disk_bytes,lru_bytes,lru_entries,session_exists,coordinator_exists,disk_exists,chosen_workers,live_workers,bake_elapsed_ms,actual_cold_jobs,fast_index_hits,coordinator_jobs,disk_frame_decodes,lru_hits,foreground_rasters,app_sleeping,pet_deep_sleep,embedded_pack_loaded_when_ready,embedded_pack_load_count_when_ready").map_err(|e|e.to_string())?;
   writeln!(files,"cycle,phase,file,exists,length,mtime_s,mtime_ns,sha256").map_err(|e|e.to_string())?;
   let root=crate::config::appdata_dir().map_err(|e|e.to_string())?.join("CatCursorPure").join(crate::cache::cache_namespace());
   if root.exists()&&std::fs::read_dir(&root).map_err(|e|e.to_string())?.next().is_some(){return Err("fixture must start with empty cache namespace".into())}
   let now=Instant::now();Ok(Self{csv,files,root,known:BTreeMap::new(),stage:0,cycle:0,clock:now,changed:now,last_sample:now,hwnd:std::ptr::null_mut(),dpi:0,active:false,dwm:-1,dwm_hr:-1,scale:0,before:[0;6]})
  }
  fn mark(&mut self){self.changed=Instant::now();}
  fn current_pack(&self,coat:u8)->PathBuf{self.root.join(format!("cat-{coat}-{:016x}.ccrp",self.scale))}
  fn row(&mut self,a:&App,phase:&str)->Result<(),String>{unsafe{
   let p=GetCurrentProcess();let mut c:Counters=mem::zeroed();c.cb=size_of::<Counters>()as u32;
   let n=c.cb;if GetProcessMemoryInfo(p,&mut c,n)==0{return Err("GetProcessMemoryInfo failed".into())}
   let open=a.dialog.as_ref().is_some_and(|d|d.is_open());
   let d=a.pet.disk_cache_stats();let (bytes,entries)=a.pet.diagnostic_cache();
   let (session,coordinator,disk)=a.pet.qa_coat_resources();let (chosen,live,ms)=a.pet.qa_coat_pool();
   let x=crate::cache::qa_coat_counts();
   let v=vec![
    std::process::id().to_string(),self.cycle.to_string(),COATS[self.cycle].to_string(),phase.to_owned(),format!("{:.3}",self.clock.elapsed().as_secs_f64()),format!("{:.3}",self.changed.elapsed().as_secs_f64()),
    c.private.to_string(),c.ws.to_string(),GetGuiResources(p,0).to_string(),GetGuiResources(p,1).to_string(),
    open.to_string(),(!self.hwnd.is_null()&&IsWindow(self.hwnd)!=0).to_string(),self.dpi.to_string(),self.active.to_string(),self.dwm_hr.to_string(),self.dwm.to_string(),
    a.settings.coat.to_string(),a.bake.coat.to_string(),format!("{:016x}",a.bake.scale.to_bits()),a.bake.state.to_string(),a.bake.done.to_string(),a.bake.total.to_string(),
    d.mode.to_string(),d.index_ready.to_string(),d.frames.to_string(),d.bytes.to_string(),bytes.to_string(),entries.to_string(),session.to_string(),coordinator.to_string(),disk.to_string(),
    chosen.to_string(),live.to_string(),ms.to_string(),x[0].to_string(),x[1].to_string(),x[2].to_string(),x[3].to_string(),x[4].to_string(),x[5].to_string(),a.sleeping.to_string(),a.pet.deep_sleep().to_string(),if a.bake.state==2{crate::m2::embedded::embedded_pack_is_loaded().to_string()}else{"".into()},if a.bake.state==2{crate::m2::embedded::embedded_pack_load_count().to_string()}else{"".into()}
   ];
   writeln!(self.csv,"{}",v.join(",")).map_err(|e|e.to_string())?;self.csv.flush().map_err(|e|e.to_string())?;Ok(())
  }}
  fn snapshot(&mut self,phase:&str,coat:u8)->Result<(),String>{
   // Observe the actual exact scale/coat files. Never write or delete cache files.
   // A fixed stack buffer avoids main-process heap spikes when hashing packs.
   let pack=self.current_pack(coat);
   let mut paths:Vec<PathBuf>=self.known.keys().cloned().collect();
   for file in [pack.clone(),pack.with_extension("ccri")]{if !paths.contains(&file){paths.push(file);}}
   for file in paths{
    let n=file.file_name().unwrap().to_string_lossy().to_string();
    if !file.is_file(){writeln!(self.files,"{},{},{},false,0,0,0,",self.cycle,phase,n).map_err(|e|e.to_string())?;self.files.flush().map_err(|e|e.to_string())?;return Err(format!("required retained cache file missing: {n}"))}
    let s=stamp(&file)?;
    writeln!(self.files,"{},{},{},true,{},{},{},{}",self.cycle,phase,n,s.0,s.1,s.2,s.3).map_err(|e|e.to_string())?;
    self.files.flush().map_err(|e|e.to_string())?;
    if let Some(old)=self.known.get(&file){if old!=&s{return Err(format!("previous exact cache file changed: {n} (rebuild, repair or namespace retention mismatch)"))}}
    else{self.known.insert(file,s);}
   }Ok(())
  }
  fn ready(&self,a:&App,dest:u8)->bool{
   let d=a.pet.disk_cache_stats();
   a.settings.coat==dest&&a.bake.state==2&&a.bake.coat==i32::from(dest)&&a.bake.total>0&&a.bake.done==a.bake.total&&d.mode==1&&d.index_ready&&d.frames==a.bake.total as u32&&d.bytes>0&&a.pet.qa_coat_pool().1==0
  }
  pub(super) fn tick(&mut self,a:&mut App)->Result<(),String>{
   if !a.settings.baked||a.settings.size!=78||a.settings.updates||a.settings.cursor_theme||a.settings.auto_quiet||a.paused{return Err("isolated normal-mode fixture drift".into())}
   let elapsed=self.changed.elapsed().as_secs_f64();
   // Periodic status evidence catches the peak/cold-worker lifecycle.
   if self.last_sample.elapsed().as_secs_f64()>=1.{self.row(a,"sample")?;self.last_sample=Instant::now();}
   match self.stage {
    0=>{
     if a.settings.coat!=0||a.bake.state==3||elapsed>420.{return Err(format!("initial black bake timed out/failed state {}",a.bake.state))}
     if self.ready(a,0){
      self.scale=a.bake.scale.to_bits();self.row(a,"initial_ready")?;
      if crate::cache::qa_coat_counts()[0]!=1||a.pet.qa_coat_pool().0==0{return Err("initial empty namespace did not perform exactly one actual cold job".into())}
      self.snapshot("initial_ready",0)?;self.cycle=1;self.mark();self.stage=1;
     }
    }
    1 if elapsed>=30.=>{
     self.row(a,"before_open")?;a.open_dialog();
     let d=a.dialog.as_ref().filter(|d|d.is_modern()&&d.is_open()).ok_or("modern HWND not created")?;
     self.hwnd=d.hwnd().0;self.active=d.backdrop_active_for_test();unsafe{self.dpi=GetDpiForWindow(self.hwnd);self.dwm=-1;self.dwm_hr=DwmGetWindowAttribute(self.hwnd,38,&mut self.dwm,4);}
     self.mark();self.stage=2;
    }
    2 if elapsed>=8.=>{
     self.row(a,"opened_before_switch")?;
     let dest=COATS[self.cycle];let p=self.current_pack(dest);
     if self.cycle==1{if p.exists()||p.with_extension("ccri").exists(){return Err("first orange target was not cold".into())}}
     else{if !self.known.contains_key(&p){return Err("warm destination was not previously baked".into())}self.snapshot("warm_before_switch",dest)?;}
     self.before=crate::cache::qa_coat_counts();
     let child=a.dialog.as_ref().filter(|d|d.is_open()).ok_or("closed before card click")?.control_for_test(modern_settings::CARD_FIRST+i32::from(dest)).0;
     if child.is_null()||unsafe{IsWindowVisible(child)}==0{return Err("real appearance card HWND unavailable".into())}
     self.row(a,"before_card_click")?;unsafe{SendMessageW(child,0xf5,0,0);} // Actual button; LIVE_MODERN event must travel through normal owner/app pump.
     self.mark();self.stage=3;
    }
    3=>{
     let dest=COATS[self.cycle];
     if a.bake.state==3&&a.settings.coat==dest||elapsed>420.{return Err(format!("coat {dest} bake failed or timed out: state {}",a.bake.state))}
     if self.ready(a,dest){
      if a.bake.scale.to_bits()!=self.scale{return Err("DPI/scale changed; not comparable exact cache keys".into())}
      self.row(a,"switch_ready")?;
      let now=crate::cache::qa_coat_counts();
      let dc=now[0]-self.before[0];let dh=now[1]-self.before[1];let dj=now[2]-self.before[2];
      if self.cycle==1{
       if dc!=1||dh!=0||dj!=1||a.pet.qa_coat_pool().0==0{return Err("cold card switch did not launch exactly one actual bake".into())}
      }else if dc!=0||dh!=1||dj!=0||a.pet.qa_coat_pool().0!=0{
       return Err("warm card switch triggered an unexpected rebake/coordinator job instead of exact index hit".into())
      }
      self.snapshot("switch_ready",dest)?;self.mark();self.stage=4;
     }
    }
    4 if elapsed>=8.=>{
     self.row(a,"before_close")?;
     if !self.ready(a,COATS[self.cycle]){return Err("bake not ready when closing".into())}
     if unsafe{host::PostMessageW(self.hwnd,0x10,0,0)}==0{return Err("WM_CLOSE failed".into())}
     self.mark();self.stage=5;
    }
    5=>{
     if !a.dialog.as_ref().is_some_and(|d|d.is_open())&&unsafe{IsWindow(self.hwnd)}==0{self.mark();self.row(a,"closed_now")?;self.stage=6;}
     else if elapsed>15.{return Err("settings HWND still alive".into())}
    }
    6 if elapsed>=60.=>{self.row(a,"closed_60s")?;self.stage=7;}
    7 if elapsed>=120.=>{
     self.row(a,"closed_120s")?;
     if !self.ready(a,COATS[self.cycle]){return Err("baked-ready state lost after close".into())}
     self.snapshot("closed_120s",COATS[self.cycle])?;
     if self.cycle==3{self.stage=8;a.quit=true;}
     else{self.cycle+=1;self.stage=1;self.hwnd=std::ptr::null_mut();self.active=false;self.dpi=0;self.dwm=-1;self.dwm_hr=-1;self.mark();}
    }
    _=>{}
   }Ok(())
  }
 }
}

