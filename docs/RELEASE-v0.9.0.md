# CatCursor Rust v0.9.0 — 统一资产引擎 / Unified Asset Engine

## 中文

- 同步上游 CatCursor Windows v1.9.0，采用官方 `.ccpack` v1.0 与 CCIR 资产规范，15 款动物共用一个官方资产包。
- 纯 Rust + Win32 + Direct2D 实时生成姿态与绘制命令，保留 15 种外观、原有动作、音效、即时设置与毛玻璃界面。
- 继续支持多线程本地烘焙、有界缓存、缓存就绪后释放渲染资源。新资产版本使用独立缓存命名空间，旧设置与缓存保留。
- Windows Server CI 完成 3,630 组新上游 C++ 对 Rust 的命令流、600×600 BGRA 与生产裁剪精确对照；另完成 540 组过渡姿态前后精确对照；官方 L2 1,641 组、batch4 645 组和 7 项能力降级验证。实体 Windows 11 长时使用与物理 DPI 仍需实机验证。
- 此次为正式手动下载版。先退出旧版本，再启动独立 EXE 或解压 ZIP；新尺寸、皮肤、DPI 的未命中缓存需要首次烘焙。需要回退时可使用 [v0.8.1](https://github.com/snowmanwa/CatCursor-Windows-rust/releases/tag/v0.8.1)，保留现有配置和旧缓存。

下载：独立 EXE 或便携 ZIP（同一可执行文件），另附 SHA-256、构建来源、实际 15 款原尺寸渲染与逐样本表。

## English

- Tracks upstream CatCursor Windows v1.9.0 using the official CCPACK v1.0 / CCIR asset specification, with a single shared pack for all 15 animals.
- Native Rust + Win32 + software Direct2D live pose and drawing-command generation; existing appearance, behavior, sound, instant settings and acrylic UI are retained.
- Parallel local baking, bounded caching and renderer release after baking are retained. New asset-version cache namespace preserves old caches and settings.
- Windows Server CI: 3,630 exact upstream C++ vs Rust command-stream, 600×600 BGRA and production-crop comparisons; 540 exact transition-frame before/after comparisons; official L2 1,641, batch4 645 and seven degradation checks. Physical Windows 11 and physical DPI verification remain separate.
- Official manual-download release. Exit the old instance first. Uncached targets require a first bake. If necessary, roll back to [v0.8.1](https://github.com/snowmanwa/CatCursor-Windows-rust/releases/tag/v0.8.1) without removing existing settings or old caches.

[Native validation logs](https://github.com/snowmanwa/CatCursor-Windows-rust/actions/runs/52889737026) · [Upstream v1.9.0](https://github.com/libook/CatCursor-Windows/releases/tag/v1.9.0) · [Official specification](https://github.com/libook/CatCursor-Windows/tree/spec-v1.0)

Thanks to [libook](https://github.com/libook/CatCursor-Windows), [ICLiuLi](https://github.com/ICLiuLi/CatCursor4Win) and contributors. Independent MIT-licensed Rust port.
