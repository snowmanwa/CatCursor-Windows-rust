# CatCursor Windows · Rust

Windows 原生桌面动物伙伴。基于 [libook/CatCursor-Windows](https://github.com/libook/CatCursor-Windows) 的 MIT 项目，采用 **Rust + Win32 + Direct2D**，实时计算原版动物的骨架、动作、轮廓和毛色，无需 WebView2、Electron、Node.js 或 Python。

## 下载 / Download

- [v0.4.0 Windows x64](https://github.com/snowmanwa/CatCursor-Windows-rust/releases/tag/v0.4.0)
- [单文件 EXE（Windows x64，无需解压）](https://github.com/snowmanwa/CatCursor-Windows-rust/releases/download/v0.4.0/CatCursor-Rust-v0.4.0-Windows-x64.exe)
- [便携 ZIP](https://github.com/snowmanwa/CatCursor-Windows-rust/releases/download/v0.4.0/CatCursor-Rust-v0.4.0-Windows-x64.zip)
- [历史 v0.3.0](https://github.com/snowmanwa/CatCursor-Windows-rust/releases/tag/v0.3.0)

退出正在运行的其它 CatCursor，直接双击单文件 EXE，或将 ZIP 解压至独立目录后双击 `CatCursorRust.exe`。右键系统托盘图标进入设置或暂停、退出。

![12种动物实际Windows原生渲染](docs/actual-live-preview.png)

## v0.4 · 跟进原版 1.6（公开预览）

- **全新 Win11 风格设置**：左侧真实动物预览、实际运行状态、试听与暂停；右侧12种动物卡、指针、尺寸、透明度及偏好。设置分批应用，支持中英文、恢复默认、滚动与 DPI 缩放，窗口无法建立时回退至原生旧设置。
- **跟随系统主题**：Windows 亮色/暗色自动刷新；深灰蓝暗色背景和橙色强调。DWM 特效视系统支持情况启用，旧系统保留可读的原生回退。

| 亮色 | 暗色 |
|---|---|
| ![亮色实际窗口](docs/v04-settings-light.png) | ![暗色实际窗口](docs/v04-settings-dark.png) |

[亮色偏好设置](docs/v04-settings-light-preferences.png) · [暗色偏好设置](docs/v04-settings-dark-preferences.png)

- **全屏/游戏自动静默**：进入全屏隐藏三层并恢复系统指针，暂停音效、监听和后台烘焙；离开自动恢复，与手动暂停独立。普通最大化窗口不被视作全屏。
- **帧率上限**：自动刷新（最高120Hz）、60 FPS、30 FPS；休息动作仍按对应低帧率运行。不因切换帧率重烘焙。
- **睡眠和唤醒**：睡眠中轻微鼠标移动不会立即惊醒；慢速/快速移动分别触发原版唤醒。
- **音量互动**：音量升降各用对应音包，轻晃呼噜、静音停止；改善 XAudio2 初始化、失效恢复、默认输出端点切换及过期通知。普通点击、滚动、拖动和奔跑不额外强行添加声效。
- **更新提醒**：默认开启，可关闭。启动与24小时周期检查本项目 GitHub 最新正式 Release，仅提示用户打开官方下载页，不自动下载、执行或安装。旧Rust配置曾强制关闭时一次性迁移，显式关闭后尊重该选择。

## 隐私与安全

界面、动画、音效与缓存均在本机运行。音量交互只监听 Windows 默认输出端点的音量/静音变化，不录音、不上传音量或鼠标信息。更新检查只向固定本仓库 HTTPS Release 地址请求公开版本信息；关闭后停止新请求。无自动安装、无远程命令执行。

## Native QA

独立参考源锁定 [CatCursor-Windows v1.6.0](https://github.com/libook/CatCursor-Windows/releases/tag/v1.6.0)（7b6ddb85e858127a4d8c4ff6a757fbfb3f559a1d）。历史 v0.3 的原版逐像素证据保留；v0.4 重新核验 Windows 原生渲染和应用行为。

- [原1.6源码差异与逐项SHA](qa/v16/upstream-render-diff.json)
- [v0.4 测试记录](docs/v04-final-qa.md)
- [v0.3 历史严格验证](docs/v03-strict-windows-qa.md)

### 20 分钟实机性能测试（2026-12-30）

维护者在真实 Windows 电脑上采集 v0.4.0 的资源占用：20 分 49 秒、123 组采样（246 条进程记录）。原始 CSV 已复算。

| 主进程指标 | 实测 |
|---|---:|
| 单核等效 CPU 平均（23.94 CPU 秒 / 1249 秒） | **1.92%** |
| CPU 采样峰值（短暂活跃段） | 32.3% |
| 工作集内存均值 / 最大 | 159.0 / 207.1 MB |
| 私有内存均值 / 最大 | 174.6 / 179.5 MB |
| 私有内存首 → 末 | 177.1 → 172.7 MB |
| 线程 / 句柄 | 16–20 / 647–656 |

两进程在全部采样点均存活；本次窗口未发现持续内存增长或重启迹象。辅助进程工作集均值 9.7 MB、私有 1.5 MB。不是长期无泄漏保证；音频、GPU 与 FPS 不在本次测试范围。

![20 分钟实机资源曲线](docs/v04-real-pc-performance.svg)

[完整实机报告](docs/v04-real-pc-performance.md) · [采样数据 CSV](docs/v04-real-pc-samples.csv)

### 已知边界

Windows Server CI 不是实体 Win11 混合 DPI、多屏和真实声卡测试。灰兔原始折耳依赖前驱状态，任意历史中的烘焙帧与实时帧不一定相同，建议灰兔使用实时模式。普通音量事件测试通过，但 CI 没有活动输出端点，实际 XAudio2 输出探测未通过；试听、音量联动与切换声卡需实体设备确认。若系统不支持现代窗口样式和 DWM 效果，仍可使用原生窗口功能。

后续版本均同时发布单文件 EXE 与便携 ZIP，且两者使用完全相同的已测试可执行文件。详见 [发布规范](docs/RELEASING.md)。

## Build from source

Windows x64 Visual Studio MSVC Build Tools、Windows SDK、Rust stable，进入 x64 Developer PowerShell：

```powershell
git clone https://github.com/snowmanwa/CatCursor-Windows-rust.git
cd CatCursor-Windows-rust
.\build-windows.ps1
```

输出 `target\x86_64-pc-windows-msvc\release\CatCursorRust.exe`。

## English

Native Rust port of the MIT-licensed CatCursor desktop pet. v0.4 follows upstream Windows 1.6 behavior, restores volume-directed animal sounds, checks the fork's own official releases, and provides a native system-theme-aware settings window. The runner uses actual independent original MSVC/Rust command and pixel comparisons; see the linked QA report for measured coverage and physical-device limitations. A separate [20-minute physical Windows PC resource monitor](docs/v04-real-pc-performance.md) covers 123 samples: 1.92% equivalent single-core CPU utilization, 174.6 MB mean private memory (main process), with no sustained memory growth observed during that window.

## License

[MIT](LICENSE)。感谢上游作者 [libook](https://github.com/libook) 和原项目贡献者。保留原版资源与许可证，本仓库为独立 Rust 移植，不代表原作者官方版本。
