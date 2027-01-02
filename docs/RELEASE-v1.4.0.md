# ChasePaw v1.4.0 · 生活动作、轻量呈现与原生互动

## 中文

### 新增与优化

- **原创生活动作（黑猫、橘猫，默认关闭）**：舔爪洗脸 5.9 秒、短距离蓄力扑击 1.3 秒、追尾 3 秒、贴墙伸展 2.8 秒。新动作均由原生姿态与 Direct2D 渲染实时生成，不依赖预制帧；其他 13 款动物仍保留原行为。当空间不足或输入打断时及时退出到原有跟随。
- 可选文字区和输入法候选框避让、情境拖拽、逗猫棒、黑猫落脚爪印、Ctrl+Alt+P 暂停快捷键、录屏捕获排除。新增功能均默认关闭；Windows API 不支持捕获排除时明确报错并回退。
- 优化相同画面的纯位置呈现、自动帧率调节、跨屏速度与抗微抖。保留固定 30/60 FPS 选择。
- 优化原生资产初始化；新增可选按需精确帧缓存和 Windows XPRESS 无损缓存压缩。原完整烘焙与实时模式仍保留，不强制迁移。
- 继续提供 15 款动物、17 种原创主题指针、四页原生设置窗口、一键恢复系统指针、安全卸载与兼容更新。
- 感谢 [@bitan_builds](https://x.com/bitan_builds) 创作原猫及动画引擎；本版的实现设计亦参考 [Meowse](https://github.com/ICLiuLi/Meowse) 与 [CatCursor-Native](https://github.com/Nemo-TuTu/CatCursor-Native)，详见 [NOTICE](../NOTICE.md)。原作官网：[CatCursor](https://www.catcursor.space/)。

### 验证范围

- [最终原生 x64 / ARM64 验收](https://github.com/snowmanwa/ChasePaw/actions/runs/53230621136)：每个平台 26 项定向原生测试通过，包括两个兼容猫的四动作、设置应用、动作取消与正常回落、指针恢复和拖拽保护。其他 13 款动物不会进入这些实验动作。
- 先前在相同功能源码（最终仅恢复一处既有逗猫棒转身条件的上一提交）完成[同机性能对照](https://github.com/snowmanwa/ChasePaw/actions/runs/53229835841)；默认关闭新增动作和可选功能。以下为每组云端 2×10 秒测试均值。CPU 为单核归一百分比，不是整机使用率。

| 场景 | v1.4 核心内测 → 含新动作 | 私有内存 MiB | FPS |
|---|---:|---:|---:|
| x64 实时 | 18.92% → 19.01% | 23.33 → 23.45 | 58.85 → 59.75 |
| x64 热缓存 | 1.58% → 2.15% | 13.04 → 12.85 | 59.80 → 59.80 |
| ARM64 实时 | 17.10% → 14.66% | 23.97 → 23.72 | 59.80 → 59.90 |
| ARM64 热缓存 | 2.64% → 3.09% | 12.31 → 12.29 | 59.60 → 59.70 |

云端短测波动明显，不能据此保证每个场景都提速。x64 普通无参数启动与退出已验证；托管 ARM64 的旧核心及新候选均无常规可见前台窗口，受控原生渲染与设置入口已验证。实体 Windows 11 高刷、多显示器混合 DPI、自然光标触发与真实录屏环境未作全面实机保证。程序未签 Authenticode，请核对 SHA-256。

### 更新与安装

程序通过现有更新提醒检查稳定 Release（启用时约每 24 小时检查，需用户确认安装），或从 [官方发行页面](https://github.com/snowmanwa/ChasePaw/releases/tag/v1.4.0) 下载与设备架构相配的 EXE、ZIP 或 Setup。旧名 EXE 别名与对应新名 EXE 字节相同；旧地址仍由 GitHub 重定向至同一仓库。旧版不能自动完成升级时，使用正式 Setup 或独立 EXE 手动升级。开启系统指针主题前，旧 Setup 安装用户需升级到支持安全恢复的新版 Setup。

## English

ChasePaw v1.4.0 adds optional, live-generated grooming (5.9 s), short pounce (1.3 s), tail chase (3 s) and wall stretch (2.8 s) for black and orange cats. The other thirteen pets retain their normal behavior. These experimental movements are off by default and yield to user input or insufficient space.

Other changes: optional context-aware text/IME candidate avoidance, contextual dragging, elastic cat wand, black-cat pawprints, pause hotkey, capture exclusion with explicit fallback, exact on-demand frame caching and lossless compression, move-only native presentation, adaptive pacing, and bounded multi-monitor motion. Existing full baking, live rendering, the optional cursor theme and cursor recovery remain supported.

Native x64 and ARM64 each passed 26 focused tests in the [final CI run](https://github.com/snowmanwa/ChasePaw/actions/runs/53230621136). Short hosted A/B comparisons, including their limitations, are shown above. Regular x64 startup/exit was observed; ordinary ARM64 foreground visibility was unavailable on the hosted runner for both the core baseline and candidate. Physical Windows 11, mixed-DPI/high-refresh displays, natural real-device pointer triggers and real recording sessions were not comprehensively covered. No universal performance improvement is claimed.

Download architecture-matching packages from the [official release](https://github.com/snowmanwa/ChasePaw/releases/tag/v1.4.0); legacy executable aliases are byte-identical to the corresponding ChasePaw EXEs. Verify SHA-256, since these executables are unsigned.
