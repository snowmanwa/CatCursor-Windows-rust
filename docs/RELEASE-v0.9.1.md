# CatCursor Rust v0.9.1 — 渲染与烘焙性能优化 / Rendering & Baking Performance

## 中文

- 在不改变上游 CCPACK v1.0 / CCIR 规范、15 款动物原始资产、画质及动作的前提下，优化 Rust 命令生成、姿态求值、帧索引和 PNG 解码。
- **首次冷烘焙提速约 2.17 倍：21.26 秒 → 9.78 秒，耗时减少约 54%。** 同一 Windows 云测试机、同一皮肤和尺寸、5,520 帧、4 组交替对照均获改善。
- 60 FPS 实时活动 CPU 单核口径平均 12.65% → 12.15%，约降低 3.9%；烘焙就绪后的私有内存约 14.59 MiB。保留 16 MiB 热缓存预算、并行烘焙与跨尺寸缓存复用。
- **画面零回归：** 3,630 组 C++ / Rust / v0.9.0 命令流、600×600 BGRA 与生产裁剪 SHA-256 完全一致；540 组过渡帧精确对照通过。原生 UI、缓存生命周期和回退验证均通过。
- 测试环境为 Windows Server 2025 CI（AMD EPYC 9V45、4 vCPU）；以上为同机测量结果，实体 Windows 11 表现取决于设备。正式版已启用更新提醒，点击 GitHub 页面手动下载；先退出老版本，再运行 EXE 或解压 ZIP。

## English

- Optimized Rust drawing-command generation, pose evaluation, frame indexing and PNG decoding without changing the official CCPACK v1.0 / CCIR specification, the original 15 animals, visuals or animation behavior.
- **Cold baking is about 2.17× faster: 21.26 s → 9.78 s (approximately 54% less time).** Four alternating comparisons on the same Windows runner, same animal/size and all 5,520 frames improved.
- Average active CPU in the 60 FPS workload (one logical core normalization) decreased from 12.65% to 12.15% (about 3.9%). Warm-cache private memory was around 14.59 MiB; the bounded 16 MiB hot cache, parallel baking and reuse of previously baked targets are retained.
- **Pixel-exact regression validation:** 3,630 matching C++ / Rust / v0.9.0 drawing-command, 600×600 BGRA and production crop hashes, plus 540 exact transition comparisons. Native UI, cache lifecycle and rollback validation succeeded.
- Measured on a Windows Server 2025 CI runner (AMD EPYC 9V45 with 4 vCPUs). Physical Windows 11 performance depends on the device. Official release with in-app update notification and manual download from GitHub; exit the previous instance before running the standalone EXE or portable ZIP.

[Native performance measurement](https://github.com/snowmanwa/CatCursor-Windows-rust/actions/runs/52903310095/job/163785640916) · [Exact comparison verification](https://github.com/snowmanwa/CatCursor-Windows-rust/actions/runs/52905225032) · [Upstream v1.9.0](https://github.com/libook/CatCursor-Windows/releases/tag/v1.9.0)

Thanks to [libook](https://github.com/libook/CatCursor-Windows), [ICLiuLi](https://github.com/ICLiuLi/CatCursor4Win) and contributors. MIT licensed.
