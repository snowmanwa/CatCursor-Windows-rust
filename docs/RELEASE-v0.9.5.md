# CatCursor Rust v0.9.5 · 更新器可靠性 / Update reliability

## 中文

- 修复部分网络下更新准备阶段 GitHub REST API 返回 HTTP 403/429 时无法继续的问题。备用路径只使用同一官方最新稳定版本的构建清单及 SHA-256 校验文件，并保留 HTTPS、版本、大小、架构、PE、SHA-256 与失败回退验证。不需要 GitHub 登录或令牌。
- 如果旧版更新器仍显示 403，请先退出旧版，手动下载本版一次；以后才可使用新的备用更新路径。
- x64 与原生 ARM64 分别提供独立 EXE、便携 ZIP、按当前用户安装的 Setup。设置及缓存保留，ARM64 独立缓存、15 款动物、渲染、音效、窗口与托盘功能不变。同架构原地升级，切换架构请手动下载。发行文件未做 Authenticode 签名，建议校验 SHA-256。
- Linux 更新模块 14 项测试通过；x64/ARM64 各 175 项原生单测、真实 WinHTTP 官方 v0.9.4 下载/校验、模拟 403/429 后的备用路径、原生更新回退验证通过。两架构安装、重装、启动、卸载和错误架构拦截验证通过后才发布。
- 未复现用户的实体网络环境。v0.9.4 的渲染与 UI 源码未变；其 ARM64 完整桌面滚动截图因云端系统窗口遮挡仍未验证，不能视为实体 Windows 11 验收。

## English

- Fixes update preparation when GitHub's REST API returns HTTP 403/429. The fallback reads the same official latest stable release's build manifest and checksum list, keeping HTTPS, exact version, size, architecture, PE, SHA-256 and rollback checks. No GitHub credentials are required.
- If your older updater is blocked, exit it and download this version manually once. Future updates can then use the fallback.
- Standalone EXE, portable ZIP and optional per-user Setup for x64 and native ARM64. Preserves settings/cache; same 15 pets, rendering, audio, UI and architecture-specific baked cache. Choose the matching architecture. No Authenticode signature.
- 14 Linux updater tests and 175 native unit tests on each architecture passed; actual Windows official v0.9.4 downloads, injected 403/429 fallback, SHA/PE checks and native rollback passed. Dual-architecture installation/reinstallation/startup/uninstall/wrong-architecture rejection are release gates.
- The user's physical network was not reproduced; v0.9.4 rendering/UI code is unchanged, and its ARM64 full live scroll capture remains unverified due to cloud desktop occlusion.

[Updater validation](https://github.com/snowmanwa/CatCursor-Windows-rust/actions/runs/52942163464) · [Native candidates](https://github.com/snowmanwa/CatCursor-Windows-rust/actions/runs/52942662655) · [v0.9.4 history](RELEASE-v0.9.4.md)
