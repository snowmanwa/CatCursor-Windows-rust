# CatCursor Windows · Rust

轻量、离线的 Windows 桌面动物伙伴。以原版 [libook/CatCursor-Windows](https://github.com/libook/CatCursor-Windows) 为基础，使用 **Rust + Win32 + Direct2D** 重写运行时。

**v0.3.0 预览版**：从 v0.2 的近似矢量重绘升级为原版实时三维骨架、物种细节及绘制命令移植。实际 Windows MSVC 验收通过 1,516 个独立样本的命令流、600×600 BGRA 和裁剪三项完全一致。它并不是通过预渲染图片或回放原版命令模拟出来的。

![v0.3 Windows MSVC 实际实时渲染：12 款动物坐姿（原始帧组合展示）](docs/actual-live-preview.png)

## 下载 / Download

- [Windows x64 v0.3.0 预览版](https://github.com/snowmanwa/CatCursor-Windows-rust/releases/tag/v0.3.0)
- [可下载 ZIP](https://github.com/snowmanwa/CatCursor-Windows-rust/releases/download/v0.3.0/CatCursor-Rust-v0.3.0-Windows-x64.zip)
- [v0.2.0 旧版](https://github.com/snowmanwa/CatCursor-Windows-rust/releases/tag/v0.2.0)

退出正在运行的其它 CatCursor 实例，解压至独立目录，双击 `CatCursorRust.exe`。无需安装 Node.js、Python 或 Electron，不需要更改系统安全设置。右键系统托盘图标打开设置、暂停或退出。

## 有什么新变化

- 12 种动物和原版 18 个动作片段，包括走路、奔跑、坐卧、睡醒、伸懒腰、抬爪、旋转、叫声和毛线球。
- 原版 f64 姿态、骨架求解、椭球投影、轮廓阴影、物种专用钩子与 Direct2D 绘制命令改为 Rust 实时生成。
- 支持透明分层窗口、尺寸、透明度、DPI 缩放、声音开关与可选帧烘焙。默认使用实时渲染。
- 125%/175% DPI 下缓存使用精确比例位模式；新缓存与旧版隔离。同步修正 Direct2D / COM 线程资源生命周期。
- 保留原版动物音效 WAV 与图标资源。生产运行时不链接 C++、不执行 JavaScript，不新增网络请求。原 C++ 仅用于独立 QA 验证。

## 验收情况

| Windows Server 2025 验收 | 结果 |
|---|---|
| 原版 MSVC 与 Rust 分别实时生成命令 | 1,516/1,516 SHA-256 一致 |
| 独立 600×600 BGRA 和实际裁剪 | 1,516/1,516 零差异 |
| 12 皮肤 × 5 DPI × 3 尺寸 × 3 透明度 | 540/540 通过 |
| 黑猫全部烘焙帧、取消、重启、旧缓存隔离 | 1,698/1,698 通过 |
| Win32 分层窗口及桌面合成测试 | 180/180 通过 |
| 同机实时 benchmark | 58.70 FPS；v0.1 混合版 58.41 FPS |

**证据：** [严格 MSVC CI](https://github.com/snowmanwa/CatCursor-Windows-rust/actions/runs/52556128856) · [最终源码生产复验](https://github.com/snowmanwa/CatCursor-Windows-rust/actions/runs/52556933075) · [逐样本 SHA-256 表](docs/windows-msvc-1516-final.csv) · [完整技术报告](docs/v03-strict-windows-qa.md) · [最终整体复验](docs/v03-final-production.md)。

这些结论来自定量 CI，非实体 Win11 全场景测试。19,672 帧在 Linux 的独立命令对照已验证，但不将其冒充 Windows 所有帧的逐像素验证。

## 已知问题与后续

- 灰兔原版折耳姿态依赖上一帧；任意前驱下，当前烘焙缓存与实时帧可能不同。建议灰兔使用实时模式，后续修正。
- 用户实机反馈声音触发偏少；音效触发映射、音频设备与长期实际交互还需验收。
- 真实 Win11 多屏混合 DPI、系统鼠标拖动、长时运行未完成全量验收。v0.3 暂作为公开预览，后续版本继续处理，欢迎提交可复现的 Issue。

## 从源码构建

环境：Windows x64、Rust stable（CI 1.100.1）、Visual Studio MSVC x64 Build Tools（CI 19.52.37032.0）、Windows SDK resource compiler。

在 Visual Studio x64 Developer PowerShell：

```powershell
git clone https://github.com/snowmanwa/CatCursor-Windows-rust.git
cd CatCursor-Windows-rust
.\build-windows.ps1
```

输出：`target\x86_64-pc-windows-msvc\release\CatCursorRust.exe`。

独立验证脚本位于 `qa/native/`、`qa-final/` 与 `.github/workflows/`。原版代码固定于上游提交 `96d3ba0cdf69181f7e100f278c1098d9a8d170eb`，仅编译参考验证器。

## English

A native, offline Windows desktop pet reimplemented in Rust and Win32/Direct2D. v0.3.0 is a public preview: 1,516 independently generated original-MSVC/Rust samples matched command-stream SHA-256, raw BGRA and adaptive crop exactly. See the linked QA evidence above. Rabbit cache order dependence, sound behavior and physical Windows 11 testing remain open. No claim of complete runtime equivalence is made.

## 许可 / License

[MIT](LICENSE)。感谢原作者 [libook](https://github.com/libook) 及原项目贡献者；保留原版 MIT 许可、署名与资源。此项目为独立 Rust 移植，不代表上游官方版本。依赖许可证位于 `licenses/`。
