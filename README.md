# CatCursor Windows · Rust

[中文](#中文) | [English](#english) | [English README](README.en.md)

[![Release v0.9.3](https://img.shields.io/badge/Release-v0.9.3-2176ae)](https://github.com/snowmanwa/CatCursor-Windows-rust/releases/tag/v0.9.3)
![Rust + Win32 + Direct2D](https://img.shields.io/badge/Rust-Win32%20%2B%20Direct2D-e7825d)
[![MIT](https://img.shields.io/badge/License-MIT-green)](LICENSE)

## 中文

轻量原生 Windows 桌面宠物，使用 **Rust + Win32 + Direct2D**。15 款动物实时生成动作与绘制命令，不依赖 Electron、WebView2、Node.js 或预制动画帧。

### v0.9.3 正式版 · 精简托盘菜单

| 下载 | 链接 |
|---|---|
| Windows x64 独立 EXE | [下载 EXE](https://github.com/snowmanwa/CatCursor-Windows-rust/releases/download/v0.9.3/CatCursor-Rust-v0.9.3-Windows-x64.exe) |
| Windows x64 便携 ZIP | [下载 ZIP](https://github.com/snowmanwa/CatCursor-Windows-rust/releases/download/v0.9.3/CatCursor-Rust-v0.9.3-Windows-x64.zip) |
| 校验与来源 | [SHA256SUMS.txt](https://github.com/snowmanwa/CatCursor-Windows-rust/releases/download/v0.9.3/SHA256SUMS.txt) · [build-manifest.json](https://github.com/snowmanwa/CatCursor-Windows-rust/releases/download/v0.9.3/build-manifest.json) |

- **托盘菜单精简：** 仅保留设置、暂停/恢复、全屏静默、本地烘焙、检查更新、开机自启和退出。最新版本号以不可点击文字展示，设置底部也显示版本号。动物、指针、大小、帧率、音效等仍可在设置中调整。
- **应用内更新（v0.9.2 起）：** 每24小时自动检查、托盘手动检查、点击下载并更新、进度与取消、官方 SHA-256 校验、安全替换重启及失败自动回退。
- v0.9.2 用户可使用应用内更新；从 v0.9.1 及以前升级需手动下载一次。无新增常驻更新进程，不自动提权。
- v0.9.1 的 **冷烘焙 21.26 → 9.78 秒，耗时减少约 54%**（同机 5,520 帧，4 组对照）；60 FPS 实时 CPU 单核口径 12.65% → 12.15%，热缓存私有内存约 14.59 MiB。
- 优化命令生成、姿态求值、帧索引和 PNG 解码，不改变官方资产或视觉效果。
- 同步上游 v1.9.0；采用官方 CCPACK v1.0 和 CCIR，所有 15 款动物使用统一资产包。
- 保留实时动作、五猫休息与推球、紧密跟随、三种指针、音效与音量、即时切换外观/尺寸/透明度、全屏静默、自启、明暗毛玻璃设置。
- 保留多线程本地烘焙、16 MiB 热缓存预算、未缓存尺寸切换 200 ms 防抖以及旧缓存隔离。
- 正式 EXE 来自已经验证的 Windows 原生构建。先退出旧版再运行，首次使用未烘焙的目标会建立新缓存；已启用更新提醒；支持应用内下载并更新，失败时可手动下载。

### 15 款动物 · 实际渲染

![15 款 v0.9 原生 Direct2D 渲染图](docs/v09-15-native-pets.png)

黑猫、橘猫、三花猫、金渐层、熊喵喵、耄耋、小狗、巴哥犬、腊肠犬、金毛、金丝熊、灰兔、银渐层、三花德文、蓝灰英长。

[v0.9.1 15 张原始 600×600 渲染（引擎与资产未变）](https://github.com/snowmanwa/CatCursor-Windows-rust/releases/download/v0.9.1/v091-native-pets.zip) · [v0.9.2 540 样本精确对照](https://github.com/snowmanwa/CatCursor-Windows-rust/releases/download/v0.9.2/v092-exact-transitions540.csv)

### 设置界面

实际 Windows Server CI 截图（系统不支持毛玻璃时的回退界面）：

![亮色窗口](docs/v09-settings-light.png)
![暗色窗口](docs/v09-settings-dark.png)

### 验证

- v0.9.3：Windows 原生菜单契约、设置滚动与精确渲染回归通过；[本轮 CI](https://github.com/snowmanwa/CatCursor-Windows-rust/actions/runs/52932204376)。实体 Windows 11 验收另行进行。
- 以下为 v0.9.2 历史证据：
- 8/8 CI 任务通过，166项 Windows 单测，540/540 帧精确对照，168个滚动检查点零差异。
- 实际官方文件下载校验、隔离原生进程替换与重启、启动失败回退、v0.9.1 缓存双向互通通过。
- 原始资产与渲染引擎未变。当时尚未有下一版正式更新，完整公网升级与实体 Win11 验收未覆盖。

[v0.9.3 更新说明](docs/RELEASE-v0.9.3.md) · [v0.9.2 更新说明](docs/RELEASE-v0.9.2.md) · [更新器设计](docs/UPDATER-v0.9.2.md) · [原生 CI](https://github.com/snowmanwa/CatCursor-Windows-rust/actions/runs/52921891660)

## English

Native Windows desktop pet in **Rust + Win32 + Direct2D**, with 15 live-generated animals. No browser runtime or prerecorded animation playback.

v0.9.3 simplifies the tray menu and shows the installed version. All detailed preferences remain in Settings. v0.9.2 introduced in-app updates: daily stable-release checks, manual tray check, explicit download confirmation, progress/cancel, SHA-256 verification, safe executable replacement/restart, and rollback on failed startup. Settings and caches are retained. No persistent updater or automatic elevation. **v0.9.2 can update in-app; older versions require a manual download once.**

- [Standalone EXE](https://github.com/snowmanwa/CatCursor-Windows-rust/releases/download/v0.9.3/CatCursor-Rust-v0.9.3-Windows-x64.exe) · [Portable ZIP](https://github.com/snowmanwa/CatCursor-Windows-rust/releases/download/v0.9.3/CatCursor-Rust-v0.9.3-Windows-x64.zip) · [Checksums](https://github.com/snowmanwa/CatCursor-Windows-rust/releases/download/v0.9.3/SHA256SUMS.txt)
- [540 exact comparison samples](https://github.com/snowmanwa/CatCursor-Windows-rust/releases/download/v0.9.2/v092-exact-transitions540.csv) · [Native CI](https://github.com/snowmanwa/CatCursor-Windows-rust/actions/runs/52921891660) · [Release notes](docs/RELEASE-v0.9.2.md)

v0.9.3 native tray, settings scroll and exact render regression passed in [CI](https://github.com/snowmanwa/CatCursor-Windows-rust/actions/runs/52932204376). Historical v0.9.2 results: eight CI jobs passed, including actual official download verification, isolated native replacement/rollback, 166 Windows tests and 540 exact transitions. Physical Win11 and complete public upgrade acceptance remain separate.

## Build from source / 源码构建

Windows x64 Visual Studio MSVC Build Tools + Windows SDK + stable Rust:

```powershell
git clone https://github.com/snowmanwa/CatCursor-Windows-rust.git
cd CatCursor-Windows-rust
.\build-windows.ps1
```

Output: `target\x86_64-pc-windows-msvc\release\CatCursorRust.exe`.

## License / 致谢

[MIT](LICENSE). 感谢 [libook/CatCursor-Windows](https://github.com/libook/CatCursor-Windows)、[ICLiuLi/CatCursor4Win](https://github.com/ICLiuLi/CatCursor4Win)（MIT）与社区贡献者。Independent Rust port; original attribution and licenses retained.
