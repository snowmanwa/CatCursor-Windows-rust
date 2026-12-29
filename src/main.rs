#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]
mod config;
mod input;
mod pump;
mod gesture;
mod motion;
mod render;
mod cache;
mod cursor_art;
mod audio_native;
#[cfg(windows)] mod pet;
#[cfg(windows)] mod host;
#[cfg(windows)] mod cursor;
#[cfg(windows)] mod app;
#[cfg(windows)] mod settings_ui;
#[cfg(windows)] fn main(){std::process::exit(app::entry())}
#[cfg(not(windows))] fn main(){eprintln!("CatCursorRust is a native Windows program. The Linux build is for pure logic tests only.");}
