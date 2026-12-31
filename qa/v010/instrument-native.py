#!/usr/bin/env python3
"""Extend v09 QA spans on a DISPOSABLE source copy. Never release this build."""
import argparse,pathlib,subprocess,sys
p=argparse.ArgumentParser();p.add_argument('root',type=pathlib.Path);p.add_argument('--kind',choices=['candidate','legacy'],default='candidate');p.add_argument('--base-instrument',type=pathlib.Path,default=pathlib.Path(__file__).resolve().parents[1]/'v09'/'instrument-perf.py');a=p.parse_args()
subprocess.run([sys.executable,str(a.base_instrument),str(a.root),a.kind],check=True)
def patch(rel,edits):
 path=a.root/rel;s=path.read_text()
 for before,after,*expect in edits:
  n=expect[0] if expect else 1
  if s.count(before)!=n:raise RuntimeError(f'{rel}: expected {n}, got {s.count(before)}: {before!r}')
  s=s.replace(before,after)
 path.write_text(s,encoding='utf-8',newline='\n')
 print('extended profile',rel,len(edits))
# Thread totals: GetThreadTimes and QueryThreadCycleTime only twice per
# measured thread/window, not per-frame. Spans retain existing QPC wall detail.
thread_helpers=r'''
 #[cfg(feature="qa-perf-probe")] thread_local! {static THREAD_START:Cell<Option<(u64,u64)>>=const{Cell::new(None)};}
 #[cfg(all(feature="qa-perf-probe",windows))]
 fn thread_sample()->Option<(u64,u64)>{
  #[repr(C)] struct Ft{low:u32,high:u32}
  impl Ft{fn value(&self)->u64{(u64::from(self.high)<<32)|u64::from(self.low)}}
  #[link(name="kernel32")] extern "system"{
   fn GetCurrentThread()->*mut std::ffi::c_void;
   fn GetThreadTimes(t:*mut std::ffi::c_void,c:*mut Ft,e:*mut Ft,k:*mut Ft,u:*mut Ft)->i32;
   fn QueryThreadCycleTime(t:*mut std::ffi::c_void,cycles:*mut u64)->i32;
  }
  let(mut c,mut e,mut k,mut u)=(Ft{low:0,high:0},Ft{low:0,high:0},Ft{low:0,high:0},Ft{low:0,high:0});let mut cycles=0;
  unsafe{let t=GetCurrentThread();if GetThreadTimes(t,&mut c,&mut e,&mut k,&mut u)==0||QueryThreadCycleTime(t,&mut cycles)==0{return None}}
  Some((k.value().saturating_add(u.value()),cycles))
 }
 #[cfg(all(feature="qa-perf-probe",not(windows)))] fn thread_sample()->Option<(u64,u64)>{None}
 #[cfg(feature="qa-perf-probe")] pub fn restart(pack_count:usize){ON.with(|s|s.set(false));DATA.with(|m|m.borrow_mut().clear());begin(pack_count);}
 #[cfg(feature="qa-perf-probe")] pub fn cold_dump(generation:u64,kind:&str,coat:u8,scale:f64,expected:usize,pack_count:usize)->Result<(),String>{
  let filename=format!("cold-profile-{generation}-{kind}.txt");let temp=format!("{filename}.tmp");
  let data={let mut buf=Vec::new();use std::io::Write;writeln!(&mut buf,"cold_profile {kind} {generation} {coat} {scale:.17} {expected}").map_err(|e|e.to_string())?;dump(&mut buf,pack_count).map_err(|e|e.to_string())?;buf};
  std::fs::write(&temp,data).map_err(|e|e.to_string())?;std::fs::rename(&temp,&filename).map_err(|e|e.to_string())?;Ok(())
 }
'''
candidate=a.kind=='candidate';pc='crate::m2::embedded::embedded_pack_load_count()' if candidate else '0'
cache=[
 (' #[cfg(feature="qa-perf-probe")] pub fn begin(pack_count:usize){',thread_helpers+'\n #[cfg(feature="qa-perf-probe")] pub fn begin(pack_count:usize){'),
 ('PACK_START.with(|p|p.set(pack_count));','PACK_START.with(|p|p.set(pack_count));THREAD_START.with(|s|s.set(thread_sample()));'),
 ('->std::io::Result<()>{writeln!(out,"probe pack_loads_after_2s','->std::io::Result<()>{match (THREAD_START.with(Cell::get),thread_sample()){(Some((a,b)),Some((c,d)))=>{writeln!(out,"probe thread_cpu_100ns {}",c.saturating_sub(a))?;writeln!(out,"probe thread_cycles {}",d.saturating_sub(b))?;},_=>{writeln!(out,"probe thread_cpu_100ns unavailable")?;writeln!(out,"probe thread_cycles unavailable")?;}}writeln!(out,"probe pack_loads_after_2s'),
 (' let mut a=stage_lock(stage);\n while a.next!=index',' let wait=perf_probe::span("cold.ordered_wait");let mut a=stage_lock(stage);\n while a.next!=index'),
 (' }\n if !active(s,j){return Err("cancelled".into())}\n if let Some(e)=&a.failure',' }\n drop(wait);if !active(s,j){return Err("cancelled".into())}\n if let Some(e)=&a.failure'),
 (' for v in header{write_u32(&mut a.file,v)?}a.file.write_all(data).map_err(ioerr)?;',' {let _s=perf_probe::span("cold.write");for v in header{write_u32(&mut a.file,v)?}a.file.write_all(data).map_err(ioerr)?;}'),
 ('fn render_worker(s:&Shared,j:Job,stage:&OrderedStage,next:&AtomicUsize,ids:&[u32])->Result<(),String>{','fn render_worker(s:&Shared,j:Job,stage:&OrderedStage,next:&AtomicUsize,ids:&[u32])->Result<(),String>{\n #[cfg(feature="qa-perf-probe")] perf_probe::restart('+pc+');'),
 (' let mut session=render::RenderSession::new()?;\n while active(s,j)',' let mut session={let _s=perf_probe::span("cold.session_create");render::RenderSession::new()?};\n while active(s,j)'),
 ('  let frame=session.render(id,j.target.value())?;\n  let data=encode(&frame)?;','  let frame={let _s=perf_probe::span("cold.render.inclusive");session.render(id,j.target.value())?};\n  perf_probe::count("cold.frames",1);perf_probe::count("cold.crop_pixels",u64::from(frame.width)*u64::from(frame.height));\n  let data={let _s=perf_probe::span("cold.png_encode");encode(&frame)?};perf_probe::count("cold.png_bytes",data.len() as u64);'),
 ('  let done=append_ordered(s,j,stage,i,header,&data)?;','  let done={let _s=perf_probe::span("cold.append.inclusive");append_ordered(s,j,stage,i,header,&data)?};'),
 (' }\n Ok(())\n}\nfn bake(s:&Shared,j:Job,dir:&Path)->Result<Disk,String>{',' }\n {let _s=perf_probe::span("cold.session_drop");drop(session);}\n #[cfg(feature="qa-perf-probe")] {let th=thread::current();perf_probe::cold_dump(j.generation,th.name().unwrap_or("worker"),j.target.coat,j.target.value(),ids.len(),'+pc+')?;}\n Ok(())\n}\nfn bake(s:&Shared,j:Job,dir:&Path)->Result<Disk,String>{\n #[cfg(feature="qa-perf-probe")] perf_probe::restart('+pc+');'),
 (' if let Ok(d)=inspect(&path,j.target){return Ok(d)}\n let ids=',' if let Ok(d)={let _s=perf_probe::span("cold.inspect_existing");inspect(&path,j.target)}{return Ok(d)}\n let ids='),
 (' thread::scope(|scope|{\n  let mut workers=Vec::with_capacity(n);',' let group=perf_probe::span("cold.worker_group");thread::scope(|scope|{\n  let mut workers=Vec::with_capacity(n);'),
 ('  for h in workers{if h.join().is_err(){fail_stage(&stage,"bake worker panicked".into())}}\n });','  for h in workers{if h.join().is_err(){fail_stage(&stage,"bake worker panicked".into())}}\n });drop(group);'),
 (' a.file.flush().map_err(ioerr)?;a.file.get_ref().sync_all().map_err(ioerr)?;drop(a);\n let mut d=inspect(&temp,j.target)?;',' {let _s=perf_probe::span("cold.flush_sync");a.file.flush().map_err(ioerr)?;a.file.get_ref().sync_all().map_err(ioerr)?;}drop(a);\n let mut d={let _s=perf_probe::span("cold.inspect_final");inspect(&temp,j.target)?};'),
 (' {let _a=lock(s);if !active(s,j){return Err("cancelled".into())}\n  if path.exists(){',' {let _publish=perf_probe::span("cold.publish.inclusive");let _a=lock(s);if !active(s,j){return Err("cancelled".into())}\n  if path.exists(){'),
 ('  prune(dir,&path);','  {let _s=perf_probe::span("cold.prune");prune(dir,&path);}'),
]
if candidate:
 cache += [(' let pack_guard=crate::m2::embedded::embedded_pack()?;',' let pack_guard={let _s=perf_probe::span("cold.pack_init");crate::m2::embedded::embedded_pack()?};'),
 (' d.path=path;\n if d.reader.is_none(){return inspect(&d.path,j.target)}\n Ok(d)',' d.path=path;\n if d.reader.is_none(){let _s=perf_probe::span("cold.inspect_reopen");d=inspect(&d.path,j.target)?;}\n #[cfg(feature="qa-perf-probe")] perf_probe::cold_dump(j.generation,"coordinator",j.target.coat,j.target.value(),ids.len(),'+pc+')?;\n Ok(d)')]
else:
 cache += [(' d.path=path;Ok(d)',' d.path=path;#[cfg(feature="qa-perf-probe")] perf_probe::cold_dump(j.generation,"coordinator",j.target.coat,j.target.value(),ids.len(),0)?;Ok(d)')]
patch('src/cache.rs',cache)
# Rasterizer command and raster stages. Command words and canvas/crop pixels
# quantify actual workload; retries counted, not silently normalized away.
patch('src/d2d.rs',[
 ('self.renderer=Some(D2dRenderer::new(self.size,self.size)?)','let _s=crate::cache::perf_probe::span("d2d.surface_create");self.renderer=Some(D2dRenderer::new(self.size,self.size)?)'),
 ('sink.reset(origin as f64,origin as f64,k);draw(sink);r.render(sink)?;sink.images.clear();','sink.reset(origin as f64,origin as f64,k);{let _s=crate::cache::perf_probe::span("rig.command.inclusive");draw(sink);}crate::cache::perf_probe::count("rig.command_words",sink.buf.len() as u64);crate::cache::perf_probe::count("d2d.canvas_pixels",(self.size as u64)*(self.size as u64));{let _s=crate::cache::perf_probe::span("d2d.render");r.render(sink)?;}sink.images.clear();'),
 ('let(mut x0,mut y0,mut x1,mut y1)=(w,h,-1,-1);for y in 0..h','let crop_scan=crate::cache::perf_probe::span("d2d.crop_scan");let(mut x0,mut y0,mut x1,mut y1)=(w,h,-1,-1);for y in 0..h'),
 ('if x1<x0{return Frame::from_pixels','drop(crop_scan);if x1<x0{return Frame::from_pixels'),
 ('self.size+=64;continue}let cw=','crate::cache::perf_probe::count("d2d.canvas_retry",1);self.size+=64;continue}let cw='),
 ('let mut crop=Vec::with_capacity((cw*ch*4)as usize);','let _copy=crate::cache::perf_probe::span("d2d.crop_copy");let mut crop=Vec::with_capacity((cw*ch*4)as usize);')
])
if candidate:
 # v0.9 baseline dispatches the frozen reader/evaluator. v0.9.1 candidate
 # prepares a typed catalog/index and reuses scratch. Measure the actual
 # selected path, never the compatibility evaluator alone.
 prepared='prepared:Option<eval::PreparedProduction>' in (a.root/'src/rig_render.rs').read_text()
 common_rig=[
  ('  let sample=eval::production_smoothed_from_index(target_id,&self.capabilities,channels)?;','  let sample={let _s=crate::cache::perf_probe::span("eval.smoothed.inclusive");eval::production_smoothed_from_index(target_id,&self.capabilities,channels)?};'),
  ('self.engine.draw(sink,q,k);','{let _s=crate::cache::perf_probe::span("rig.engine_draw");self.engine.draw(sink,q,k);}'),
  ('self.engine.draw(sink,sample.raw_pose,k);','{let _s=crate::cache::perf_probe::span("rig.engine_draw");self.engine.draw(sink,sample.raw_pose,k);}',2)]
 if prepared:
  common_rig += [
   ('  let pack=self.asset()?;\n  if self.prepared.as_ref().is_none_or(|p|!p.matches(&pack,&self.capabilities)){self.prepared=Some(eval::PreparedProduction::new(Arc::clone(&pack),&self.capabilities)?);}', '  let pack={let _s=crate::cache::perf_probe::span("asset.acquire");self.asset()?};\n  if self.prepared.as_ref().is_none_or(|p|!p.matches(&pack,&self.capabilities)){let _s=crate::cache::perf_probe::span("eval.prepared_build");self.prepared=Some(eval::PreparedProduction::new(Arc::clone(&pack),&self.capabilities)?);}'),
   ('  let sample=self.prepared.as_mut().expect("prepared initialized").frame(id)?;','  let sample={let _s=crate::cache::perf_probe::span("eval.production.inclusive");self.prepared.as_mut().expect("prepared initialized").frame(id)?};')]
 else:
  common_rig += [('  let pack=self.asset()?;\n  let sample=eval::production_frame(&pack,id,&self.capabilities)?;','  let pack={let _s=crate::cache::perf_probe::span("asset.acquire");self.asset()?};\n  let sample={let _s=crate::cache::perf_probe::span("eval.production.inclusive");eval::production_frame(&pack,id,&self.capabilities)?};')]
 patch('src/rig_render.rs',common_rig)
 common_eval=[
  ('    let f=clip_index::frame_for_id(pack,id)?;','    let f={let _s=crate::cache::perf_probe::span("eval.frame_lookup");clip_index::frame_for_id(pack,id)?};',1),
  ('    let programs=hooks_for(pack,f.skin);','    let programs={let _s=crate::cache::perf_probe::span("eval.hook_lookup");hooks_for(pack,f.skin)};'),
  ('    let x=build_frame_eval(pack,f.skin,f.frame,yaw_index,direction,frame_no,override_pose,geometry_required(&programs))?;','    let x={let _s=crate::cache::perf_probe::span("eval.pose_spec_geometry");build_frame_eval(pack,f.skin,f.frame,yaw_index,direction,frame_no,override_pose,geometry_required(&programs))?};'),
  ('    let (active_capabilities,skipped_capabilities)=production_effects(pack,&x,capabilities,&programs)?;','    let (active_capabilities,skipped_capabilities)={let _s=crate::cache::perf_probe::span("eval.ccir_effects");production_effects(pack,&x,capabilities,&programs)?};'),
  ('        let mut pose=pose::make_frame_pose(f.meta.key,frame_no as u32,f.meta.count,yaw,Some(style));','        let _s=crate::cache::perf_probe::span("eval.classic_aux_pose");let mut pose=pose::make_frame_pose(f.meta.key,frame_no as u32,f.meta.count,yaw,Some(style));')]
 if prepared:
  common_eval += [
   ('        let f=self.index.frame_for_id(id)?;', '        let f={let _s=crate::cache::perf_probe::span("eval.frame_lookup");self.index.frame_for_id(id)?};'),
   ('        let binding=self.skins.get(coat as usize).ok_or("invalid bound skin")?;', '        let pose_span=crate::cache::perf_probe::span("eval.pose_spec_geometry");let binding=self.skins.get(coat as usize).ok_or("invalid bound skin")?;'),
   ('        let inputs=typed_inputs(&binding.palette,&binding.dimensions,&skeleton,&raw_pose);','        drop(pose_span);let _ccir=crate::cache::perf_probe::span("eval.ccir_effects");let inputs=typed_inputs(&binding.palette,&binding.dimensions,&skeleton,&raw_pose);')]
 patch('src/m2/eval.rs',common_eval)
else:
 patch('src/rig_render.rs',[
  ('  let q=Self::legacy_pose(kind,coat,local)?;','  let q={let _s=crate::cache::perf_probe::span("eval.legacy_pose");Self::legacy_pose(kind,coat,local)?};',2),
  ('self.engine.draw(sink,q,k);','{let _s=crate::cache::perf_probe::span("rig.engine_draw");self.engine.draw(sink,q,k);}',3)])
