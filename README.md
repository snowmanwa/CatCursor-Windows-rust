# 猫猫光标 · 纯 Rust v0.2.0 Preview

这是当前 **纯 Rust + Win32 预发布版**，项目运行时代码全部为 Rust。v0.1.0 混合架构仍保留在历史版本中。没有任何项目 C++ 或 JavaScript 源码参与编译或运行。Windows 系统 API、系统 DLL、Rust 标准库和纯 Rust crates 仍为必要依赖；RC 仅编译版本、图标、设置对话框及 WAV 资源。

[下载 Windows x64 便携版](https://github.com/snowmanwa/CatCursor-Windows-rust/releases/tag/v0.2.0) · [English](README.en.md)

## 运行

Windows 10 2004+ / Windows 11 x64 目标。先退出正在运行的任何 CatCursor，再解压并双击 `CatCursorRust.exe`。新版本独立配置目录为 `%LOCALAPPDATA%\CatCursorPure`，本地帧缓存使用独立版本目录，旧版配置只读迁移；默认系统原指针，激光和自启动必须显式选择。不进行网络更新检查。此版未签名，请核对 SHA-256，无需关闭防护软件。

## 此次改动
- Rust 自己生成 12 种动物造型、18 类动作（其中两类是毛线球），使用 tiny-skia 的实时透明矢量绘制。
- Rust 实现追随、挥爪、滚动、休眠唤醒、拖球和摇晃；Win32 分层窗、Raw Input/HID、托盘、设置、指针守护沿用上一版 Rust 代码。
- 10 种激光光标几何按原数学公式逐字节对照；光标异常恢复可执行 `CatCursorRust.exe --restore`。
- 音效使用 36 个原始 WAV；Rust 调用系统 XAudio2 和 Core Audio，禁用联网及录音。
- 纯 Rust LRU 内存缓存以及后台 1,698 帧本地烘焙，与混合版旧缓存隔离。

本版新构建的动物是基于原配色和几何风格的近似矢量重建，不是原 C++ SDF 骨骼引擎的逐像素移植。外观和部分动画细节会变化。预览图为当前 Rust 渲染器输出，并非 Windows 实机截图或原版截图。

![当前纯 Rust 12 种实际渲染预览](docs/pure-render-preview.png)

## 实际验证

| 检查 | 结果 |
|---|---|
| Windows x64 GUI 交叉编译 | 成功 |
| Windows 测试程序链接 | 成功，未执行 |
| Linux 纯 Rust 逻辑与渲染测试 | 32/32 |
| 12 皮肤全部动画帧扫描 | 20,376/20,376 |
| 额外 DPI/姿势采样 | 1,308 帧通过 |
| 冷烘焙 | 实际 1,698 帧完成，抽样 155 帧回读像素完全相同 |
| 光标数学对照 | 70 组全部逐字节相同 |
| 36 个原始 WAV | PE 字节一致 |
| 实体 Windows UI、触摸板、锁屏与光标恢复、资源占用 | **未实测** |
| 原 C++ 黄金帧对比 | 未进行；不宣称像素等效 |

## 构建

Rust 1.101.0 / LLVM-MinGW 20261215 + Rust x86_64-pc-windows-gnu 目标已验证。安装对应 Rust 工具链，将 LLVM_MINGW 设置为解包目录，执行 `./build-cross.sh`。Windows MSVC + SDK 的构建脚本保留，未在真实 Windows 编译。无需 C++ 源代码；交叉编译器仅用于链接与 RC 资源编译。

```sh
cargo test --release --locked
cargo run --release --locked --example render_preview -- docs/pure-render-preview.png
cargo run --release --locked --example full_scan
cargo run --release --locked --example dpi_scan
```

cache_probe 示例需要可写、隔离的 LOCALAPPDATA 测试目录。验证日志见 docs/qa/。

## 许可和来源

基于 [libook/CatCursor-Windows](https://github.com/libook/CatCursor-Windows) 上游 v1.5.0 固定提交 96d3ba0cdf69181f7e100f278c1098d9a8d170eb，源于 SpaceX-Vision/CatCursor。MIT 许可、原始图标和音效保留；新代码参考上游原有动作、色板及素材。[v0.1.0 混合版](https://github.com/snowmanwa/CatCursor-Windows-rust/releases/tag/v0.1.0) 的源码和发行包仍可通过旧标签取得。

独立源码包中不包含 C++/JS 原程序文件；在仅有该 Rust 源码、资源和 Cargo.lock 的目录下，另一次全新 Windows 目标编译也成功（并通过 PE 资源校验）。不同构建目录生成的二进制哈希并不一致，不宣称可逐字节重现。
