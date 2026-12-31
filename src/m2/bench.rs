//! Official spec-v1.0 eval-pack benchmark. Inputs are selected exactly as the
//! reference benchmark (pin: 583fa37); the adapter supplies independent Rust
//! evaluation. No fixture responses, rendering, process spawn, or disk I/O in
//! the measured loop. The working-set metric matches the reference on Windows.
use super::pack::{Clip, Pack, Skin};
use serde_json::{json, Value};
use std::time::Instant;

const ENGINE: &str = "catcursor-rust-m2";
const VERSION: &str = "0.8.0-m2.1";
const CLIPS: [&str; 4] = ["clip.idle", "clip.walk", "clip.run", "clip.sit"];

fn valid_iterations(v: Option<&Value>, default: usize) -> usize {
    // Mirror the reference positive numeric/default behavior, safely bounded
    // before the float-to-integer conversion.
    match v.and_then(Value::as_f64) {
        Some(n) if n.is_finite() && n > 0.0 => n.floor().clamp(1.0,500.0) as usize,
        _ => default,
    }
}

fn clip<'a>(pack: &'a Pack, skin: &Skin, id: &str) -> Option<&'a Clip> {
    let clips = pack.clips.get(skin.clip_start..skin.clip_start.checked_add(skin.clip_count)?)?;
    clips.iter().find(|c| pack.contracts.get(c.contract_index).is_some_and(|k| k.id == id))
        .or_else(|| clips.iter().find(|c| c.id == id))
}

fn request_for(pack: &Pack, skins: &[&Skin], i: usize) -> Result<Value,String> {
    let skin = skins[i % skins.len()];
    let mut id = CLIPS[(i / skins.len()) % CLIPS.len()];
    let c = match clip(pack,skin,id) {
        Some(c) => c,
        None => {
            let c = pack.clips.get(skin.clip_start).ok_or("empty bench skin")?;
            id = &pack.contracts.get(c.contract_index).ok_or("invalid bench contract")?.id;
            c
        }
    };
    let frame = (i * 7) % c.frame_count.max(1);
    Ok(json!({"skinKey":skin.key, "clipId":id,"yawIndex":0,"direction":1,"frame":frame}))
}

#[cfg(windows)]
fn resident_mib() -> Result<f64,String> {
    // PROCESS_MEMORY_COUNTERS: workingSetSize, not private commitment.
    #[repr(C)]
    struct Counters {
        cb: u32, page_fault_count:u32, peak_working_set_size:usize, working_set_size:usize,
        quota_peak_paged_pool_usage:usize, quota_paged_pool_usage:usize,
        quota_peak_non_paged_pool_usage:usize, quota_non_paged_pool_usage:usize,
        pagefile_usage:usize, peak_pagefile_usage:usize,
    }
    #[link(name="kernel32")]
    extern "system" {
        fn GetCurrentProcess() -> *mut std::ffi::c_void;
        fn K32GetProcessMemoryInfo(process:*mut std::ffi::c_void, counters:*mut Counters, size:u32) -> i32;
    }
    // SAFETY: plain integer C layout, all fields initialized. The pseudo-handle
    // is valid in this process and needs no CloseHandle.
    let mut counters = Counters {
        cb:std::mem::size_of::<Counters>() as u32, page_fault_count:0,
        peak_working_set_size:0, working_set_size:0, quota_peak_paged_pool_usage:0,
        quota_paged_pool_usage:0, quota_peak_non_paged_pool_usage:0,
        quota_non_paged_pool_usage:0, pagefile_usage:0, peak_pagefile_usage:0,
    };
    let size=counters.cb;
    if unsafe { K32GetProcessMemoryInfo(GetCurrentProcess(), &mut counters,size) } == 0 {
        return Err(format!("working-set measurement failed: {}",std::io::Error::last_os_error()));
    }
    Ok(counters.working_set_size as f64 / (1024.0*1024.0))
}

#[cfg(target_os="linux")]
fn resident_mib() -> Result<f64,String> {
    let status=std::fs::read_to_string("/proc/self/status").map_err(|e|format!("memory measurement failed: {e}"))?;
    let kb=status.lines().find_map(|l|l.strip_prefix("VmRSS:"))
        .and_then(|l| l.split_whitespace().next()).and_then(|v|v.parse::<u64>().ok())
        .ok_or("VmRSS unavailable")?;
    Ok(kb as f64 / 1024.0)
}

#[cfg(not(any(windows,target_os="linux")))]
fn resident_mib() -> Result<f64,String> {
    Err("working-set measurement is not implemented on this platform".into())
}

fn one_workload(
    pack: &Pack, skins: &[&Skin], iterations:usize,
    eval: &mut impl FnMut(&Value) -> Result<(),String>
) -> Result<Value,String> {
    let first=Instant::now();
    let req=request_for(pack,skins,0)?;
    eval(&req)?;
    let first_frame=first.elapsed().as_secs_f64()*1000.0;
    let mut samples=Vec::with_capacity(iterations);
    let wall_start=Instant::now();
    let mut total=0.0;
    for i in 0..iterations {
        let start=Instant::now();
        let req=request_for(pack,skins,i)?;
        eval(&req)?;
        let ms=start.elapsed().as_secs_f64()*1000.0;
        total+=ms;
        samples.push(ms);
    }
    let wall=wall_start.elapsed().as_secs_f64()*1000.0;
    samples.sort_by(f64::total_cmp);
    let percentile=|p:f64| samples[(p*(samples.len()-1) as f64) as usize];
    let p50=percentile(0.50);
    let p95=percentile(0.95);
    if p50 == 0.0 || wall == 0.0 {
        return Err("insufficient timer resolution for a valid benchmark".into());
    }
    Ok(json!({
        "firstFrameMs":first_frame,
        "singleFrameMsP50":p50,
        "singleFrameMsP95":p95,
        // Reference convention: elapsed eval section / loop wall time, not
        // actual process CPU % and not a desktop rendering rate.
        "steadyCpuPercent":(100.0*total/wall).min(100.0),
        "fps":1000.0/p50,
        "memoryMiB":resident_mib()?,
        // Reference convention: p95 proxy under rotating skin/clip workload.
        "skinSwitchMs":p95,
        "evalTotalMs":total
    }))
}

/// Runs the reference workload once (cold first frame + sampled iterations).
/// The callback must evaluate all requested fields, not merely retrieve frames.
pub fn run(pack:&Pack, request:&Value, mut eval:impl FnMut(&Value)->Result<(),String>) -> Result<Value,String> {
    let skins:Vec<_>=pack.skins.iter().filter(|s| clip(pack,s,"clip.idle").is_some()).collect();
    if skins.is_empty() { return Err("pack has no benchable skins".into()); }
    let iterations=valid_iterations(request.get("iterations"),24);
    let mut workload_iterations=iterations;
    // Protocol v1 permits workload names or objects. Our only implemented
    // benchmark is the upstream's eval-pack; reject unknown or conflicting
    // workloads instead of silently relabeling measurements.
    if let Some(w)=request.get("workloads") {
        let list=w.as_array().ok_or("workloads must be an array")?;
        if list.len()>1 {return Err("only eval-pack workload is supported".into());}
        if let Some(entry)=list.first() {
            let name=entry.as_str().or_else(||entry.get("name").and_then(Value::as_str));
            if name!=Some("eval-pack") {return Err("unsupported bench workload".into());}
            workload_iterations=valid_iterations(entry.get("iterations"),iterations);
        }
    }
    let metrics=one_workload(pack,&skins,workload_iterations,&mut eval)?;
    Ok(json!({
        "engine":{"name":ENGINE,"version":VERSION,"stack":"rust"},
        "packBytes":pack.byte_size,
        "workloads":[{"name":"eval-pack","iterations":workload_iterations,"metrics":metrics.clone()}],
        "summary":metrics
    }))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn schedule_rotates_skin_and_clip_then_falls_back() {
        use super::super::pack::Contract;
        let mk_skin=|key:&str,start,count| Skin{key:key.into(),title:String::new(),rig:String::new(),animal:String::new(),coat:String::new(),owner:String::new(),family:String::new(),hook_family:String::new(),animal_scale:1.0,clip_start:start,clip_count:count,capability_start:0,capability_count:0};
        let mk_clip=|id:&str,contract,count| Clip{id:id.into(),contract_index:contract,frame_start:0,frame_count:count,duration:1.0,looped:true};
        let mk_contract=|id:&str| Contract{id:id.into(),role:String::new(),placement:String::new(),gait_family:String::new(),transition:String::new(),version:1};
        // First skin has idle/walk, second idle only. Contract lookup is
        // preferred to a skin-specific clip ID, as in official reference.
        let pack=Pack{minor:0,skins:vec![mk_skin("black",0,2),mk_skin("orange",2,1)],clips:vec![mk_clip("black.idle",0,13),mk_clip("black.walk",1,9),mk_clip("orange.idle",0,17)],frames:vec![],tails:vec![],contracts:vec![mk_contract("clip.idle"),mk_contract("clip.walk")],capability_refs:vec![],capabilities:vec![],hooks:vec![],specs:None,event_slots:vec![],event_candidates:vec![],warnings:vec![],sha256:String::new(),byte_size:0};
        let skins=pack.skins.iter().collect::<Vec<_>>();
        assert_eq!(request_for(&pack,&skins,0).unwrap(),json!({"skinKey":"black","clipId":"clip.idle","yawIndex":0,"direction":1,"frame":0}));
        assert_eq!(request_for(&pack,&skins,1).unwrap()["frame"],7);
        assert_eq!(request_for(&pack,&skins,2).unwrap()["clipId"],"clip.walk");
        assert_eq!(request_for(&pack,&skins,2).unwrap()["frame"],5);
        assert_eq!(request_for(&pack,&skins,3).unwrap()["clipId"],"clip.idle");
        assert_eq!(request_for(&pack,&skins,3).unwrap()["frame"],4);
        assert_eq!(request_for(&pack,&skins,6).unwrap()["clipId"],"clip.idle");
        let err=run(&pack,&json!({"iterations":1}),|_|Err("eval error".into())).unwrap_err();
        assert_eq!(err,"eval error");
        assert!(run(&pack,&json!({"workloads":["render"]}),|_|Ok(())).is_err());
    }
    #[test]
    fn iterations_are_safe_and_match_reference_defaults(){
        assert_eq!(valid_iterations(None,24),24);
        assert_eq!(valid_iterations(Some(&json!(0)),24),24);
        assert_eq!(valid_iterations(Some(&json!(0.5)),24),1);
        assert_eq!(valid_iterations(Some(&json!(60)),24),60);
        assert_eq!(valid_iterations(Some(&json!(999999999999u64)),24),500);
    }
}
