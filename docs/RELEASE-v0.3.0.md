## v0.3.0 · 纯 Rust 实时移植（公开预览）

- 原版 12 款动物与 18 个动作片段改为真实 Rust rig 计算，保留原始视觉、原音效资源与 Win32 交互，非帧回放。
- Windows/MSVC 1,516 组独立实时样本命令、600×600 BGRA 与实际裁剪 SHA-256 三项零差异。
- 540 组 DPI/尺寸/透明度、1698 黑猫缓存帧及 180 分层窗口组合通过。
- Windows x64 便携版，解压即可运行，保留旧版并建议单独试用。

**已知问题：**灰兔不同前驱姿态的折耳缓存不完全等价；实机反馈声音偏少，需后续验收；实体 Win11 多屏/混合 DPI 和长期使用未全量验证。本版作为预览，后续 v0.4/1.0 再完善。

[完整 QA](https://github.com/snowmanwa/CatCursor-Windows-rust/blob/main/docs/v03-final-production.md) · [逐样本 SHA 表](https://github.com/snowmanwa/CatCursor-Windows-rust/blob/main/docs/windows-msvc-1516-final.csv)

ZIP SHA-256: `02079952fcd6575c8e98e97cdb494a99c6e3885bdc3adab4cac9380adcfb0c1f`
EXE SHA-256: `7e4214c62686fbe25d0eb1454da928195c799f05b34693c0569f9bc54c206e60`

MIT. Respect and thanks to [libook/CatCursor-Windows](https://github.com/libook/CatCursor-Windows).
