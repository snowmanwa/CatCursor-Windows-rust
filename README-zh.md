# 猫猫光标 Rust · v0.1.0 试用构建
**实验版，不是正式发布版。** 原项目 MIT，固定源提交 96d3ba0cdf69181f7e100f278c1098d9a8d170eb。原项目未被修改或发布。

## 如何试用
1. Windows 10 2004+/Windows 11 x64，先退出原猫猫光标或其他测试实例。
2. 解压便携包后双击 CatCursorRust.exe。默认使用系统原指针；托盘右键进入“设置”，选择12种动物、大小、透明度、指针模式、声音等。
3. 不会自动开启自启或更新检查。原动画引擎使用独立的 CatCursorRust 本地配置、帧缓存和日志；旧配置仅只读迁移，首次迁移激光模式会安全退回系统指针。
4. 激光模式会临时替换系统指针，需显式选择。程序有异常恢复守护；若系统指针仍异常，退出程序后执行 CatCursorRust.exe --restore，或使用 Windows 鼠标属性重新应用指针方案。
5. 文件未签名。请核对 SHA-256，不要为测试关闭安全软件。没有进行实体 Windows、Windows Defender、触摸板或高权限窗口实测。

## 本轮实际完成
- Rust 原生 Win32 主控、窗口、消息循环、Raw Input/HID、托盘、设置控件、配置、光标模式、异常恢复、休眠调度。
- 静态编译并链接上游 12 种动物 C++ 骨骼动画、Direct2D/WIC、XAudio2、Core Audio 和后台烘焙核心；这是单 EXE 的混合迁移首版，**不是纯 Rust**，不需要额外 C++ 应用、WebView2、Electron 或 .NET。
- 消除原 WM_APP+3/+4 事件编号冲突；防止测试和正常实例同时访问缓存；独立设置项/缓存，安全默认系统指针。
- 未发布的 fork 不查询上游更新服务器，更新选项暂不可用。原版与此版不能同时运行。其他兼容性差异待 QA。

## 实际验证
- Linux rustc 1.101.0 + LLVM-MinGW 23.1.8 交叉编译 Windows x64 GUI PE 成功，Cargo.lock 固定。
- 9 项纯逻辑测试实际运行全部通过。Windows 目标测试 EXE 已链接（未执行）。
- 47 个 PE 资源条目；36/36 个 WAV 与原始资源逐字节一致、7 个 ICO 图像、原生对话框、版本资源、PerMonitorV2 与 asInvoker 清单。
- C++ 桥接 smoke test Windows EXE 已编译，未执行。云端 Wine/虚拟桌面启动失败（本地虚拟 X socket 无法建立），因此不得视为 Windows 实际 GUI 或动画通过。
- 原版 Direct2D 动画代码精确保持，但新的宿主时序、跨屏、音频、触摸板和实际 CPU/内存/FPS 需用户设备验证。上游黄金帧测试未重新运行，不保证比原 C++ 更省资源。

## 构建与测试
- 已验证 Linux 交叉编译：Rust 1.101.0，x86_64-pc-windows-gnu target；LLVM-MinGW 20261215 msvcrt Ubuntu x64。设置 LLVM_MINGW 解包路径，运行 ./build-cross.sh。Windows MSVC 脚本作为另一种构建路径，尚未实测。
- 原上游测试及源码全保留在 upstream/，构建模式不依赖运行时 Node.js。
- docs/qa/ 收录真实编译与测试输出，docs/IMPLEMENTATION.md 描述架构，tests/verify_pe.py 验证实际 EXE 资源，tests/bridge_smoke.cpp 为实际 Windows 安全渲染 smoke 测试。
- MIT License 和第三方许可证随包保留；此构建不向外部公开发布。
