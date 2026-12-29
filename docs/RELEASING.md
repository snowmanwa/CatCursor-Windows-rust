# 发布规范 / Release contract

每次 Windows x64 版本发布必须同时提供：

- `CatCursor-Rust-vX.Y.Z-Windows-x64.exe`：独立可执行文件，无需解压。
- `CatCursor-Rust-vX.Y.Z-Windows-x64.zip`：便携包（同一个 `CatCursorRust.exe`、许可证、说明与 SHA256.txt）。

两个文件必须来自实际通过测试的同一构建，不分开重新编译。上传前校验 ZIP SHA-256 和单独 EXE SHA-256，且解压 ZIP 的 EXE 后再次检查哈希完全一致。发版工作流应直接上传两项资产；如果 ZIP 已发布、需要补充独立 EXE，可从 Actions 手动运行 [Publish standalone verified EXE](../.github/workflows/release-standalone-exe.yml)，填入已发布版本与两个已测试 SHA-256。禁止覆盖校验不一致的既有资产。

发布后验证两个公开下载链接及资产摘要，下载区/更新公告同时列出 EXE 与 ZIP。保留原版许可证与归属说明。未验证的实体设备测试必须明确保留为遗留项。
