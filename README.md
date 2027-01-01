# ChasePaw · Windows v1.1.0

[中文](#中文) | [English](#english) | [English README](README.en.md)

[![Release v1.1.0](https://img.shields.io/badge/Release-v1.1.0-2176ae)](https://github.com/snowmanwa/CatCursor-Windows-rust/releases/tag/v1.1.0)
![Rust + Win32 + Direct2D](https://img.shields.io/badge/Rust-Win32%20%2B%20Direct2D-e7825d)
[![MIT](https://img.shields.io/badge/License-MIT-green)](LICENSE)

## 中文

> ChasePaw（原 CatCursor Rust）：使用 Rust + Win32 + Direct2D 的原生桌面宠物。15 款动物实时生成姿态与绘制命令，不依赖 Electron、WebView2 或预制动画帧。

### 下载 v1.1.0

| 下载 | Windows x64 | Windows ARM64（原生） |
|---|---|---|
| 独立 EXE | [EXE](https://github.com/snowmanwa/CatCursor-Windows-rust/releases/download/v1.1.0/ChasePaw-v1.1.0-Windows-x64.exe) | [EXE](https://github.com/snowmanwa/CatCursor-Windows-rust/releases/download/v1.1.0/ChasePaw-v1.1.0-Windows-arm64.exe) |
| 便携 ZIP | [ZIP](https://github.com/snowmanwa/CatCursor-Windows-rust/releases/download/v1.1.0/ChasePaw-v1.1.0-Windows-x64.zip) | [ZIP](https://github.com/snowmanwa/CatCursor-Windows-rust/releases/download/v1.1.0/ChasePaw-v1.1.0-Windows-arm64.zip) |
| 安装包 | [Setup.exe](https://github.com/snowmanwa/CatCursor-Windows-rust/releases/download/v1.1.0/ChasePaw-v1.1.0-Windows-x64-Setup.exe) | [Setup.exe](https://github.com/snowmanwa/CatCursor-Windows-rust/releases/download/v1.1.0/ChasePaw-v1.1.0-Windows-arm64-Setup.exe) |

[发行页面](https://github.com/snowmanwa/CatCursor-Windows-rust/releases/tag/v1.1.0) · [完整更新及测试说明](docs/RELEASE-v1.1.0.md) · [SHA-256 校验](https://github.com/snowmanwa/CatCursor-Windows-rust/releases/download/v1.1.0/SHA256SUMS.txt) · [构建清单](https://github.com/snowmanwa/CatCursor-Windows-rust/releases/download/v1.1.0/build-manifest.json)

### 此次更新：互动增强

在「设置 → 偏好设置」开启 **互动增强（实验）**，点击「应用」生效。默认关闭，原有设置与经典互动方式保持兼容。

- **点击与拖拽：** 短按在松手时触发拍爪，连续两次合格短按使用原有双爪动作；长按或移动达到阈值时进入握球/推球拖拽。支持 Windows 主鼠标键交换，并修复漏松手状态。
- **绕圈：** 光标连续同向绕过 3–5 个有效完整圈后，桌宠使用原有眩晕倒地动画，固定倒地位置，再平滑恢复跟随。
- **屏幕边缘：** 在增强模式下尽量让桌宠留在屏幕内，同时保留指针净空；普通屏内位置计算保持经典行为。
- **文字区域：** 识别到标准 Windows I-beam 文字指针时，逐渐降至用户所设透明度的约 32%，离开后恢复。只识别指针类型，不读取输入的文字。超出深睡保留预算的静态画面按原透明度显示，唤醒后恢复此功能。
- 保留 15 款动物、原始动画、既有缓存格式、16 MiB 热缓存预算、安装路径和更新通道；没有新增动物模型或预制帧。

### 测试与性能提示

- x64、ARM64 各 237 项原生测试通过；15 款动物默认经典模式 10,800 个运动状态逐项精确一致，两架构各 880 个原生分层窗口样本的裁剪、可见 BGRA 与提交参数一致。
- 同机 x64 云端长测的正常热缓存私有内存均值为旧版 23.27 MiB、新版经典 23.38 MiB、增强 23.34 MiB。唤醒、内存和位置呈现代理指标达到本轮门槛；部分 CPU 与受控帧率指标未达门槛，不能宣称整体性能提升。[完整数据与限制](docs/RELEASE-v1.1.0.md)。
- 云端 Windows 测试不是实体设备验收。ARM64 的正常桌面可见性、光标替换/恢复、桌面合成，实体鼠标的实际增强互动与混合 DPI，多项仍需真实设备验证。x64 的原生窗口、滚动和光标恢复已有独立证据。
- 正式发行物来自[精确产品源码](https://github.com/snowmanwa/CatCursor-Windows-rust/commit/36855635bcf6e6b7f01f72284f3665f3058bf215)及[原生构建证据](https://github.com/snowmanwa/CatCursor-Windows-rust/actions/runs/53146628966)；[实际打包与最终测试](https://github.com/snowmanwa/CatCursor-Windows-rust/actions/runs/53147374069)。发行 tag 指向该已测试源码，main 的后续 README / 发行文字更新不改变编译源码与清单。

### 15 款动物 / Pets

![15 款原生渲染图](docs/v09-15-native-pets.png)

黑猫、橘猫、三花猫、金渐层、熊喵喵、耄耋、小狗、巴哥犬、腊肠犬、金毛、金丝熊、灰兔、银渐层、三花德文、蓝灰英长。

### 设置界面

以下是既有 Windows 原生设置截图，用于展示延续的亮色、暗色视觉风格；实际 v1.1.0 已加入新的偏好开关。

![设置界面亮色](docs/v094-settings-light.png)
![设置界面暗色](docs/v094-settings-dark.png)

### 使用与兼容

- 旧名 `CatCursor-Rust` EXE 与同架构新名 EXE 逐字节相同，仅保留作更新兼容别名。ARM64 请选原生版；旧 x64 模拟版不会自动切换架构。
- Setup 按用户安装，卸载保留偏好及缓存。若需回退，请先退出并关闭自启动；安装版可卸载后使用[历史发行版本](https://github.com/snowmanwa/CatCursor-Windows-rust/releases)中匹配架构的便携版，不建议强行覆盖安装目录降级。
- 发行物无 Authenticode 签名，请核对官方 SHA-256。完整公网自动更新交接仍待正常非提升实体 Windows 用户桌面确认。

## English

ChasePaw (formerly CatCursor Rust) is an independent native Windows desktop pet with 15 live-generated animals, built in Rust + Win32 + Direct2D. v1.1.0 introduces **optional Enhanced interactions (experimental)**, off by default: tap, double-tap, hold/grab, deliberate circular gestures, improved screen-edge placement and presentation-only text-cursor dimming. Enable the option in Settings → Preferences and apply it.

Native x64 and ARM64 standalone EXE, ZIP and per-user Setup are available above. Existing animation assets, cached frames, preferences and updater aliases remain compatible. Read the [English README](README.en.md) and [full validation and performance notes](docs/RELEASE-v1.1.0.md#english). Hosted validation is not physical-device acceptance, and some CPU/FPS gates remained unmet.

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
