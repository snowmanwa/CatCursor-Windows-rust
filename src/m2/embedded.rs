//! Production animal data: the exact upstream v1.9.0 embedded spec-v1.0
//! CCPACK wrapper. The immutable file is compiled into the single executable;
//! neither network access nor a sidecar asset file is required.
//!
//! A mutex serializes first load and all concurrent cold-bake workers share
//! an Arc. Global storage owns only Weak, not Pack: once realtime/bake sessions
//! and the startup validation scope release their Arc, large decoded pools
//! are dropped and hot-cache operation does not retain them.

use super::pack::Pack;
use flate2::{Decompress, FlushDecompress, Status};
use sha2::{Digest, Sha256};
use std::sync::{Arc, Mutex, OnceLock, Weak};

pub const EMBEDDED_PACK_SHA256: &str =
    "ee308dd4f1e6eba407d1772a8059b5c6f21d306ec557a9655b1f90bc3854894f";
pub const PACK_SHA256: &str = EMBEDDED_PACK_SHA256;
pub const EMBEDDED_WRAPPER_SHA256: &str =
    "c8bf41104df309bdfb4b149171354d844dea98170bd482b33d5799cd1ffed51f";
pub const EMBEDDED_COMPRESSED_BYTES: usize = 413_437;
pub const EMBEDDED_RAW_BYTES: usize = 568_496;
pub const UPSTREAM_COMMIT: &str = "1fa709d38b43c91bc812a41a4413201d40fef061";
pub const SPEC_COMMIT: &str = "583fa37d7279e24d60183fed1085a0430729fefe";

// Fixed-size array is an additional build-time length check.
const EMBEDDED_WRAPPER: &[u8; EMBEDDED_COMPRESSED_BYTES] =
    include_bytes!("../../assets/animal-pack/animals.ccpack.deflate");

#[derive(Default)]
struct EmbeddedState {
    weak: Weak<Pack>,
    // Embedded bytes cannot become repaired while this process is running.
    // Fail closed rather than repeatedly retrying corrupt immutable data.
    failure: Option<String>,
    successful_loads: usize,
}

static SHARED: OnceLock<Mutex<EmbeddedState>> = OnceLock::new();
static WRAPPER_VERIFIED: OnceLock<Result<(), String>> = OnceLock::new();

fn verify_wrapper(bytes: &[u8]) -> Result<(), String> {
    if bytes.len() != EMBEDDED_COMPRESSED_BYTES {
        return Err("embedded CCPACK wrapper length does not match build pin".into());
    }
    if format!("{:x}", Sha256::digest(bytes)) != EMBEDDED_WRAPPER_SHA256 {
        return Err("embedded CCPACK wrapper SHA-256 does not match build pin".into());
    }
    Ok(())
}

/// Checks the already compressed immutable asset without inflating any data.
pub fn validate_embedded_wrapper() -> Result<(), String> {
    WRAPPER_VERIFIED
        .get_or_init(|| verify_wrapper(EMBEDDED_WRAPPER))
        .clone()
}

/// Upstream wrapper is [u32 little-endian rawSize][raw RFC1951 DEFLATE].
/// The allocation is bounded by the exact pinned size, not attacker-supplied
/// values. Reject truncated, oversized, and trailing compressed streams.
fn inflate_wrapper(bytes: &[u8]) -> Result<Vec<u8>, String> {
    if bytes.len() < 4 {
        return Err("embedded CCPACK wrapper header is truncated".into());
    }
    let raw_size = u32::from_le_bytes(bytes[..4].try_into().unwrap()) as usize;
    if raw_size != EMBEDDED_RAW_BYTES {
        return Err("embedded CCPACK raw length does not match build pin".into());
    }
    let mut raw = vec![0u8; raw_size + 1];
    let mut decoder = Decompress::new(false);
    let status = decoder
        .decompress(&bytes[4..], &mut raw, FlushDecompress::Finish)
        .map_err(|e| format!("embedded CCPACK inflate failed: {e}"))?;
    if status != Status::StreamEnd
        || decoder.total_out() != raw_size as u64
        || decoder.total_in() != (bytes.len() - 4) as u64
    {
        return Err("embedded CCPACK inflate length/terminator mismatch".into());
    }
    raw.truncate(raw_size);
    Ok(raw)
}

fn load_verified_pack() -> Result<Pack, String> {
    validate_embedded_wrapper()?;
    let raw = inflate_wrapper(EMBEDDED_WRAPPER)?;
    // Full v1 container and CCIR checks (digest, CRC, bounds, semantic refs,
    // decompressed pools, bounded typed program/control flow) are authoritative.
    let pack = Pack::parse(&raw)?;
    if pack.sha256 != EMBEDDED_PACK_SHA256 || pack.byte_size != EMBEDDED_RAW_BYTES {
        return Err("embedded CCPACK SHA-256 or byte size does not match build pin".into());
    }
    Ok(pack)
}

fn acquire(state: &Mutex<EmbeddedState>) -> Result<Arc<Pack>, String> {
    // Keep the mutex held during load to prevent six cold-bake workers from
    // independently inflating/allocating six copies of the same pack.
    let mut state = state.lock().map_err(|_| "embedded pack mutex poisoned".to_string())?;
    if let Some(pack) = state.weak.upgrade() {
        return Ok(pack);
    }
    if let Some(error) = &state.failure {
        return Err(error.clone());
    }
    match load_verified_pack() {
        Ok(pack) => {
            let pack = Arc::new(pack);
            state.weak = Arc::downgrade(&pack);
            state.successful_loads += 1;
            Ok(pack)
        }
        Err(error) => {
            state.failure = Some(error.clone());
            Err(error)
        }
    }
}

/// Acquire the one shared, verified production pack. The caller must retain
/// its Arc for the duration of a realtime render or bake session: repeatedly
/// acquiring and dropping for individual frames can cause needless reloads.
/// Startup initializes the compact scheduler index from one Arc then releases
/// it. No legacy or on-disk fallback is ever selected.
pub fn embedded_pack() -> Result<Arc<Pack>, String> {
    acquire(SHARED.get_or_init(|| Mutex::new(EmbeddedState::default())))
}

/// Read-only diagnostics used by production cache QA. Never loads the pack.
pub fn embedded_pack_is_loaded() -> bool {
    SHARED.get()
        .and_then(|state| state.lock().ok().map(|state| state.weak.strong_count() > 0))
        .unwrap_or(false)
}

pub fn embedded_pack_load_count() -> usize {
    SHARED.get()
        .and_then(|state| state.lock().ok().map(|state| state.successful_loads))
        .unwrap_or(0)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::{Barrier, atomic::{AtomicBool, Ordering}};

    #[test]
    fn exact_pack_and_bounded_wrapper() {
        validate_embedded_wrapper().unwrap();
        let pack = load_verified_pack().unwrap();
        assert_eq!(pack.sha256, EMBEDDED_PACK_SHA256);
        assert_eq!(pack.byte_size, EMBEDDED_RAW_BYTES);
        assert_eq!((pack.skins.len(),pack.clips.len(),pack.frames.len(),pack.tails.len(),pack.hooks.len(),pack.capabilities.len()),
                   (15,493,18_258,1_685,45,7));
        let mut tampered=EMBEDDED_WRAPPER.to_vec();
        tampered[4]^=1;
        assert!(verify_wrapper(&tampered).is_err());
        tampered=EMBEDDED_WRAPPER.to_vec();
        tampered[..4].copy_from_slice(&u32::MAX.to_le_bytes());
        assert!(inflate_wrapper(&tampered).is_err());
        assert!(inflate_wrapper(&EMBEDDED_WRAPPER[..EMBEDDED_COMPRESSED_BYTES-1]).is_err());
        tampered=EMBEDDED_WRAPPER.to_vec();
        tampered.push(0);
        assert!(inflate_wrapper(&tampered).is_err());
    }

    #[test]
    fn six_concurrent_cold_workers_share_then_release_and_reload() {
        let state=Arc::new(Mutex::new(EmbeddedState::default()));
        let barrier=Arc::new(Barrier::new(6));
        let all_valid=Arc::new(AtomicBool::new(true));
        let ids=std::thread::scope(|scope| {
            let workers:Vec<_>=(0..6).map(|_| {
                let (state,barrier,all_valid)=(state.clone(),barrier.clone(),all_valid.clone());
                scope.spawn(move || {
                    let pack=acquire(&state).unwrap();
                    if pack.sha256!=EMBEDDED_PACK_SHA256{all_valid.store(false,Ordering::Relaxed);}
                    let id=Arc::as_ptr(&pack) as usize;
                    // All six retain Arc simultaneously, exercising shared cold load.
                    barrier.wait();
                    id
                })
            }).collect();
            workers.into_iter().map(|worker|worker.join().unwrap()).collect::<Vec<_>>()
        });
        assert!(all_valid.load(Ordering::Relaxed));
        assert!(ids.iter().all(|&id|id==ids[0]));
        {
            let state=state.lock().unwrap();
            assert_eq!(state.successful_loads,1);
            assert!(state.weak.upgrade().is_none());
        }
        let next=acquire(&state).unwrap();
        let again=acquire(&state).unwrap();
        assert!(Arc::ptr_eq(&next,&again));
        assert_eq!(state.lock().unwrap().successful_loads,2);
        drop((next,again));
        assert!(state.lock().unwrap().weak.upgrade().is_none());
    }
}
