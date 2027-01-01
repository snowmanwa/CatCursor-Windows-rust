//! This module is compiled solely into the immutable official v1.2.0 test
//! checkout, never into the candidate executable. Verify actual legacy
//! parser's before/after rename behavior using the exact candidate package.
use super::*;
use serde_json::Value;

#[test]
fn original_v120_accepts_bridge_before_rename_and_rejects_new_slug_after() {
    let p=std::path::PathBuf::from(std::env::var_os("CHASEPAW_BRIDGE_FIXTURE_DIR").expect("exact candidate fixture"));
    let raw=std::fs::read(p.join("api.json")).unwrap();
    let m:Value=serde_json::from_slice(&raw).unwrap();
    let tag=m["tag_name"].as_str().unwrap();
    assert_eq!(tag,"v1.3.0");
    assert!(newer(tag,env!("CARGO_PKG_VERSION")));
    assert_eq!(env!("CARGO_PKG_VERSION"),"1.2.0");
    let old="snowmanwa/CatCursor-Windows-rust";
    let new="snowmanwa/ChasePaw";
    let before=format!("https://github.com/{old}/releases/tag/{tag}");
    let after=format!("https://github.com/{new}/releases/tag/{tag}");
    let next=format!("https://github.com/{new}/releases/latest");
    assert!(crate::updates::release_from_redirect(302,&before).is_some(), "old direct tag must be supported before rename");
    assert!(crate::updates::release_from_redirect(301,&next).is_none(), "frozen previous binary does not follow intermediate rename redirect");
    assert!(crate::updates::release_from_redirect(302,&after).is_none(), "frozen previous binary does not accept canonical new tag");
    let mut renamed=m.clone();
    for a in renamed["assets"].as_array_mut().unwrap(){
        let url=a["browser_download_url"].as_str().unwrap().to_owned();
        let old_prefix=format!("https://github.com/{old}/releases/download/{tag}/");
        assert!(url.starts_with(&old_prefix));
        a["browser_download_url"]=serde_json::json!(url.replacen(old,new,1));
    }
    let post=serde_json::to_vec(&renamed).unwrap();
    for arch in [TargetArch::X64,TargetArch::Arm64]{
        let a=parse_release_metadata_for(&raw,tag,"1.2.0",arch).expect("old before rename official alias metadata");
        let name=format!("CatCursor-Rust-{tag}-Windows-{}.exe",arch.label());
        let bytes=std::fs::read(p.join(name)).unwrap();
        let sha:[u8;32]=Sha256::digest(&bytes).into();
        assert_eq!(a.size,bytes.len() as u64);
        assert_eq!(a.sha256,sha);
        assert!(parse_release_metadata_for(&post,tag,"1.2.0",arch).is_err(),"old parser must not silently accept a new-slug synthetic metadata envelope");
        println!("FROZEN_V120_RENAME_BOUNDARY {} before:PASS exact candidate SHA/size, after simulated new metadata:REJECT",arch.label());
    }
    println!("Old installed users must update to bridge before rename or manually install it; no true rename or public bridge download in this test.");
}
