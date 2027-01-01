# 发布规范 / Release contract

ChasePaw（原 CatCursor Rust）正式发行以实际同一原生应用二进制构建：

- `ChasePaw-vX.Y.Z-Windows-{x64|arm64}.exe` 独立可执行文件。
- `ChasePaw-vX.Y.Z-Windows-{x64|arm64}.zip` 便携包，内含同一 EXE、许可及说明。
- `ChasePaw-vX.Y.Z-Windows-{x64|arm64}-Setup.exe` 按用户安装；安装后的 EXE、第三方许可字节与原包一致。
- 同时提供逐字相同的旧 EXE 别名 `CatCursor-Rust-vX.Y.Z-Windows-{x64|arm64}.exe`；发行清单及 SHA256SUMS 保持兼容。检查版本、PE架构、SHA-256、文件长度；拒绝错架构与错误来源。

## 构建与打包工具

- `build-windows.ps1 -TargetArch x64|arm64` 使用 `tools/init-msvc.ps1` 初始化 Windows SDK / MSVC，静态 CRT、锁定依赖，生成原生 EXE 与 SHA-256。
- `tools/release/version.py` 校验版本；`tools/release/repo_identity.py` 在官方 GitHub Actions 验证同一 repository ID 及批准的旧/新名称。
- `tools/release/package-candidate.py` 从实际原生应用 EXE 生成 ZIP、许可、构建清单和校验和。它保留正式包源与PE/体积/资产完整性检查，不是独立运动/UI测试。
- `installer/Build-Setup.ps1` 构建严格架构、同字节应用与许可的安装包，保留系统指针恢复和升级兼容。
- `tools/release/assemble.py` 根据真实原生构建与安装证明组装双架构发行候选以及旧别名，验证 manifest、SHA 与旧版兼容信息；不创建 GitHub Release，不伪造测试/安装证明。
- Linux GNU交叉构建仍支持 `build-cross.sh`，不代替原生MSVC发行。

## 验证证据

v1.3 起不在公开产品源码树保留历代独立 QA 目录、临时 runner 或旧版本专用工作流。保留的构建/安装/发行完整性工具与应用内Rust安全单测不增加发行运行时依赖。此前真正执行过的独立脚本和统一验证源永久位于[开发归档 4711dff9](https://github.com/snowmanwa/CatCursor-Windows-rust/tree/4711dff977111a40b1cafa355cd7961e97c2d985)；未来需要独立验证时，从固定提交或其后续独立开发分支取合适的 harness，不改发行源。

正式发行仍要求同一 EXE、真实构建证明、架构和包体校验；从隔离验证分支运行受影响的安全验收、旧解析器/安装验证，记录实际测试结果及未覆盖项，绝不把历史证据冒充当前源码验证。发布后核对真实 tag、latest、官方资产 SHA 和升级路径。仓库更名见[迁移说明](REPOSITORY-MIGRATION-v1.3.md)。
