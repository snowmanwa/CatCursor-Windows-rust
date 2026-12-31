# ChasePaw v1.0.0 · 正式更名 / New name

**原 CatCursor Rust，现正式更名为 ChasePaw。** 同一社区 Rust 项目，15 款动物、实时渲染、动作、音效、配置、缓存、安装路径与更新通道保持兼容。保留原 GitHub 仓库和旧版 Release；旧名 EXE 是字节相同的更新兼容别名，不是另一套程序。

- Windows x64 / ARM64：独立 EXE、便携 ZIP、按用户安装的 Setup。
- 真实旧版 v0.9.5 原位升级、单一安装注册、原设置与缓存、旧启动项、卸载和错架构/降级拒绝：两架构均通过。
- 每架构175项原生单测通过；实际发布候选的旧更新器解析6/6通过。ARM64 旧 GUI 自动烘焙未确认；使用旧发布源原生生成1698帧、新源原生读取且逐像素数据摘要一致。
- 云端原生 Windows 测试不等于实体设备验收。未实测用户设备上的完整公网自更新；发行物无 Authenticode 签名，使用 SHA-256 校验。若旧版更新遭遇403，可先手动下载本版。需要回退请退出后使用 [v0.9.5](https://github.com/snowmanwa/CatCursor-Windows-rust/releases/tag/v0.9.5) 同架构便携版本；安装器保护不允许直接降级。

**ChasePaw (formerly CatCursor Rust)** is the same independent community Rust port. Fifteen live-generated pets, assets, settings, caches, installed paths and the update channel are preserved. Both native architectures passed 175 tests and real v0.9.5 Setup upgrade/uninstall and compatibility tests. The ARM64 old-source native cache test verified 1,698 frames with identical decoded BGRA/crop digest; normal GUI baking on that hosted runner was not confirmed. Physical-device self-update remains unverified. The old-name executable aliases are byte-identical to the new brand downloads.

Evidence: [native](https://github.com/snowmanwa/CatCursor-Windows-rust/actions/runs/52949226651) · [install/upgrade](https://github.com/snowmanwa/CatCursor-Windows-rust/actions/runs/52951277852) · [old parser](https://github.com/snowmanwa/CatCursor-Windows-rust/actions/runs/52951998396).

原始猫咪形象及动画引擎由 [@bitan_builds](https://x.com/bitan_builds) 创作。请支持 [CatCursor 正版官网](https://www.catcursor.space/)；本项目并非官方发行版。 Original character and animation engine by bitan_builds; thanks to upstream MIT contributors. 
