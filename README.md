# CatCursor Windows · Rust

[中文](#中文) | [English](#english) | [English README](README.en.md)

[![Release v0.9.5](https://img.shields.io/badge/Release-v0.9.5-2176ae)](https://github.com/snowmanwa/CatCursor-Windows-rust/releases/tag/v0.9.5)
![Rust + Win32 + Direct2D](https://img.shields.io/badge/Rust-Win32%20%2B%20Direct2D-e7825d)
[![MIT](https://img.shields.io/badge/License-MIT-green)](LICENSE)

## 中文

> **品牌更名预告：** 从 v1.0.0 起，本项目将正式更名为 **ChasePaw（原 CatCursor Rust）**。这只是独立社区 Rust 移植项目的品牌过渡，不是一个新项目，也不是 CatCursor 的官方发行版。当前 v0.9.5 仍可正常下载使用；新版正在进行旧版自动更新、设置、缓存及 Windows x64 / ARM64 安装兼容性测试。

轻量原生 Windows 桌面宠物，使用 **Rust + Win32 + Direct2D**。15 款动物实时生成动作及绘制命令，不依赖 Electron、WebView2、Node.js 或预制动画帧。

### v0.9.5 · 修复更新准备失败

| 下载 | Windows x64 | Windows ARM64（原生） |
|---|---|---|
| 独立 EXE | [EXE](https://github.com/snowmanwa/CatCursor-Windows-rust/releases/download/v0.9.5/CatCursor-Rust-v0.9.5-Windows-x64.exe) | [EXE](https://github.com/snowmanwa/CatCursor-Windows-rust/releases/download/v0.9.5/CatCursor-Rust-v0.9.5-Windows-arm64.exe) |
| 便携 ZIP | [ZIP](https://github.com/snowmanwa/CatCursor-Windows-rust/releases/download/v0.9.5/CatCursor-Rust-v0.9.5-Windows-x64.zip) | [ZIP](https://github.com/snowmanwa/CatCursor-Windows-rust/releases/download/v0.9.5/CatCursor-Rust-v0.9.5-Windows-arm64.zip) |
| 安装包 | [Setup.exe](https://github.com/snowmanwa/CatCursor-Windows-rust/releases/download/v0.9.5/CatCursor-Rust-v0.9.5-Windows-x64-Setup.exe) | [Setup.exe](https://github.com/snowmanwa/CatCursor-Windows-rust/releases/download/v0.9.5/CatCursor-Rust-v0.9.5-Windows-arm64-Setup.exe) |

[SHA-256 校验](https://github.com/snowmanwa/CatCursor-Windows-rust/releases/download/v0.9.5/SHA256SUMS.txt) · [构建清单](https://github.com/snowmanwa/CatCursor-Windows-rust/releases/download/v0.9.5/build-manifest.json) · [完整更新说明](docs/RELEASE-v0.9.5.md)

- 修复 GitHub REST API 返回 HTTP 403/429 时无法准备更新的问题：通过同一官方最新稳定发布的构建清单和 SHA-256 校验文件备用获取元数据，保留版本、大小、架构、SHA-256、HTTPS 和回退验证。旧版若仍遇到 403，请先手动下载本版一次。
- 保留 v0.9.4 的标题栏图标、DPI 响应、亮暗主题和滚动修复。
- Windows x64 与 ARM64 原生应用。可选 Setup 按当前用户安装，无需管理员权限；提供开始菜单与可选桌面快捷方式，卸载保留设置与缓存。
- 应用内更新选择运行程序自己的架构，并核验对应独立 EXE。x64 模拟版不会自动换成 ARM64；首次迁移 ARM64 请先退出旧版，再手动下载原生版本。
- ARM64 烘焙缓存独立，x64 原有缓存保持兼容。15 款动物、动画、渲染、音频与官方 CCPACK/CCIR 资产未变。
- 保留 v0.9.1 的烘焙优化、即时切换、毛玻璃设置、应用内安全更新和托盘精简菜单。
- 发行文件未做 Authenticode 签名；可使用官方 SHA-256 校验。ARM64 Setup 引导程序通过 Windows x86 模拟运行，安装的应用本身为原生 ARM64。ARM64 云端测试使用 Windows 11。

### 15 款动物 · 实际渲染

![15 款原生 Direct2D 渲染图](docs/v09-15-native-pets.png)

黑猫、橘猫、三花猫、金渐层、熊喵喵、耄耋、小狗、巴哥犬、腊肠犬、金毛、金丝熊、灰兔、银渐层、三花德文、蓝灰英长。

### 设置界面 / Settings (Windows Server CI)

![Settings v0.9.4 light](docs/v094-settings-light.png)
![Settings v0.9.4 dark](docs/v094-settings-dark.png)

### 验证

- v0.9.5：Linux 更新模块 14 项测试通过；原生 x64/ARM64 各 175 项单测通过。两架构均真实验证 403/429 备用路径、官方 v0.9.4 文件下载/SHA/PE、更新器原生回退；未在用户实体网络上复现 403。 [更新修复 CI](https://github.com/snowmanwa/CatCursor-Windows-rust/actions/runs/52942163464) · [候选构建 CI](https://github.com/snowmanwa/CatCursor-Windows-rust/actions/runs/52942662655)
- 以下为 v0.9.4 历史渲染/界面证据，本版相关源码未变：

- x64 原有黄金命令及裁剪 540/540 一致。
- 跨架构实际 Direct2D 输入及裁剪像素 540/540 一致；ARM64 两次独立进程的原始命令 540/540 一致。
- 跨架构原始 f64 命令 275/540 逐位一致，其余 265 个样本有低位差异；不宣称原始跨架构命令流完全相同。
- x64 168 个实际桌面滚动检查点通过；ARM64 原生设置窗口操作和窗口截图通过，但完整桌面滚动截图因云端系统窗口遮挡未验证。
- 云端双架构原生 QA 及安装器测试详见 [本轮更新说明](docs/RELEASE-v0.9.4.md)。实体 Windows 11 与未来 ARM64 公网升级另行验证。

[跨架构逐样本表](https://github.com/snowmanwa/CatCursor-Windows-rust/releases/download/v0.9.4/v094-arm64-cross-arch-typed540.csv) · [x64 严格对照表](https://github.com/snowmanwa/CatCursor-Windows-rust/releases/download/v0.9.4/v094-x64-exact-transitions540.csv)

### 既有性能优化

v0.9.1 历史 x64 同机数字：5,520 帧冷烘焙 21.26 → 9.78 秒（约 −54%），热缓存私有内存约 14.59 MiB。本数据不等于 ARM64 或本版本全机型性能承诺。

## English

> **Name transition:** Starting with v1.0.0, this project will officially be called **ChasePaw (formerly CatCursor Rust)**. It is a continuation of the independent community Rust port, not a new project or an official CatCursor release. The current v0.9.5 remains available; the new version is undergoing compatibility testing for upgrades, settings, caches, and Windows x64 / ARM64 installations.

Native Windows desktop pet in **Rust + Win32 + Direct2D**, with 15 live-generated animals. Available for x64 and native ARM64 as standalone EXE, portable ZIP and per-user Setup. See the download table above.

v0.9.5 adds a verified same-release manifest/checksum fallback if GitHub's REST API returns HTTP 403/429. If an older updater is blocked, download v0.9.5 manually once. v0.9.4 introduced the real title-bar icon, adds architecture-aware secure updates and native ARM64 support with a separate baked cache. All existing x64 caches, settings and animals are retained. Install/uninstall safeguards protect preferences and cache. The Setup bootstrapper uses x86 emulation on ARM64, while the installed executable is native ARM64.

540/540 x64 raw commands/crop matches, 540/540 cross-architecture typed Direct2D inputs and crop pixels, 540/540 ARM64 repeat raw commands. Cross-architecture raw f64 matches are 275/540. x64 live scroll passed all 168 checkpoints; ARM64 full live scroll capture was occluded by a Windows system window. See the [English README](README.en.md) for full validation and release links.

## Build from source / 源码构建

Windows + Visual Studio MSVC Build Tools + Windows SDK + Rust:

```powershell
.\build-windows.ps1 -TargetArch x64
.\build-windows.ps1 -TargetArch arm64
```

[安装器说明](installer/README.md) · [发布规范](docs/RELEASING.md) · [QA 说明](qa/README.md)

## License / 致谢

猫咪形象与原始动画引擎由 [@bitan_builds](https://x.com/bitan_builds) 创作，特别感谢原作者。欢迎通过 [CatCursor 正版官网](https://www.catcursor.space/) 支持原作；本仓库为独立的社区 Rust 移植版，并非官方发行版本。

The original cat character and animation engine were created by [@bitan_builds](https://x.com/bitan_builds). Please support the original creator at the [official CatCursor website](https://www.catcursor.space/). This repository is an independent community Rust port, not an official release.

[MIT](LICENSE). 感谢 [libook/CatCursor-Windows](https://github.com/libook/CatCursor-Windows)、[ICLiuLi/CatCursor4Win](https://github.com/ICLiuLi/CatCursor4Win)（MIT）、[SpaceX-Vision/CatCursor](https://github.com/SpaceX-Vision/CatCursor) 与社区贡献者。第三方许可证见 [NOTICE.md](NOTICE.md)。
