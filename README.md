# 猫猫光标 Rust · CatCursor Windows

**基于 Rust + Win32 的原生桌面猫猫光标实验版。** 轻量单 EXE，无需 Electron、WebView2、.NET 或 Node.js 运行时。保留原项目的十二款动物、矢量动画，以及鼠标交互。

[![Version](https://img.shields.io/badge/version-0.1.0--preview-yellow)](releases/v0.1.0)
[![Platform](https://img.shields.io/badge/platform-Windows%20x64-blue)](#系统要求)
[![License](https://img.shields.io/badge/license-MIT-green)](LICENSE)

> 当前为 **v0.1.0 试用版**，并非全量纯 Rust 移植。Rust 实现 Win32 应用主控，原 C++ 动画、Direct2D/WIC 渲染和音频核心通过静态链接保留，最终只有一个 EXE。实体 Windows 兼容性及性能尚待测试。

![十二款动物预览（原项目资源）](upstream/Assets/skins-preview.png)

## 下载与使用

[GitHub Release · v0.1.0 Preview](https://github.com/snowmanwa/CatCursor-Windows-rust/releases/tag/v0.1.0)

- [Windows x64 便携版（v0.1.0）](https://github.com/snowmanwa/CatCursor-Windows-rust/releases/download/v0.1.0/CatCursor-Rust-v0.1.0-Windows-x64.zip) · [仓库镜像](releases/v0.1.0/CatCursor-Rust-v0.1.0-Windows-x64.zip)
- [SHA-256 校验文件](releases/v0.1.0/checksums.txt)

解压后运行 `CatCursorRust.exe`。请先退出正在运行的原版 CatCursor；同一时间只允许运行一个实例。右键系统托盘猫猫图标进入设置，双击托盘图标暂停或恢复。

**默认使用系统原指针，不自动修改光标方案、开启自启动或联网检查更新。** 首版配置及缓存独立于原版，旧配置只读迁移。

程序未经代码签名。遇到系统安全提示时，请先检查下载来源和 SHA-256，不建议关闭安全防护。

## 功能

- 十二款动物：黑猫、橘猫、三花猫、金渐层、熊喵喵、耄耋、小狗、巴哥犬、腊肠犬、金毛、金丝熊、灰兔。
- 跟随鼠标、挥爪、滚动翻滚、拖动推毛线球、摇晃转圈与睡眠动画。
- 原生 Win32 设置窗口，中英文切换、尺寸、透明度、音效设置。
- 系统原指针、原指针叠加红点、可选激光替换指针三种模式。
- Rust Raw Input 与精密触摸板 HID 处理；独立游标异常恢复守护。
- 保留实时矢量渲染、可选本地动画烘焙缓存、静止约 8 秒停帧。
- 自启显式选择；本实验版无自动更新网络请求。

## 为什么使用 Rust + Win32？

| 模块 | 当前实现 |
| --- | --- |
| 程序入口、窗口及消息循环 | Rust + Win32 |
| 鼠标输入、HID、动作事件调度 | Rust |
| 托盘、设置窗口、配置 | Rust + Win32 |
| 激光光标模式、恢复守护 | Rust |
| 12 种动物骨骼、动作与姿态 | 原 C++ 核心，静态链接 |
| Direct2D、WIC、动画缓存与本地音效 | 原 C++ 核心，C ABI |

本阶段的重点是将系统交互与生命周期迁入 Rust，同时避免牺牲已有动画质量。未来可逐步将 C++ 动画与绘图模块移植成 Rust。Rust 替换语言本身并不保证更低 CPU 占用。

## v0.1.0 验证情况

| 项目 | 结果 |
| --- | --- |
| Windows x64 GUI PE 交叉编译 | 通过，单 EXE 3,842,560 字节 |
| Linux 平台无关逻辑测试 | 9/9 通过 |
| Windows 目标测试程序链接 | 通过，未执行 |
| 36 个内嵌 WAV 资源 | 逐字节一致 |
| ICO、设置窗口、清单和版本资源 | PE 静态核验通过 |
| 原版两组 Win32 消息编号冲突 | 已分离并做唯一性测试 |
| Windows 实际 GUI、触摸板、混合 DPI、光标恢复与性能 | 待实机验证 |
| 原动画黄金帧回归 | 尚未重新运行 |

独立 QA 检查未发现未修复的 P0 静态缺陷。云端虚拟显示未能启动，未进行实体 Windows 运行测试；不宣称性能优于原 C++ 版本。详见 [实现与测试边界](docs/IMPLEMENTATION.md) 和 [测试日志](docs/qa/)。

## 系统要求

目标 Windows 10 2004+ / Windows 11 x64，运行时使用 Windows 系统 DLL。无需安装额外的 C++ 应用或网页运行时。支持范围尚待实机确认。

## 从源码构建

### Windows

安装 Rust（MSVC 目标）及 Visual Studio C++ 桌面开发工具链、Windows SDK。在 x64 Developer PowerShell 中运行：

```powershell
.\build-windows.ps1
```

此原生 MSVC 构建路径尚未实测。已经验证的构建环境为 Linux + Rust 1.101.0 + LLVM-MinGW 20261215（Clang 23.1.8），并安装 `x86_64-pc-windows-gnu` target：

```bash
export LLVM_MINGW=/path/to/llvm-mingw
./build-cross.sh
```

详细构建和回归说明：[README-zh.md](README-zh.md)。

## 光标恢复及测试

激光模式仅在用户显式启用时替换系统指针。如果异常退出后系统指针未恢复，请先结束运行中的 CatCursor，再执行：

```powershell
.\CatCursorRust.exe --restore
```

或在 Windows 鼠标属性中重新应用原来的指针方案。建议先在测试桌面验证三种模式、暂停、退出、锁屏唤醒和恢复。

## 项目来源与许可证

- 基于 [libook/CatCursor-Windows](https://github.com/libook/CatCursor-Windows) 的 v1.5.0 源码，固定提交 [96d3ba0](https://github.com/libook/CatCursor-Windows/commit/96d3ba0cdf69181f7e100f278c1098d9a8d170eb)。
- 原始项目及动物素材来自 [SpaceX-Vision/CatCursor](https://github.com/SpaceX-Vision/CatCursor) 及贡献者。完整原始源码保留于 `upstream/`，未改动。
- 此实验版是独立的 Rust 迁移项目，非原仓库官方发行版。保留 [MIT License](LICENSE) 和[第三方许可证](licenses/)。
