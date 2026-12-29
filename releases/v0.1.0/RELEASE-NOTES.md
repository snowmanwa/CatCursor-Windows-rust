## 猫猫光标 Rust v0.1.0 试用版

基于上游 v1.5.0（96d3ba0）的第一阶段 Rust + Win32 移植。保留原 C++ 矢量动画和音频核心，Rust 接管消息循环、窗口、托盘、设置、输入、指针恢复和调度；静态链接为单 EXE。

- 保留 12 款动物和原有矢量动画路径。
- 修复两组 Win32 消息编号冲突。
- 独立配置/缓存、默认系统原指针、显式自启和激光模式；不联网检查更新。
- Windows x64 EXE 3,842,560 字节，无额外应用运行时。

**验证：** 交叉编译成功，9/9 纯逻辑测试通过，Windows 测试 EXE 已链接，36 个内嵌音效逐字节一致。实体 Windows、GPU/CPU 性能、黄金帧、触摸板及指针恢复未实测。程序未签名。

先退出原版 CatCursor，解压便携包运行 CatCursorRust.exe。请核对 checksums.txt。本阶段是混合架构，不是纯 Rust 或性能已经优于原版的正式版本。

原项目 [libook/CatCursor-Windows](https://github.com/libook/CatCursor-Windows) / [SpaceX-Vision/CatCursor](https://github.com/SpaceX-Vision/CatCursor)，MIT。
