# ChasePaw · Windows v1.2.0

[中文](#中文) | [English](#english) | [English README](README.en.md)

[![Release v1.2.0](https://img.shields.io/badge/Release-v1.2.0-2176ae)](https://github.com/snowmanwa/CatCursor-Windows-rust/releases/tag/v1.2.0)
![Rust + Win32 + Direct2D](https://img.shields.io/badge/Rust-Win32%20%2B%20Direct2D-e7825d)
[![MIT](https://img.shields.io/badge/License-MIT-green)](LICENSE)

## 中文

> ChasePaw（原 CatCursor Rust）：使用 Rust + Win32 + Direct2D 的原生桌面宠物。15 款动物实时生成姿态与绘制命令，不依赖 Electron、WebView2 或预制动画帧。

> **仓库地址过渡（计划）：** 目前正式发行仍使用 `snowmanwa/CatCursor-Windows-rust`，尚未改名。计划先在原地址发布支持双地址的 v1.3.0 过渡版并验证升级，再将**同一个仓库**改名为 `snowmanwa/ChasePaw`。建议在改名前更新至过渡版；若旧客户端改名后不能自动更新，可通过原发行页重定向手动下载安装。新地址在正式切换前可能返回 404。[迁移与兼容说明](docs/REPOSITORY-MIGRATION-v1.3.md)

### 下载 v1.2.0

| 下载 | Windows x64 | Windows ARM64（原生） |
|---|---|---|
| 独立 EXE | [EXE](https://github.com/snowmanwa/CatCursor-Windows-rust/releases/download/v1.2.0/ChasePaw-v1.2.0-Windows-x64.exe) | [EXE](https://github.com/snowmanwa/CatCursor-Windows-rust/releases/download/v1.2.0/ChasePaw-v1.2.0-Windows-arm64.exe) |
| 便携 ZIP | [ZIP](https://github.com/snowmanwa/CatCursor-Windows-rust/releases/download/v1.2.0/ChasePaw-v1.2.0-Windows-x64.zip) | [ZIP](https://github.com/snowmanwa/CatCursor-Windows-rust/releases/download/v1.2.0/ChasePaw-v1.2.0-Windows-arm64.zip) |
| 安装包 | [Setup.exe](https://github.com/snowmanwa/CatCursor-Windows-rust/releases/download/v1.2.0/ChasePaw-v1.2.0-Windows-x64-Setup.exe) | [Setup.exe](https://github.com/snowmanwa/CatCursor-Windows-rust/releases/download/v1.2.0/ChasePaw-v1.2.0-Windows-arm64-Setup.exe) |

[发行页面](https://github.com/snowmanwa/CatCursor-Windows-rust/releases/tag/v1.2.0) · [完整更新及测试说明](docs/RELEASE-v1.2.0.md) · [SHA-256 校验](https://github.com/snowmanwa/CatCursor-Windows-rust/releases/download/v1.2.0/SHA256SUMS.txt) · [构建清单](https://github.com/snowmanwa/CatCursor-Windows-rust/releases/download/v1.2.0/build-manifest.json)

### 此次更新：17 款原创猫系系统指针

在「设置 → 指针与显示」将指针模式设为「系统指针」，随后开启 **使用 ChasePaw 指针主题** 并确认。主题默认关闭，原来的激光光标、系统指针、系统指针和红点三种模式均保留。

- 17 种原创矢量指针：普通、链接、忙碌、后台运行、不可用、精确、文字、帮助、手写、备用、上下/左右、两个对角、移动、位置、人员。忙碌与后台运行由 Windows 播放原生八帧 ANI，其他静态 CUR。
- 开启前确认将全局替换；持久备份当前用户的方案键值、类型及路径，17 种指针整体安装，任一失败完整回滚。支持一键恢复，异常退出守护及重启恢复；发现用户主动更换系统方案时不偷偷覆盖，提供明确选择。
- 旧安装器仅通过 EXE 自动更新到此版本时，主题会安全拒启；请用新版 Setup 覆盖安装，或在独立目录运行便携版。新版卸载先恢复系统指针，失败则保留程序和恢复记录。
- 保留原有互动增强（实验）、15 款实时动物、动画资产、16 MiB 热缓存预算、旧更新器及设置格式。

### 验证与使用限制

x64、ARM64 各 41 项定向原生测试通过；定版 17 指针在每架构 119 项静态尺寸与 112 个显式 ANI 帧中热点偏差为 0，重复资源循环未见持续句柄增长。x64 云端实际 App 的确认、取消、切换、强杀重启、冲突处理和有效恢复卸载均已有证据。部分工程性能目标未达；实体四档 DPI 点击、实际动画播放时间及 ARM64 桌面仍需确认。请查看[完整测试数据与已知限制](docs/RELEASE-v1.2.0.md)，不要将云端测试当作实体设备证明。

正式源码：[03a6c1a1](https://github.com/snowmanwa/CatCursor-Windows-rust/commit/03a6c1a18567dbccf0d5d7912cbab8e0213891b4) · [双架构原生验证](https://github.com/snowmanwa/CatCursor-Windows-rust/actions/runs/53160658688) · [最终装配及旧更新器兼容](https://github.com/snowmanwa/CatCursor-Windows-rust/actions/runs/53164356207)。

### 15 款动物 / Pets

![15 款原生渲染图](docs/v09-15-native-pets.png)

黑猫、橘猫、三花猫、金渐层、熊喵喵、耄耋、小狗、巴哥犬、腊肠犬、金毛、金丝熊、灰兔、银渐层、三花德文、蓝灰英长。

### 设置界面

以下是既有 Windows 原生设置截图，用于展示延续的亮色、暗色视觉风格；v1.2.0 已新增可选主题指针和一键恢复；这里并非新版实机截图。

![设置界面亮色](docs/v094-settings-light.png)
![设置界面暗色](docs/v094-settings-dark.png)

### 使用与兼容

- 旧名 `CatCursor-Rust` EXE 与同架构新名 EXE 逐字节相同，仅保留作更新兼容别名。ARM64 请选原生版；旧 x64 模拟版不会自动切换架构。
- Setup 按用户安装，卸载保留偏好及缓存。若需回退，请先退出并关闭自启动；安装版可卸载后使用[历史发行版本](https://github.com/snowmanwa/CatCursor-Windows-rust/releases)中匹配架构的便携版，不建议强行覆盖安装目录降级。
- 发行物无 Authenticode 签名，请核对官方 SHA-256。完整公网自动更新交接仍待正常非提升实体 Windows 用户桌面确认。

## English

ChasePaw is an independent native Windows desktop pet. v1.2.0 adds an optional **17-role original cat-themed cursor set**, including two native eight-frame animations, with explicit opt-in, durable cursor-scheme backup, all-or-nothing activation, one-click and crash recovery, and guarded uninstall. Use the new installer if your old Setup installation was updated via EXE only. See the [English README](README.en.md) and [full validation notes](docs/RELEASE-v1.2.0.md#english). Some hosted performance targets remain unmet; physical acceptance is incomplete.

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
