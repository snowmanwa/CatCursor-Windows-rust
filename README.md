# CatCursor v0.3 · 原版实时纯 Rust 移植（QA 开发分支）

基于 MIT 上游 libook/CatCursor-Windows v1.5.0 提交 96d3ba0cdf69181f7e100f278c1098d9a8d170eb。与 v0.2 近似矢量重建不同，本分支完整移植原版 f64 pose、真实三维骨架/逆运动学、椭球投影、SDF、轮廓/阴影、原12种物种专用钩子和原生 Direct2D 绘图。运行时纯 Rust + Win32，全部实时计算，不使用预渲染图集、Node/JavaScript、C++桥接或联网。原36个WAV和图标保留。

![Windows Server 2025 真实全实时 Rust 引擎，12款坐姿，200% DPI](docs/actual-live-preview.png)

## 已实际验证
- 原版默认比例全部 19,672 帧真实 Rust LiveRig 指令、内嵌像素经独立原 C++ 数学基准对照逐位一致，0 差异；四尺度分层 3,304 帧亦逐位一致。
- 384 帧跨皮肤、跨尺度持续复用，原 C++ / Rust 输出 200,817,848 字节完全相同。
- 原姿态 349,272 样本 29,688,120 个 f64 通道逐位一致；SDF 与骨骼 1,152 样本、194,114,336 个数值逐字节一致。
- 实际 GitHub Windows Server 2025 固定画布后端回放 17/17 原版 C++ 与 Rust BGRA SHA-256 相同，[CI日志](https://github.com/snowmanwa/CatCursor-Windows-rust/actions/runs/52551002590/job/162593023624)，见 [样本与哈希对照表](docs/windows-17-qa.md)。
- 生产资源生命周期修复：显式线程内拥有 Direct2D / COM，后台线程退出前 join。Windows CI 29/29 完全实时原生渲染、19/19 自适应裁剪均逐字节一致；app 同一版本三项 benchmark 全部 exit=0。见 [实际 Windows CI](https://github.com/snowmanwa/CatCursor-Windows-rust/actions/runs/52552828279)。
- 黄金样本原定义逐行 SHA 表见 [1516 个命令流样本](docs/qa-golden/golden108.csv)：官方 1296 + Loading 216 + 4 特殊，全量逐字节一致（Linux 原 C++/Rust，MSVC Windows 原生基准仍另验）。

## 运行与构建

本分支不是正式公开发布。实际游戏式 desktop pet 用户硬件（混合 DPI、触摸板、音频、光标、性能）仍须真机验收。Windows x64 Release 可用 Rust 1.101.0 + LLVM-MinGW 20261215 交叉编译；执行 build-cross.sh。MSVC + SDK 使用 build-windows.ps1。启动前退出其他 CatCursor，默认系统指针；无须关闭防护软件。配置沿用 CatCursorPure，实时引擎使用单独 frame-cache-v6；缓存尺寸键保存 f64 精确位模式，修复 125%/175% 缓存实际比例被四舍五入的问题；该缓存修订仍需 Windows 复验。

原犬种 C++ 存在迭代器失效的范围擦除，Rust 使用安全显式 backing model 实现已观察参考绘制次序。Linux原版C++输出已对照一致；不同编译器对原UB的行为需Windows官方MSVC基准再确认。

## License
MIT，上游原作者和资源许可声明见 LICENSE。依赖许可证见 licenses/。本开发分支不包含原C++运行时代码。
