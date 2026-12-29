use std::{env, path::PathBuf, process::Command};
fn main(){
 let target=env::var("TARGET").unwrap();
 if !target.contains("windows") { return; }
 let out=PathBuf::from(env::var_os("OUT_DIR").unwrap());
 let root=PathBuf::from(env::var_os("CARGO_MANIFEST_DIR").unwrap());
 let upstream=root.join("upstream/Windows/native");
 let bridge=root.join("native/rust_bridge.cpp");
 println!("cargo:rerun-if-changed={}",bridge.display());
 println!("cargo:rerun-if-changed=native");
 println!("cargo:rerun-if-changed=resources");
 println!("cargo:rerun-if-changed=upstream/Windows/native");
 println!("cargo:rerun-if-changed=upstream/Resources/Sounds");
 println!("cargo:rerun-if-changed=upstream/Assets/AppIcon.ico");
 assert!(bridge.is_file(),"missing native/rust_bridge.cpp");
 let msvc=target.ends_with("msvc");
 let mut b=cc::Build::new();
 b.cpp(true).std("c++17").opt_level(2).include(&upstream).include(root.join("native"))
   .define("UNICODE",None).define("_UNICODE",None).define("_WIN32_WINNT",Some("0x0A00"))
   .file(&bridge).warnings(false);
 if msvc {b.static_crt(true).flag("/EHsc").flag("/utf-8");}
 else {b.cpp_link_stdlib(None).flag("-fexceptions").flag("-DNTDDI_VERSION=0x0A000000");}
 b.compile("catcursor_engine");
 // Native system libraries only. For LLVM-MinGW link libc++ statically via provided compiler's search path.
 if !msvc {println!("cargo:rustc-link-lib=static=c++");println!("cargo:rustc-link-lib=static=c++abi");println!("cargo:rustc-link-lib=static=unwind");}
 for lib in ["user32","gdi32","shell32","ole32","uuid","d2d1","windowscodecs","shcore","advapi32","hid","wtsapi32","comctl32",if msvc{"xaudio2"}else{"xaudio2_9"},"mmdevapi","winhttp","version"] {println!("cargo:rustc-link-lib={lib}");}
 let rc=root.join("resources/app.rc");assert!(rc.is_file(),"missing resources/app.rc");
 let res=out.join(if msvc{"app.res"}else{"app-res.o"});
 let exe=env::var_os("CATCURSOR_RC").or_else(||env::var_os("RC")).unwrap_or_else(||if msvc{"rc.exe".into()}else{"x86_64-w64-mingw32-windres".into()});
 let mut cmd=Command::new(exe);cmd.current_dir(&root);
 if msvc{cmd.arg("/nologo").arg("/fo").arg(&res).arg(&rc);}else{cmd.arg("-I").arg(root.join("resources")).arg("-I").arg(&upstream).arg("-i").arg(&rc).arg("-O").arg("coff").arg("-o").arg(&res);}
 let status=cmd.status().expect("run native resource compiler");assert!(status.success(),"resource compiler failed");
 println!("cargo:rustc-link-arg={}",res.display());
}
