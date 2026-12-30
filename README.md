# CatCursor Windows · Rust

Windows 原生桌面动物伙伴，基于 [libook/CatCursor-Windows](https://github.com/libook/CatCursor-Windows) 的 MIT 项目，以 **Rust + Win32 + Direct2D** 实时计算原版动物的骨架、动作、轮廓与毛色。无需 WebView2、Electron、Node.js 或 Python。

> **v0.8.0 开发候选**：同步上游 [1.8.1 与 1.8.2](https://github.com/libook/CatCursor-Windows/blob/c85768424807b92f77076855cda4f920c4a88ca2/docs/releases/v1.8.2.md)，固定源码 c857684。多线程烘焙、每帧确定性与软件 D2D 正在严格验证，尚未发布。以下下载仍为稳定 v0.7.0。

## 下载 · v0.7.0

| Windows x64 | 下载 |
|---|---|
| 独立 EXE（不需解压） | [CatCursor v0.7.0.exe](https://github.com/snowmanwa/CatCursor-Windows-rust/releases/download/v0.7.0/CatCursor-Rust-v0.7.0-Windows-x64.exe) |
| 便携 ZIP（包含同一 EXE、许可证和说明） | [CatCursor v0.7.0.zip](https://github.com/snowmanwa/CatCursor-Windows-rust/releases/download/v0.7.0/CatCursor-Rust-v0.7.0-Windows-x64.zip) |
| 校验文件 | [SHA256SUMS.txt](https://github.com/snowmanwa/CatCursor-Windows-rust/releases/download/v0.7.0/SHA256SUMS.txt) |

[完整发布说明](https://github.com/snowmanwa/CatCursor-Windows-rust/releases/tag/v0.7.0) · [构建清单](https://github.com/snowmanwa/CatCursor-Windows-rust/releases/download/v0.7.0/build-manifest.json)

先退出旧版程序，再启动新版。旧配置保持兼容，v0.7 使用独立的 v7 烘焙缓存格式，不覆盖 v0.6 缓存。

## 15 款动物

![15 款实际 Rust Direct2D 渲染](docs/v07-15-native-pets.png)

黑猫、橘猫、三花猫、金渐层、熊喵喵、耄耋、小狗、巴哥犬、腊肠犬、金毛、金丝熊、灰兔、银渐层、三花德文、蓝灰英长。

[15 张原尺寸渲染图](docs/v07-native-pets/) · [预览图逐款 SHA](docs/v07-preview-sha256.csv)。以上为实际程序实时生成的 600×600 渲染导出，不是概念图或预制帧回放。

## Win11 原生设置窗口

支持系统明暗模式及 DWM Desktop Acrylic。窗口背景、动物卡片、预览、偏好区及底栏一致使用真实半透明绘制；文字和动物保持清晰。系统关闭透明效果、高对比度、远程桌面及不支持的环境自动回退。

下面是最终版本实际 Windows Server 原生窗口截图，使用不透明回退材质，而不是伪造的 Win11 透光效果图。

![v0.7 明色设置窗口](docs/v07-settings-light.png)

![v0.7 暗色设置窗口](docs/v07-settings-dark.png)

## v0.7.0 更新

- 同步上游 v1.7、v1.8 与后续修复，固定 [bd5ee05](https://github.com/libook/CatCursor-Windows/commit/bd5ee05331306d9ee756cff795179d7a9453f1e2)。本 Rust 版本为 **0.7.0**，并非上游 1.8.0。
- 新增银渐层、三花德文、蓝灰英长；五猫新休息周期、两段式醒来与推球四档步态；紧密跟随开关及六项配置。
- 同步停步、Idle / LastStep、防止指针穿插、顶部围栏和姿态级平滑修复。
- 设置界面统一原生毛玻璃、15 张可选卡片、预览及触控式操作；保留 v0.6 滚动完整子树重绘。
- 保留系统指针/激光/红点、三档尺寸、透明度、自动高刷/60/30 FPS、音效、全屏静默、烘焙缓存、自启；更新提醒启动检查本仓库，点击打开 GitHub 下载页，不自动替换 EXE。
- 保留 v0.5 的 16 MiB 烘焙驻留内存预算、缓存就绪后释放两套实时渲染资源、有效热缓存不重复创建渲染器。

## 验证与已知问题

| 测试 | 结果 |
|---|---|
| 原 C++ 与 Rust 独立实时命令、600×600 BGRA、生产裁剪 SHA-256 | 3,630/3,630 三重零差异 |
| 本地烘焙、磁盘缓存和重新启动 | 28,687 帧严格一致（已记录灰兔历史依赖边界） |
| Windows 原生应用单元测试 | 97/97 |
| 全界面半透明像素与重绘 | 28/28 语义透明度检查、336/336 滚动检查通过 |
| 云端运行活跃 benchmark | 59.90 FPS（Windows Server，不代表实体 PC） |

[最终 QA 及所有样本证据](docs/v07-exact-qa-report.md) · [原生构建](https://github.com/snowmanwa/CatCursor-Windows-rust/actions/runs/52697194180) · [严格像素复验](https://github.com/snowmanwa/CatCursor-Windows-rust/actions/runs/52697194200) · [烘焙性能调查](docs/v07-bake-speed-investigation.md)

- 首次烘焙新尺寸或新 DPI 时，五款新休息流程的动物需要 5,192–5,554 帧。维护者实机报告约 2–3 分钟；缓存完成后可复用。三轮提速实验未证明显著收益，未合入。后续计划分阶段精确烘焙、断点续烘，不降低像素精度。
- 灰兔原版折耳依赖前驱姿态历史，任意历史不能以固定烘焙帧保证一致，建议使用实时模式。
- 已在 Windows 11 实机确认第一版外框 DWM 透光；最终内部半透明修复的 Win11 明暗视觉、所有实体 DPI、声卡与 v0.7 长时 CPU/内存仍需实测。不可用 Windows Server 隔离模块结果代替。
- 历史：[v0.6 滚动修复及实机测试](docs/v06-physical-performance-report.md)（20 分钟私有内存均值 11.61 MiB、设置窗口 19.82 MiB）；[v0.5 内存优化](docs/RELEASE-v0.5.0.md)。历史数据不代表 v0.7。

## Build from source

Windows x64 Visual Studio MSVC Build Tools、Windows SDK、Rust stable，进入 x64 Developer PowerShell：

```powershell
git clone https://github.com/snowmanwa/CatCursor-Windows-rust.git
cd CatCursor-Windows-rust
.\build-windows.ps1
```

输出 `target\x86_64-pc-windows-msvc\release\CatCursorRust.exe`。

## English

Native Windows desktop pet, Rust + Win32 + Direct2D. v0.7 follows upstream v1.8 and subsequent fixes pinned to bd5ee05; 15 skins, tight following, new rest cycles and native translucent settings. Independent real-time command, BGRA and crop hashes match all 3,630 samples. The 28,687 baked-frame tests and native scroll tests pass. Cold baking for a new size is still a known performance limitation; no unproven speedup has been merged. Physical final Win11 transparency, DPI and resource measurements remain pending. Download the standalone EXE or identical portable ZIP above.

## License

[MIT](LICENSE)。感谢 [libook/CatCursor-Windows](https://github.com/libook/CatCursor-Windows) 原作者、项目贡献者，及 [ICLiuLi/CatCursor4Win](https://github.com/ICLiuLi/CatCursor4Win)（MIT）贡献的三只新猫、重做休息、推球步态、紧密跟随及相关脚本数据。保留原版资源与许可；本仓库为独立 Rust 移植，非原作者官方版本。
