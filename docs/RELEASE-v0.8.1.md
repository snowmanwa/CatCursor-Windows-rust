# CatCursor Rust v0.8.1 · 即时设置 / Live settings (manual pre-release)

> **重要：本版本未经过实体 Win11 实机测试，仅通过 Windows Server 2025 / 云端 CI 测试。如出现问题，请先退出新版，删除或卸载此版本，下载 [v0.8.0 稳定版](https://github.com/snowmanwa/CatCursor-Windows-rust/releases/tag/v0.8.0) 回退。保留设置与缓存，不必删档。**
>
> **Important: this build has not been tested on physical Windows 11 hardware. It passed Windows Server 2025 / cloud CI only. If problems occur, exit, remove or uninstall this version, and download [stable v0.8.0](https://github.com/snowmanwa/CatCursor-Windows-rust/releases/tag/v0.8.0) to roll back. Keep preferences and caches; no need to delete your data.**

**本版本为预发行版（Pre-release），仅手动下载，不推送自动更新；v0.8.0 仍为最新稳定版。**  
**Manual pre-release only: no automatic update notifications; v0.8.0 remains the latest stable release.**

## 中文更新

- 点击动物卡片、大小、指针模式和拖动透明度后即时应用；不必再次点击「应用」才看到宠物变化。
- 未完成的冷缓存目标在连续切换尺寸时执行 200 ms 尾沿等待，只为最终尺寸开始烘焙；已完成缓存立即命中，等待期间保留实时渲染。
- 状态与实际配置相互确认，避免延迟、失败或过期确认把新设置覆盖；其他偏好仍使用明确确认流程。
- 保留 15 款原生动物渲染、毛玻璃明暗设置、v8 原有烘焙格式与缓存隔离、16 MiB 驻留预算、六线程上限，未改更新模块逻辑。

### 下载
- [Windows x64 独立 EXE](https://github.com/snowmanwa/CatCursor-Windows-rust/releases/download/v0.8.1/CatCursor-Rust-v0.8.1-Windows-x64.exe)
- [Windows x64 便携 ZIP](https://github.com/snowmanwa/CatCursor-Windows-rust/releases/download/v0.8.1/CatCursor-Rust-v0.8.1-Windows-x64.zip)
- [SHA256SUMS.txt](https://github.com/snowmanwa/CatCursor-Windows-rust/releases/download/v0.8.1/SHA256SUMS.txt) · [build-manifest.json](https://github.com/snowmanwa/CatCursor-Windows-rust/releases/download/v0.8.1/build-manifest.json)

独立 EXE 与 ZIP 内的 CatCursorRust.exe 是同一份经过验证的原生 CI 二进制。EXE 原始 7,922,688 B；无需重新安装运行库。首次试用前请退出稳定版，不要同时运行两份，勿删除原设置与缓存。

### 原生 CI 实测（不是实体 Win11）

[完整 Windows Server 2025 CI](https://github.com/snowmanwa/CatCursor-Windows-rust/actions/runs/52730388669)，候选源码 4120db11dc42670e74b23b9c87e46509a257d326：

- 11/11 jobs、114/114 production unit tests。
- 新版 3,630/3,630 上游 v1.8.2 原生 C++ 与独立 Rust 命令流、600×600 BGRA 和实际生产裁剪 SHA 完全一致，无容差。
- 15 款设置卡片、实时大小/指针/透明度、过期/失败确认、暂存偏好、亮暗及滚动窗口检查通过。200 ms 尾沿冷烘焙、快速切换、暖缓存、禁用、恢复、旧 v7 隔离通过；55→78→55 已完成尺寸复用 9.323 ms。
- 灰兔 1,698 帧 × 1/2/4/6 worker 的缓存文件 SHA 一致，解码像素和裁剪逐帧相同；原生 runner 冷烘焙耗时分别 5.200/2.969/3.036/2.683 s，96 帧暖样本私有内存均值 9.09/8.78/11.44/9.78 MiB。不同机器与尺寸表现不可由此推断。
- 未启用烘焙的前台短测：活动 59.8997 FPS，私有内存均值 14.99 MiB，峰值 19.72 MiB，CPU 单核均值 13.72%；20 秒 idle 24.6787 FPS，均值 11.41 MiB，峰值 14.29 MiB，CPU 单核均值 4.63%。非长时实机、非声卡/DPI 完整实测。
- [v0.8.0 232,308 条历史矩阵](docs/v08-bake-matrix-results.md)仍保留，本次并未重跑完整19组多线程矩阵；不冒用历史证据。

## English

- Live animal selection, size, pointer mode and opacity without an extra Apply click. Pending preferences keep their confirmation flow.
- A 200 ms trailing delay starts cold baking only after the final uncached size selection; complete caches are used immediately, with realtime rendering while waiting.
- Stale/failing acknowledgments do not overwrite the newest live selection. Existing v8 cache format, 16 MiB warm-cache budget, six-worker cap and all 15 exact native animals remain.
- This **pre-release** has no physical Win11 verification. The Windows Server/cloud CI run passed 11 jobs, 114 production unit tests, all 3,630 independent command/BGRA/production-crop SHA comparisons, native live settings, scroll and cache lifecycle, and a new all-1,698-frame rabbit pack comparison for 1/2/4/6 workers. Historical v0.8.0 232,308-record matrix is not claimed as a new v0.8.1 test.
- Short native realtime benchmarks (bake off): active 59.8997 FPS, 14.99 MiB mean private memory, 19.72 MiB peak and 13.72% one-core CPU; idle 24.6787 FPS, 11.41 MiB mean, 14.29 MiB peak and 4.63% one-core CPU. No claim of long physical testing or all devices.

Credits: [libook/CatCursor-Windows](https://github.com/libook/CatCursor-Windows), [ICLiuLi/CatCursor4Win](https://github.com/ICLiuLi/CatCursor4Win), and contributors (MIT). Independent Rust port, pinned upstream c85768424807b92f77076855cda4f920c4a88ca2.
