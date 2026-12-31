# CatCursor Rust v0.9.4 · 双架构与安装包 / Windows x64 & ARM64

## 中文
- 修复设置窗口标题栏未显示应用图标的问题，复用原有图标资源并适配 DPI。
- 增加可选 Setup 安装包，继续提供独立便携 EXE 和 ZIP，x64 / ARM64 均各有三种下载。
- 新增 Windows ARM64 原生应用。Setup 按当前用户安装，无需管理员权限，提供开始菜单快捷方式和可选桌面快捷方式，卸载保留设置及缓存，仅清除本安装实例管理的启动项。
- 应用内更新自动选择当前二进制所属架构的独立 EXE，拒绝错误架构，继续 SHA-256 校验、备份和失败回退。ARM64 独立烘焙缓存，x64 原有缓存不变。
- 保留全部 15 款动物、官方资产、动画、声音、即时设置、托盘菜单与渲染引擎。
- x64 原有原始命令和裁剪像素严格 540/540 一致。跨架构实际 Direct2D 绘制输入和裁剪像素 540/540 一致，ARM64 两次独立进程的原始命令 540/540 一致。跨架构原始 f64 命令 275/540 逐位一致，其余 265 个样本存在低位差异。
- x64 的 168 个实际桌面滚动检查点通过；ARM64 设置窗口操作与窗口截图通过，完整桌面滚动截图因云端系统窗口遮挡未验证。实体 Windows 11 与未来 ARM64 公网升级仍未单独实测。

从 v0.9.3 x64 可以应用内更新。首次转到 ARM64 请先退出旧版并手动下载 ARM64。Setup 引导程序是 x86，在 ARM 的模拟层运行，安装的程序本身是原生 ARM64。文件未做 Authenticode 签名，建议核对 SHA-256。系统已安装应用列表的版本可能显示上一次 Setup 安装版本；应用内更新后以程序标题栏版本为准。

## English
- Restores the native application icon in the Settings title bar, including DPI changes.
- Adds an optional per-user Setup in addition to standalone portable EXE and ZIP for both x64 and native ARM64. Uninstall preserves preferences/cache and removes only installer-owned startup entries.
- Architecture-specific in-app update asset and PE verification, separate ARM64 baked cache. All 15 pets, rendering and audio engine retained.
- x64 historical raw command/crop matches 540/540; cross-architecture actual typed Direct2D inputs and native crop pixels 540/540; ARM64 raw repeat 540/540. Cross-architecture raw f64 bit equality 275/540, with low-bit differences in 265 samples.
- x64 passed 168 live scroll checkpoints. ARM64 native settings operations and window screenshots passed; full live desktop scroll capture is unverified because a Windows system window occluded the cloud runner. No physical Windows 11 or future public ARM64 self-update claim.

[Native x64 QA](https://github.com/snowmanwa/CatCursor-Windows-rust/actions/runs/52938389762) · [ARM64 typed parity](https://github.com/snowmanwa/CatCursor-Windows-rust/actions/runs/52938467754) · [ARM64 native and scroll environment](https://github.com/snowmanwa/CatCursor-Windows-rust/actions/runs/52939636572) · [x64 installer](https://github.com/snowmanwa/CatCursor-Windows-rust/actions/runs/52939584079) · [ARM64 installer](https://github.com/snowmanwa/CatCursor-Windows-rust/actions/runs/52939806499)
