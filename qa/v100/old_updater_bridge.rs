//! Independent QA appended as a test-only module to pinned v0.9.5. No production logic changes.
use super::*;
use serde_json::{json,Value};

const TAG:&str="v1.0.0";
const OLD:&str="0.9.5";
fn api_asset(name:&str, size:u64, sha:&str)->Value {
    json!({"name":name,"size":size,"digest":format!("sha256:{sha}"),"state":"uploaded",
      "browser_download_url":format!("https://github.com/snowmanwa/CatCursor-Windows-rust/releases/download/{TAG}/{name}")})
}
fn fixture()->(Value,Value,String) {
    let mut assets=vec![];
    let mut architectures=json!({});
    let mut sums=String::new();
    for (arch,size,hash) in [(TargetArch::X64,5293568u64,"86".repeat(32)),(TargetArch::Arm64,4900352u64,"aa".repeat(32))] {
        // Literal independently known names, not calculated by implementation under test.
        let label=match arch {TargetArch::X64=>"x64",TargetArch::Arm64=>"arm64"};
        let old=format!("CatCursor-Rust-v1.0.0-Windows-{label}.exe");
        let alias=format!("PawCursor-v1.0.0-Windows-{label}.exe");
        assets.push(api_asset(&old,size,&hash));
        assets.push(api_asset(&alias,size,&hash));
        architectures[label]=json!({"pe_machine":if label=="x64"{"0x8664"}else{"0xaa64"},
          "exe":{"name":old,"bytes":size,"sha256":hash},
          "display_exe":{"name":alias,"bytes":size,"sha256":hash}});
        sums.push_str(&format!("{hash}  {old}\n{hash}  {alias}\n"));
    }
    (json!({"tag_name":TAG,"draft":false,"prerelease":false,"body":"PawCursor","assets":assets}),
     json!({"version":"1.0.0","source_commit":"1".repeat(40),"release_commit":"2".repeat(40),"architectures":architectures}),sums)
}
fn api(v:&Value,a:TargetArch)->Result<Asset,String>{parse_release_metadata_for(&serde_json::to_vec(v).unwrap(),TAG,OLD,a)}
fn manifest(v:&Value,s:&str,a:TargetArch)->Result<Asset,String>{parse_manifest_for(&serde_json::to_vec(v).unwrap(),s.as_bytes(),TAG,OLD,a)}
fn architectures()->[TargetArch;2]{[TargetArch::X64,TargetArch::Arm64]}
fn assert_bridge(v:&Value,m:&Value,s:&str) {
    for a in architectures() {
        let label=match a{TargetArch::X64=>"x64",TargetArch::Arm64=>"arm64"};
        let legacy=format!("CatCursor-Rust-v1.0.0-Windows-{label}.exe");
        let alias=format!("PawCursor-v1.0.0-Windows-{label}.exe");
        let x=api(v,a).expect("old API parser must accept");
        let y=manifest(m,s,a).expect("old fallback parser must accept");
        assert_eq!((x.tag,x.size,x.sha256),(y.tag,y.size,y.sha256));
        assert_eq!(asset_name_for(TAG,a),legacy);
        let assets=v["assets"].as_array().unwrap();
        let l=assets.iter().filter(|x|x["name"]==legacy).collect::<Vec<_>>();
        let b=assets.iter().filter(|x|x["name"]==alias).collect::<Vec<_>>();
        assert_eq!(l.len(),1);assert_eq!(b.len(),1);
        assert_eq!(l[0]["size"],b[0]["size"]);assert_eq!(l[0]["digest"],b[0]["digest"]);
        let digest=b[0]["digest"].as_str().unwrap().strip_prefix("sha256:").unwrap();
        assert!(s.lines().any(|x|x==format!("{digest}  {alias}")));
        println!("OLD_BRIDGE arch={label} api_manifest_agree size={} sha256={digest}",x.size);
    }
}
#[test] fn v100_version_and_exact_latest(){
    assert!(newer(TAG,OLD));assert!(crate::updates::is_newer(OLD,TAG));
    assert!(!newer("v0.9.5",OLD));assert!(!newer("v1.0.0", "1.0.0"));
    for bad in ["v1.0.0-beta","v01.0.0","v1.0","v1.0.0/../v2.0.0"] { assert!(!newer(bad,OLD)); }
    let l=crate::updates::release_from_redirect(302,"https://github.com/snowmanwa/CatCursor-Windows-rust/releases/tag/v1.0.0").unwrap();
    assert!(latest_matches(TAG,l.tag()));
    assert!(!latest_matches(TAG,"v1.0.1")); assert!(!latest_matches(TAG,"v0.9.5"));
    assert!(crate::updates::release_from_redirect(302,"https://github.com/snowmanwa/PawCursor/releases/tag/v1.0.0").is_none());
}
#[test] fn v100_dual_names_both_architectures(){
    let(v,m,s)=fixture();assert_bridge(&v,&m,&s);
}
#[test] fn v100_api_rejects_deceptive_assets(){
    let(v,_,_)=fixture();
    for a in architectures(){
      let name=asset_name_for(TAG,a);
      let idx=v["assets"].as_array().unwrap().iter().position(|b|b["name"]==name).unwrap();
      for (field,bad) in [
        ("name",json!(format!("PawCursor-v1.0.0-Windows-{}.exe",a.label()))),
        ("name",json!(format!("CatCursor-Rust-v1.0.0-Windows-{}-Setup.exe",a.label()))),
        ("browser_download_url",json!(format!("https://github.com/snowmanwa/PawCursor/releases/download/{TAG}/{name}"))),
        ("state",json!("new")),("digest",json!("sha256:bad")),("size",json!(511))
      ] {let mut j=v.clone();j["assets"][idx][field]=bad;assert!(api(&j,a).is_err(),"{field}");}
      let mut j=v.clone();let dup=j["assets"][idx].clone();j["assets"].as_array_mut().unwrap().push(dup);assert!(api(&j,a).is_err());
      let mut j=v.clone();j["assets"].as_array_mut().unwrap().retain(|x|x["name"]!=name);assert!(api(&j,a).is_err());
      for field in ["draft","prerelease"]{let mut j=v.clone();j[field]=json!(true);assert!(api(&j,a).is_err());}
    }
}
#[test] fn v100_fallback_rejects_cross_arch_and_corruption(){
    let(_,m,s)=fixture();
    for a in architectures(){
      let label=a.label();let other=if label=="x64"{"arm64"}else{"x64"};
      for (k,val) in [
        ("name",json!(format!("CatCursor-Rust-v1.0.0-Windows-{other}.exe"))),
        ("name",json!(format!("PawCursor-v1.0.0-Windows-{label}.exe"))),
        ("bytes",json!(511)),("sha256",json!("12".repeat(32)))
      ] {let mut j=m.clone();j["architectures"][label]["exe"][k]=val;assert!(manifest(&j,&s,a).is_err());}
      let mut j=m.clone();j["architectures"][label]["pe_machine"]=m["architectures"][other]["pe_machine"].clone();assert!(manifest(&j,&s,a).is_err());
      let canonical=asset_name_for(TAG,a);
      let target=s.lines().find(|l|l.ends_with(&canonical)).unwrap();
      let missing=s.lines().filter(|l|*l!=target).collect::<Vec<_>>().join("\n");
      assert!(manifest(&m,&missing,a).is_err());
      assert!(manifest(&m,&format!("{s}{target}\n"),a).is_err());
      assert!(manifest(&m,&format!("{s}{}\n",target.to_uppercase()),a).is_err());
      let mut j=m.clone();j["source_commit"]=json!("bad");assert!(manifest(&j,&s,a).is_err());
    }
}
#[test] fn v100_dispatch_only_403_429_fallback(){
    let(v,m,s)=fixture();
    let f=||manifest(&m,&s,TARGET_ARCH);
    for code in [403,429]{assert!(resolve_metadata(Ok(ApiReply::Restricted(code)),TAG,OLD,f).is_ok());}
    for code in [404,500,301]{assert!(resolve_metadata(Ok(ApiReply::Restricted(code)),TAG,OLD,||panic!("unexpected fallback")).is_err());}
    assert!(resolve_metadata(Ok(ApiReply::Body(b"bad json".to_vec())),TAG,OLD,||panic!("unexpected fallback")).is_err());
    assert!(resolve_metadata(Ok(ApiReply::Body(serde_json::to_vec(&v).unwrap())),TAG,OLD,||panic!("unexpected fallback")).is_ok());
}
#[test] fn v100_candidate_actual_metadata_if_supplied(){
    let Some(dir)=std::env::var_os("PAWCURSOR_BRIDGE_FIXTURE_DIR") else {println!("CANDIDATE_NOT_SUPPLIED: synthetic fixtures only");return};
    let p=std::path::PathBuf::from(dir);
    let v:Value=serde_json::from_slice(&std::fs::read(p.join("api.json")).unwrap()).unwrap();
    let m:Value=serde_json::from_slice(&std::fs::read(p.join("build-manifest.json")).unwrap()).unwrap();
    let s=std::fs::read_to_string(p.join("SHA256SUMS.txt")).unwrap();
    assert_bridge(&v,&m,&s);
    for a in architectures(){
      let name=format!("CatCursor-Rust-v1.0.0-Windows-{}.exe",a.label());
      let alias=format!("PawCursor-v1.0.0-Windows-{}.exe",a.label());
      let raw=std::fs::read(p.join(&name)).unwrap();
      assert_eq!(raw,std::fs::read(p.join(&alias)).unwrap());
      let asset=api(&v,a).unwrap();assert_eq!(raw.len() as u64,asset.size);
      let actual:[u8;32]=sha2::Sha256::digest(&raw).into();assert_eq!(actual,asset.sha256);
      // PE parser takes explicit arch, even when test runs on other ISA.
      let mut rd=std::io::Cursor::new(&raw);
      assert!(verify_pe_for(&mut rd,raw.len() as u64,a.machine()),"{name}");
    }
    println!("CANDIDATE_BYTES_AND_METADATA_VERIFIED");
}
