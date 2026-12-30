# CatCursor Rust v0.7.0 实体 Windows 11 验收（未执行）

请先退出已运行的 CatCursor, 保留旧版和配置。另建目录解压候选测试包。不要在未验收时替换正式 v0.6 安装文件。

## 操作验证
1. 启动 v0.7 测试 EXE，右键托盘打开设置；系统设置 → 个性化 → 颜色 → 透明效果打开，系统应用模式亮/暗分别测试。窗口背景应相较系统桌面有实际 Acrylic 模糊；透明效果关闭时应可读的不透明回退。不要把 Windows Server 的 API 成功或模拟截图当作实体机透光通过。
2. 在实际 Windows 显示缩放 100/125/150/175/200% 下检查两种主题；快速/往返滚动、滚动条拖动、窗口缩放、选卡及 slider/toggle 真实可操作。15 款全部显示，三只新猫在同一窗口正确预览。记录每组实际截图，异常特别记录。
3. 选黑/橘/银渐层/三花德文/蓝灰英长，验证休息、两段醒来、推球、紧密跟随六项；其他 10 款应保留旧流程。光标边缘、屏幕顶端不穿过，停步不抖动。设置保存重开保持。
4. 安装目录自启交互只在愿意实际创建开机启动项时测试；仅消耗测试目录，确认选定安装位置后启用、关闭、重登，程序路径指向新安装位置。

## 性能
关闭所有其他 CatCursor 进程后，在包目录打开 Windows PowerShell。先验证 provided SHA256.txt 的候选 EXE 行。以下命令使用同一个正确 EXE 文件路径和实际 SHA（将 $exe 指向它）：

```powershell
$exe = (Resolve-Path .\CatCursor-Rust-v0.7.0-Windows-x64.exe).Path
$sha = '195e3e4efd18b9b93f37c87c6c5cc517919020da20a24e4b924b2dcf403e5938'
if ((Get-FileHash $exe -Algorithm SHA256).Hash -ine $sha) { throw 'Candidate SHA-256 mismatch' }
.\perf-app.ps1 -Exe $exe -ExpectedSha256 $sha -OutDir .\QA07-Perf-Longhair -Coat 14 -Size 55 -MonitorSeconds 1200 -MotionProbeSeconds 20
.\settings-memory-v07.ps1 -Exe $exe -ExpectedSha256 $sha -OutDir .\QA07-Settings-Longhair -Coat 14 -Size 55 -Cycles 10
```

- 第一份脚本单独记录活动 benchmark、冷/热烘焙、持续 20 分钟监控，选定皮肤缓存独立隔离（默认蓝灰英长）；正常模式 20 分钟主进程私有内存均值 ≤25 MiB 作为验收目标。单核等效 CPU、FPS 和 P95/P99 记录，不用某次峰值冒充长期平均。注意新版五猫实际有休息动画，不能拿 v0.6 的冻结睡眠 CPU 直接作为同画面性能比较。
- 第二份需要用户在每轮提示时手动从**该测试应用**托盘打开设置。其余脚本自动采样、用真实滚动消息验证底/顶、关闭设置并继续采样。全部 10 轮后从测试托盘退出。记录设置内存、GDI、USER、句柄与线程趋势，不能预先认定无持续增长。自动滚动只证明位置，残影与拖动仍需人工目视。
- 所有脚本使用隔离 LOCALAPPDATA，不网络查更新、不自动设置系统启动项、不修改真实鼠标指针、不读个人数据或自动上传。
- 上传 compact JSON、采样 CSV、benchmark.txt、截图或录屏和填写的验收表即可；未执行项标 NOT RUN，不需要上传程序缓存或大体积文件。
