# 发布规范 / Release contract

从 v1.0.0（原 CatCursor Rust 更名为 ChasePaw）起，每次正式发行按已验证的架构提供同一份实际通过测试的应用二进制：

- `ChasePaw-vX.Y.Z-Windows-{x64|arm64}.exe`：独立可执行文件，无需解压。
- `ChasePaw-vX.Y.Z-Windows-{x64|arm64}.zip`：便携包，内含同一 EXE、完整许可及说明。
- `ChasePaw-vX.Y.Z-Windows-{x64|arm64}-Setup.exe`：可选 per-user 安装程序，实际安装后的 EXE 和第三方许可字节必须等同原包。
- 旧更新器兼容：必须同时提供逐字节相同的 `CatCursor-Rust-vX.Y.Z-Windows-{x64|arm64}.exe` 旧名别名；构建清单 `architectures[arch].exe` 指向旧名，`display_exe` 指向新名；SHA256SUMS 含两者且哈希相同。原仓库 URL、架构、SHA-256 校验与旧版资产不变。应用内更新按运行架构取用。验收 PE Machine、PE32+、SHA-256、文件长度，拒绝错架构。Setup 本身可使用 Inno 的 x86 引导程序；验收实际安装的应用架构。
- 原始 x64 命令和裁剪像素对照严格零差异，不以阈值回归代替。跨架构实际 D2D 类型化参数、像素、ARM64 自身重复验证单独列出；报告原始跨架构 f64 差异。
- 验证实际安装、启动、覆盖安装、卸载保留数据、错架构拒绝、许可与哈希，不把云端虚拟机描述为实体设备。

以已通过的 CI 构建物打包，不分开重新编译不同发行资产，不得覆盖校验不一致的既有资产。公开发布后下载所有资产、校验哈希、确认 latest 后推送升级。历史版本的临时 QA 和发布脚本从主分支清理，原 Git 标签和证据保留。当前测试入口见 [QA 说明](../qa/README.md)。
