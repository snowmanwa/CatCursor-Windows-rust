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
#[cfg(windows)] mod win {
 use super::*;
 use std::{ffi::c_void,ptr,rc::Rc,marker::PhantomData,slice,sync::{Arc,atomic::{AtomicBool,AtomicIsize,AtomicU32,AtomicU64,Ordering}},time::{Duration,Instant}};
 use windows::{core::{implement,Interface,PCWSTR,Result as WinResult},Win32::{Media::Audio::{self,Endpoints::{IAudioEndpointVolume,IAudioEndpointVolumeCallback,IAudioEndpointVolumeCallback_Impl},XAudio2::{IXAudio2,IXAudio2MasteringVoice,IXAudio2SourceVoice,IXAudio2VoiceCallback,XAUDIO2_BUFFER,XAUDIO2_END_OF_STREAM,XAUDIO2_DEFAULT_PROCESSOR,XAUDIO2_DEFAULT_FREQ_RATIO},IMMDeviceEnumerator,IMMNotificationClient,IMMNotificationClient_Impl,AUDIO_VOLUME_NOTIFICATION_DATA,DEVICE_STATE,EDataFlow,ERole,WAVEFORMATEX,MMDeviceEnumerator,eRender,eConsole,AudioCategory_GameEffects},System::Com::{CoCreateInstance,CLSCTX_ALL},UI::Shell::PropertiesSystem::PROPERTYKEY}};
 type Raw=*mut c_void;
 #[link(name="kernel32")] extern "system" {
  fn GetModuleHandleW(name:*const u16)->Raw;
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
 type XCreate=unsafe extern "system" fn(*mut Raw,u32,u32)->i32;
 struct Engine {module:Raw,engine:Option<IXAudio2>,master:Option<IXAudio2MasteringVoice>,voice:Option<IXAudio2SourceVoice>,happy:Option<IXAudio2SourceVoice>}
 impl Engine{
  fn new()->Option<Self>{unsafe{
   let name:Vec<u16>="xaudio2_9.dll".encode_utf16().chain(Some(0)).collect();
   let module=LoadLibraryExW(name.as_ptr(),ptr::null_mut(),0x800);if module.is_null(){return None;}
   let mut a=Self{module,engine:None,master:None,voice:None,happy:None};
   let f=GetProcAddress(module,b"XAudio2Create\0".as_ptr());if f.is_null(){return None;}
   let create:XCreate=std::mem::transmute(f);let mut raw=ptr::null_mut();if create(&mut raw,0,XAUDIO2_DEFAULT_PROCESSOR)<0||raw.is_null(){return None;}
   a.engine=Some(IXAudio2::from_raw(raw));let e=a.engine.as_ref()?;
   e.CreateMasteringVoice(&mut a.master,0,0,0,PCWSTR::null(),None,AudioCategory_GameEffects).ok()?;
   let format=WAVEFORMATEX{wFormatTag:1,nChannels:1,nSamplesPerSec:44100,nAvgBytesPerSec:88200,nBlockAlign:2,wBitsPerSample:16,cbSize:0};
   e.CreateSourceVoice(&mut a.voice,&format,0,XAUDIO2_DEFAULT_FREQ_RATIO,None::<&IXAudio2VoiceCallback>,None,None).ok()?;
   e.CreateSourceVoice(&mut a.happy,&format,0,XAUDIO2_DEFAULT_FREQ_RATIO,None::<&IXAudio2VoiceCallback>,None,None).ok()?;
   if a.master.is_none()||a.voice.is_none()||a.happy.is_none(){return None;}Some(a)
  }}
  fn stop(v:&Option<IXAudio2SourceVoice>){if let Some(v)=v{unsafe{let _=v.Stop(0,0);let _=v.FlushSourceBuffers();}}}
  fn play(v:&Option<IXAudio2SourceVoice>,w:Wav<'static>,volume:f32,loops:u32)->bool{let Some(v)=v else{return false;};unsafe{
   if v.Stop(0,0).is_err()||v.FlushSourceBuffers().is_err(){return false;}
   let b=XAUDIO2_BUFFER{Flags:XAUDIO2_END_OF_STREAM,AudioBytes:w.data.len() as u32,pAudioData:w.data.as_ptr(),PlayBegin:0,PlayLength:0,LoopBegin:0,LoopLength:0,LoopCount:loops,pContext:ptr::null_mut()};
   v.SetVolume(volume,0).and_then(|_|v.SubmitSourceBuffer(&b,None)).and_then(|_|v.Start(0,0)).is_ok()
  }}
 }
 impl Drop for Engine{fn drop(&mut self){unsafe{
  for v in [&mut self.happy,&mut self.voice]{if let Some(q)=v.take(){let _=q.Stop(0,0);let _=q.FlushSourceBuffers();q.DestroyVoice();}}
  if let Some(e)=self.engine.as_ref(){e.StopEngine();}
  if let Some(m)=self.master.take(){m.DestroyVoice();}
  drop(self.engine.take());if !self.module.is_null(){FreeLibrary(self.module);}
 }}}
 pub struct AudioPlayer{engine:Option<Engine>,retry:Option<Instant>,enabled:bool,last_up:f64,last_down:f64,rng:u64,_thread:PhantomData<Rc<()>>}
 impl AudioPlayer{
  pub fn new()->Self{Self{engine:None,retry:None,enabled:true,last_up:f64::NEG_INFINITY,last_down:f64::NEG_INFINITY,rng:0x98c4a6d2a1b29e61,_thread:PhantomData}}
  pub fn disabled()->Self{let mut s=Self::new();s.enabled=false;s}
  fn ensure(&mut self)->bool{if !self.enabled{return false;}if self.engine.is_some(){return true;}if self.retry.is_some_and(|t|Instant::now()<t){return false;}
   self.engine=Engine::new();self.retry=if self.engine.is_none(){Some(Instant::now()+Duration::from_secs(5))}else{None};self.engine.is_some()}
  fn choose(&mut self,ids:&[u16])->u16{self.rng^=self.rng<<13;self.rng^=self.rng>>7;self.rng^=self.rng<<17;ids[(self.rng%ids.len() as u64) as usize]}
  pub fn call(&mut self,coat:u8,up:bool,t:f64,audible:bool){if !audible||!t.is_finite(){return;}let last=if up{self.last_up}else{self.last_down};if t>=last&&t-last<(if up{0.7}else{0.35}){return;}let p=pack(coat);let id=self.choose(if up{p.up}else{p.down});let Some(w)=wav(id) else{return;};if !self.ensure(){return;}
   if Engine::play(&self.engine.as_ref().unwrap().voice,w,0.65,0){if up{self.last_up=t}else{self.last_down=t}}else{self.reset_device()}}
  pub fn turn(&mut self,coat:u8,seconds:f64){if !seconds.is_finite()||seconds<=0.0{return;}let Some(w)=wav(pack(coat).happy) else{return;};if !self.ensure(){return;}let loops=((seconds/w.seconds).ceil()-1.0).clamp(0.0,254.0) as u32;
   if !Engine::play(&self.engine.as_ref().unwrap().happy,w,0.45,loops){self.reset_device()}}
  pub fn stop_happy(&mut self){if let Some(e)=self.engine.as_ref(){Engine::stop(&e.happy);}}
  pub fn stop_all(&mut self){if let Some(e)=self.engine.as_ref(){Engine::stop(&e.voice);Engine::stop(&e.happy);}self.last_up=f64::NEG_INFINITY;self.last_down=f64::NEG_INFINITY;}
  pub fn reset_device(&mut self){self.stop_all();self.engine=None;self.retry=None;}
 }
 pub const VOLUME_MESSAGE:u32=0x8005;
 pub const DEVICE_MESSAGE:u32=0x8006;
 pub const MUTE_MESSAGE:u32=0x8007;
 struct Signal{hwnd:AtomicIsize,generation:AtomicU64}
 impl Signal{
  fn post(&self,msg:u32,value:usize){let h=self.hwnd.load(Ordering::Acquire) as Raw;if !h.is_null(){unsafe{PostMessageW(h,msg,value,0);}}}
  fn current(&self,g:u64)->bool{self.generation.load(Ordering::Acquire)==g}
  fn post_if(&self,g:u64,msg:u32,w:usize){if self.current(g){self.post(msg,w)}}
 }
 struct EndpointState{last:AtomicU32,audible:AtomicBool}
 #[implement(IAudioEndpointVolumeCallback)]
 struct EndpointSink{signal:Arc<Signal>,state:Arc<EndpointState>,generation:u64}
 #[allow(non_snake_case)]
 impl IAudioEndpointVolumeCallback_Impl for EndpointSink_Impl{
  fn OnNotify(&self,p:*mut AUDIO_VOLUME_NOTIFICATION_DATA)->WinResult<()>{
   if p.is_null()||!self.signal.current(self.generation){return Ok(());}
   let (v,muted)=unsafe{((*p).fMasterVolume,(*p).bMuted.as_bool())};if !v.is_finite(){return Ok(());}
   let v=v.clamp(0.0,1.0);let previous=f32::from_bits(self.state.last.swap(v.to_bits(),Ordering::AcqRel));
   let a=!muted&&v>0.0;let was=self.state.audible.swap(a,Ordering::AcqRel);
   if was&&!a{self.signal.post_if(self.generation,MUTE_MESSAGE,0);}
   if (v-previous).abs()>0.0001{self.signal.post_if(self.generation,VOLUME_MESSAGE,if v>previous{1}else{0});}
   Ok(())
  }
 }
 #[implement(IMMNotificationClient)]
 struct DeviceSink{signal:Arc<Signal>}
 #[allow(non_snake_case)]
 impl IMMNotificationClient_Impl for DeviceSink_Impl{
  fn OnDeviceStateChanged(&self,_:&PCWSTR,_:DEVICE_STATE)->WinResult<()>{Ok(())}
  fn OnDeviceAdded(&self,_:&PCWSTR)->WinResult<()>{Ok(())}
  fn OnDeviceRemoved(&self,_:&PCWSTR)->WinResult<()>{Ok(())}
  fn OnDefaultDeviceChanged(&self,flow:EDataFlow,role:ERole,_:&PCWSTR)->WinResult<()>{if flow==eRender&&role==eConsole{self.signal.post(DEVICE_MESSAGE,0);}Ok(())}
  fn OnPropertyValueChanged(&self,_:&PCWSTR,_:&PROPERTYKEY)->WinResult<()>{Ok(())}
 }
 pub struct Volume{enumerator:IMMDeviceEnumerator,device_sink:IMMNotificationClient,signal:Arc<Signal>,endpoint:Option<IAudioEndpointVolume>,endpoint_sink:Option<IAudioEndpointVolumeCallback>,active:Option<Arc<EndpointState>>,_thread:PhantomData<Rc<()>>}
 impl Volume{
  pub fn new(hwnd:Raw)->Option<Self>{if hwnd.is_null(){return None;}unsafe{
   let enumerator:IMMDeviceEnumerator=CoCreateInstance(&MMDeviceEnumerator,None::<&windows::core::IUnknown>,CLSCTX_ALL).ok()?;
   let signal=Arc::new(Signal{hwnd:AtomicIsize::new(hwnd as isize),generation:AtomicU64::new(0)});
   let device_sink:IMMNotificationClient=DeviceSink{signal:signal.clone()}.into();
   enumerator.RegisterEndpointNotificationCallback(&device_sink).ok()?;
   let mut v=Self{enumerator,device_sink,signal,endpoint:None,endpoint_sink:None,active:None,_thread:PhantomData};v.reattach();Some(v)
  }}
  pub fn audible(&self)->bool{self.active.as_ref().is_some_and(|s|s.audible.load(Ordering::Acquire))}
  fn detach(&mut self){self.signal.generation.fetch_add(1,Ordering::AcqRel);if let (Some(e),Some(c))=(&self.endpoint,&self.endpoint_sink){unsafe{let _=e.UnregisterControlChangeNotify(c);}}self.endpoint_sink=None;self.endpoint=None;self.active=None;}
  fn attach(&mut self)->WinResult<()> {unsafe{
   let d=self.enumerator.GetDefaultAudioEndpoint(eRender,eConsole)?;
   let e:IAudioEndpointVolume=d.Activate(CLSCTX_ALL,None)?;
   let initial=e.GetMasterVolumeLevelScalar()?.clamp(0.0,1.0);let muted=e.GetMute()?.as_bool();
   let active=Arc::new(EndpointState{last:AtomicU32::new(initial.to_bits()),audible:AtomicBool::new(initial.is_finite()&&!muted&&initial>0.0)});
   let g=self.signal.generation.load(Ordering::Acquire);let callback:IAudioEndpointVolumeCallback=EndpointSink{signal:self.signal.clone(),state:active.clone(),generation:g}.into();
   e.RegisterControlChangeNotify(&callback)?;self.endpoint=Some(e);self.endpoint_sink=Some(callback);self.active=Some(active);Ok(())
  }}
  pub fn reattach(&mut self){let was=self.audible();self.detach();let _=self.attach();if was&&!self.audible(){self.signal.post(MUTE_MESSAGE,0);}}
 }
 impl Drop for Volume{fn drop(&mut self){self.signal.hwnd.store(0,Ordering::Release);self.detach();unsafe{let _=self.enumerator.UnregisterEndpointNotificationCallback(&self.device_sink);}}}
}
#[cfg(windows)] pub use win::{AudioPlayer,Volume,VOLUME_MESSAGE,DEVICE_MESSAGE,MUTE_MESSAGE};
#[cfg(test)] mod tests {use super::*;
 #[test] fn all_original_wavs_are_pcm(){let path=std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("assets/Sounds");let mut n=0;for f in std::fs::read_dir(path).unwrap(){let f=f.unwrap();if f.path().extension().and_then(|x|x.to_str())!=Some("wav"){continue;}let bytes=std::fs::read(f.path()).unwrap();let w=parse_wav(&bytes).unwrap_or_else(||panic!("bad resource {:?}",f.path()));assert!(w.seconds>0.0&&w.data.len()%2==0);assert!(parse_wav(&bytes[..11]).is_none());n+=1;}assert_eq!(n,36);}
 #[test] fn species_coverage(){let mut ids=std::collections::BTreeSet::new();for c in 0..12{let p=pack(c);assert!(!p.up.is_empty()&&!p.down.is_empty());ids.extend(p.up.iter().copied());ids.extend(p.down.iter().copied());ids.insert(p.happy);}assert_eq!(ids,(200..=235).collect());}
 #[test] fn malformed_wave_rejected(){assert!(parse_wav(b"RIFF\xff\xff\xff\xffWAVE").is_none());assert!(parse_wav(b"RIFF\x04\0\0\0WAVE").is_none());}
}
