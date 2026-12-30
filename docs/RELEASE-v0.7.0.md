# CatCursor Rust v0.7.0（开发候选更新说明，尚未发布）

Rust 版本 **0.7.0**；同步上游 CatCursor Windows v1.7/v1.8 与后续修复，固定上游提交 `bd5ee05331306d9ee756cff795179d7a9453f1e2`。

- 新增银渐层、三花德文、蓝灰英长，15 款实时 Rust/Direct2D 生成。
- 黑猫、橘猫及三只新猫采用新休息、两段式醒来、推球四档步态；其余走上游旧流程。新增紧密跟随主开关与六项细分配置。
- 同步停步、Idle/LastStep、指针净空、顶部围栏及姿态级平滑。
- 设置窗口 15 卡、新增跟随配置、安装目录自启；保留 v0.6 延迟完整子树重绘，v0.5 烘焙 16 MiB 预算。毛玻璃采用原生 Win11 Desktop Acrylic，兼容系统透明度禁用与其他 Windows 环境的稳定回退，仍需实体显示器验证真实材质。
- 保留更新提醒（启动与定期查询自己仓库、用户选择打开 GitHub 下载页），不自动下载安装或替换。

[严格渲染及缓存验收](v07-exact-qa-report.md)：最终提交 118811aa 复验 3,630 独立 MSVC / Rust 命令、原始 600×600 BGRA、生产裁剪全部一致；28,687 帧实际缓存，最终 97 项单测通过。原始图已附；实机 DPI、视觉、内存与 CPU/FPS 仍待最终验收，不使用 v0.6 数值充当新版本证据。

感谢 [libook/CatCursor-Windows](https://github.com/libook/CatCursor-Windows) 及 [ICLiuLi/CatCursor4Win](https://github.com/ICLiuLi/CatCursor4Win)（MIT）。三只新猫、重做休息、推球四档步态、紧密跟随及相关脚本与数据来自社区贡献。保留原项目 MIT 许可与来源说明。
