# ChasePaw v1.3.0 · 四页原生设置 / Four native settings tabs

本版本继续使用同一原生 Rust/Win32/Direct2D 引擎、原官方动物资产与旧设置和缓存身份。版本与 Git tag、实际发行 EXE 的源提交和 SHA-256 以最终官方 `build-manifest.json` 和 `SHA256SUMS.txt` 为准。发行源码清理了独立历代测试文件；验证中使用的原合并源为 [4711dff9](https://github.com/snowmanwa/CatCursor-Windows-rust/commit/4711dff977111a40b1cafa355cd7961e97c2d985)，产品 `src/`、资源、资产和 Cargo 锁定版本保持逐字一致。

## 中文

- 设置重构：外观、指针、互动、性能四页；真实宠物和指针预览、独立页面滚动、明暗稿和原生 Acrylic/不透明回退。保留原有实时应用、偏好 Apply 及17角色主题安全确认、一键恢复、卸载恢复机制。
- 指针预览尺寸32/48/64 DIP按选定像素重新从定版矢量光栅化，不修改系统尺寸。
- 使用独立短命预览进程，不让设置窗口预览资源长期驻留在桌宠渲染进程。
- 修复开启猫系主题推球后松开鼠标键时的同步重复17角色安装。暂停、退出、异常和系统方案变更的恢复保护不变。
- 同一个官方 GitHub repository ID 支持两种仓库名。保留旧名别名、旧更新协议与用户配置。先发布旧地址桥接版，实际改名完成后才切换对外地址；旧客户端未先升级可能需要手动下载。
- 保持原生 x64/ARM64 EXE、ZIP、Setup。独立旧 QA 目录及历史工作流移出当前源码树；在固定开发提交和历史标签中保留证据、许可与资产源。

### 定向实际验证

| 项目 | 已有定向证据 |
|---|---|
| 原生窗口 | x64/ARM64 每架构34项原生布局/协议及预览测试；真实 PrintWindow 明暗四页各一张。每架构470 BGRA+470 alpha mask精确对照；窗口资源循环2→2。[原生UI](https://github.com/snowmanwa/CatCursor-Windows-rust/actions/runs/53166523966) |
| 更新器迁移 | 原地址真实同 ID API、发布及 CDN 下载 SHA 验证通过；x64/ARM64 各39定向测试，两个名称的合成用例单独验证。[迁移QA](https://github.com/snowmanwa/CatCursor-Windows-rust/actions/runs/53170152536) |
| 预览隔离 | x64/ARM64 各2项原生测试，真实设置开启启动隔离进程，15张动物原始预览和旧直接渲染逐字一致，进程退出/取消/完整消息边界通过。[隔离QA](https://github.com/snowmanwa/CatCursor-Windows-rust/actions/runs/53172220018) |
| 松手停顿 | 主题开启时真实x64 App 12对按下/松开、31原生指针帧签名不变，无重复安装事务。旧重新安装38.386ms，实测新版松手effect最大0.0004ms；该独立run的最后日志筛选失败，但两个原生测试本身通过。[原生测试日志](https://github.com/snowmanwa/CatCursor-Windows-rust/actions/runs/53171051606/job/164653043885) |

### 同机热缓存对照

旧 v1.3 设置候选与预览隔离候选，主题开启、复用同一旧热烘焙缓存：

| 指标 | 原候选 | 隔离候选 |
|---|---:|---:|
| 关窗主进程+守护私有内存（平均） | 27.965 MiB | 20.996 MiB |
| 降幅 | — | 24.9% |
| 主进程稳态私有内存 | 约23.18 MiB | 约16.30 MiB |

首次打开设置需短命进程约0.375秒，开窗期间有约4 MiB增量；该对照不代表其他硬件、所有动物、实际桌面CPU或物理DPI的相同数值。独立证据的源、场景和步骤不混同最终发行EXE。

**限制：** 以上 Windows 托管原生测试未覆盖实体 Win11 DWM 毛玻璃、混合物理 DPI、所有实际桌面与外部方案，以及改名后真实新地址（实际改名之后单独验证）。不将模拟兼容数据当作真实网络迁移，也不把 PrintWindow 说成实体桌面截图。完整旧版本交互式非提升更新交接若缺少可观察环境，保留未验证限制。

## English

v1.3.0 introduces four native settings tabs, real local previews, an isolated short-lived pet-preview renderer, and a fix for drag-release stutter when the optional cat-themed cursor set is active. The original renderer, official animal assets, user preferences, cache identities and recovery safeguards remain unchanged.

Hosted x64 and ARM64 window validation each covered 34 targeted tests and 470 exact native preview BGRA/alpha-mask pairs. A matched baked-cache, theme-enabled comparison reduced closed-settings average app-plus-guard private memory from **27.965 to 20.996 MiB (−24.9%)**; a temporary preview process is used during opening. The focused x64 drag test preserved all observed native pointer signatures and removed repeated theme installation from normal drag events; the recorded old reinstall took 38.386 ms, while the new Drop effect measured at most 0.0004 ms. Those event timings are not physical display latency.

The repository updater accepts the two approved names only for the same stable GitHub repository ID. Existing EXE alias, manifest, SHA-256 and architecture safeguards remain. Upgrade to the bridge at the original address before the rename; older clients may require a manual download. Synthetic new-address fixtures do not establish actual post-rename connectivity.

Standalone historical QA and runner files are archived in [4711dff9](https://github.com/snowmanwa/CatCursor-Windows-rust/tree/4711dff977111a40b1cafa355cd7961e97c2d985); the product source, build tools, licensing and assets remain. Physical Windows 11 compositor, mixed-DPI behavior, actual timed cursor animation and complete old non-elevated interactive upgrade still require real-device evidence. See the links above and official package manifest for exact build provenance.
