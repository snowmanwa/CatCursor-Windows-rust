# 发布规范 / Release contract

从 v1.0.0（原 CatCursor Rust 更名为 ChasePaw）起，每次正式发行按已验证的架构提供同一份实际通过测试的应用二进制：

- `ChasePaw-vX.Y.Z-Windows-{x64|arm64}.exe`：独立可执行文件，无需解压。
- `ChasePaw-vX.Y.Z-Windows-{x64|arm64}.zip`：便携包，内含同一 EXE、完整许可及说明。
- `ChasePaw-vX.Y.Z-Windows-{x64|arm64}-Setup.exe`：可选 per-user 安装程序，实际安装后的 EXE 和第三方许可字节必须等同原包。
- 旧更新器兼容：必须同时提供逐字节相同的 `CatCursor-Rust-vX.Y.Z-Windows-{x64|arm64}.exe` 旧名别名；构建清单 `architectures[arch].exe` 指向旧名，`display_exe` 指向新名；SHA256SUMS 含两者且哈希相同。原仓库 URL、架构、SHA-256 校验与旧版资产不变。应用内更新按运行架构取用。验收 PE Machine、PE32+、SHA-256、文件长度，拒绝错架构。Setup 本身可使用 Inno 的 x86 引导程序；验收实际安装的应用架构。
- 原始 x64 命令和裁剪像素对照严格零差异，不以阈值回归代替。跨架构实际 D2D 类型化参数、像素、ARM64 自身重复验证单独列出；报告原始跨架构 f64 差异。
- 验证实际安装、启动、覆盖安装、卸载保留数据、错架构拒绝、许可与哈希，不把云端虚拟机描述为实体设备。

以已通过的 CI 构建物打包，不分开重新编译不同发行资产，不得覆盖校验不一致的既有资产。公开发布后下载所有资产、校验哈希、确认 latest 后推送升级。历史版本的临时 QA 和发布脚本从主分支清理，原 Git 标签和证据保留。当前测试入口见 [QA 说明](../qa/README.md)。

## 通用候选包（v1.0.1 起）

维护人从稳定源创建 `candidate/chasepaw-vX.Y.Z` 分支；版本只在 Cargo.toml/Cargo.lock 与 resources/app.rc 统一修改。候选工作流 `.github/workflows/chasepaw-candidate.yml` 校验三处一致，原生 x64 / ARM64 MSVC 分别运行单测并生成唯一 EXE，记录 Rust/Cargo/MSVC/Windows SDK、OS、目标和编译参数。一次构建的 EXE 原样用于 ZIP 及 Setup。Setup 在 Windows x64 上统一打包，然后在各自架构运行安装/重装/卸载、错架构与 SHA 检验。独立冻结 v1.0.0 读取器测试新旧文件名、同版本的候选实际 EXE、PE 架构及 SHA-256/manifest；不将合成 API 元数据测试误称为公网更新测试。

最终候选 artifact 包含每架构 EXE / ZIP / Setup / 旧名 EXE 别名及许可，build-manifest.json 和 SHA256SUMS.txt；`candidate_only=true`、`published=false`。ZIP 的 README 是可直接发行的中性文案，不含候选公告。通过 SHA、同字节及包体门槛并不代表完成实体机器验收；完整旧版安装升级、更新中断回滚、性能和画面回归需另外形成证据，才能决定是否发布。该工作流没有写仓库或发布权限，不创建 Release、不修改 latest，也禁止将候选 manifest 声称为已公开。

公开本地构建仍使用 `build-windows.ps1`（不依赖 CI 的 RUNNER_TEMP）。正式流水线需保存实际工具链及包体校验结果；`--locked` 只保证锁定依赖版本，不能单独证明不同 SDK/编译器的位级复现。
