// Compile only Windows resource data (manifest, icon, dialog, WAV). No C/C++ compiler or linker bridge.
use std::{env, path::PathBuf, process::Command};
fn main() {
    println!("cargo:rerun-if-changed=resources");
    println!("cargo:rerun-if-changed=assets");
    let target=env::var("TARGET").unwrap();
    if !target.contains("windows") { return; }
    let root=PathBuf::from(env::var_os("CARGO_MANIFEST_DIR").unwrap());
    let out=PathBuf::from(env::var_os("OUT_DIR").unwrap());
    let msvc=target.ends_with("msvc");
    let rc=root.join("resources/app.rc");
    let res=out.join(if msvc{"app.res"}else{"app-res.o"});
    let exe=env::var_os("CATCURSOR_RC").or_else(||env::var_os("RC")).unwrap_or_else(||if msvc{"rc.exe".into()}else{"x86_64-w64-mingw32-windres".into()});
    let mut cmd=Command::new(exe);
    cmd.current_dir(&root);
    if msvc {cmd.arg("/nologo").arg("/I").arg(root.join("resources")).arg("/fo").arg(&res).arg(&rc);}
    else {cmd.arg("-I").arg(root.join("resources")).arg("-i").arg(&rc).arg("-O").arg("coff").arg("-o").arg(&res);}
    assert!(cmd.status().expect("run Windows resource compiler").success(),"resource compiler failed");
    println!("cargo:rustc-link-arg={}",res.display());
}
