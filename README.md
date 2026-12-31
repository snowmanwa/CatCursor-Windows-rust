# CatCursor Windows · Rust

[中文](#中文) | [English](#english) | [English README](README.en.md)

[![Release v0.9.1](https://img.shields.io/badge/Release-v0.9.1-2176ae)](https://github.com/snowmanwa/CatCursor-Windows-rust/releases/tag/v0.9.1)
![Rust + Win32 + Direct2D](https://img.shields.io/badge/Rust-Win32%20%2B%20Direct2D-e7825d)
[![MIT](https://img.shields.io/badge/License-MIT-green)](LICENSE)

## 中文

轻量原生 Windows 桌面宠物，使用 **Rust + Win32 + Direct2D**。15 款动物实时生成动作与绘制命令，不依赖 Electron、WebView2、Node.js 或预制动画帧。

### v0.9.1 正式版 · 性能优化

| 下载 | 链接 |
|---|---|
| Windows x64 独立 EXE | [下载 EXE](https://github.com/snowmanwa/CatCursor-Windows-rust/releases/download/v0.9.1/CatCursor-Rust-v0.9.1-Windows-x64.exe) |
| Windows x64 便携 ZIP | [下载 ZIP](https://github.com/snowmanwa/CatCursor-Windows-rust/releases/download/v0.9.1/CatCursor-Rust-v0.9.1-Windows-x64.zip) |
| 校验与来源 | [SHA256SUMS.txt](https://github.com/snowmanwa/CatCursor-Windows-rust/releases/download/v0.9.1/SHA256SUMS.txt) · [build-manifest.json](https://github.com/snowmanwa/CatCursor-Windows-rust/releases/download/v0.9.1/build-manifest.json) |

- **冷烘焙 21.26 → 9.78 秒，耗时减少约 54%**（同机 5,520 帧，4 组对照）；60 FPS 实时 CPU 单核口径 12.65% → 12.15%，热缓存私有内存约 14.59 MiB。
- 优化命令生成、姿态求值、帧索引和 PNG 解码，不改变官方资产或视觉效果。
- 同步上游 v1.9.0；采用官方 CCPACK v1.0 和 CCIR，所有 15 款动物使用统一资产包。
- 保留实时动作、五猫休息与推球、紧密跟随、三种指针、音效与音量、即时切换外观/尺寸/透明度、全屏静默、自启、明暗毛玻璃设置。
- 保留多线程本地烘焙、16 MiB 热缓存预算、未缓存尺寸切换 200 ms 防抖以及旧缓存隔离。
- 正式 EXE 来自已经验证的 Windows 原生构建。先退出旧版再运行，首次使用未烘焙的目标会建立新缓存；已启用更新提醒；用户可点击 GitHub 页面手动下载。

### 15 款动物 · 实际渲染

![15 款 v0.9 原生 Direct2D 渲染图](docs/v09-15-native-pets.png)

黑猫、橘猫、三花猫、金渐层、熊喵喵、耄耋、小狗、巴哥犬、腊肠犬、金毛、金丝熊、灰兔、银渐层、三花德文、蓝灰英长。

[15 张实际 600×600 原图及 SHA-256](https://github.com/snowmanwa/CatCursor-Windows-rust/releases/download/v0.9.1/v091-native-pets.zip) · [逐样本精确对照表](https://github.com/snowmanwa/CatCursor-Windows-rust/releases/download/v0.9.1/v091-exact-3630.csv.gz)

### 设置界面

实际 Windows Server CI 截图（系统不支持毛玻璃时的回退界面）：

![亮色窗口](docs/v09-settings-light.png)
![暗色窗口](docs/v09-settings-dark.png)

### 验证

| 项目 | 本轮结果 |
|---|---|
| 新上游 C++ / Rust 独立命令、BGRA、生产裁剪 SHA-256 | 3,630 / 3,630 |
| 优化前后过渡姿态命令与裁剪 | 540 / 540 |
| 官方 CCIR L2 / batch4 / capability degrade | 1,641 / 645 / 7 |
| 原生设置、滚动、缓存生命周期、旧缓存回退 | 对应原生 CI 任务通过 |

[详细更新说明](docs/RELEASE-v0.9.1.md) · [原生 CI 原始结果](https://github.com/snowmanwa/CatCursor-Windows-rust/actions/runs/52903310095) · [精确对照复验](https://github.com/snowmanwa/CatCursor-Windows-rust/actions/runs/52905225032)。测试环境为 Windows Server CI，不等同实体 Win11 全量实机验收。

## English

Native Windows desktop pet written in **Rust + Win32 + Direct2D**, with 15 live-generated animals. No browser runtime or prerecorded animation playback.

v0.9.1 optimizes drawing commands, pose evaluation, frame indexing and PNG decoding. Cold baking: **21.26 s → 9.78 s (~54% less time)** in four paired 5,520-frame tests on the same Windows runner. Active CPU (one-core normalization): 12.65% → 12.15%; warm private memory: ~14.59 MiB.

The Rust port uses the official upstream CatCursor Windows v1.9.0 CCPACK/CCIR asset specification; preserves existing behavior, sound, live appearance/size/opacity settings, native acrylic UI, parallel local baking and bounded caches.

- [Standalone EXE](https://github.com/snowmanwa/CatCursor-Windows-rust/releases/download/v0.9.1/CatCursor-Rust-v0.9.1-Windows-x64.exe) · [Portable ZIP](https://github.com/snowmanwa/CatCursor-Windows-rust/releases/download/v0.9.1/CatCursor-Rust-v0.9.1-Windows-x64.zip) · [SHA-256 checksums](https://github.com/snowmanwa/CatCursor-Windows-rust/releases/download/v0.9.1/SHA256SUMS.txt)
- [Original 600×600 renders](https://github.com/snowmanwa/CatCursor-Windows-rust/releases/download/v0.9.1/v091-native-pets.zip) · [3,630-sample comparison data](https://github.com/snowmanwa/CatCursor-Windows-rust/releases/download/v0.9.1/v091-exact-3630.csv.gz)
- [Native CI](https://github.com/snowmanwa/CatCursor-Windows-rust/actions/runs/52903310095) · [Release notes](docs/RELEASE-v0.9.1.md)

3,630 new-upstream / v0.9.0 command/BGRA/crop SHA comparisons and 540 transition before/after comparisons are exact. Official L2, batch4 and degradation checks also succeeded. Physical Windows 11 acceptance remains separate. This is an official release. The in-app update notification opens GitHub for a manual download. Exit any running older instance before launching.

## Build from source / 源码构建

Windows x64 Visual Studio MSVC Build Tools + Windows SDK + stable Rust:

```powershell
git clone https://github.com/snowmanwa/CatCursor-Windows-rust.git
cd CatCursor-Windows-rust
.\build-windows.ps1
```

Output: `target\x86_64-pc-windows-msvc\release\CatCursorRust.exe`.

## License / 致谢

[MIT](LICENSE). 感谢 [libook/CatCursor-Windows](https://github.com/libook/CatCursor-Windows)、[ICLiuLi/CatCursor4Win](https://github.com/ICLiuLi/CatCursor4Win)（MIT）与社区贡献者。Independent Rust port; original attribution and licenses retained.
