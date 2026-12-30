# CatCursor Windows · Rust

[中文](#中文) | [English](#english) | [English README](README.en.md)

[![Stable Release v0.8.0](https://img.shields.io/badge/Release-v0.8.0-2176ae)](https://github.com/snowmanwa/CatCursor-Windows-rust/releases/tag/v0.8.0)
![Rust + Win32 + Direct2D](https://img.shields.io/badge/Rust-Win32%20%2B%20Direct2D-e7825d)
[![MIT](https://img.shields.io/badge/License-MIT-green)](LICENSE)

## 中文

轻量原生 Windows 桌面宠物，完全使用 **Rust + Win32 + Direct2D**。15 款动物实时生成骨骼、动作与材质；不依赖 WebView2、Electron、Node.js 或 Python，不使用预先绘制的动画帧冒充实时渲染。

### 稳定版 v0.8.0（自动更新仍指向此版本）

| 版本 | 下载 |
|---|---|
| Windows x64 独立 EXE | [直接下载](https://github.com/snowmanwa/CatCursor-Windows-rust/releases/download/v0.8.0/CatCursor-Rust-v0.8.0-Windows-x64.exe) |
| Windows x64 便携 ZIP | [下载压缩包](https://github.com/snowmanwa/CatCursor-Windows-rust/releases/download/v0.8.0/CatCursor-Rust-v0.8.0-Windows-x64.zip) |
| 校验值和构建来源 | [SHA256SUMS.txt](https://github.com/snowmanwa/CatCursor-Windows-rust/releases/download/v0.8.0/SHA256SUMS.txt) · [build-manifest.json](https://github.com/snowmanwa/CatCursor-Windows-rust/releases/download/v0.8.0/build-manifest.json) |

[完整更新记录](https://github.com/snowmanwa/CatCursor-Windows-rust/releases/tag/v0.8.0)

先退出旧版，再运行独立 EXE 或解压便携包。兼容旧设置；v0.8 使用独立 v8 缓存目录。首次打开某皮肤、尺寸或 DPI 会重新生成一次缓存，旧 v7 缓存不删除、不覆盖。

### v0.8.1 手动测试版（Pre-release，不推送自动更新）

> **重要：v0.8.1 未经过实体 Windows 11 实机测试，仅通过 Windows Server 2025 / 云端 CI。若出现异常，先退出新版，删除或卸载新版程序，重新下载 [v0.8.0 稳定版](https://github.com/snowmanwa/CatCursor-Windows-rust/releases/tag/v0.8.0)。保留设置和缓存，无需删档。** 本次发布为预发行版，不会被自动更新提醒推送。

| v0.8.1 手动测试下载 | 链接 |
|---|---|
| Windows x64 独立 EXE | [下载测试版 EXE](https://github.com/snowmanwa/CatCursor-Windows-rust/releases/download/v0.8.1/CatCursor-Rust-v0.8.1-Windows-x64.exe) |
| Windows x64 便携 ZIP | [下载测试版 ZIP](https://github.com/snowmanwa/CatCursor-Windows-rust/releases/download/v0.8.1/CatCursor-Rust-v0.8.1-Windows-x64.zip) |
| 校验与来源 | [SHA256SUMS.txt](https://github.com/snowmanwa/CatCursor-Windows-rust/releases/download/v0.8.1/SHA256SUMS.txt) · [build-manifest.json](https://github.com/snowmanwa/CatCursor-Windows-rust/releases/download/v0.8.1/build-manifest.json) |

**本轮变化：** 动物、尺寸、指针模式、透明度即时生效；尺寸快速切换时仅在未缓存目标停留 200 ms 后触发冷烘焙，缓存已完成的目标即时使用。其他偏好仍按原设置流程确认，不回退已即时生效的值。保持 v8 缓存、16 MiB 烘焙内存预算与实时精确渲染。

**本轮原生 CI：** [11/11 任务通过](https://github.com/snowmanwa/CatCursor-Windows-rust/actions/runs/52730388669)，114 项生产单测、3,630/3,630 独立命令流/BGRA/生产裁剪 SHA 一致，原生设置与缓存生命周期回归通过。灰兔 1,698 帧在 1/2/4/6 worker 的全量缓存重复验证一致；v0.8.0 的 232,308 条矩阵证据保留为历史数据，不冒充新版。实际原生图未改变。

[详细 v0.8.1 更新记录](docs/RELEASE-v0.8.1.md) · [GitHub 手动测试发行页](https://github.com/snowmanwa/CatCursor-Windows-rust/releases/tag/v0.8.1)

### 15 款动物 · 实际原生渲染

![15 款原生 Direct2D 渲染图](docs/v08-15-native-pets.png)

黑猫、橘猫、三花猫、金渐层、熊喵喵、耄耋、小狗、巴哥犬、腊肠犬、金毛、金丝熊、灰兔、银渐层、三花德文、蓝灰英长。

[15 张原尺寸 PNG](docs/v08-native-pets/) · [逐款 BGRA SHA-256 对照](docs/v08-preview-sha256.csv)。图片来自实际 v0.8 程序 600×600 原生渲染验证，不是概念图。

### v0.8 新增与优化

- **多线程本地烘焙：** 自适应使用最多 6 个低优先级工作线程，动态分帧；每线程独立渲染上下文，顺序写入有界 staging。完成后统一校验并原子发布，支持中途取消、切换尺寸、重启复用。
- **确定性像素：** 同步上游 1.8.1 / 1.8.2，固定 [c857684](https://github.com/libook/CatCursor-Windows/commit/c85768424807b92f77076855cda4f920c4a88ca2)。Direct2D 软件目标，每帧独立画布，灰兔耳朵状态随姿态保存，不再依赖历史顺序。
- **深睡内存：** 进入稳定休息时清理一次旧帧，缓存收紧至 8 MiB / 128 项，唤醒自动恢复；保留已就绪的 16 MiB 烘焙驻留上限及原有渲染资源释放机制。
- 继续保留 15 款动物、五猫休息/推球、紧密跟随、三种指针、尺寸与透明度、音量联动、帧率选择、全屏静默、自启及更新提醒。
- 保留系统明暗模式的 Win11 原生毛玻璃，所有卡片、预览、底栏风格统一；系统不支持时提供可读回退界面。

### 性能对照

同一 Windows Server 4 逻辑核运行器，实际前台应用、尺寸 78px / scale .39，生产默认 3 个工作线程：

| 动物 | 帧数 | v0.7 首次烘焙 | v0.8 首次烘焙 | v0.8 完成后 60 秒私有内存均值 |
|---|---:|---:|---:|---:|
| 黑猫 | 5,192 | 18.83 s | **9.33 s** | 14.56 MiB |
| 蓝灰英长 | 5,520 | 42.10 s | **20.14 s** | 13.63 MiB |
| 熊喵喵 | 1,698 | 14.63 s | **7.35 s** | 15.59 MiB |
| 耄耋 | 1,698 | 14.69 s | **7.31 s** | 16.73 MiB |

实际前台约 **1.99–2.09 倍**；独立 1/2/4/6 线程矩阵最高约 2.46 倍。维护者的实体 Win11 非仪器化测试报告：首次烘焙从约 2–3 分钟改善到十几秒（皮肤、尺寸、DPI 未完整记录）。

独立稳定深睡 A/B：私有内存均值 **15.91→9.10 MiB**，约下降 42.8%；唤醒首帧 12.61 ms。此 A/B 固定渲染器，非全应用实机对照。

> 多线程以额外的瞬时 CPU 和内存换取时间；实际前台重型动物冷烘焙峰值最高约 81 MiB，强制六线程模块压力测试最高约 123 MiB。完成后释放工作线程资源。四款前台样本均低于 25 MiB，但不能推论所有机器/皮肤或 20 分钟实机指标。部分实时 CPU 对照上升，仍待实体设备重复测量。4 核运行器强制 4 线程最佳，生产保留一个逻辑核心；16/19 模块样本达到绝对耗时目标。

### 原生设置

实际最终 Windows Server 窗口截图（不透明回退材质，不冒充实体 Win11 毛玻璃效果）：

![亮色窗口](docs/v08-settings-light.png)
![暗色窗口](docs/v08-settings-dark.png)

### 严格验收与资料

| 项目 | 结果 |
|---|---|
| 上游 C++ / Rust 独立命令流、600×600 BGRA 与生产裁剪 SHA-256 | **3,630/3,630** |
| 全 15 款 × 多线程、19 个皮肤/尺寸样本矩阵 | **232,308** 条解码帧记录零差异，缓存文件 SHA 一致 |
| 灰兔两档尺寸 | 全 1,698 帧正序、逆序、并行确定 |
| 原生单测及滚动重绘 | 103/103，168/168 检查点零差异 |
| 取消、换尺寸、写失败、v7 缓存隔离 | 通过；55→78→55 已完成尺寸复用 12.26 ms |

[完整新基线 SHA 表](qa/v182/evidence/README.md) · [1/2/4/6 线程全量数据](docs/v08-bake-matrix-results.md) · [四款实际进程性能](docs/v08-app-perf-results.md) · [深睡与唤醒验证](docs/v08-runtime-lifecycle.md)

旧 v1.8.0 历史画布和兔耳依赖已被上游改变，旧、新 C++ 的 63 个命令、435 个 BGRA、445 个裁剪 SHA 发生变化；v0.8 严格对照**新**原版。未用近似阈值替代逐像素一致。长时实机、物理多 DPI 与真实声卡测试仍待补测。

## English

**CatCursor Rust v0.8.0** is a lightweight native Windows desktop pet with 15 independently generated animals. It uses Rust, Win32 and Direct2D, with no browser engine or prerecorded animation playback.

### Stable download (v0.8.0)
- [Standalone Windows x64 EXE](https://github.com/snowmanwa/CatCursor-Windows-rust/releases/download/v0.8.0/CatCursor-Rust-v0.8.0-Windows-x64.exe)
- [Portable ZIP](https://github.com/snowmanwa/CatCursor-Windows-rust/releases/download/v0.8.0/CatCursor-Rust-v0.8.0-Windows-x64.zip)
- [SHA-256 checksums](https://github.com/snowmanwa/CatCursor-Windows-rust/releases/download/v0.8.0/SHA256SUMS.txt) · [Release notes](https://github.com/snowmanwa/CatCursor-Windows-rust/releases/tag/v0.8.0)

### v0.8.1 manual test build (pre-release)

> **Important: v0.8.1 has not been tested on a physical Windows 11 device. It has only passed Windows Server 2025 / cloud CI. If problems occur, exit it, remove or uninstall this build, and download [stable v0.8.0](https://github.com/snowmanwa/CatCursor-Windows-rust/releases/tag/v0.8.0). Keep existing preferences and caches; no data deletion is required.** The pre-release is not offered by the automatic update notification.

- [Manual standalone EXE](https://github.com/snowmanwa/CatCursor-Windows-rust/releases/download/v0.8.1/CatCursor-Rust-v0.8.1-Windows-x64.exe) · [Manual portable ZIP](https://github.com/snowmanwa/CatCursor-Windows-rust/releases/download/v0.8.1/CatCursor-Rust-v0.8.1-Windows-x64.zip) · [SHA-256 checksums](https://github.com/snowmanwa/CatCursor-Windows-rust/releases/download/v0.8.1/SHA256SUMS.txt)
- Live animal, size, pointer mode, and opacity controls. For uncached size targets, a 200 ms trailing delay avoids repeated cold baking; ready targets are reused immediately.
- [Native CI](https://github.com/snowmanwa/CatCursor-Windows-rust/actions/runs/52730388669): all 11 jobs, 114 production unit tests, all 3,630 independent command/BGRA/production-crop SHA comparisons, targeted cache lifecycle and full rabbit worker-pack parity succeeded. See [full v0.8.1 notes](docs/RELEASE-v0.8.1.md). The v0.8.0 extensive matrix below is historical evidence.

### What's new in stable v0.8.0
- Adaptive parallel local baking with up to six independent low-priority workers, deterministic frame ordering, bounded staged output, cancellation and atomic publication.
- Follows upstream 1.8.1/1.8.2 at `c857684`; software Direct2D, fresh canvas per frame, rabbit ear state attached to the pose. Legacy v7 cache files are left untouched; the new v8 cache is rebuilt once for each new target.
- Reduced deep-rest cache budget, resource release after baking, existing 16 MiB hot baked-cache budget, native Windows acrylic settings with system light/dark and readable fallback.
- Preserves all pet appearances, sound, pointer modes, tight follow, FPS/opacity/size preferences, fullscreen quiet, startup and update notifications.

### Results
On a four-logical-core Windows Server runner using three default workers, the actual application cold bake was about 2× faster: black cat 18.83→9.33 s, blue-gray longhair 42.10→20.14 s, panda 14.63→7.35 s, maodie 14.69→7.31 s. Post-bake private memory means (60 s) were 13.63–16.73 MiB for these four. The owner reported a physical first bake of roughly ten-plus seconds, down from 2–3 minutes; exact conditions were not instrumented.

3,630/3,630 new-upstream command/BGRA/production-crop SHA-256 samples, 232,308 parallel decoded frame records, 19/19 worker matrix jobs, 103 native unit tests and 168 scroll checks pass. Independent deep-rest A/B was 15.91→9.10 MiB with 12.61 ms wake first frame. Peak **cold** memory may rise (81 MiB observed in one full-app default-worker run); CPU measurements were mixed, not a blanket CPU non-regression pass. Physical long-duration memory and all DPI tests remain pending.

See the [detailed English README](README.en.md), [exact evidence](qa/v182/evidence/README.md) and [actual process measurements](docs/v08-app-perf-results.md).

## Build from source / 源码构建

Windows x64 Visual Studio MSVC Build Tools + Windows SDK + stable Rust:

```powershell
git clone https://github.com/snowmanwa/CatCursor-Windows-rust.git
cd CatCursor-Windows-rust
.\build-windows.ps1
```

Output: `target\x86_64-pc-windows-msvc\release\CatCursorRust.exe`.

## License / 致谢

[MIT](LICENSE). 感谢 [libook/CatCursor-Windows](https://github.com/libook/CatCursor-Windows) 及 [ICLiuLi/CatCursor4Win](https://github.com/ICLiuLi/CatCursor4Win)（MIT）和社区贡献者。This is an independent Rust port, not the upstream official build. Original artwork, code attribution and license are retained.
