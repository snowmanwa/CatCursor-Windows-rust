# ChasePaw v1.2 — 17 款指针验收（独立 QA）

本目录只用于验收，不进入正常应用、不改系统指针方案、注册表、配置或缓存。正式源固定：
- `src/cursor_theme_art.rs`：视觉定版 9da50fed6178d0e1ee49ddc93f1d4b159067ea1e，blob `e46c71c1377a3b42f3c746253077b23bdaacee92`。
- `src/cursor_theme_format.rs`：blob `b1e23eeb2ea37dd9b50c1c8e47cda22e8731b1bf`，17个原序号、单尺寸 CUR/ANI；Busy/Background 原生八帧。
- 早先六角色分支只是历史实验，不参与本成品。

## 自动原生格式测试

Windows 原生 x64 / ARM64 两架构（无第三方测试包）：`rustc --edition=2021 -O qa/v120-final/format-native.rs -o format-native.exe`，然后 `format-native.exe native-proof`；输出目录须不存在。 `./qa/v120-final/hash-native.ps1 -Directory native-proof` 生成 SHA256 对照表。

- 7 固定尺寸 16/24/32/48/64/96/128px × 17 CUR，并以实际系统 API `GetSystemMetricsForDpi(13/14, dpi)` 查询 96/120/144/192 dpi 的尺寸（如新增尺寸，加入同样矩阵）。这是 API 查询，不是实体显示器更换 DPI。
- 两款 ANI × 全部测试尺寸 × 8 个显式 DrawIconEx 帧；每帧大小/文件 hotspot 均一致，native pointer hotspot 和 artwork hotspot 0px 偏差；黑白底合成 RGB 的整数舍入允许最多 3 通道值，保留真实逐项误差及原始 BGRA；不宣称物理动画播放定时。
- 冷进程记录每个原生资源阶段。检查 GetGuiResources 零值错误、每次清理调用的返回值、精确持有 ledger。全部尺寸与角色预热后连续三轮逐角色/尺寸验证 GDI/USER 零增长；保留原冷值，若首次初始化增长只能据分阶段证据解释，不硬编码容忍。早期 run 53153718982 的 GDI0→4 为未完成定位的旧测试，而非已证产品泄漏。
- `native-proof/hotspots.csv` 和 `hotspots-sha256.csv` 为实际 native 表；`dpi_mapping.csv`、`resource-stages.csv`、`summary.json`、所有实际 CUR/ANI、原始源/Win32 BGRA、可直接查看的无缩放 BMP 和 SHA256SUMS。

## 实体 Windows 11 验收（用户运行，未由 Hosted CI 代做）

无需管理员，无需编译器。需要同一个待测 EXE 和 Windows PowerShell 5.1。先确认待测应用已运行，退出设置窗、保持桌宠/尺寸/透明度等配置不变；以下脚本不替用户安装/切换任何系统指针，不写注册表。

1. **真实点击与四档 DPI：**
   在项目根目录打开 PowerShell，运行：
   ```powershell
   powershell -NoProfile -File .\qa\v120-final\physical-probe.ps1
   ```
   探针窗口只用 `WM_SETCURSOR` 选择操作系统当前的真实共享指针句柄，绝不复制动画、不自绘、不用循环重设。选择指针主题。将十字准星作为视觉目标，在 Normal、Link、Busy、Background、Unavailable、Precision、Text、Help、Handwriting、Alternate、Vertical、Horizontal、NWSE、NESW、Move、Pin、Person 各角色依次真实点击。先固定鼠标，视觉对准再点击；切换到 Windows 显示设置 100/125/150/200% 后重复（总计68项）。窗口实际 DPI、系统指标尺寸、真实 HCURSOR 尺寸/热点、点击屏幕坐标、物理指针坐标、目标坐标均写入 `physical-cursor-proof/physical-hotspots-*.csv`。选择深色底再次目视检查轮廓。点击与物理指针偏差应为(0,0)，点位与十字目标偏差应为(0,0)；若手动移动发生事件采样偏差，保留失败记录并重新静止点击。不模拟点击、不用坐标作弊。与自动热点表交叉核验。四条实际 DPI 若任一未测，就是未覆盖。

2. **真实播放速率：**
   选择 Busy 和 Background，指针静止置于测试窗口中央，录像每个角色至少15秒（建议四档 DPI 各一次，先系统默认 stock ANI 正对照）。建议手机120fps实拍显示屏，或可确认包含**实际鼠标指针**的60fps以上屏幕录像；切勿使用离屏 DrawIconEx 或 GIF/预览图冒充实机。保存原始视频及实际fps，确认画面真实可见鼠标及8帧先后变化；按时间戳计算相邻形态转换（文件 jifRate=8，理论 8 / 60 = 133.333ms/帧，7.5个变化/秒，8帧一轮 1.0667s）。记录中位数/p95变化间隔、重复/缺帧、总时长。视频捕获若不含硬件指针，或不足以分辨8帧，明确未验证；不能从 HCURSOR 句柄或显式 DrawIconEx 帧推断真实播放节奏。当前 CI 只能验证该系统真实原生句柄保留全部8帧。

3. **同机 CPU：**
   录像关闭以免捕获进程干扰 CPU。测试工具窗口保持相同区域、同一背景、同一真实 Busy/Background 指针状态；保持鼠标静止。先系统默认后主题，并重复镜像序列 System/Theme/Theme/System (ABBA)。每段60秒、5秒预热，设置窗关闭，桌宠其他偏好一致。
   ```powershell
   powershell -NoProfile -File .\qa\v120-final\measure-cursor-cpu.ps1 -Label system-busy -Seconds 60
   powershell -NoProfile -File .\qa\v120-final\measure-cursor-cpu.ps1 -Label theme-busy -Seconds 60
   ```
   手动切换软件指针模式再启动对应段，不在采样中切换；运行前会预告移动鼠标。需要时提供 `-AppPid 1234`（任务管理器「详细信息」）及 `-ProbePid`（探针启动时显示的PID）。Background 用 `system-background`/`theme-background` 标签。每阶段输出逐秒真实 GetProcessTimes 的 kernel/user 累计100ns刻度、私有/工作集内存、线程/句柄及错误；统计单核与全机 CPU，应用/恢复guard/DWM/探针/测量助手分别列。DWM访问不足或guard不存在时标记未测，不补零。
   
   将实际 CSV/JSON/视频一并返回；物理指标不以自动 CI 值替代。
