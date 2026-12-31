# CatCursor Rust v0.9.3 · 精简托盘菜单 / Simplified tray menu

## 中文
- 右键托盘菜单仅保留设置、暂停/恢复、全屏/游戏自动静默、使用本地烘焙、检查更新、开机静默自启、退出。
- 动物选择、指针模式、大小、帧率、动物音效、随场景变化、更新提醒开关继续在设置窗口中使用。
- 检查更新下方显示不可点击的当前版本号；设置窗口底部也显示版本号。
- 不改动动物资产、渲染、动画、音效、缓存和现有更新机制，保留已有设置和缓存。
- Windows Server CI 已验证原生菜单（中英文、暂停/恢复与勾选状态）、设置滚动和 540 个命令流/裁剪精确样本；实体 Win11 和公网完整升级链路尚待实际使用确认。

v0.9.2 用户可在应用内检查更新并下载安装。更早版本需手动下载一次。仍提供独立 EXE、便携 ZIP 和 SHA-256 校验。

## English
- Simplified tray: Settings, Pause/Resume, fullscreen quiet, local baking, Check for updates, Launch at login and Exit. Detailed controls remain in Settings.
- Displays the current version in the tray and settings footer.
- Existing assets, rendering, animation, audio, caches and in-app update mechanism remain unchanged.
- Windows Server CI validates the native menu, settings scroll and 540 exact command/crop samples. Physical Windows 11 and the complete public upgrade path remain separate.

[QA run](https://github.com/snowmanwa/CatCursor-Windows-rust/actions/runs/52932204376) · [Upstream v1.9.1 version display](https://github.com/libook/CatCursor-Windows/releases/tag/v1.9.1)
