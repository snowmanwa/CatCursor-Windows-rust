# ChasePaw v1.1.0 · 互动增强 / Enhanced interactions

发行 tag 指向精确已测试产品源码：[`36855635bcf6e6b7f01f72284f3665f3058bf215`](https://github.com/snowmanwa/CatCursor-Windows-rust/commit/36855635bcf6e6b7f01f72284f3665f3058bf215)。main 后续 README / 发行说明为纯文档提交；实际发行程序、构建清单与产品源码不变。

## 中文

### 新功能

「设置 → 偏好设置 → 互动增强（实验）」默认关闭，点击「应用」后启用。

- 短按、双击、长按与拖拽分流：短按在释放时触发，双击使用原有双爪，持键约 180ms 或达到 5 逻辑像素位移阈值时进入原握球/推球拖拽。支持系统双击时间和主键交换；漏松手、暂停、显示变化时取消悬挂状态，不制造额外点击。
- 识别 3–5 个同向完整圆周后，复用原 SpinFall/NkSpinFall 动画。倒地期间固定实际桌宠锚点，随后按距离平滑回归跟随；保留原有独立摇晃识别。
- 改进增强模式边缘安置，普通屏内位置逐位保持旧逻辑；若显示空间不足，优先保留指针净空。
- 标准 Windows I-beam 指针持续确认后，分段平滑降低至用户所设 alpha 的约 32%，离开后恢复；不读取文字内容，不替换系统指针，不改用户透明度设置。大于原静眠保留预算的画面释放 DIB 前恢复原 alpha，不增加睡眠资源预算。
- 15 款动物、原始姿态/片段、CatPack/CCIR、缓存身份和烘焙数据、16 MiB 热缓存预算、更新渠道、安装路径维持不变。独立 EXE、ZIP、Setup 和旧名兼容 EXE 均提供 x64 / ARM64 架构。

### 实际验证

本次正式程序为 [36855635](https://github.com/snowmanwa/CatCursor-Windows-rust/commit/36855635bcf6e6b7f01f72284f3665f3058bf215)。不从源码重新构建已验收发行包。

| 范围 | 结果与边界 |
|---|---|
| 最终 C 原生 x64 / ARM64 | 各 237 项通过，0 失败；x64 11 项、ARM64 10 项忽略（既有专项/诊断项）。 |
| 最终 C 经典运动 | 15 款 × 720 = 10,800 个状态与 v1.0.1 逐位一致；Frame 供应 14,700、姿态供应 568、平滑供应 495、结束转换 10,320 次完全一致。 |
| 最终 C 分层窗口 | 每架构 880 项可见 BGRA、裁剪/位置/alpha SHA 对照一致，跨架构同一 CSV SHA。新大 DIB 静眠恢复 alpha、无重渲染淡化及近帧等待调度回归通过。 |
| 先前冻结互动候选、C 不变的代码 | 6,006 条经典输入事件逐条一致；每架构 225 种皮肤×尺寸×DPI 组合及 540/540 历史转换样本跨架构类型化命令、BGRA 与裁剪 SHA 一致；x64 另 655/655 代表历史黄金样本精确。C 未改资产/渲染/缓存/输入模块，不重复宣称全量 3,630 样本或全动物烘焙新测。 |
| 设置与输入 | 先前冻结候选 x64 真实窗口滚动像素对照无差异、14 类系统指针形状和 hotspot 恢复；ARM64 24/24 窗口级布局/开关/键盘，48/48 PrintWindow 通过。ARM64 真实桌面合成、正常及 laser 可见性/恢复在云端不可观测，官方 v1.0.1 同机也不可观测。不能视为实体通过。 |
| 实际发行包 | 双架构安装器、错误架构拒绝、旧更新器兼容别名及实际候选包校验通过。完整公网更新交接仍需正常非提升实体用户桌面验证。 |

证据：[最终 C 原生构建及 10,800 状态对照](https://github.com/snowmanwa/CatCursor-Windows-rust/actions/runs/53146628966) · [不变模块独立回归](https://github.com/snowmanwa/CatCursor-Windows-rust/actions/runs/53141998729) · [ARM64/跨架构补测](https://github.com/snowmanwa/CatCursor-Windows-rust/actions/runs/53143442941) · [ARM64 官方前版对照](https://github.com/snowmanwa/CatCursor-Windows-rust/actions/runs/53144009137) · [实际最终 C 打包、安装器、旧更新器和性能](https://github.com/snowmanwa/CatCursor-Windows-rust/actions/runs/53147374069)。

### 同机性能记录（不是性能全面达标报告）

最终 C 与实际官方 v1.0.1 EXE 在同一台原生 x64 Windows 云端运行器测试。正常热缓存每种模式 4×48 秒，使用真实桌面光标移动轨迹；独立内置 benchmark 用于 FPS 测量。CPU 为单核心口径，位置呈现代理并非物理屏幕 FPS。

| 场景 | v1.0.1 | v1.1.0 经典 | v1.1.0 增强 |
|---|---:|---:|---:|
| 正常模式热缓存 CPU | 9.59% | 12.39% | 11.17% |
| 正常模式热缓存私有内存均值 | 23.27 MiB | 23.38 MiB | 23.34 MiB |
| 正常模式位置呈现代理中位数 | 58.18 Hz | 58.81 Hz | 58.26 Hz |
| 受控 realtime CPU | 16.62% | 16.05% | 未覆盖 |
| 受控 realtime FPS 中位数 | 59.70 | 58.25 | 未覆盖 |
| 受控热缓存 CPU | 1.64% | 2.93% | 未覆盖 |
| 受控热缓存私有内存 | 13.81 MiB | 13.98 MiB | 未覆盖 |
| 受控热缓存 FPS 中位数 | 59.80 | 59.75 | 未覆盖 |
| 受控闲置 CPU | 5.21% | 5.65% | 未覆盖 |
| 睡眠唤醒首帧延迟中位数 | 4.15 ms | 3.74 ms | 未覆盖 |

私有内存、唤醒、深睡资源及位置呈现代理门槛通过；正常 CPU、受控 realtime FPS、热缓存 CPU 和闲置 CPU 门槛未通过。相同官方旧 EXE 的独立 A/A 对照自身也出现 1.69 个百分点正常 CPU 及 3.36 个百分点 realtime CPU 差值；云端计时与宿主波动可能影响结果，不以此为理由把门槛改成通过，亦不据此推断所有实体电脑会有相同差异。[最终长测原始记录](https://github.com/snowmanwa/CatCursor-Windows-rust/actions/runs/53147374069/job/164578655224) · [A/A 与 A/B 短诊断](https://github.com/snowmanwa/CatCursor-Windows-rust/actions/runs/53145962938)。

### 实体设备仍待验证

实际鼠标上的绕圈/短按/长按、标准文字指针淡化、混合 DPI 与显示器交界、ARM64 正常桌面和系统指针恢复、实体长期 CPU/内存/FPS，以及正常非提升用户完整公网自动更新。发行物无 Authenticode 签名，使用[官方 SHA-256](https://github.com/snowmanwa/CatCursor-Windows-rust/releases/download/v1.1.0/SHA256SUMS.txt)核对。

## English

### What's new

Enable **Enhanced interactions (experimental)** in Settings → Preferences and select Apply. The default is off.

- Release-classified short taps, a qualifying double-tap using the existing double-paw action, and timed/spatial holds using the original yarn/grab or push interaction; Windows primary-button swapping, missing releases and lifecycle resets are handled.
- Three to five valid, same-direction circles use the original SpinFall/NkSpinFall at a fixed physical pet anchor, followed by smooth recovery. Independent existing shake recognition is retained.
- Enhanced edge placement seeks a visible position without compromising pointer clearance. Classic interior placement is unchanged.
- Standard I-beam recognition controls only presentation alpha, fading to roughly 32% of the chosen opacity and restoring on departure. No typed text is read. Oversized static sleep frames restore their original alpha before their DIB is reclaimed.
- Existing 15 animals, CatPack/CCIR, cache identities and data, the 16 MiB hot-cache budget, updater and installation identities remain compatible. Both architectures receive a standalone EXE, portable ZIP, per-user Setup and byte-identical legacy updater EXE alias.

### Validation scope

The tag points to exact tested product source [`36855635bcf6e6b7f01f72284f3665f3058bf215`](https://github.com/snowmanwa/CatCursor-Windows-rust/commit/36855635bcf6e6b7f01f72284f3665f3058bf215); later main-branch README and release-note changes are documentation only. Release packages use the exact tested executables, without rebuilding them.

- Final C x64 and ARM64: 237 native tests passed each, zero failures (11 and 10 ignored diagnostic/specialized cases respectively).
- Final C: 10,800 classic-mode Motion ticks across all 15 coats match the old v1.0.1 oracle bit-for-bit; supply counts match (14,700 frames, 568 poses, 495 smoothed frames, 10,320 transition ends).
- Final C: 880 native layered-window samples per architecture match in visible BGRA, crop, position and submitted alpha, including identical cross-ISA CSV checksums. New oversized static sleep and fade/scheduler regression tests passed.
- Independent preceding frozen candidate tests cover code unchanged in C: 6,006 old input events match; 225 coat/size/DPI combinations and 540 historical transition samples per architecture match across ISA in typed Direct2D inputs, BGRA and crop; an additional 655 x64 representative raw600 historical goldens match. The render, asset, cache and input modules were not changed in C. This does not claim a fresh full 3,630-sample or all-coat baking rerun.
- The existing UI/scroll and system-cursor evidence is retained. x64 window compositor regression and fourteen cursor bitmap/hotspot restorations passed. ARM64 window-level layout, new toggle, thread keyboard and 48 PrintWindow captures passed; real desktop compositing and normal/laser visibility or cursor restoration were unavailable, including on the official predecessor on the same hosted environment.
- Exact final packages, Setup architecture safeguards and frozen predecessor updater compatibility checks passed. Normal non-elevated, end-to-end public update handoff remains unverified on physical Windows.

[Native build and exact motion proof](https://github.com/snowmanwa/CatCursor-Windows-rust/actions/runs/53146628966) · [Earlier independent unchanged-module regression](https://github.com/snowmanwa/CatCursor-Windows-rust/actions/runs/53141998729) · [ARM and cross-ISA supplement](https://github.com/snowmanwa/CatCursor-Windows-rust/actions/runs/53143442941) · [Official ARM predecessor comparison](https://github.com/snowmanwa/CatCursor-Windows-rust/actions/runs/53144009137) · [Final package, installer, updater and performance](https://github.com/snowmanwa/CatCursor-Windows-rust/actions/runs/53147374069).

### Same-machine measurements and limitations

The final C executable and official v1.0.1 release executable ran on the same native x64 hosted Windows machine. Each normal-mode configuration was measured in four 48-second runs. CPU uses a one-core basis; the position-presentation proxy is not physical display FPS.

| Measurement | v1.0.1 | v1.1.0 classic | v1.1.0 enhanced |
|---|---:|---:|---:|
| Normal warm-cache CPU | 9.59% | 12.39% | 11.17% |
| Normal warm-cache private memory | 23.27 MiB | 23.38 MiB | 23.34 MiB |
| Normal position-presentation proxy (median) | 58.18 Hz | 58.81 Hz | 58.26 Hz |
| Controlled realtime CPU | 16.62% | 16.05% | Not covered |
| Controlled realtime FPS (median) | 59.70 | 58.25 | Not covered |
| Controlled warm-cache CPU | 1.64% | 2.93% | Not covered |
| Controlled warm-cache private memory | 13.81 MiB | 13.98 MiB | Not covered |
| Controlled warm-cache FPS (median) | 59.80 | 59.75 | Not covered |
| Controlled idle CPU | 5.21% | 5.65% | Not covered |
| Median first frame after sleep/wake | 4.15 ms | 3.74 ms | Not covered |

Private memory, wake, deep-sleep resource and position-proxy gates passed. Normal CPU, controlled realtime FPS, warm-cache CPU and idle CPU gates did not pass. A separate identical-binary A/A comparison showed up to 1.69 percentage points of normal-mode CPU variation and 3.36 points of realtime CPU variation on the hosted platform. This supports caution about the observed timing but does not override the failed gates or establish a universal speedup. [Final measured evidence](https://github.com/snowmanwa/CatCursor-Windows-rust/actions/runs/53147374069/job/164578655224) · [A/A and A/B diagnostic](https://github.com/snowmanwa/CatCursor-Windows-rust/actions/runs/53145962938).

Physical mouse interaction, actual I-beam fading, mixed-DPI monitor transitions, ARM64 desktop visibility/compositing, long-running performance and the complete public updater handoff still need physical-device acceptance. Release files are unsigned and have [official SHA-256 checksums](https://github.com/snowmanwa/CatCursor-Windows-rust/releases/download/v1.1.0/SHA256SUMS.txt).

Original cat character and animation engine by [@bitan_builds](https://x.com/bitan_builds). Support the [official CatCursor website](https://www.catcursor.space/). This is an independent community Rust port, not an official CatCursor release.
