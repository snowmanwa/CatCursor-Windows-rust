//! Standalone Windows diagnostic; copy to examples/memory_phases.rs.
//! Uses the production LiveRig and D2dRenderer, not an atlas or mock.
//! stdout: CSV memory stages. Raw output: 96 concatenated top-down premultiplied BGRA frames.
//! Run each backend in a new process. See memory-phases.md.
#![allow(dead_code, non_snake_case)]
#[path="../src/draw_sink.rs"] mod draw_sink;
#[path="../src/pose.rs"] mod pose;
#[path="../src/rig_engine.rs"] mod rig_engine;
#[path="../src/rig_draw.rs"] mod rig_draw;
#[path="../src/standard_paint.rs"] mod standard_paint;
#[path="../src/animals_gen.rs"] mod animals_gen;
#[path="../src/animal_hooks.rs"] mod animal_hooks;
#[path="../src/species_hooks.rs"] mod species_hooks;
#[path="../src/panda_hooks.rs"] mod panda_hooks;
#[path="../src/dog_exact.rs"] mod dog_exact;
#[path="../src/retriever_exact.rs"] mod retriever_exact;
#[path="../src/small_exact.rs"] mod small_exact;
#[path="../src/clip_index.rs"] mod clip_index;
#[path="../src/yarn_draw.rs"] mod yarn_draw;
#[path="../src/rig_render.rs"] mod rig_render;
#[cfg(windows)] #[path="../src/render.rs"] mod render;
#[cfg(windows)] #[path="../src/d2d.rs"] mod d2d;

#[cfg(not(windows))]
fn main() {
    eprintln!("This diagnostic requires Windows Direct2D.");
    std::process::exit(1);
}

#[cfg(windows)]
mod win {
    use super::*;
    use std::{ffi::c_void, fs::File, io::{self, Write}, time::{Duration, Instant}};
    use windows::Win32::Graphics::Direct2D::{
        D2D1_RENDER_TARGET_TYPE_DEFAULT, D2D1_RENDER_TARGET_TYPE_SOFTWARE,
    };

    const COUNT: usize = 96;
    const MIB: f64 = 1024.0 * 1024.0;

    // PROCESS_MEMORY_COUNTERS_EX as in psapi.h: DWORD, DWORD, nine SIZE_Ts.
    #[repr(C)]
    #[derive(Default)]
    struct Counters {
        cb: u32,
        page_fault_count: u32,
        peak_working_set: usize,
        working_set: usize,
        quota_peak_paged_pool: usize,
        quota_paged_pool: usize,
        quota_peak_non_paged_pool: usize,
        quota_non_paged_pool: usize,
        pagefile_usage: usize,
        peak_pagefile_usage: usize,
        private_usage: usize,
    }
    #[link(name="kernel32")]
    extern "system" {
        fn GetCurrentProcess() -> *mut c_void;
        fn K32GetProcessMemoryInfo(process: *mut c_void, counters: *mut Counters, cb: u32) -> i32;
        fn GetProcessHandleCount(process: *mut c_void, count: *mut u32) -> i32;
    }
    #[link(name="ole32")]
    extern "system" {
        fn CoInitializeEx(reserved: *mut c_void, flags: u32) -> i32;
        fn CoUninitialize();
    }

    struct Com;
    impl Com {
        fn new() -> Result<Self, String> {
            let hr = unsafe { CoInitializeEx(std::ptr::null_mut(), 2) };
            if hr < 0 { return Err(format!("CoInitializeEx failed: {hr:08x}")); }
            Ok(Self)
        }
    }
    impl Drop for Com {
        fn drop(&mut self) { unsafe { CoUninitialize(); } }
    }

    fn snapshot() -> Result<(Counters, u32), String> {
        let mut p = Counters::default();
        p.cb = std::mem::size_of::<Counters>() as u32;
        let (ok, handles) = unsafe {
            let h = GetCurrentProcess();
            let mut handles = 0;
            let ok = K32GetProcessMemoryInfo(h, &mut p, std::mem::size_of::<Counters>() as u32);
            if GetProcessHandleCount(h, &mut handles) == 0 { handles = u32::MAX; }
            (ok, handles)
        };
        if ok == 0 { return Err(io::Error::last_os_error().to_string()); }
        Ok((p, handles))
    }

    fn sample(start: Instant, phase: &str, frames: usize) -> Result<(), String> {
        let (p, h) = snapshot()?;
        println!("{phase},{frames},{:.3},{},{:.3},{},{:.3},{}",
            start.elapsed().as_secs_f64()*1000.0, p.private_usage, p.private_usage as f64/MIB,
            p.working_set, p.working_set as f64/MIB, h);
        io::stdout().flush().map_err(|e|e.to_string())
    }

    #[inline(never)]
    fn make_rig() -> Box<rig_render::LiveRig> { Box::new(rig_render::LiveRig::new()) }

    // Fixed deterministic schedule: all 16 animal clips plus two yarn clips.
    // Each iteration selects a real legal native sprite ID from META, not a fabricated pose.
    // Same schedule, scale and canvas for DEFAULT and SOFTWARE; no backend-dependent branch.
    fn input(i: usize, coat: u8, scale: f64) -> (u32, f64) {
        let kind = (i+1)%clip_index::META.len();
        let round = i/clip_index::META.len();
        let m = clip_index::META[kind];
        let direction = ((round*3+kind) as u32)%m.dirs;
        let frame = if round>=4 { m.count-1 } else { round as u32*(m.count-1)/4 };
        let animal = if kind>=16 { 0 } else { coat };
        let id = ((kind as u32)<<16)|((animal as u32)<<12)|(direction*m.count+frame);
        // In the native Pet, the yarn uses half the animal scale.
        (id, if kind>=16 { scale/2.0 } else { scale })
    }

    fn make_commands(rig: &mut rig_render::LiveRig, id: u32, scale: f64, canvas: i32)
        -> Result<draw_sink::DrawSink, String>
    {
        let (_,_,_,k) = rig_render::LiveRig::draw_params(id, scale)?;
        let mut sink = draw_sink::DrawSink::new();
        let o = (canvas/2) as f64;
        sink.reset(o,o,k);
        rig.commands(id,scale,&mut sink)?;
        Ok(sink)
    }

    fn alpha_bounds(p: &[u8], canvas: usize) -> (i32,i32,u32,u32,bool) {
        let (mut x0,mut y0,mut x1,mut y1)=(canvas,canvas,0usize,0usize);
        for (i,px) in p.chunks_exact(4).enumerate() {
            if px[3]!=0 {
                let (x,y)=(i%canvas,i/canvas);
                x0=x0.min(x); y0=y0.min(y); x1=x1.max(x); y1=y1.max(y);
            }
        }
        if x0==canvas {return (0,0,0,0,false);}
        let border=x0==0||y0==0||x1==canvas-1||y1==canvas-1;
        let o=(canvas/2) as i32;
        (x0 as i32-o,y0 as i32-o,(x1-x0+1) as u32,(y1-y0+1) as u32,border)
    }

    fn emit(renderer: &d2d::D2dRenderer, out: &mut File, manifest: &mut File,
            i: usize, id: u32, scale: f64, sink: &draw_sink::DrawSink,
            command_ms: f64, draw_ms: f64) -> Result<bool,String> {
        let p=renderer.pixels();
        let canvas=renderer.width() as usize;
        if p.len()!=canvas*canvas*4 {return Err("unexpected DIB byte length".into());}
        let (x,y,w,h,border)=alpha_bounds(p,canvas);
        if w==0||h==0 {return Err(format!("blank original frame index={i}, id={id}"));}
        // Write borrowed DIB directly; do not retain all frames in Rust heap.
        out.write_all(p).map_err(|e|e.to_string())?;
        let m=renderer.metrics();
        writeln!(manifest,"{i},{id},{scale:.17},{canvas},{x},{y},{w},{h},{border},{},{},{},{},{:.3},{:.3}",
            sink.buf.len(),sink.images.len(),m.ops,m.segments,command_ms,draw_ms)
            .map_err(|e|e.to_string())?;
        Ok(border)
    }

    fn run_inner(start: Instant) -> Result<(),String> {
        let args:Vec<String>=std::env::args().collect();
        if args.len()<3||args.len()>6 {
            return Err("usage: memory_phases default|software output.bgra [scale=0.39] [coat=0] [canvas=native-initial]".into());
        }
        let target=match args[1].as_str() {
            "default"=>D2D1_RENDER_TARGET_TYPE_DEFAULT,
            "software"=>D2D1_RENDER_TARGET_TYPE_SOFTWARE,
            _=>return Err("backend must be default or software".into()),
        };
        let scale:f64=args.get(3).map_or(Ok(0.39),|v|v.parse()).map_err(|_|"invalid scale")?;
        let coat:u8=args.get(4).map_or(Ok(0),|v|v.parse()).map_err(|_|"invalid coat")?;
        if !scale.is_finite()||scale<=0.0||scale>4.64||coat>=12 {
            return Err("scale must be in (0,4.64], coat in [0,11]".into());
        }
        // Same initial canvas calculation as production Rasterizer. Fixed size here
        // isolates the D2D target; explicit 600 matches the raw600 golden convention.
        let need=(220.0*2.0*1.05*scale).ceil() as i32;
        let native=(((need+63)/64)*64).clamp(192,1024);
        let canvas:i32=args.get(5).map_or(Ok(native),|v|v.parse()).map_err(|_|"invalid canvas")?;
        if !(192..=1280).contains(&canvas)||canvas%2!=0 {return Err("canvas must be even, in [192,1280]".into());}
        eprintln!("backend={}, scale={}, coat={}, canvas={}, frames={COUNT}",args[1],scale,coat,canvas);
        let com=Com::new()?;
        sample(start,"com_initialized",0)?;
        let mut rig=make_rig();
        sample(start,"live_rig_created",0)?;
        let (id,sc)=input(0,coat,scale);
        let t=Instant::now();
        let first=make_commands(&mut rig,id,sc,canvas)?;
        let command_ms=t.elapsed().as_secs_f64()*1000.;
        sample(start,"pure_commands_generated",0)?;

        // The target-type change is the only alternate execution path.
        let mut renderer=d2d::D2dRenderer::new_typed(canvas,canvas,target)?;
        sample(start,"d2d_target_created",0)?;
        let t=Instant::now();
        renderer.render(&first)?;
        let draw_ms=t.elapsed().as_secs_f64()*1000.;
        sample(start,"first_frame_drawn",1)?;

        // Open output only after first target/draw samples, so file bookkeeping
        // cannot be confused with the initial renderer jump.
        let mut out=File::create(&args[2]).map_err(|e|e.to_string())?;
        let mut manifest=File::create(format!("{}.frames.csv",&args[2])).map_err(|e|e.to_string())?;
        writeln!(manifest,"index,sprite_id,scale,canvas,crop_x,crop_y,crop_w,crop_h,touches_border,command_values,images,draw_ops,segments,command_ms,draw_ms").map_err(|e|e.to_string())?;
        let mut borders=emit(&renderer,&mut out,&mut manifest,0,id,sc,&first,command_ms,draw_ms)? as usize;
        drop(first);
        sample(start,"first_commands_dropped",1)?;
        for i in 1..COUNT {
            let (id,sc)=input(i,coat,scale);
            let t=Instant::now();
            let sink=make_commands(&mut rig,id,sc,canvas)?;
            let command_ms=t.elapsed().as_secs_f64()*1000.;
            let t=Instant::now();
            renderer.render(&sink)?;
            let draw_ms=t.elapsed().as_secs_f64()*1000.;
            borders+=emit(&renderer,&mut out,&mut manifest,i,id,sc,&sink,command_ms,draw_ms)? as usize;
            drop(sink);
            if [24,48,72].contains(&(i+1)) {sample(start,"frame_batch",i+1)?;}
        }
        out.flush().map_err(|e|e.to_string())?;
        manifest.flush().map_err(|e|e.to_string())?;
        drop(out); drop(manifest);
        sample(start,"after_96_frames",COUNT)?;

        // Keep LiveRig and COM through the first idle checkpoint to isolate the
        // renderer/device/DIB release from numerical buffers and COM shutdown.
        drop(renderer);
        sample(start,"renderer_dropped",COUNT)?;
        std::thread::sleep(Duration::from_secs(5));
        sample(start,"renderer_dropped_idle_5s",COUNT)?;
        drop(rig);
        sample(start,"live_rig_dropped",COUNT)?;
        drop(com);
        sample(start,"com_uninitialized",COUNT)?;
        eprintln!("border_touch_frames={borders}; exact output bytes={}",COUNT*canvas as usize*canvas as usize*4);
        if borders>0 {
            // Keep the file for memory comparison but fail visual validation:
            // a fixed canvas may clip where production would grow by 64 pixels.
            return Err("at least one frame touched the canvas boundary; rerun with a larger even canvas for complete pixel comparison".into());
        }
        Ok(())
    }

    pub fn run() -> Result<(),String> {
        let start=Instant::now();
        // First observation before parsing args/COM/allocating a LiveRig.
        println!("phase,frames,elapsed_ms,private_bytes,private_mib,working_set_bytes,working_set_mib,handles");
        sample(start,"process_startup",0)?;
        run_inner(start)
    }
}

#[cfg(windows)]
fn main() {
    if let Err(e)=win::run(){eprintln!("memory_phases: {e}");std::process::exit(1);}
}
