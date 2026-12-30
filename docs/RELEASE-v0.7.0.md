# CatCursor Rust v0.7.0 · 上游 1.8 同步与全窗毛玻璃

同步上游 v1.7、v1.8 及后续修复，固定提交 `bd5ee05331306d9ee756cff795179d7a9453f1e2`。这是 **Rust v0.7.0**，不是上游 1.8.0 版本。

## 本次更新

- 新增银渐层、三花德文、蓝灰英长，共 15 款实时 Rust + Direct2D 动物。
- 黑猫、橘猫及三只新猫新增休息周期、两段式醒来、推球四档步态；其余保持原流程。紧密跟随六项可独立配置。
- 同步停步、Idle / LastStep、防穿指针、顶部围栏、姿态级平滑及安装目录自启。
- Win11 原生 Desktop Acrylic：统一半透明预览、卡片、偏好区和底部操作栏，跟随系统亮/暗色。系统透明度关闭、不支持、远程桌面、高对比度环境回退。保留 v0.6 滚动重绘修复。
- 开启更新提醒时，启动检查这个仓库的正式 Release，提示点击打开 GitHub 下载页，不自动替换程序。
- 保留 v0.5 的 16 MiB 烘焙驻留缓存预算和资源生命周期优化。

## 测试

- [最终原生应用 97/97](https://github.com/snowmanwa/CatCursor-Windows-rust/actions/runs/52697194180)：实际 Windows Server 运行 599 帧 / 10.0002 秒，59.8988 FPS。
- [3,630/3,630 独立原版 MSVC / Rust](https://github.com/snowmanwa/CatCursor-Windows-rust/actions/runs/52697194200)：命令、600×600 BGRA、生产裁剪 SHA-256 全部零差异。
- [28,687 帧缓存回归与隔离内存](https://github.com/snowmanwa/CatCursor-Windows-rust/actions/runs/52691464552)：对应未改变的渲染缓存模块，磁盘、实时、重启精确一致；保留灰兔历史依赖边界。隔离模块不代表实体应用性能。
- [全窗半透明 28/28 与 336/336 滚动检查](https://github.com/snowmanwa/CatCursor-Windows-rust/actions/runs/52696500119)：实际预合成 BGRA 透明度检查及画面重绘通过。最终 Windows 11 内部毛玻璃视觉及实机各 DPI、长时内存/CPU/FPS 尚未完整验收，第一版实机仅确认外框 DWM 透光。

## 已知问题及后续

- 新尺寸、DPI 首次烘焙可能耗时较长（维护者实机 5,192 帧约 2–3 分钟），已完成的同尺寸磁盘缓存可以复用。三轮提速实验无显著收益，不合入，以保留像素精度和运行稳定性。后续考虑分阶段精确缓存、断点续烘及后台快速烘焙。
- 灰兔折耳依赖前驱姿态；建议实时模式。实际声卡输出、混合 DPI 多屏及所有主题物理验收仍待补充。

## 下载

直接运行 Windows x64 独立 EXE，或解压便携 ZIP。两者包含完全相同的已测试二进制。先退出旧版，保留原配置；v7 烘焙缓存独立，不覆盖 v6。SHA-256 与构建清单随发布资产提供。

感谢 [libook/CatCursor-Windows](https://github.com/libook/CatCursor-Windows)、原项目贡献者与 [ICLiuLi/CatCursor4Win](https://github.com/ICLiuLi/CatCursor4Win)（MIT）。三只新猫、重做休息、推球四档步态、紧密跟随及相关脚本与数据来自社区贡献，保留原许可证和来源。
