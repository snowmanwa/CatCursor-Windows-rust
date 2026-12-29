# CatCursor · Native Windows Edition (CatCursor-Windows)

**English** · [简体中文](README.md)

A lightweight Windows desktop cursor companion: twelve cats and small animals live in the system tray, follow your mouse, paw at the pointer on click, roll on scroll, push a yarn ball while you drag, and react to the system volume.

This is an independent Windows-native edition that contains only Windows code. It continues the Windows implementation from the upstream [SpaceX-Vision/CatCursor](https://github.com/SpaceX-Vision/CatCursor) project and is distributed under the [MIT License](LICENSE).

![Twelve skins: Black Cat, Orange Cat, Calico Cat, Golden Shaded Cat, Panda Cat, Maodie, Brown Dog, Pug, Dachshund, Golden Retriever, Golden Hamster and Gray Rabbit](Assets/skins-preview.png)

## Contents

- [Features](#features)
- [Download and install](#download-and-install)
- [Usage](#usage)
- [How it works and privacy](#how-it-works-and-privacy)
- [Build from source](#build-from-source)
- [Repository layout](#repository-layout)
- [License](#license)

## Features

- **Native and lightweight**: C++ and Win32; only the layered windows for the animal, yarn ball and laser dot are updated. No WebView2, .NET or Node.js runtime is required. Animal animation is computed by the built-in C++ Direct2D vector renderer; the package ships no pre-baked animation frames, bitmap assets or JS engine.
- **Twelve animated animals**: Black Cat, Orange Cat, Calico Cat, Golden Shaded Cat, Panda Cat, Maodie, Brown Dog, Pug, Dachshund, Golden Retriever, Golden Hamster and Gray Rabbit, in small, medium and large sizes. The Golden Retriever model comes from upstream `animals.js`; the other animals keep local detailing. All of them are ported hook-by-hook from the JS rig, animation curves and coat hooks and verified with frame-by-frame golden regression tests.
- **Local baking mode (low CPU)**: real-time C++ vector rendering is the default, with rendered frames kept in an in-memory LRU cache. When **Use Local Baked Frames (Low CPU)** is enabled in Settings or the tray menu, the app bakes all 1,698 frames of the current animal and size (including the yarn ball) on this PC in the background as lossless PNGs under `%LOCALAPPDATA%\CatCursor\frame-cache\`, then plays those local frames directly. On the reference machine with the default medium size, real-time rendering used about 41% of one core at 44 FPS; baked playback used about 7% of one core at 58 FPS, reducing private memory from about 65 MiB to 22 MiB (results vary by machine and size). Bake progress is shown at the bottom of the Settings window and in the tray tooltip; the app remains usable while baking (unfinished frames fall back to real-time rendering). Baked animal/size combinations are reused after switching or restarting; at most 8 cache files (about 160 MB) are kept and the oldest caches are removed when the limit is exceeded or the exe is updated.
- **Animal sounds and volume interaction**: parity with the macOS edition — changing the system volume makes the animal peek and make one sound (different sounds for volume up/down), a gentle shake spins with a purr or pant loop, and muting stops the sound. Clicking, scrolling, dragging and fast shakes animate silently. Sounds use embedded WAV data and local XAudio2 playback and can be turned off in the tray menu or Settings.
- **Three pointer modes**: Laser Cursor (context-shaped I-beam, resize arrows, move arrows, crosshair, forbidden ring, small fish, etc.), System Pointer, and System Pointer + Laser Dot; switchable in Settings.
- **Chinese and English UI**: the Settings window, tray menu, dropdown options, animal names and hint texts support Simplified Chinese and English. Simplified Chinese is the default; switch instantly from the Language dropdown at the top of Settings and the choice is saved automatically.
- **Update notification**: enabled by default. On startup and every 24 hours, the app checks this repository's latest published GitHub Release (draft/prerelease versions are ignored). If a version newer than the running exe is available, a dialog offers **Open Release Page** or **Remind Me Later**. Nothing is downloaded automatically and no local data is uploaded. Turn off **Update Notifications** in Settings to stop all update-check requests.
- **Native Settings window**: right-click the tray icon and choose **Settings…** to adjust language, animal, size, Pet and Yarn Opacity (10%–100%), pointer mode, adaptive pointer shapes, animal sounds, local baked frames, launch at login, update notifications and pause/resume. Changes apply instantly and are saved automatically.
- **Context-shaped laser pointer**: an I-beam beam for text selection, resize arrows for window borders, move arrows, crosshair for precision selection, forbidden ring for unavailable actions, and a minimalist fish for links (mouth tip at the real click point); arrows, busy and help cursors keep the laser dot.
- **Gentle and fast shakes**: a gentle left-right shake triggers a purr spin; a fast shake triggers a faster spin, with a cooldown to avoid accidental triggers.
- **Clears the pointer and title bar**: resting and walking keep roughly one character of clearance from the pointer; the animal and yarn ball avoid title-bar buttons at the top of the screen.
- **Drag with the real pointer**: keep the actual system cursor shape while dragging; the yarn ball sits behind the pointer, follows the Pet and Yarn Opacity setting and flips its tail automatically. The laser dot stays opaque.
- **Two-finger touchpad roll**: reads Windows Precision Touchpad contact reports directly, so rolling works in Chrome, Firefox, WorkBuddy and similar apps.
- **Elevated-window support**: restart as administrator from the tray menu to receive mouse input over Task Manager and other elevated windows.
- **Lock screen and sleep recovery**: restores the pointer and layered windows after unlocking or waking from sleep, and reasserts topmost state if the system clears it.
- **Low-usage sleep and status**: after about 8 seconds without activity the animal stays in a sleeping pose, stops drawing and releases bitmap caches and Direct2D surfaces; moving the pointer or touchpad wakes it. The tray tooltip shows live FPS and the longest frame interval over the last two seconds, or background bake progress when local baking is enabled.
- **Launch at login**: **Launch Silently at Login** (off by default; writes only the current user's registry Run entry).

## Download and install

1. Download `CatCursor-Windows-x64.zip` from [Releases](https://github.com/libook/CatCursor-Windows/releases/latest) (the package is under 4 MB).
2. Exit any older CatCursor instance, unzip the archive and run `CatCursor.exe`; no installer is needed.
3. Requires Windows 10 2004 or newer / Windows 11, x64.

The executable is not code-signed, so Windows may show a security prompt. You can verify the archive in PowerShell with `Get-FileHash .\CatCursor-Windows-x64.zip -Algorithm SHA256` against the SHA-256 on the Release page.

## Usage

- Right-click the tray icon: open **Settings…**, switch UI language, switch among the 12 animals in the **Animal** submenu, choose small/medium/large size and Pet and Yarn Opacity, toggle **Adaptive Pointer Shapes**, **Animal Sounds**, **Use Local Baked Frames (Low CPU)**, **Launch Silently at Login**, **Update Notifications**, **Restart as Administrator**, pause/resume or exit.
- Double-click the tray icon: pause or resume.
- Left/right/middle click: the animal paws at the pointer (silent).
- Scroll the wheel or two-finger scroll on a precision touchpad: the animal rolls (silent).
- Hold and drag the left button: the animal pushes the yarn ball; after release the ball rolls, fades out and is silent.
- Shake the pointer quickly or gently left-right: the animal spins; a gentle shake plays the purr/pant loop, a fast shake is silent.
- Change the system volume: the animal peeks and makes a sound based on volume direction; muting stops the sound.
- The app temporarily replaces common system cursors only in **Laser Cursor** mode. A second process with the same name restores the system cursors if the main process exits or crashes. If both processes are force-killed, run `CatCursor.exe --restore` from the app folder or re-apply the pointer scheme in Mouse Properties.
- Settings are stored in `%LOCALAPPDATA%\CatCursor\preferences.txt`; the first four lines remain compatible with older versions, and appended keys store sounds, opacity, pointer mode, baked mode, update notifications and language. The diagnostic log at `%LOCALAPPDATA%\CatCursor\catcursor.log` records only lifecycle events such as start, exit, lock/unlock and wake; mouse positions are never logged.
- With **Use Local Baked Frames (Low CPU)** enabled, the app bakes 1,698 frames of the current animal and size in the background (1,634 frames across the cat's 16 motion segments plus 64 frames for the yarn ball in both directions) into `%LOCALAPPDATA%\CatCursor\frame-cache\<exe timestamp>\<coat>_<scale×10000>.bin` and `ball_<scale×10000>.bin`. Until baking finishes, new frames fall back to real-time rendering; once complete, the app switches to local baked frames and releases the vector renderer surface. Switching animal or size bakes the new combination in the background; the same combination is reused on the next launch. At most 8 files and about 160 MB are kept; the oldest non-current files are deleted, and program updates invalidate old caches through the exe timestamp.
- Switch to **System Pointer** or **System Pointer and Laser Dot** to restore the system pointer immediately.

## How it works and privacy

The Windows edition uses Win32 layered windows and a C++ Direct2D native vector renderer by default, drawing the animal and yarn ball in real time from the current pose, motion progress and coat without embedded pre-baked bitmaps. With **Use Local Baked Frames (Low CPU)** enabled, it bakes the current animal and size into lossless PNG frames on the local PC and decodes those frames at runtime, greatly reducing CPU usage. Layered windows let pointer events pass through. **Update Notifications** is on by default and can be disabled in Settings; while enabled, the app requests the public GitHub Releases version redirect on startup and every 24 hours (no mouse events, volume data or preferences are sent). When disabled, it makes no update-check requests at all. Apart from that, the app runs offline and processes mouse events locally only; it does not save or upload pointer trajectories and does not modify the system pointer scheme (except temporarily replacing common cursors in Laser Cursor mode and restoring them on exit). Apps with custom-drawn cursors or exclusive full-screen apps may show the original pointer.

Animal sounds are embedded 44.1 kHz mono PCM WAV data played locally through XAudio2. Volume interaction reads only the default output device's volume, mute state and change notifications through Windows Core Audio; it creates no recording stream and never captures, stores or uploads audio, playback content or volume history.

## Build from source

Requires Windows 10/11 x64 and Visual Studio 2022 or newer with **Desktop development with C++** and the Windows SDK. Node.js, npm and third-party packages are not required. From the repository root in PowerShell:

```powershell
.\Windows\build.ps1
```

The build script:

1. Compiles `main.cpp` in `Windows\native` with MSVC (C++ animal models, motion curves, coat hooks and Direct2D renderer are built in), links the resource file and Common Controls, Direct2D, WIC, XAudio2, MMDevice API, WinHTTP and Version API, and produces `dist\native\CatCursor.exe` (version resource from `Windows\native\app.rc`).
2. Packages `dist\CatCursor-Windows-x64.zip` (containing `CatCursor.exe`, `LICENSE`, `README.md` and `README.en.md`) and prints its SHA-256.

If you only change C++ code, run `Windows\native\build.cmd` directly; no pre-generation step is needed.

Verification and performance checks:

```powershell
# Golden-frame regression: compare native rendering with the repo's JS CatRig truth
# (requires Node.js and the npm dependencies under Windows/native; development only)
node Windows\native\rig\tools\golden_regress.cjs --quick

# Measure real-time rendering, local baked playback and idle sleep in turn
.\Windows\native\measure.ps1
```

You can also run `CatCursor.exe --benchmark`, `--benchmark-baked` or `--benchmark-idle`; results are written to `benchmark.txt` in the current directory and these modes never modify system pointers. `--benchmark-baked` reads caches produced by local baking; if the cache for the current exe/size does not exist it falls back to real-time rendering, so run the app once and finish local baking before measuring. See [Windows/native/README.md](Windows/native/README.md) for more implementation details.

### GitHub Actions build and release

The repository includes `.github/workflows/release.yml`, which uses a GitHub-hosted `windows-latest` runner:

- Pushing a `v*` tag (for example `v1.6.0`) runs `Windows\build.ps1`, verifies that the tag matches the `ProductVersion` of `CatCursor.exe`, uploads `CatCursor-Windows-x64.zip`, `CatCursor.exe` and `checksums.txt` as artifacts, and creates a GitHub Release with automatically generated notes.
- Running the `workflow_dispatch` workflow manually builds and uploads the Actions artifact only; it does not create a Release.
- Before publishing a new version, update `FILEVERSION` in `Windows/native/app.rc` to the new version and commit it, then push a tag:

```powershell
git tag v1.6.0
git push origin v1.6.0
```

## Repository layout

- `Windows/native/`: native Windows C++/Win32 sources and resources, including `main.cpp`, real-time renderer bridge `graphics.h`, clip metadata `clips.h`, local bake cache `frame_cache.h`, PNG codec `frame_png.h` and update checker `updates.h`, plus historical baking/checking scripts (not used by the default build).
- `Windows/native/rig/`: C++ native vector renderer and the 12 ported skins, used directly by the desktop app; see [PORTING.md](Windows/native/rig/PORTING.md).
- `Windows/build.ps1`: full build and packaging script.
- `Resources/`: upstream cat and animal rig/animation scripts (`cat.js`, `calico.js`, `golden.js`, `yarn.js`, `animals.js`, etc.) used as porting source and golden-regression truth, plus 36 animal sound WAV files under `Sounds/`.
- `Assets/`: application icon and the 12-skin preview image.
- `tests/calico.html`: calico color check page.

## License

MIT License — see [LICENSE](LICENSE). Copyright (c) 2026 CatCursor contributors.

Based on the Windows implementation of [SpaceX-Vision/CatCursor](https://github.com/SpaceX-Vision/CatCursor), including Windows-related changes from community PRs #13, #14, #20 and #23. The Golden Retriever model (`Resources/animals.js`) and animal sound assets (`Resources/Sounds/`) come from upstream v1.3.0 under the MIT License. The original project and those contributions are likewise MIT-licensed. This independent Windows repository is maintained separately; please report issues here.
