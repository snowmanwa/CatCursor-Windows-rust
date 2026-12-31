# PawCursor v1.0.0 · rename test candidate

Same independent community Rust port, formerly CatCursor Rust. No release or latest promotion until approved.
- User-visible branding: PawCursor. Existing installed executable, AppId, data paths, cache, mutex, recovery, update protocol, registry identity, and compatibility PE ProductName `CatCursor Rust` are deliberately retained for backward compatibility; FileDescription is PawCursor for Windows.
- New branded standalone/ZIP/Setup names. The two canonical legacy EXE names must be byte-identical aliases and retained for the existing updater, with matching SHA-256 entries and canonical manifest schema. Existing repo remains the trust root. No placeholder release.
- 保留原配置、缓存、安装路径以及更新协议。PE ProductName 兼容旧程序识别，用户可见 FileDescription 改为 PawCursor。正式发布之前仅测试。
- Rendering/asset/audio code untouched. Prior pixel evidence is historical; new physical Windows acceptance and the actual public v1.0 update remain unverified until separately tested.
- Original character/engine credit: [@bitan_builds](https://x.com/bitan_builds), [official CatCursor](https://www.catcursor.space/), upstream MIT contributors.
