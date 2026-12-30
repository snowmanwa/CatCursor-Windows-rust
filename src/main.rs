#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]
mod config;
mod desktop_policy;
mod updates;
mod input;
mod pump;
mod gesture;
mod motion;
mod render;
mod clip_index;
mod draw_sink;
mod pose;
mod animals_gen;
mod rig_engine;
mod rig_render;
mod rig_draw;
mod standard_paint;
mod animal_hooks;
mod species_hooks;
mod panda_hooks;
mod dog_exact;
mod retriever_exact;
mod small_exact;
mod yarn_draw;
#[cfg(windows)] mod d2d;
mod cache;
mod cursor_art;
mod audio_native;
#[cfg(windows)] mod pet;
#[cfg(windows)] mod host;
#[cfg(windows)] mod cursor;
#[cfg(windows)] mod app;
#[cfg(windows)] mod settings_ui;
#[cfg(windows)] mod modern_settings;
#[cfg(windows)] mod settings_preview;
#[cfg(windows)] mod installation;
#[cfg(windows)] fn main(){std::process::exit(app::entry())}
#[cfg(not(windows))] fn main(){eprintln!("CatCursorRust is a native Windows program. The Linux build is for pure logic tests only.");}
