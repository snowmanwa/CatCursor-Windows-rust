//! QA-only Windows phase profiler. Place in examples/memory_audio_phases.rs
//! in an exact v0.4 checkout (audio_native.rs has AudioPlayer::prepare()).
//! Never launches the pet, registers mouse input, modifies system volume,
//! submits an audio buffer, changes cursor settings, or contacts the network.
#![allow(dead_code)]
#[cfg(all(windows, not(test)))]
#[path = "../src/audio_native.rs"]
mod audio_native;

#[cfg(all(windows, not(test)))]
mod win {
    use super::audio_native::{AudioPlayer, Volume};
    use std::{ffi::c_void, io::{self, Write}, ptr::{null, null_mut}, time::{Duration, Instant}};
    use windows::Win32::{
        Media::Audio::{Endpoints::IAudioEndpointVolume, IMMDeviceEnumerator, MMDeviceEnumerator, eRender, eConsole},
        System::Com::{CoCreateInstance, CLSCTX_ALL},
        Foundation::HWND,
        UI::WindowsAndMessaging::{MSG, PeekMessageW, TranslateMessage, DispatchMessageW, PM_REMOVE},
    };

    type H = *mut c_void;
    const MIB: f64 = 1024.0 * 1024.0;
    // psapi.h PROCESS_MEMORY_COUNTERS_EX (DWORD, DWORD, nine SIZE_T fields).
    #[repr(C)]
    #[derive(Default)]
    struct Counters {
        cb: u32,
        faults: u32,
        peak_working_set: usize,
        working_set: usize,
        quota_peak_paged: usize,
        quota_paged: usize,
        quota_peak_nonpaged: usize,
        quota_nonpaged: usize,
        pagefile_usage: usize,
        peak_pagefile_usage: usize,
        private_usage: usize,
    }
    #[link(name = "kernel32")]
    extern "system" {
        fn GetCurrentProcess() -> H;
        fn K32GetProcessMemoryInfo(process: H, counters: *mut Counters, cb: u32) -> i32;
        fn GetProcessHandleCount(process: H, count: *mut u32) -> i32;
        fn GetModuleHandleW(name: *const u16) -> H;
    }
    #[link(name = "ole32")]
    extern "system" {
        fn CoInitializeEx(reserved: H, flags: u32) -> i32;
        fn CoUninitialize();
    }
    #[link(name = "user32")]
    extern "system" {
        fn CreateWindowExW(ex: u32, class: *const u16, name: *const u16, style: u32,
            x: i32, y: i32, w: i32, h: i32, parent: H, menu: H, instance: H, data: H) -> H;
        fn DestroyWindow(wnd: H) -> i32;
    }

    struct Com;
    impl Com {
        fn new() -> Result<Self, String> {
            let hr = unsafe { CoInitializeEx(null_mut(), 2) }; // COINIT_APARTMENTTHREADED
            if hr < 0 { return Err(format!("CoInitializeEx failed 0x{:08X}", hr as u32)); }
            Ok(Self)
        }
    }
    impl Drop for Com { fn drop(&mut self) { unsafe { CoUninitialize(); } } }

    struct MessageWindow(H);
    impl MessageWindow {
        fn new() -> Result<Self, String> {
            // Built-in STATIC window class, message-only parent HWND_MESSAGE.
            // Never show a window or touch the user's current input/focus.
            let class = [83u16, 84, 65, 84, 73, 67, 0];
            let h = unsafe { CreateWindowExW(0, class.as_ptr(), null(), 0,
                0, 0, 0, 0, (-3isize) as H, null_mut(), GetModuleHandleW(null()), null_mut()) };
            if h.is_null() { return Err(format!("message-only STATIC: {}", io::Error::last_os_error())); }
            Ok(Self(h))
        }
    }
    impl Drop for MessageWindow { fn drop(&mut self) { unsafe { DestroyWindow(self.0); } } }

    fn pump() {
        let mut msg = MSG::default();
        for _ in 0..128 {
            if !unsafe { PeekMessageW(&mut msg, HWND::default(), 0, 0, PM_REMOVE) }.as_bool() { break; }
            // The STATIC window discards posted private audio notifications.
            // Crucially we do not dispatch application actions or play sounds.
            unsafe { let _ = TranslateMessage(&msg); let _ = DispatchMessageW(&msg); }
        }
    }
    fn pump_wait(duration: Duration) {
        let end = Instant::now() + duration;
        loop {
            pump();
            let left = end.saturating_duration_since(Instant::now());
            if left.is_zero() { break; }
            std::thread::sleep(left.min(Duration::from_millis(20)));
        }
        pump();
    }
    fn fmt_bool(v: Option<bool>) -> &'static str {
        match v { Some(true) => "true", Some(false) => "false", None => "unknown" }
    }

    // Independent read-only probe of the same default endpoint as Volume::new.
    // Volume::new Some() means an enumerator, NOT necessarily an attached
    // audible endpoint. Run this AFTER the monitor-created checkpoint and let
    // all temporary COM interfaces drop before the next measured checkpoint.
    // Never print a device ID or the current volume scalar.
    #[derive(Default)]
    struct EndpointProbe { found: Option<bool>, controls: Option<bool>, audible: Option<bool>, hr: Option<u32> }
    fn probe_endpoint() -> EndpointProbe {
        let mut p = EndpointProbe::default();
        unsafe {
            let e: IMMDeviceEnumerator = match CoCreateInstance(&MMDeviceEnumerator,
                None::<&windows::core::IUnknown>, CLSCTX_ALL) {
                Ok(e) => e,
                Err(e) => { p.hr = Some(e.code().0 as u32); return p; }
            };
            let d = match e.GetDefaultAudioEndpoint(eRender, eConsole) {
                Ok(d) => { p.found = Some(true); d },
                Err(e) => { p.found = Some(false); p.hr = Some(e.code().0 as u32); return p; }
            };
            let a: IAudioEndpointVolume = match d.Activate(CLSCTX_ALL, None) {
                Ok(a) => a,
                Err(e) => { p.controls = Some(false); p.hr = Some(e.code().0 as u32); return p; }
            };
            match (a.GetMasterVolumeLevelScalar(), a.GetMute()) {
                (Ok(v), Ok(mute)) if v.is_finite() => { p.controls = Some(true); p.audible = Some(!mute.as_bool() && v > 0.0); }
                (Err(e), _) | (_, Err(e)) => { p.controls = Some(false); p.hr = Some(e.code().0 as u32); }
                _ => { p.controls = Some(false); }
            }
        }
        p
    }

    #[derive(Default)]
    struct Status {
        monitor_created: Option<bool>,
        monitor_audible: Option<bool>,
        endpoint: EndpointProbe,
        mixer_prepare_ok: Option<bool>,
        mixer_alive: Option<bool>,
    }
    fn sample(start: Instant, phase: &str, operation: Option<Instant>, state: &Status) -> Result<(), String> {
        let mut m = Counters::default();
        let cb = std::mem::size_of::<Counters>() as u32;
        m.cb = cb;
        let mut handles = 0u32;
        let ok = unsafe {
            let p = GetCurrentProcess();
            let ok = K32GetProcessMemoryInfo(p, &mut m, cb);
            if GetProcessHandleCount(p, &mut handles) == 0 { handles = u32::MAX; }
            ok
        };
        if ok == 0 { return Err(format!("K32GetProcessMemoryInfo: {}", io::Error::last_os_error())); }
        // GetModuleHandleW does not take a module reference.
        let xaudio = [120u16,97,117,100,105,111,50,95,57,46,100,108,108,0];
        let dll_present = !unsafe { GetModuleHandleW(xaudio.as_ptr()) }.is_null();
        let op_ms = operation.map(|t| format!("{:.3}", t.elapsed().as_secs_f64() * 1000.0)).unwrap_or_default();
        let hr = state.endpoint.hr.map(|h| format!("0x{h:08X}")).unwrap_or_default();
        println!("{phase},{:.3},{op_ms},{},{:.3},{},{:.3},{},{},{},{},{},{},{},{},{},{},{}",
            start.elapsed().as_secs_f64()*1000.0,
            m.private_usage, m.private_usage as f64/MIB,
            m.working_set, m.working_set as f64/MIB,
            m.pagefile_usage, handles,
            fmt_bool(state.monitor_created), fmt_bool(state.monitor_audible),
            fmt_bool(state.endpoint.found), fmt_bool(state.endpoint.controls),
            fmt_bool(state.endpoint.audible), hr,
            fmt_bool(state.mixer_prepare_ok), fmt_bool(state.mixer_alive), dll_present);
        io::stdout().flush().map_err(|e| e.to_string())
    }

    pub fn run() -> Result<(), String> {
        let start = Instant::now();
        let mut s = Status::default();
        println!("phase,elapsed_ms,operation_ms,private_bytes,private_mib,working_set_bytes,working_set_mib,pagefile_bytes,handles,monitor_created,monitor_audible,endpoint_found,endpoint_controls_readable,endpoint_audible,endpoint_probe_hresult,mixer_prepare_ok,mixer_alive,xaudio2_9_dll_present");
        sample(start, "process_start", None, &s)?;

        let t = Instant::now();
        let com = Com::new()?;
        sample(start, "com_initialized", Some(t), &s)?;

        let t = Instant::now();
        let window = MessageWindow::new()?;
        sample(start, "message_window_created", Some(t), &s)?;

        let t = Instant::now();
        let volume = Volume::new(window.0);
        s.monitor_created = Some(volume.is_some());
        s.monitor_audible = volume.as_ref().map(Volume::audible);
        sample(start, "volume_monitor_created", Some(t), &s)?;

        let t = Instant::now();
        s.endpoint = probe_endpoint(); // read-only, no retained extra COM interfaces
        sample(start, "endpoint_probe_dropped", Some(t), &s)?;

        let t = Instant::now();
        let mut player = AudioPlayer::new();
        s.mixer_alive = Some(false);
        sample(start, "audio_player_created", Some(t), &s)?;

        let t = Instant::now();
        let prepared = player.prepare(); // real v0.4 XAudio mixer, NO audio submission
        s.mixer_prepare_ok = Some(prepared);
        s.mixer_alive = Some(prepared);
        sample(start, "audio_prepare_returned", Some(t), &s)?;
        if !prepared {
            eprintln!("NOTE: mixer unavailable. Do not attribute this run as a successfully opened mixer; inspect endpoint columns and the native audio diagnostic.");
        }

        pump_wait(Duration::from_secs(5));
        s.monitor_audible = volume.as_ref().map(Volume::audible);
        sample(start, "audio_prepared_idle_5s", None, &s)?;

        let t = Instant::now();
        player.reset_device();
        s.mixer_alive = Some(false);
        sample(start, "audio_reset_device", Some(t), &s)?;

        let t = Instant::now();
        drop(player);
        sample(start, "audio_player_dropped", Some(t), &s)?;

        pump_wait(Duration::from_secs(5));
        s.monitor_audible = volume.as_ref().map(Volume::audible);
        sample(start, "audio_dropped_idle_5s_monitor_alive", None, &s)?;

        // Reverse ownership: unregister callbacks while HWND and COM live.
        let t = Instant::now();
        drop(volume);
        pump();
        s.monitor_audible = None;
        sample(start, "volume_monitor_dropped", Some(t), &s)?;

        let t = Instant::now();
        drop(window);
        sample(start, "message_window_destroyed", Some(t), &s)?;

        let t = Instant::now();
        drop(com);
        sample(start, "com_uninitialized", Some(t), &s)?;

        std::thread::sleep(Duration::from_secs(5));
        sample(start, "all_resources_dropped_idle_5s", None, &s)?;
        Ok(())
    }
}
#[cfg(all(windows, not(test)))]
fn main() {
    if let Err(e) = win::run() { eprintln!("{e}"); std::process::exit(1); }
}
#[cfg(all(not(windows), not(test)))]
fn main() { eprintln!("This QA diagnostic requires Windows"); std::process::exit(1); }
#[cfg(test)]
fn main() {}
