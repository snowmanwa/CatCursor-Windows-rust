# CatCursor Windows · Rust

Windows 原生桌面动物伙伴。基于 [libook/CatCursor-Windows](https://github.com/libook/CatCursor-Windows) 的 MIT 项目，采用 **Rust + Win32 + Direct2D**，实时计算原版动物的骨架、动作、轮廓和毛色，无需 WebView2、Electron、Node.js 或 Python。

> Rust v0.7.0 开发候选，已将上游基线跟进到 [bd5ee05](https://github.com/libook/CatCursor-Windows/commit/bd5ee05331306d9ee756cff795179d7a9453f1e2)（v1.8.0 后续修复），严格渲染与云端回归通过，实体 Win11 验收待完成，不代表已发布版本。见 [移植和验收计划](docs/v18-upstream-plan.md)。

## v0.7.0 下载 / Download

本分支尚未发布。候选 Windows x64 独立 EXE 已完成云端构建，正式下载待实体验收及维护者确认。旧版本下载直链不再列在此处。本轮实际 15 款原始 600×600 BGRA/PNG 已核验，新版设置窗口实际截图如下。

![15 款实际 Rust Direct2D 渲染（v0.7.0，新增三款）](docs/v07-15-native-pets.png)

实际原生设置窗口（Windows Server 回退材质，非毛玻璃效果图）：

![v0.7 明色设置窗口](docs/v07-settings-light.png)

![v0.7 暗色设置窗口](docs/v07-settings-dark.png)

[15 张单独原尺寸 PNG](docs/v07-native-pets/) · [逐款 SHA](docs/v07-preview-sha256.csv) · [完整 3630 样本验收](docs/v07-exact-qa-report.md)

## v0.7 · 同步上游 1.8（开发中）

- 上游基线 pin: [bd5ee05](https://github.com/libook/CatCursor-Windows/commit/bd5ee05331306d9ee756cff795179d7a9453f1e2)。Rust 版本号为 0.7.0，不是上游 1.8。
- 三款新增皮肤（银渐层、三花德文、蓝灰英长）；五猫新休息、推球、紧密跟随及后续放置契约修复。
- 保持 16 MiB 烘焙内存预算、滚动完整子树重绘及原生 UI。15 张卡片、旧设置兼容、安装目录自启动。Win11 原生 DWM Desktop Acrylic 已整合；系统关闭透明度、远程桌面、高对比度及不支持的环境稳定回退。Windows Server 下实际界面采用回退材质，实体 Win11 的真实模糊效果待验证。
- 启动更新提醒仅查询本仓库正式 Release，点击前往 GitHub，不自动下载或替换程序。
- 独立 Windows MSVC/Rust 已通过 3,630/3,630 命令流、600×600 BGRA 与生产裁剪三重 SHA 对照，28,687 帧烘焙回归及 最终 97 项原生单测通过。该证据已在最终构建提交 118811aa 复验；毛玻璃独立整合候选 5f16b4d 另通过 336 项实际滚动重绘检查（零差异），实体 Win11 性能与毛玻璃视觉待复验。[验收报告](docs/v07-exact-qa-report.md)。

## v0.6 · 设置窗口滚动修复

- 修复同步移动子控件时重入自绘导致的丢绘风险，统一延迟刷新和子窗口无效区补绘；设置设计、控件功能、动物绘制与烘焙内存优化不变。
- Windows Server 云端候选回归：24 个原生交互场景、168 个截图检查点；原版 1,516 个样本、烘焙 1,698 帧零像素差异。
- Windows 11 实机候选报告：20 分钟私有内存均值 **11.61 MiB**；设置窗口平均 **19.82 MiB**，10 轮开关未见资源持续增长；实时帧率基本一致。
- 限制：实际 100–200% DPI、明暗主题的目视验收尚未完成；冷烘焙 CPU 19.22%→23.59%，原因待复核。云端强制重入复现不等于原始物理环境自然复现。毛玻璃升级不在本次范围。

[更新说明](docs/RELEASE-v0.6.0.md) · [云端 QA](docs/v06-scroll-qa-report.md) · [实机性能报告](docs/v06-physical-performance-report.md)

## v0.5 · 内存与响应优化（历史更新）

- 本地烘焙完成后，释放前台和烘焙工作线程的实时渲染资源；已有有效缓存的热启动直接加载，不重复创建完整 Direct2D 渲染器。
- 烘焙缓存驻留预算调整为 16 MiB（实时模式原预算不变），降低图像解码复制与重复分配；保留旧缓存格式和原版画面。
- 对低频资源采用按需初始化或释放，包括音频混音器与 WinHTTP；深度休眠时释放原生绘制表面，唤醒仍使用原 Direct2D 原生路径。
- 优化原版姿态解算和绘制命令的临时缓冲复用，不更改浮点算法、帧率上限或材质。
- 1,516 个独立原版样本及 1,698 帧黑猫缓存逐像素对照通过；详细链接见实机报告。

### 实测资源占用对比（2026-12-30）

同一台 Intel i3-12100 / Windows 11 实机，v0.5 测试候选连续采样 21 分钟（126 点）。

| 主进程指标 | v0.4.0 | v0.5 测试候选 | 降幅 |
|---|---:|---:|---:|
| 私有内存均值 | 174.6 MiB | **17.25 MiB** | **90.1%** |
| 私有内存峰值 | 179.5 MiB | **18.7 MiB** | |
| 工作集均值 | 159.0 MiB | **38.60 MiB** | **75.7%** |
| 单核 CPU 均值 | 1.917% | **0.394%** | **79.5%** |

上述为用户日常使用/空闲混合的主进程采样；不代表每一模式 CPU 均下降、同配置 C++ 直接比较或全进程总内存。正式 v0.5 基于实测 E 候选，仅更新发行版本标识并重新构建、回归测试。

[完整实机报告](docs/v05-real-pc-performance.md) · [脱敏原始 CSV](docs/v05-real-pc-samples.csv) · [v0.5 更新说明](docs/RELEASE-v0.5.0.md)

### v0.5 已知问题

新版设置窗口滚动时，在部分 Windows 环境可能出现卡片或控件重绘残影、重复、截断和错位。当前版本保留原设置 UI；v0.6 针对重绘机制实施修复，实体显示验收仍待完成。

## v0.4 · 跟进原版 1.6（历史更新）

- **全新 Win11 风格设置**：左侧真实动物预览、实际运行状态、试听与暂停；右侧12种动物卡、指针、尺寸、透明度及偏好。设置分批应用，支持中英文、恢复默认、滚动与 DPI 缩放，窗口无法建立时回退至原生旧设置。
- **跟随系统主题**：Windows 亮色/暗色自动刷新；深灰蓝暗色背景和橙色强调。DWM 特效视系统支持情况启用，旧系统保留可读的原生回退。

- **全屏/游戏自动静默**：进入全屏隐藏三层并恢复系统指针，暂停音效、监听和后台烘焙；离开自动恢复，与手动暂停独立。普通最大化窗口不被视作全屏。
- **帧率上限**：自动刷新（最高120Hz）、60 FPS、30 FPS；休息动作仍按对应低帧率运行。不因切换帧率重烘焙。
- **睡眠和唤醒**：睡眠中轻微鼠标移动不会立即惊醒；慢速/快速移动分别触发原版唤醒。
- **音量互动**：音量升降各用对应音包，轻晃呼噜、静音停止；改善 XAudio2 初始化、失效恢复、默认输出端点切换及过期通知。普通点击、滚动、拖动和奔跑不额外强行添加声效。
- **更新提醒**：默认开启，可关闭。启动与24小时周期检查本项目 GitHub 最新正式 Release，仅提示用户打开官方下载页，不自动下载、执行或安装。旧Rust配置曾强制关闭时一次性迁移，显式关闭后尊重该选择。

## 隐私与安全

界面、动画、音效与缓存均在本机运行。音量交互只监听 Windows 默认输出端点的音量/静音变化，不录音、不上传音量或鼠标信息。更新检查只向固定本仓库 HTTPS Release 地址请求公开版本信息；关闭后停止新请求。无自动安装、无远程命令执行。

## Native QA

独立参考源锁定 [CatCursor-Windows v1.6.0](https://github.com/libook/CatCursor-Windows/releases/tag/v1.6.0)（7b6ddb85e858127a4d8c4ff6a757fbfb3f559a1d）。历史 v0.3 的原版逐像素证据保留；v0.4 重新核验 Windows 原生渲染和应用行为。

- [原1.6源码差异与逐项SHA](qa/v16/upstream-render-diff.json)
- [v0.4 测试记录](docs/v04-final-qa.md)
- [v0.3 历史严格验证](docs/v03-strict-windows-qa.md)

### 20 分钟实机性能测试（2026-12-30）

维护者在真实 Windows 电脑上采集 v0.4.0 的资源占用：20 分 49 秒、123 组采样（246 条进程记录）。原始 CSV 已复算。

| 主进程指标 | 实测 |
|---|---:|
| 单核等效 CPU 平均（23.94 CPU 秒 / 1249 秒） | **1.92%** |
| CPU 采样峰值（短暂活跃段） | 32.3% |
| 工作集内存均值 / 最大 | 159.0 / 207.1 MB |
| 私有内存均值 / 最大 | 174.6 / 179.5 MB |
| 私有内存首 → 末 | 177.1 → 172.7 MB |
| 线程 / 句柄 | 16–20 / 647–656 |

两进程在全部采样点均存活；本次窗口未发现持续内存增长或重启迹象。辅助进程工作集均值 9.7 MB、私有 1.5 MB。不是长期无泄漏保证；音频、GPU 与 FPS 不在本次测试范围。

![20 分钟实机资源曲线](docs/v04-real-pc-performance.svg)

[完整实机报告](docs/v04-real-pc-performance.md) · [采样数据 CSV](docs/v04-real-pc-samples.csv)

### 已知边界

Windows Server CI 不是实体 Win11 混合 DPI、多屏和真实声卡测试。灰兔原始折耳依赖前驱状态，任意历史中的烘焙帧与实时帧不一定相同，建议灰兔使用实时模式。普通音量事件测试通过，但 CI 没有活动输出端点，实际 XAudio2 输出探测未通过；试听、音量联动与切换声卡需实体设备确认。若系统不支持现代窗口样式和 DWM 效果，仍可使用原生窗口功能。

后续版本均同时发布单文件 EXE 与便携 ZIP，且两者使用完全相同的已测试可执行文件。详见 [发布规范](docs/RELEASING.md)。

## Build from source

Windows x64 Visual Studio MSVC Build Tools、Windows SDK、Rust stable，进入 x64 Developer PowerShell：

```powershell
git clone https://github.com/snowmanwa/CatCursor-Windows-rust.git
cd CatCursor-Windows-rust
.\build-windows.ps1
```

输出 `target\x86_64-pc-windows-msvc\release\CatCursorRust.exe`。

## English

Native Rust port of the MIT-licensed CatCursor desktop pet. v0.5 focuses on baked-cache memory lifecycle and lazy resources; the physical 21-minute test recorded 17.25 MiB mean private memory and 0.394% one-core CPU in the main process, down from 174.6 MiB and 1.917% in the earlier v0.4 run on the same machine. v0.6 targets settings scrolling repaint artifacts without changing layout or renderer; physical visual acceptance and cold-bake CPU variance remain outstanding. v0.4 follows upstream Windows 1.6 behavior, restores volume-directed animal sounds, checks the fork's own official releases, and provides a native system-theme-aware settings window. The runner uses actual independent original MSVC/Rust command and pixel comparisons; see the linked QA report for measured coverage and physical-device limitations. A separate [20-minute physical Windows PC resource monitor](docs/v04-real-pc-performance.md) covers 123 samples: 1.92% equivalent single-core CPU utilization, 174.6 MB mean private memory (main process), with no sustained memory growth observed during that window.

## License

[MIT](LICENSE)。感谢上游作者 [libook](https://github.com/libook) 和原项目贡献者。上游 v1.8 三款新猫、重做的休息周期、推球四档步态、紧密跟随与相关脚本及数据来自 [ICLiuLi/CatCursor4Win](https://github.com/ICLiuLi/CatCursor4Win)（MIT），此分支将保留其来源与许可声明。保留原版资源与许可证，本仓库为独立 Rust 移植，不代表原作者官方版本。
