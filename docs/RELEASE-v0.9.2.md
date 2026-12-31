# CatCursor Rust v0.9.2 — 应用内更新 / In-app Updates

## 中文

- **自动检查更新：** 启用更新提醒后，每 24 小时检查官方正式版本；托盘菜单也可主动检查。
- **下载并更新：** 新版弹窗显示版本、更新内容与下载大小。用户点击后，后台下载独立 EXE、显示进度，校验 SHA-256、文件长度及 x64 PE 格式，安装前允许取消。
- **安全替换与回退：** 保存设置后等待旧进程退出，使用同卷备份及原子替换，自动启动新版；启动确认失败时恢复旧 EXE 并重新启动。保留原有设置与缓存，不引入常驻更新服务或新依赖，不自动提权。
- 保留 v0.9.1 的渲染及烘焙优化、15 款官方统一资产、即时切换、音效、毛玻璃界面。
- Windows Server CI 八项任务全部通过：166 项 Windows 单测、官方文件实际下载校验、隔离原生安装与启动失败回退、168 个滚动检查点、540 样本精确对照、v0.9.1 缓存双向兼容。公网未来正式版本升级链路及实体 Windows 11 验证与这些分项测试分开。

**重要：从 v0.9.1 或更早版本升级到 v0.9.2，需要手动下载并启动一次；之后更新即可使用应用内下载安装。** 请先退出旧版本，保留设置及已有缓存。检查更新或下载失败时仍可打开官方发布页。

## English

- **Check for updates:** Automatic stable-release checks every 24 hours when enabled, plus a manual tray command.
- **Download and update:** An explicit confirmation shows version, release notes and size. The background download shows progress, allows cancellation before installation, and checks the official SHA-256, file length and x64 PE format.
- **Safe replacement and rollback:** Save settings, wait for the original process to exit, back up and atomically replace the executable on the same volume, then restart. Failed startup confirmation restores and relaunches the previous executable. Settings and caches are retained; no persistent updater service, new dependency or automatic elevation.
- Retains all 15 official assets and v0.9.1 rendering/baking optimizations.
- All eight Windows/Linux CI jobs succeeded, including 166 Windows tests, real official download verification, isolated native replacement/rollback, 168 scroll checkpoints, 540 exact render comparisons and bidirectional v0.9.1 cache reuse. A real public upgrade to a future version and physical Windows 11 usage remain separate.

**Users upgrading from v0.9.1 or earlier must manually download v0.9.2 once.** Future versions can then be downloaded and installed in-app. Exit the previous instance before launching.

[Native QA](https://github.com/snowmanwa/CatCursor-Windows-rust/actions/runs/52921891660) · [Updater design and trust boundary](https://github.com/snowmanwa/CatCursor-Windows-rust/blob/main/docs/UPDATER-v0.9.2.md)

Thanks to [libook](https://github.com/libook/CatCursor-Windows), [ICLiuLi](https://github.com/ICLiuLi/CatCursor4Win) and contributors. MIT licensed.
