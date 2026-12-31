//! Standalone production-resource probe. It runs the same compiled-in loader
//! and weak ownership path as the application, with no sidecar pack/renderer.
#![allow(dead_code)]
#[path = "../src/m2/pack.rs"]
mod pack;
#[path = "../src/m2/embedded.rs"]
mod embedded;

use serde_json::{Value,json};
use std::{sync::Arc,time::Instant};

fn elapsed_ms(start:Instant)->f64{start.elapsed().as_secs_f64()*1000.}
fn memory() -> Value {
    #[cfg(target_os="linux")]
    {
        let status=std::fs::read_to_string("/proc/self/status").unwrap_or_default();
        let smaps=std::fs::read_to_string("/proc/self/smaps_rollup").unwrap_or_default();
        let read=|s:&str,key:&str| s.lines().find_map(|line|{
            line.strip_prefix(key).and_then(|tail|tail.split_whitespace().next()?.parse::<u64>().ok())
        });
        let private_kib=read(&smaps,"Private_Clean:").zip(read(&smaps,"Private_Dirty:")).map(|(a,b)|a+b);
        json!({"rssKiB":read(&status,"VmRSS:"),"rssHighWaterKiB":read(&status,"VmHWM:"),"privateCleanPlusDirtyKiB":private_kib})
    }
    #[cfg(not(target_os="linux"))] { json!({"notMeasured":"Host does not expose Linux /proc memory counters; measure native Windows private memory in production QA."}) }
}

fn main() {
    let before=memory();
    assert!(!embedded::embedded_pack_is_loaded());
    let start=Instant::now();
    embedded::validate_embedded_wrapper().expect("exact immutable wrapper");
    let wrapper_validate_ms=elapsed_ms(start);
    let start=Instant::now();
    let first=embedded::embedded_pack().expect("verified production pack");
    let initial_load_ms=elapsed_ms(start);
    assert_eq!(embedded::embedded_pack_load_count(),1);
    let loaded=memory();
    let start=Instant::now();
    let held=embedded::embedded_pack().unwrap();
    let reuse_ms=elapsed_ms(start);
    assert!(Arc::ptr_eq(&first,&held));
    let counts=json!({"skins":first.skins.len(),"clips":first.clips.len(),"frames":first.frames.len(),"tails":first.tails.len(),"hooks":first.hooks.len(),"capabilities":first.capabilities.len()});
    drop((first,held));
    assert!(!embedded::embedded_pack_is_loaded());
    let dropped=memory();
    let owner_first=std::env::args().any(|arg|arg=="--owner-first");
    let start=Instant::now();
    let owner=if owner_first{Some(embedded::embedded_pack().expect("owner preacquisition"))}else{None};
    let workers=std::thread::scope(|scope|{
        let jobs:Vec<_>=(0..6).map(|_|scope.spawn(embedded::embedded_pack)).collect();
        jobs.into_iter().map(|j|j.join().expect("worker").expect("embedded pack")).collect::<Vec<_>>()
    });
    let six_workers_ms=elapsed_ms(start);
    assert!(workers.iter().all(|p|Arc::ptr_eq(p,&workers[0])));
    assert_eq!(embedded::embedded_pack_load_count(),2);
    let workers_loaded=memory();
    drop((workers,owner));
    assert!(!embedded::embedded_pack_is_loaded());
    let final_memory=memory();
    println!("{}",serde_json::to_string_pretty(&json!({
        "ok":true,
        "upstreamCommit":embedded::UPSTREAM_COMMIT,
        "specCommit":embedded::SPEC_COMMIT,
        "packSha256":embedded::EMBEDDED_PACK_SHA256,
        "wrapperSha256":embedded::EMBEDDED_WRAPPER_SHA256,
        "rawBytes":embedded::EMBEDDED_RAW_BYTES,
        "wrapperBytes":embedded::EMBEDDED_COMPRESSED_BYTES,
        "counts":counts,"wrapperValidateMs":wrapper_validate_ms,
        "freshDecodeMs":initial_load_ms,"sharedAcquireMs":reuse_ms,
        "sixColdWorkerAcquireMs":six_workers_ms,"ownerFirst":owner_first,
        "successfulLoads":embedded::embedded_pack_load_count(),
        "loadedAfterAllRelease":embedded::embedded_pack_is_loaded(),
        "memory":{"before":before,"loaded":loaded,"dropped":dropped,"workersLoaded":workers_loaded,"final":final_memory},
        "environment":std::env::consts::OS
    })).unwrap());
}
