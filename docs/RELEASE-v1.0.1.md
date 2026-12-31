# ChasePaw v1.0.1 · 运行效率与可靠性更新 / Runtime efficiency and reliability

原 CatCursor Rust，纯 Rust + Win32 + Direct2D 社区桌宠。15 款动物、实时生成动画、原设置与缓存格式、安装路径和既有更新通道继续兼容。

## 中文
- 优化静止休息和低频维护调度，减少重复渲染、输入轮询、等待列表分配及 DIB 重建。步态索引采用紧凑的无损数据表示。
- 优化缓存索引和后台校验，损坏缓存自动隔离重建；保留 200ms 防抖、16 MiB 热缓存预算和原生多线程烘焙。
- 设置保存失败可提示并重试，改进窗口紧凑布局、键盘焦点滚动及高对比模式。
- 强化更新中断恢复和安装/卸载互斥保护；保留设置、缓存、启动项以及旧名称更新兼容别名。
- Windows x64 / 原生 ARM64：分别提供独立 EXE、ZIP 及按用户安装的 Setup。

**同一台 x64 Windows 云端机器对照官方 v1.0.0 与本次实际 EXE**（[原始记录](https://github.com/snowmanwa/CatCursor-Windows-rust/actions/runs/52975599346)）：

| 场景 | v1.0.0 | v1.0.1 |
|---|---:|---:|
| 正常模式热缓存 CPU（单核心口径） | 6.42% | 6.04% |
| 正常模式热缓存私有内存均值 | 26.14 MiB | 24.53 MiB |
| 正常模式每轮读取操作数中位数 | 1,336 | 336.5 |
| 独立短时合成热缓存 CPU（单核心口径） | 1.05% | 0.65% |
| 独立短时合成热缓存私有内存 | 14.54 MiB | 13.70 MiB |
| 独立短时合成帧率中位数 | 59.90 FPS | 59.90 FPS |

正常模式每版累计约 384 秒，共四组交替对照。CPU 差值在这次样本中为负，配对置信区间跨零，不宣称所有电脑均有同等 CPU 提升。帧率数值来自独立短时合成测试。

- 实际最终产品源码：[7e6babe](https://github.com/snowmanwa/CatCursor-Windows-rust/commit/7e6babe758d5922876f98814ebe9b030e9f1ea34)，双架构各 198 项原生单测通过：[构建证据](https://github.com/snowmanwa/CatCursor-Windows-rust/actions/runs/52974747383)。
- 发行字节一致性及原生安装测试：[候选打包证据](https://github.com/snowmanwa/CatCursor-Windows-rust/actions/runs/52979032686)。
- 最终源码严格回归：x64 黄金样本 3,630/3,630 完全一致；新增转换测试各架构 540/540 同架构一致，跨架构类型化 Direct2D 参数、600×600 BGRA 和裁剪像素 540/540 一致（原始跨架构 f64 命令仅 275/540 逐位相等）。x64 全 15 款烘焙 43,969 帧完全一致；ARM64 2 款代表动物共 7,252 帧完全一致，其余 13 款 ARM64 完整烘焙未覆盖。双方旧缓存迁移、热命中、损坏 IDAT 修复到原 pack SHA、取消验证通过。x64 设置界面 24 场景 live/clean 零差异；ARM64 24/24 HWND/底栏与线程键盘、48/48 PrintWindow 验证通过，桌面合成和前台键盘因外部遮挡未覆盖。[严格回归证据](https://github.com/snowmanwa/CatCursor-Windows-rust/actions/runs/52978917623)。
- 云端 Windows QA 不等于实体设备验收。原版发布程序的完整公网自动更新交接仍需正常非提升交互式 Windows 桌面实测；现有旧更新器解析实际候选字节及恢复测试单独记录。发行物无 Authenticode 签名，提供 SHA-256 校验。

## English
- Less redundant drawing, button polling, DIB allocation and wait-list allocation; lossless compact gait index.
- Faster cache validation and recovery of corrupted frames while retaining the existing cache format and the 16 MiB hot-cache budget.
- Settings save-failure feedback and retry, keyboard focus scrolling, compact layout and high-contrast support.
- Hardened interrupted-update recovery and Setup/uninstall gates. Existing settings, cache, startup identity and legacy updater names are preserved.
- Native Windows x64 and ARM64 standalone EXE, portable ZIP and per-user Setup are provided.

In the same-machine x64 hosted Windows comparison against the actual official v1.0.0 binary, normal-mode warm-cache private memory was 26.14 → 24.53 MiB and observed single-core CPU 6.42% → 6.04%. The separate short synthetic warm-cache check measured 14.54 → 13.70 MiB, 1.05% → 0.65% CPU and approximately 59.90 FPS for both versions. CPU estimates have sampling variation, and hosted measurements do not establish physical-machine results or universal speedups.

The final source passed 198 native tests per architecture. Native strict regression verified 3,630/3,630 x64 samples, 540/540 same-architecture transitions on both architectures, 540/540 cross-architecture typed Direct2D inputs and BGRA/crop pixels (275/540 raw f64 cross-architecture matches). Baking matched 43,969 frames across all 15 x64 animals and 7,252 frames for two representative ARM64 animals; the remaining ARM64 full baking coverage is still pending. Old-cache migration, warm hits, corrupt-IDAT restoration and cancellation passed on both architectures. x64 UI live/clean matched in 24 scenarios; ARM64 HWND/footer and thread-keyboard scenarios and PrintWindow checks passed, while desktop-compositor and foreground-keyboard validation was occluded. [Strict evidence](https://github.com/snowmanwa/CatCursor-Windows-rust/actions/runs/52978917623). Release files remain unsigned and are provided with SHA-256 checksums. Full real-world automatic update handoff on a normal non-elevated user desktop remains unverified.

Original cat character and animation engine by [@bitan_builds](https://x.com/bitan_builds). Support the original [CatCursor website](https://www.catcursor.space/). This is an independent community Rust port, not an official CatCursor release.
