# CatCursor Rust audio parity repair (isolated, unmerged)

## Source and findings
* Official release [v1.6.0](https://github.com/libook/CatCursor-Windows/releases/tag/v1.6.0) (commit `7b6ddb85e858127a4d8c4ff6a757fbfb3f559a1d`), released 29 Dec: release body links to full changelog, not individual sound changes.
* Tagged [sounds.h](https://github.com/libook/CatCursor-Windows/blob/v1.6.0/src/sounds.h), [volume.h](https://github.com/libook/CatCursor-Windows/blob/v1.6.0/src/volume.h), [input.cpp](https://github.com/libook/CatCursor-Windows/blob/v1.6.0/src/input.cpp), [pet.h](https://github.com/libook/CatCursor-Windows/blob/v1.6.0/src/pet.h), [main.cpp](https://github.com/libook/CatCursor-Windows/blob/v1.6.0/src/main.cpp). Original sound assets, up/down packs, 0.7s/0.35s cooldowns, 1.1s meow animation, 0.65 call gain, 0.45 happy gain, 2.6s gentle-shake action, initial endpoint baseline and 0.0001 scalar threshold are present in Rust and retained.
* Original volume events are suppressed during dragging, pause, benchmark and v1.6 full-screen auto-quiet. Click, wheel, drag and rapid shake are intentionally silent. Original quiet mode is a separate integration task.
* Actual differences found: original mixer starts before first interaction; v0.3 lazily initializes and silently drops failed initialization/play attempts. Default-device notification registration and volume getter failures could prevent usable endpoint monitoring for the remainder of the process. Original reattaches on any render role change; v0.3 only eConsole. Existing endpoint-generation validation occurred before posting, not before UI dispatch, allowing outdated queued callback messages to affect the new endpoint. The user's device-specific root cause remains unverified until real machine tests. No arbitrary cooldown changes, added mouse event sounds, or modified WAVs.
* The patch preserves fail-closed sound on unknown mute status (the original has a more permissive fallback if the monitor cannot read initial state). The exact RNG stream of C++ rand versus Rust xorshift is not claimed.

## Patch
`audio-parity.patch` applies to v0.3 release source commit `81bce31bf67d02da57f52e5c0771d92e3ef58015` before unrelated work. Four source files: audio_native.rs, host.rs, pet.rs, app.rs. The main release checkout is unmodified.
* Non-benchmark warmup, bounded native failure recovery, read-only error stage/HRESULT debug diagnostics.
* Independent Core Audio endpoint and default-device registration recovery, low cadence using existing 2s repair loop; callback baseline atomic and first sample silent; stale generation filtered at the real UI entry. Coalesces burst default-render notifications. No system-volume write or microphone stream.
* Merge with other v0.4 changes by guarding audio whenever auto-quiet is active alongside the original pause guard.

## Verification
`python verify_static.py` reproduced `static-qa.log` through exact local git-tag reads and patch preflight:
36/36 original WAV bytes and all PCM formats equal; 12/12 species packs equal; exact thresholds/gains retained; source dispatch and safety assertions, original patch check passed.

On a real Windows Rust/MSVC environment after applying the patch:
```powershell
cargo test audio_native -- --nocapture
```
This includes the actual IAudioEndpointVolumeCallback implementation and hidden Win32 control-window message dispatch, using synthetic scalar data only (no system volume is changed). Pure cooldown/mute/source mapping tests must also pass.

Optional actual native XAudio2 smoke, on machine with an active output:
```powershell
$env:CATCURSOR_NATIVE_AUDIO_TEST="1"
cargo test native_audio_probe -- --nocapture
Remove-Item Env:CATCURSOR_NATIVE_AUDIO_TEST
```
This tests actual resource loads, native mixer creation and source-voice buffer submission at zero gain. It is not an acoustic test.

Real user entry acceptance (manual, with normal app instance and animal sounds on):
1. Select black cat, unmute default playback output. Change system volume up with keyboard 3 times spaced >=0.8s. Observe peeking animation and distinct upward calls.
2. Lower 3 times >=0.4s apart while remaining above zero. Observe quieter downward calls.
3. Repeated quick adjustments should still obey separate cooldowns; adjustment to zero or system mute stops both voices; unmute without scalar change must not force a call.
4. Gentle left-right shake at normal pace when sound on starts purr loop; changing volume during that action stops purr and calls; fast shake, click/wheel/drag remain silent. Pause, change volume: no call. Resume and change again.
5. Change default output (speaker/headphones) and wait for audible output; repeat steps1–2 on new device. Test no output at startup then reconnect output, and Windows sleep/resume. Ensure no startup reconnect call with unchanged scalar.
6. Test full-screen auto-quiet; upon leaving mode, actual future changes produce calls, never queued stale sounds. Repeat one cat, dog, hamster and rabbit; verify with ears. Do not infer physical hearing from buffer-submit return codes.

Current cloud has no Rust toolchain, Windows endpoint or audio output; the Rust tests above were authored, NOT run. Static check passed only. No release or user system pointer/volume change performed.
