//! Pure Rust animal audio: original MIT WAV resources and Windows system APIs.
#[derive(Clone,Copy)]
struct Wav<'a>{data:&'a [u8],seconds:f64}
fn u16le(x:&[u8],p:usize)->Option<u16>{Some(u16::from_le_bytes(x.get(p..p.checked_add(2)?)?.try_into().ok()?))}
fn u32le(x:&[u8],p:usize)->Option<u32>{Some(u32::from_le_bytes(x.get(p..p.checked_add(4)?)?.try_into().ok()?))}
fn parse_wav(bytes:&[u8])->Option<Wav<'_>>{
 if bytes.get(0..4)?!=b"RIFF"||bytes.get(8..12)?!=b"WAVE"{return None;}
 let end=8usize.checked_add(u32le(bytes,4)? as usize)?;if end>bytes.len()||end<12{return None;}
 let mut p=12usize;let mut fmt=None;let mut data=None;
 while p.checked_add(8)?<=end{let n=u32le(bytes,p+4)? as usize;let lo=p+8;let hi=lo.checked_add(n)?;if hi>end{return None;}
  match &bytes[p..p+4]{b"fmt " if n>=16=>fmt=Some(&bytes[lo..hi]),b"data"=>data=Some(&bytes[lo..hi]),_=>{}}
  p=hi.checked_add(n&1)?;if p>end{return None;}
 }
 let f=fmt?;let d=data?;
 if u16le(f,0)?!=1||u16le(f,2)?!=1||u32le(f,4)?!=44100||u32le(f,8)?!=88200||u16le(f,12)?!=2||u16le(f,14)?!=16||d.is_empty()||d.len()%2!=0||d.len()>u32::MAX as usize{return None;}
 Some(Wav{data:d,seconds:d.len() as f64/88200.0})
}
#[derive(Clone,Copy)] struct Pack{up:&'static [u16],down:&'static [u16],happy:u16}
fn pack(coat:u8)->Pack{match coat{
 6=>Pack{up:&[203,204,205,206],down:&[207,208],happy:217},
 7=>Pack{up:&[200,201,202],down:&[207,208],happy:217},
 8=>Pack{up:&[221,222,223],down:&[207,208],happy:217},
 9=>Pack{up:&[233,234,235],down:&[207,208],happy:217},
 10=>Pack{up:&[224,225,226,227],down:&[218,219],happy:216},
 11=>Pack{up:&[228,229,230],down:&[231,232],happy:215},
 _=>Pack{up:&[209,210,211,212],down:&[213,214],happy:220},
}}
// Single atomic baseline: the initial endpoint sample never counts as a change.
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
struct VolumeDelta { mute:bool, direction:Option<bool> }
const AUDIBLE_BIT:u64=1<<32;
const KNOWN_BIT:u64=1<<33;
fn sample(volume:f32,muted:bool)->Option<u64>{
 if !volume.is_finite(){return None}
 let v=volume.clamp(0.0,1.0);
 Some(KNOWN_BIT|(if !muted&&v>0.0{AUDIBLE_BIT}else{0})|u64::from(v.to_bits()))
}
fn volume_delta(old:u64,new:u64)->VolumeDelta{
 let previous=f32::from_bits(old as u32);let next=f32::from_bits(new as u32);
 VolumeDelta{mute:old&AUDIBLE_BIT!=0&&new&AUDIBLE_BIT==0,
 direction:if old&KNOWN_BIT!=0&&(next-previous).abs()>0.0001{Some(next>previous)}else{None}}
}
#[derive(Default)]
struct CallGate{up:Option<f64>,down:Option<f64>}
impl CallGate{
 fn allows(&self,up:bool,t:f64,audible:bool)->bool{
  if !audible||!t.is_finite(){return false}
  let last=if up{self.up}else{self.down};
  !last.is_some_and(|last|t>=last&&t-last<(if up{0.7}else{0.35}))
 }
 fn mark(&mut self,up:bool,t:f64){if up{self.up=Some(t)}else{self.down=Some(t)}}
 fn stop(&mut self){self.up=None;self.down=None}
}
#[cfg(windows)] mod win {
 use super::*;
 use std::{ffi::c_void,ptr,rc::Rc,marker::PhantomData,slice,sync::{Arc,atomic::{AtomicBool,AtomicIsize,AtomicU64,AtomicUsize,Ordering}},time::{Duration,Instant}};
 use windows::{core::{implement,Interface,PCWSTR,Result as WinResult},Win32::{Media::Audio::{self,Endpoints::{IAudioEndpointVolume,IAudioEndpointVolumeCallback,IAudioEndpointVolumeCallback_Impl},XAudio2::{IXAudio2,IXAudio2MasteringVoice,IXAudio2SourceVoice,IXAudio2VoiceCallback,XAUDIO2_BUFFER,XAUDIO2_END_OF_STREAM,XAUDIO2_DEFAULT_PROCESSOR,XAUDIO2_DEFAULT_FREQ_RATIO},IMMDeviceEnumerator,IMMNotificationClient,IMMNotificationClient_Impl,AUDIO_VOLUME_NOTIFICATION_DATA,DEVICE_STATE,EDataFlow,ERole,WAVEFORMATEX,MMDeviceEnumerator,eRender,eConsole,AudioCategory_GameEffects},System::Com::{CoCreateInstance,CLSCTX_ALL},UI::Shell::PropertiesSystem::PROPERTYKEY}};
 type Raw=*mut c_void;
 #[link(name="kernel32")] extern "system" {
  fn GetModuleHandleW(name:*const u16)->Raw;
  fn OutputDebugStringW(text:*const u16);
  fn GetLastError()->u32;
  fn FindResourceW(module:Raw,name:*const u16,kind:*const u16)->Raw;
  fn LoadResource(module:Raw,r:Raw)->Raw;
  fn SizeofResource(module:Raw,r:Raw)->u32;
  fn LockResource(handle:Raw)->Raw;
  fn LoadLibraryExW(name:*const u16,file:Raw,flags:u32)->Raw;
  fn GetProcAddress(module:Raw,name:*const u8)->Raw;
  fn FreeLibrary(module:Raw)->i32;
 }
 #[link(name="user32")] extern "system" {fn PostMessageW(hwnd:Raw,msg:u32,w:usize,l:isize)->i32;}
 fn wav(id:u16)->Option<Wav<'static>>{if !(200..=235).contains(&id){return None;}unsafe{
  let m=GetModuleHandleW(ptr::null());if m.is_null(){return None;}
  let r=FindResourceW(m,id as usize as *const u16,10usize as *const u16);if r.is_null(){return None;}
  let n=SizeofResource(m,r) as usize;if !(12..=16*1024*1024).contains(&n){return None;}
  let h=LoadResource(m,r);if h.is_null(){return None;}let data=LockResource(h);if data.is_null(){return None;}
  parse_wav(slice::from_raw_parts(data.cast::<u8>(),n))
 }}
 // Diagnostics are fixed stage labels and error codes, never a volume or input log.
 fn report(stage:&str,code:u32){let msg:Vec<u16>=format!("CatCursor audio: {stage} 0x{code:08X}\n").encode_utf16().chain(Some(0)).collect();unsafe{OutputDebugStringW(msg.as_ptr())}}
 fn checked<T>(r:WinResult<T>,stage:&str)->Option<T>{match r{Ok(v)=>Some(v),Err(e)=>{report(stage,e.code().0 as u32);None}}}
 type XCreate=unsafe extern "system" fn(*mut Raw,u32,u32)->i32;
 struct Engine {module:Raw,engine:Option<IXAudio2>,master:Option<IXAudio2MasteringVoice>,voice:Option<IXAudio2SourceVoice>,happy:Option<IXAudio2SourceVoice>}
 impl Engine{
  fn new()->Option<Self>{unsafe{
   let name:Vec<u16>="xaudio2_9.dll".encode_utf16().chain(Some(0)).collect();
   let module=LoadLibraryExW(name.as_ptr(),ptr::null_mut(),0x800);if module.is_null(){report("load system xaudio2_9.dll",GetLastError());return None;}
   let mut a=Self{module,engine:None,master:None,voice:None,happy:None};
   let f=GetProcAddress(module,b"XAudio2Create\0".as_ptr());if f.is_null(){report("XAudio2Create address",GetLastError());return None;}
   let create:XCreate=std::mem::transmute(f);let mut raw=ptr::null_mut();let hr=create(&mut raw,0,XAUDIO2_DEFAULT_PROCESSOR);if hr<0||raw.is_null(){report("XAudio2Create",hr as u32);return None;}
   a.engine=Some(IXAudio2::from_raw(raw));let e=a.engine.as_ref()?;
   checked(e.CreateMasteringVoice(&mut a.master,0,0,0,PCWSTR::null(),None,AudioCategory_GameEffects),"CreateMasteringVoice")?;
   let format=WAVEFORMATEX{wFormatTag:1,nChannels:1,nSamplesPerSec:44100,nAvgBytesPerSec:88200,nBlockAlign:2,wBitsPerSample:16,cbSize:0};
   checked(e.CreateSourceVoice(&mut a.voice,&format,0,XAUDIO2_DEFAULT_FREQ_RATIO,None::<&IXAudio2VoiceCallback>,None,None),"CreateSourceVoice call")?;
   checked(e.CreateSourceVoice(&mut a.happy,&format,0,XAUDIO2_DEFAULT_FREQ_RATIO,None::<&IXAudio2VoiceCallback>,None,None),"CreateSourceVoice happy")?;
   if a.master.is_none()||a.voice.is_none()||a.happy.is_none(){return None;}Some(a)
  }}
  fn stop(v:&Option<IXAudio2SourceVoice>){if let Some(v)=v{unsafe{let _=v.Stop(0,0);let _=v.FlushSourceBuffers();}}}
  fn play(v:&Option<IXAudio2SourceVoice>,w:Wav<'static>,volume:f32,loops:u32)->bool{let Some(v)=v else{return false;};unsafe{
   if checked(v.Stop(0,0),"Stop voice").is_none()||checked(v.FlushSourceBuffers(),"FlushSourceBuffers").is_none(){return false;}
   let b=XAUDIO2_BUFFER{Flags:XAUDIO2_END_OF_STREAM,AudioBytes:w.data.len() as u32,pAudioData:w.data.as_ptr(),PlayBegin:0,PlayLength:0,LoopBegin:0,LoopLength:0,LoopCount:loops,pContext:ptr::null_mut()};
   checked(v.SetVolume(volume,0),"SetVolume").is_some()&&checked(v.SubmitSourceBuffer(&b,None),"SubmitSourceBuffer").is_some()&&checked(v.Start(0,0),"Start voice").is_some()
  }}
 }
 impl Drop for Engine{fn drop(&mut self){unsafe{
  for v in [&mut self.happy,&mut self.voice]{if let Some(q)=v.take(){let _=q.Stop(0,0);let _=q.FlushSourceBuffers();q.DestroyVoice();}}
  if let Some(e)=self.engine.as_ref(){e.StopEngine();}
  if let Some(m)=self.master.take(){m.DestroyVoice();}
  drop(self.engine.take());if !self.module.is_null(){FreeLibrary(self.module);}
 }}}
 pub struct AudioPlayer{engine:Option<Engine>,retry:Option<Instant>,hold_until:Option<Instant>,enabled:bool,gate:CallGate,rng:u64,_thread:PhantomData<Rc<()>>}
 impl AudioPlayer{
  pub fn new()->Self{Self{engine:None,retry:None,hold_until:None,enabled:true,gate:CallGate::default(),rng:0x98c4a6d2a1b29e61,_thread:PhantomData}}
  pub fn disabled()->Self{let mut s=Self::new();s.enabled=false;s}
  fn ensure(&mut self)->bool{if !self.enabled{return false;}if self.engine.is_some(){return true;}if self.retry.is_some_and(|t|Instant::now()<t){return false;}
   self.engine=Engine::new();self.retry=if self.engine.is_none(){Some(Instant::now()+Duration::from_secs(5))}else{None};if self.engine.is_some(){self.hold_until=Some(Instant::now()+Duration::from_secs(8));}self.engine.is_some()}
  // First cold cue gets one bounded initialization retry. Respect an earlier
  // failed-attempt cooldown so a broken device cannot spin on every event.
  fn ensure_for_cue(&mut self)->bool{if !self.enabled{return false}if self.engine.is_some(){return true}if self.retry.is_some_and(|t|Instant::now()<t){return false}if self.ensure(){return true}self.retry=None;self.ensure()}
  fn choose(&mut self,ids:&[u16])->u16{self.rng^=self.rng<<13;self.rng^=self.rng>>7;self.rng^=self.rng<<17;ids[(self.rng%ids.len() as u64) as usize]}
  // The mixer opens only on the first audible event; timer-based maintenance never opens it.
  // Allow the submitted sample/loops to finish, then destroy voices and the native engine.
  pub fn trim_idle(&mut self){if self.hold_until.is_some_and(|d|Instant::now()>=d){self.engine=None;self.hold_until=None;}}
  // Recover a failed native voice once, without replaying a previously accepted
  // sound or repeatedly tearing down the engine in an error loop.
  fn play(&mut self,w:Wav<'static>,gain:f32,loops:u32,happy:bool)->bool{
   if !self.ensure_for_cue(){return false}
   for attempt in 0..2 {
    let e=self.engine.as_ref().unwrap();
    if Engine::play(if happy{&e.happy}else{&e.voice},w,gain,loops){let until=Instant::now()+Duration::from_secs_f64(w.seconds*(f64::from(loops)+1.)+8.);self.hold_until=Some(self.hold_until.map_or(until,|old|old.max(until)));return true}
    self.engine=None;self.retry=None;self.hold_until=None;
    if attempt==0&&!self.ensure(){return false}
   }
   self.retry=Some(Instant::now()+Duration::from_secs(5));false
  }
  pub fn call(&mut self,coat:u8,up:bool,t:f64,audible:bool){
   if !self.gate.allows(up,t,audible){return}
   let p=pack(coat);let id=self.choose(if up{p.up}else{p.down});
   let Some(w)=wav(id) else{report("missing/invalid call WAV",0);return;};
   // Original separate rising/falling cooldowns, and identical 0.65 gain.
   if self.play(w,0.65,0,false){self.gate.mark(up,t)}
  }
  pub fn turn(&mut self,coat:u8,seconds:f64){
   if !seconds.is_finite()||seconds<=0.0{return;}
   let Some(w)=wav(pack(coat).happy) else{report("missing/invalid happy WAV",0);return;};
   let loops=((seconds/w.seconds).ceil()-1.0).clamp(0.0,254.0) as u32;
   self.play(w,0.45,loops,true);
  }
  pub fn stop_happy(&mut self){if let Some(e)=self.engine.as_ref(){Engine::stop(&e.happy);}}
  pub fn stop_all(&mut self){if let Some(e)=self.engine.as_ref(){Engine::stop(&e.voice);Engine::stop(&e.happy);}self.gate.stop();}
  pub fn reset_device(&mut self){self.stop_all();self.engine=None;self.retry=None;self.hold_until=None;}
 }
 pub const VOLUME_MESSAGE:u32=0x8005;
 pub const DEVICE_MESSAGE:u32=0x8006;
 pub const MUTE_MESSAGE:u32=0x8007;
 // Keep generation tokens unique across monitor destruction/recreation as well
 // as reattach. Discard callback messages from the prior endpoint in the UI.
 static GENERATIONS:AtomicUsize=AtomicUsize::new(1);
 fn generation()->usize{GENERATIONS.fetch_add(1,Ordering::Relaxed)}
 struct Signal{hwnd:AtomicIsize,generation:AtomicUsize,device_pending:AtomicBool}
 impl Signal{
  fn post(&self,msg:u32,value:usize,g:usize)->bool{let h=self.hwnd.load(Ordering::Acquire) as Raw;!h.is_null()&&unsafe{PostMessageW(h,msg,value,g as isize)!=0}}
  fn current(&self,g:usize)->bool{self.generation.load(Ordering::Acquire)==g}
  fn post_if(&self,g:usize,msg:u32,w:usize){if self.current(g){self.post(msg,w,g);}}
  fn device_changed(&self){if !self.device_pending.swap(true,Ordering::AcqRel)&&!self.post(DEVICE_MESSAGE,0,0){self.device_pending.store(false,Ordering::Release)}}
 }
 // 0 means no valid baseline; a successful initial read or callback seeds it.
 #[derive(Default)]
 struct EndpointState{word:AtomicU64}
 impl EndpointState{
  fn seed(&self,v:f32,muted:bool){if let Some(s)=sample(v,muted){let _=self.word.compare_exchange(0,s,Ordering::AcqRel,Ordering::Acquire);}}
  fn known(&self)->bool{self.word.load(Ordering::Acquire)&KNOWN_BIT!=0}
  fn audible(&self)->bool{self.word.load(Ordering::Acquire)&AUDIBLE_BIT!=0}
  fn notify(&self,v:f32,muted:bool)->Option<VolumeDelta>{
   let s=sample(v,muted)?;Some(volume_delta(self.word.swap(s,Ordering::AcqRel),s))
  }
 }
 #[implement(IAudioEndpointVolumeCallback)]
 struct EndpointSink{signal:Arc<Signal>,state:Arc<EndpointState>,generation:usize}
 #[allow(non_snake_case)]
 impl IAudioEndpointVolumeCallback_Impl for EndpointSink_Impl{
  fn OnNotify(&self,p:*mut AUDIO_VOLUME_NOTIFICATION_DATA)->WinResult<()>{
   if p.is_null()||!self.signal.current(self.generation){return Ok(());}
   let (v,muted)=unsafe{((*p).fMasterVolume,(*p).bMuted.as_bool())};
   if let Some(d)=self.state.notify(v,muted){
    if d.mute{self.signal.post_if(self.generation,MUTE_MESSAGE,0);}
    if let Some(up)=d.direction{self.signal.post_if(self.generation,VOLUME_MESSAGE,up as usize);}
   }Ok(())
  }
 }
 #[implement(IMMNotificationClient)]
 struct DeviceSink{signal:Arc<Signal>}
 #[allow(non_snake_case)]
 impl IMMNotificationClient_Impl for DeviceSink_Impl{
  fn OnDeviceStateChanged(&self,_:&PCWSTR,_:DEVICE_STATE)->WinResult<()>{Ok(())}
  fn OnDeviceAdded(&self,_:&PCWSTR)->WinResult<()>{Ok(())}
  fn OnDeviceRemoved(&self,_:&PCWSTR)->WinResult<()>{Ok(())}
  fn OnDefaultDeviceChanged(&self,flow:EDataFlow,_:ERole,_:&PCWSTR)->WinResult<()>{if flow==eRender{self.signal.device_changed();}Ok(())}
  fn OnPropertyValueChanged(&self,_:&PCWSTR,_:&PROPERTYKEY)->WinResult<()>{Ok(())}
 }
 pub struct Volume{enumerator:IMMDeviceEnumerator,device_sink:IMMNotificationClient,device_registered:bool,signal:Arc<Signal>,endpoint:Option<IAudioEndpointVolume>,endpoint_sink:Option<IAudioEndpointVolumeCallback>,active:Option<Arc<EndpointState>>,_thread:PhantomData<Rc<()>>}
 impl Volume{
  pub fn new(hwnd:Raw)->Option<Self>{if hwnd.is_null(){return None;}unsafe{
   let enumerator:IMMDeviceEnumerator=checked(CoCreateInstance(&MMDeviceEnumerator,None::<&windows::core::IUnknown>,CLSCTX_ALL),"MMDeviceEnumerator")?;
   let signal=Arc::new(Signal{hwnd:AtomicIsize::new(hwnd as isize),generation:AtomicUsize::new(generation()),device_pending:AtomicBool::new(false)});
   let device_sink:IMMNotificationClient=DeviceSink{signal:signal.clone()}.into();
   // Registering default-device change notifications and attaching the current
   // endpoint are independent. Temporary failure in one must not disable both.
   let mut v=Self{enumerator,device_sink,device_registered:false,signal,endpoint:None,endpoint_sink:None,active:None,_thread:PhantomData};
   v.maintain();Some(v)
  }}
  pub fn audible(&self)->bool{self.active.as_ref().is_some_and(|s|s.audible())}
  pub fn accepts(&self,g:usize)->bool{self.active.is_some()&&self.signal.current(g)}
  fn detach(&mut self){self.signal.generation.store(generation(),Ordering::Release);if let (Some(e),Some(c))=(&self.endpoint,&self.endpoint_sink){unsafe{let _=e.UnregisterControlChangeNotify(c);}}self.endpoint_sink=None;self.endpoint=None;self.active=None;}
  fn seed(&self){
   if let (Some(e),Some(a))=(&self.endpoint,&self.active){
    if !a.known(){unsafe{
     if let (Some(v),Some(m))=(checked(e.GetMasterVolumeLevelScalar(),"GetMasterVolumeLevelScalar"),checked(e.GetMute(),"GetMute")){a.seed(v,m.as_bool())}
    }}
   }
  }
  fn attach(&mut self)->WinResult<()> {unsafe{
   let d=self.enumerator.GetDefaultAudioEndpoint(eRender,eConsole)?;
   let e:IAudioEndpointVolume=d.Activate(CLSCTX_ALL,None)?;
   let active=Arc::new(EndpointState::default());
   let g=generation();self.signal.generation.store(g,Ordering::Release);let callback:IAudioEndpointVolumeCallback=EndpointSink{signal:self.signal.clone(),state:active.clone(),generation:g}.into();
   // Register first, then seed once. The first callback without a prior sample
   // is just a baseline, and a racing callback cannot be overwritten by a read.
   e.RegisterControlChangeNotify(&callback)?;
   self.endpoint=Some(e);self.endpoint_sink=Some(callback);self.active=Some(active);self.seed();Ok(())
  }}
  // Called on the UI thread at startup and the existing slow repair cadence.
  // Successful registrations and established baselines are not polled.
  pub fn maintain(&mut self){
   if !self.device_registered{self.device_registered=checked(unsafe{self.enumerator.RegisterEndpointNotificationCallback(&self.device_sink)},"RegisterEndpointNotificationCallback").is_some();if self.device_registered&&self.endpoint.is_some(){self.detach();}}
   if self.endpoint.is_none(){if let Err(e)=self.attach(){report("Attach default render endpoint",e.code().0 as u32)}}else{self.seed()}
  }
  pub fn reattach(&mut self){self.signal.device_pending.store(false,Ordering::Release);self.detach();self.maintain();}
 }
 impl Drop for Volume{fn drop(&mut self){self.signal.hwnd.store(0,Ordering::Release);self.detach();if self.device_registered{unsafe{let _=self.enumerator.UnregisterEndpointNotificationCallback(&self.device_sink);}}}}
 #[cfg(test)] mod native_tests{
  use super::*;
  #[test]fn native_callback_to_window(){
   // Actual COM interface method, hidden Win32 control HWND, scheduler dispatch.
   // Synthetic scalar notifications only; this never alters system audio.
   use crate::{host::{self,Event},pump};
   use windows::Win32::Foundation::BOOL;
   let host=host::Host::new(true).expect("hidden audio QA control window");
   let g=generation();let signal=Arc::new(Signal{hwnd:AtomicIsize::new(host.control as isize),generation:AtomicUsize::new(g),device_pending:AtomicBool::new(false)});
   let state=Arc::new(EndpointState::default());
   let callback:IAudioEndpointVolumeCallback=EndpointSink{signal:signal.clone(),state:state.clone(),generation:g}.into();
   let notify=|v:f32,muted:bool|unsafe{
    let mut n:AUDIO_VOLUME_NOTIFICATION_DATA=std::mem::zeroed();
    n.fMasterVolume=v;n.bMuted=BOOL(if muted{1}else{0});callback.OnNotify(&mut n).unwrap();
   };
   let events=||{assert!(!pump::drain_messages(128,None));host::events().into_iter().filter(|e|matches!(e,Event::Volume(..)|Event::Mute(_)|Event::Device)).collect::<Vec<_>>()};
   notify(0.5,false);assert!(state.audible());assert!(events().is_empty());
   notify(0.7,false);let v=events();assert!(matches!(v.as_slice(),[Event::Volume(true,token)] if *token==g));
   notify(0.2,false);let v=events();assert!(matches!(v.as_slice(),[Event::Volume(false,token)] if *token==g));
   notify(0.2,true);let v=events();assert!(matches!(v.as_slice(),[Event::Mute(token)] if *token==g));assert!(!state.audible());
   notify(0.2,false);assert!(state.audible());assert!(events().is_empty());
   notify(0.0,false);let v=events();assert!(matches!(v.as_slice(),[Event::Mute(a),Event::Volume(false,b)] if *a==g&&*b==g));
   signal.device_changed();signal.device_changed();assert!(matches!(events().as_slice(),[Event::Device]));
   // Callback still alive after replacement: its old generation cannot post.
   signal.generation.store(generation(),Ordering::Release);
   notify(0.9,false);assert!(events().is_empty());
   signal.hwnd.store(0,Ordering::Release);
  }
  // Real native mixer/PE resource test, opt-in and silent. No cursor, input,
  // system volume, microphone or preferences touched. The CI may lack a device.
  #[test]fn native_audio_probe(){
   if std::env::var_os("CATCURSOR_NATIVE_AUDIO_TEST").is_none(){eprintln!("SKIP native audio (set CATCURSOR_NATIVE_AUDIO_TEST=1 on a Windows audio machine)");return}
   unsafe{use windows::Win32::System::Com::{CoInitializeEx,CoUninitialize,COINIT_APARTMENTTHREADED};
    let hr=CoInitializeEx(None,COINIT_APARTMENTTHREADED);assert!(hr.is_ok(),"COM initialization {hr:?}");
    struct Com;impl Drop for Com{fn drop(&mut self){unsafe{CoUninitialize()}}}let _com=Com;
    for id in 200..=235{assert!(wav(id).is_some(),"missing PE WAV {id}")}
    let e=Engine::new().expect("XAudio2 native mixer unavailable (requires active Windows audio output)");
    // Gains are zero ONLY for this smoke test: verifies native buffer submit
    // and start on both real voice objects, not physical acoustic output.
    assert!(Engine::play(&e.voice,wav(209).unwrap(),0.0,0));
    assert!(Engine::play(&e.happy,wav(220).unwrap(),0.0,0));
    drop(e);
    let mut player=AudioPlayer::new();assert!(player.engine.is_none(),"startup must not allocate mixer");
    assert!(player.play(wav(209).unwrap(),0.0,0,false),"first cold initialization");
    assert!(player.hold_until.is_some());assert!(player.engine.is_some());
    player.trim_idle();assert!(player.engine.is_some(),"do not free before deadline");
    // Silent test seam: force expired deadline rather than waiting for real playback.
    player.hold_until=Some(Instant::now());player.trim_idle();assert!(player.engine.is_none());
    assert!(player.play(wav(220).unwrap(),0.0,0,true),"reopen after trim");
    player.reset_device();assert!(player.engine.is_none());
    eprintln!("PASS XAudio2 native source voices and AudioPlayer cold/trim/reopen lifecycle; no acoustic playback asserted");
   }
  }
 }

}
#[cfg(windows)] pub use win::{AudioPlayer,Volume,VOLUME_MESSAGE,DEVICE_MESSAGE,MUTE_MESSAGE};
#[cfg(test)] mod tests {use super::*;
 #[test] fn all_original_wavs_are_pcm(){let path=std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("assets/Sounds");let mut n=0;for f in std::fs::read_dir(path).unwrap(){let f=f.unwrap();if f.path().extension().and_then(|x|x.to_str())!=Some("wav"){continue;}let bytes=std::fs::read(f.path()).unwrap();let w=parse_wav(&bytes).unwrap_or_else(||panic!("bad resource {:?}",f.path()));assert!(w.seconds>0.0&&w.data.len()%2==0);assert!(parse_wav(&bytes[..11]).is_none());n+=1;}assert_eq!(n,36);}
 #[test] fn species_coverage(){let mut ids=std::collections::BTreeSet::new();for c in 0..15{let p=pack(c);assert!(!p.up.is_empty()&&!p.down.is_empty());ids.extend(p.up.iter().copied());ids.extend(p.down.iter().copied());ids.insert(p.happy);}assert_eq!(ids,(200..=235).collect());}
 #[test] fn upstream_new_cats_share_original_cat_sound_pack(){let ordinary=pack(0);for c in [12,13,14]{let p=pack(c);assert_eq!(p.up,ordinary.up);assert_eq!(p.down,ordinary.down);assert_eq!(p.happy,ordinary.happy);}}
 #[test]fn volume_baseline_direction_mute(){
  let half=sample(0.5,false).unwrap();let more=sample(0.7,false).unwrap();let less=sample(0.2,false).unwrap();let zero=sample(0.0,false).unwrap();
  assert_eq!(volume_delta(0,half),VolumeDelta{mute:false,direction:None});
  assert_eq!(volume_delta(half,more),VolumeDelta{mute:false,direction:Some(true)});
  assert_eq!(volume_delta(more,less),VolumeDelta{mute:false,direction:Some(false)});
  assert_eq!(volume_delta(less,zero),VolumeDelta{mute:true,direction:Some(false)});
  let muted=sample(0.7,true).unwrap();
  assert_eq!(volume_delta(more,muted),VolumeDelta{mute:true,direction:None});
  assert_eq!(volume_delta(muted,more),VolumeDelta{mute:false,direction:None});
  assert_eq!(volume_delta(half,sample(0.50001,false).unwrap()).direction,None);
  assert!(sample(f32::NAN,false).is_none());assert!(sample(f32::INFINITY,false).is_none());
 }
 #[test]fn original_independent_volume_cooldowns(){
  let mut g=CallGate::default();
  assert!(g.allows(true,10.0,true));g.mark(true,10.0);
  assert!(!g.allows(true,10.69,true));assert!(g.allows(true,10.71,true));
  assert!(g.allows(false,10.01,true));g.mark(false,10.01);
  assert!(!g.allows(false,10.35,true));assert!(g.allows(false,10.37,true));
  assert!(!g.allows(true,20.0,false));assert!(!g.allows(true,f64::NAN,true));
  g.stop();assert!(g.allows(true,10.1,true));assert!(g.allows(false,10.1,true));
 }
 #[test] fn malformed_wave_rejected(){assert!(parse_wav(b"RIFF\xff\xff\xff\xffWAVE").is_none());assert!(parse_wav(b"RIFF\x04\0\0\0WAVE").is_none());}
}
