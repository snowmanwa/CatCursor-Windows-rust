# ChasePaw · Windows v1.0.1

[中文](#中文) | [English](#english) | [English README](README.en.md)

[![Release v1.0.1](https://img.shields.io/badge/Release-v1.0.1-2176ae)](https://github.com/snowmanwa/CatCursor-Windows-rust/releases/tag/v1.0.1)
![Rust + Win32 + Direct2D](https://img.shields.io/badge/Rust-Win32%20%2B%20Direct2D-e7825d)
[![MIT](https://img.shields.io/badge/License-MIT-green)](LICENSE)

## 中文

> ChasePaw（原 CatCursor Rust）：原生轻量桌面宠物，采用 Rust + Win32 + Direct2D。15 款动物实时生成动作与绘制命令，无 Electron、WebView2 或预制动画帧依赖。

### 下载 v1.0.1

| 下载 | Windows x64 | Windows ARM64（原生） |
|---|---|---|
| 独立 EXE | [EXE](https://github.com/snowmanwa/CatCursor-Windows-rust/releases/download/v1.0.1/ChasePaw-v1.0.1-Windows-x64.exe) | [EXE](https://github.com/snowmanwa/CatCursor-Windows-rust/releases/download/v1.0.1/ChasePaw-v1.0.1-Windows-arm64.exe) |
| 便携 ZIP | [ZIP](https://github.com/snowmanwa/CatCursor-Windows-rust/releases/download/v1.0.1/ChasePaw-v1.0.1-Windows-x64.zip) | [ZIP](https://github.com/snowmanwa/CatCursor-Windows-rust/releases/download/v1.0.1/ChasePaw-v1.0.1-Windows-arm64.zip) |
| 安装包 | [Setup.exe](https://github.com/snowmanwa/CatCursor-Windows-rust/releases/download/v1.0.1/ChasePaw-v1.0.1-Windows-x64-Setup.exe) | [Setup.exe](https://github.com/snowmanwa/CatCursor-Windows-rust/releases/download/v1.0.1/ChasePaw-v1.0.1-Windows-arm64-Setup.exe) |

[完整更新说明](https://github.com/snowmanwa/CatCursor-Windows-rust/releases/tag/v1.0.1) · [SHA-256 校验](https://github.com/snowmanwa/CatCursor-Windows-rust/releases/download/v1.0.1/SHA256SUMS.txt) · [构建清单](https://github.com/snowmanwa/CatCursor-Windows-rust/releases/download/v1.0.1/build-manifest.json)

### 此次更新

- 降低重复渲染、DIB 分配和输入轮询成本；无损紧凑步态索引。
- 本地缓存快速复用、校验与损坏后自动隔离重建。
- 设置保存失败提示与重试、键盘操作、高对比模式和紧凑布局优化。
- 更新中断恢复、安装卸载安全强化，继续保留既有设置、缓存、安装目录和更新通道。
- 两种架构均提供三种发行文件。ARM64 请下载原生版本；旧 x64 模拟版不会自动切换架构。

### 实测性能

同机 x64 云端 Windows 对照官方 v1.0.0 和本次实际发行 EXE。正常热缓存私有内存 26.14 → 24.53 MiB，单核心口径 CPU 6.42% → 6.04%；独立短时合成热缓存私有内存 14.54 → 13.70 MiB，帧率均约 59.90 FPS。[完整实测证据](https://github.com/snowmanwa/CatCursor-Windows-rust/actions/runs/52975599346)。CPU 估计存在样本波动，不等于用户每台机器的结果。

### 15 款动物 / Pets

![15 款原生渲染图](docs/v09-15-native-pets.png)

黑猫、橘猫、三花猫、金渐层、熊喵喵、耄耋、小狗、巴哥犬、腊肠犬、金毛、金丝熊、灰兔、银渐层、三花德文、蓝灰英长。

### 设置界面

以下为既有 Windows 原生设置界面截图，具体 v1.0.1 操作体验见实际程序。

![设置界面亮色](docs/v094-settings-light.png)
![设置界面暗色](docs/v094-settings-dark.png)

### 使用与验证提示

- 同架构旧名 EXE 是新名文件的逐字节相同兼容别名，不是第二套程序。
- Setup 按用户安装，卸载保留偏好及缓存。若需回退，先退出新程序并关闭其自启动；安装版可卸载后使用旧的便携版本，避免在同一目录直接强行降级。
- 发行文件无 Authenticode 签名，请使用官方 SHA-256 校验。云端原生测试不等于实体设备验证。完整真实公网自动更新仍需实体正常用户桌面确认。
- 严格回归：x64 3,630/3,630 黄金样本与15款43,969帧烘焙一致；ARM64代表两款7,252帧烘焙一致，其他13款完整烘焙未覆盖。两架构各540个转换样本同架构一致，跨架构类型化参数及像素一致540/540，raw f64仅275/540一致。[回归证据](https://github.com/snowmanwa/CatCursor-Windows-rust/actions/runs/52978917623)。
- 双架构各 198 项原生测试：[最终构建](https://github.com/snowmanwa/CatCursor-Windows-rust/actions/runs/52974747383)；发行包、安装和旧更新器：[候选证据](https://github.com/snowmanwa/CatCursor-Windows-rust/actions/runs/52979032686)。

## English

ChasePaw (formerly CatCursor Rust) is an independent native Windows desktop pet with 15 live-generated animals, built in Rust + Win32 + Direct2D. v1.0.1 improves runtime scheduling, cache efficiency, update recovery, settings reliability and installer safeguards. Download x64 or native ARM64 as a standalone EXE, portable ZIP or per-user Setup from the table above.

See the [full release notes](https://github.com/snowmanwa/CatCursor-Windows-rust/releases/tag/v1.0.1) and [English README](README.en.md). Existing settings, caches and updater aliases remain compatible. Hosted CI does not replace physical-device acceptance.

## Build from source / 源码构建

Windows + Visual Studio MSVC Build Tools + Windows SDK + Rust:

```powershell
.\build-windows.ps1 -TargetArch x64
.\build-windows.ps1 -TargetArch arm64
```

[安装器说明](installer/README.md) · [发布规范](docs/RELEASING.md) · [QA 说明](qa/README.md)

## License / 致谢

猫咪形象与原始动画引擎由 [@bitan_builds](https://x.com/bitan_builds) 创作，欢迎通过 [CatCursor 正版官网](https://www.catcursor.space/) 支持原作。本仓库为独立社区 Rust 移植版，并非官方发行版本。

The original cat character and animation engine were created by [@bitan_builds](https://x.com/bitan_builds). Please support the original creator at the [official CatCursor website](https://www.catcursor.space/). This repository is an independent community Rust port, not an official release.

[MIT](LICENSE). 感谢 [libook/CatCursor-Windows](https://github.com/libook/CatCursor-Windows)、[ICLiuLi/CatCursor4Win](https://github.com/ICLiuLi/CatCursor4Win)（MIT）、[SpaceX-Vision/CatCursor](https://github.com/SpaceX-Vision/CatCursor) 与社区贡献者。第三方许可：[NOTICE.md](NOTICE.md)。
