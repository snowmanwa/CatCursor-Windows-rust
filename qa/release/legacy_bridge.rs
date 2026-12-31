//! Appended solely as a test module in the immutable v1.0.0 source checkout.
use super::*;
use serde_json::Value;

#[test]
fn generic_candidate_actual_bytes() {
    let p = std::path::PathBuf::from(std::env::var_os("CHASEPAW_BRIDGE_FIXTURE_DIR").expect("actual candidate fixture required"));
    let api = std::fs::read(p.join("api.json")).unwrap();
    let manifest_bytes = std::fs::read(p.join("build-manifest.json")).unwrap();
    let manifest: Value = serde_json::from_slice(&manifest_bytes).unwrap();
    let sums = std::fs::read(p.join("SHA256SUMS.txt")).unwrap();
    let tag = format!("v{}",manifest["version"].as_str().unwrap());
    assert!(newer(&tag, env!("CARGO_PKG_VERSION")));
    for arch in [TargetArch::X64,TargetArch::Arm64] {
        let legacy = format!("CatCursor-Rust-{}-Windows-{}.exe",tag,arch.label());
        let display = format!("ChasePaw-{}-Windows-{}.exe",tag,arch.label());
        assert_eq!(asset_name_for(&tag,arch),legacy);
        let x = parse_release_metadata_for(&api,&tag,env!("CARGO_PKG_VERSION"),arch).expect("frozen API parser");
        let y = parse_manifest_for(&manifest_bytes,&sums,&tag,env!("CARGO_PKG_VERSION"),arch).expect("frozen manifest parser");
        assert_eq!((x.tag.as_str(),x.size,x.sha256),(y.tag.as_str(),y.size,y.sha256));
        let raw = std::fs::read(p.join(&legacy)).unwrap();
        assert_eq!(raw,std::fs::read(p.join(&display)).unwrap());
        assert_eq!(raw.len() as u64,x.size);
        let sha:[u8;32]=sha2::Sha256::digest(&raw).into();
        assert_eq!(sha,x.sha256);
        let mut rd=std::io::Cursor::new(&raw);
        assert!(verify_pe_for(&mut rd,raw.len() as u64,arch.machine()));
        let mut bad=manifest.clone();
        bad["architectures"][arch.label()]["exe"]["name"]=serde_json::json!(display);
        assert!(parse_manifest_for(&serde_json::to_vec(&bad).unwrap(),&sums,&tag,env!("CARGO_PKG_VERSION"),arch).is_err());
        println!("FROZEN_UPDATER_OK {} {} {} {:?}",tag,arch.label(),x.size,sha);
    }
    println!("CANDIDATE_BYTES_AND_METADATA_VERIFIED (synthetic API envelope; no public release)");
}
