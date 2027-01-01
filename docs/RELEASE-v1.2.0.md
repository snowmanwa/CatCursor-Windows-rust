# ChasePaw v1.2.0 · 猫系指针主题 / Cat-themed cursor set

精确发行源码 / Exact tested product source: [03a6c1a18567dbccf0d5d7912cbab8e0213891b4](https://github.com/snowmanwa/CatCursor-Windows-rust/commit/03a6c1a18567dbccf0d5d7912cbab8e0213891b4). main 的后续文档更新不改变原发行物、源码 tag 或 SHA。发布原始候选包，未重新编译。

## 中文

### 新增与使用

- 17种原创矢量系统指针；忙碌及后台运行两项为原生8帧 ANI（每帧8 jiffy，理论7.5帧/秒），不增加常驻绘制线程。旧三种指针模式保留。
- 独立主题默认关、明确启用确认、取消原样、一键恢复；任意角色替换或两ANI原生装载验证失败整体回滚。保存当前用户指针方案的原始键值/类型/缺失状态和文件路径，受同用户保护的持久恢复记录，正常启用不改注册表方案。异常结束后恢复；用户主动改变系统方案时保留并提示冲突选择。
- 新 Setup 在卸载删除前先调用恢复，失败即阻止卸载。旧 Setup 安装经仅替换 EXE 更新后不能安全启用主题，请先覆盖安装新版 Setup，或用独立目录便携 EXE。退出前可点「一键恢复系统指针」。
- 原有15款动物、原生渲染/资产、互动、设置即时更新、16 MiB 缓存预算、更新器及原仓库地址保留。

### 已验证范围与限制

| 项目 | 云端实际结果 |
|---|---|
| 定版所有17款 | x64 与 ARM64 各119静态尺寸和112显式ANI步骤、热点偏差0像素；399预热后资源循环无增长。这里是原生加载/显式帧，不是物理播放时间。 |
| 最终原生产品 | x64/ARM64 各41/41定向测试通过（含实际17角色、两组8帧、3个局部故障、恢复标记/ACK、旧Laser、5轮切换及Drop、GDI/USER计数不增）。 |
| 真实 x64 App | 托盘Settings、确认/取消、17角色启用、旧指针模式暂停/恢复、正常退出、原自定义方案值及路径哈希、杀主进程守护、主/守护双失后重启恢复、外部方案冲突三种真实选择：通过。全屏静默前台未完整覆盖。 |
| x64 实际安装/卸载 | 旧Setup+仅EXE升级拒绝主题，新 Setup ownership marker，有效恢复记录卸载前恢复所有17个指针再删程序，坏记录阻断且保留，活进程互斥、错误ACL真实AccessDenied提示及原值不改：通过。 |
| ARM64 实际安装/卸载 | 基本安装、架构保护、配置/缓存保留、新marker、坏记录阻断、无记录卸载通过；托盘前台及有效活动记录的真实桌面操作在云端不可观测。 |
| 设置窗口 | x64 24场景/168检查点滚动实时与清洁重绘像素无差；ARM64 24窗口布局/键盘及48 PrintWindow，实际桌面合成不可观测。 |
| 最终发行包/兼容 | 12个原候选文件，11条SHA校验全通过，旧更新器别名字节相同，冻结v1.1解析器使用实际包验证。 |
 
一次隔离的权限拒绝测试真实触发拒绝访问、程序明确报错且原指针/方案不变；但 QA 测试目录清理后的 ACL SDDL 字符串未与备份逐字相等，保留该红项，没有宣称整套CI全绿。[原生/设置/安装包 CI](https://github.com/snowmanwa/CatCursor-Windows-rust/actions/runs/53160658688) · [定版 Art 格式对照](https://github.com/snowmanwa/CatCursor-Windows-rust/actions/runs/53157325356) · [真实App与短性能](https://github.com/snowmanwa/CatCursor-Windows-rust/actions/runs/53162234326) · [最终安全缺段](https://github.com/snowmanwa/CatCursor-Windows-rust/actions/runs/53163802161) · [候选装配和旧解析器](https://github.com/snowmanwa/CatCursor-Windows-rust/actions/runs/53164356207)。

### 同机短测（不是全面性能达标报告）

同一云端 x64，正式v1.1.0 / v1.2主题关 / v1.2主题开。单核 CPU，私有内存含主进程+守护；同一黑猫78热缓存由旧版生成，逐字复用（不重新全量烘焙）。

| 场景 | CPU：旧 / OFF / ON | 私有内存 MiB：旧 / OFF / ON |
|---|---|---|
| 实时活动 | 12.82% / 14.26% / 14.52% | 39.61 / 39.62 / 41.31 |
| 实时闲置 | 3.45% / 2.15% / 3.13% | 41.43 / 41.56 / 43.29 |
| 烘焙活动 | 10.29% / 13.67% / 13.80% | 30.82 / 30.28 / 32.73 |
| 烘焙静止 | 0.00% / 0.78% / 0.13% | 31.53 / 31.11 / 33.18 |

主题 ON 相对 OFF：实时活动增加1.70 MiB和0.26个百分点单核CPU；实时闲置增加1.73 MiB和0.98个百分点；烘焙活动增加2.44 MiB、静止增加2.07 MiB，部分目标（+2 MiB、+0.5pp及热缓存≤25 MiB量级）未达到。旧正式版在此同场景的烘焙内存也约30–31 MiB，不能把不同硬件/场景的历史11.61 MiB作为同机对照。位置呈现代理实时OFF/ON 59.83/59.83 Hz、烘焙57.58/57.91 Hz，内置System benchmark旧58.197、新59.697 FPS；它们不是物理显示帧率。守护计时量化为0不意味着绝对零CPU。原始结果[查看](https://github.com/snowmanwa/CatCursor-Windows-rust/actions/runs/53162234326/job/164625311008)。

**实体未覆盖：** 100/125/150/200%实际68次点击、混合DPI、两ANI实际计时、实体CPU、真实设备完整退出/卸载/强杀及ARM真实桌面。可用[独立实机工具](https://github.com/snowmanwa/CatCursor-Windows-rust/actions/runs/53164356207/artifacts/18410674498)（GitHub Actions需登录）。未用托管测试代替实体验收，也不宣称总体提速。

## English

v1.2.0 adds an optional original 17-role Windows cursor theme, using static CUR and native eight-frame ANI for Busy and Background (8 jiffies per frame, nominal 7.5 frames/s). Off by default, with explicit confirmation; all 17 roles install or roll back as one operation. It durably records the current user's scheme values, types, presence and paths before substitution, without writing the persistent registry scheme during normal activation. One-click recovery, abnormal-exit guard, restart recovery and explicit external scheme-conflict choices are included. The new Setup restores first and aborts uninstall on restoration failure. An old Setup install updated by EXE alone lacks the new uninstaller guarantee; activation is refused until upgraded with the new Setup, or when using a separate portable copy. The existing three pointer modes, 15 pets, original rendering and animation assets, cache budget, settings and updater identity are retained.

### Actual validation scope

- Both architectures: 119 static size/role samples and 112 explicit ANI steps, zero hotspot discrepancy, 399 warmed resource cycles without continuing handle growth. Native frame validation is not elapsed physical desktop animation.
- Exact final product: 41/41 focused tests each x64 and ARM64, including all 17 installed roles, native animated frame comparisons, three partial-install fault rollbacks, recovery journal/ACK, original laser mode, five restore cycles and stable GDI/USER counters.
- Hosted x64 real app: confirmation and cancellation, activation, mode/pause restore, normal exit, custom scheme value/path hashes, real parent process termination and recovery guard, both-process loss followed by restart recovery and disabling theme, external scheme conflict choices. Actual x64 old-installation compatibility, new installer marker, invalid recovery record abort, valid-record uninstall restoring all 17 before deletion, active-process mutex, and real access-denied handling were observed. Quiet foreground behavior was not fully covered.
- Native ARM64 setup and error-record recovery were tested. Real hosted foreground app/active valid-record uninstall was not observable on ARM64; neither physical ARM64 desktop nor physical cross-monitor acceptance is claimed.
- x64 scrolling/layout 24 scenarios and 168 checkpoints matched clean and live redraw pixels; ARM64 layout/focus and 48 PrintWindow checks passed, compositor unobserved.
- One temporary isolated hosted QA directory's cleanup ACL SDDL did not match its original representation byte-for-byte, while the actual product rejected access and cursor scheme remained unchanged. The failed cleanup assertion is retained; not all CI gates are green.
- 12 release files were assembled byte-identically from the tested candidate; 11 SHA rows and the frozen v1.1 updater parser were checked. The source tag pins the tested product; main's subsequent README/release-note changes are documentation only.

[Native product & package](https://github.com/snowmanwa/CatCursor-Windows-rust/actions/runs/53160658688) · [Final cursor art and format](https://github.com/snowmanwa/CatCursor-Windows-rust/actions/runs/53157325356) · [App and performance](https://github.com/snowmanwa/CatCursor-Windows-rust/actions/runs/53162234326) · [Recovery and access-denied](https://github.com/snowmanwa/CatCursor-Windows-rust/actions/runs/53163802161) · [Exact package/legacy parser](https://github.com/snowmanwa/CatCursor-Windows-rust/actions/runs/53164356207).

### Performance limitations and physical testing

The same hosted x64 machine ran official v1.1.0, v1.2 OFF and v1.2 ON with the same genuine black-cat size-78 warm cache generated once by the old EXE. CPU percentages are on a one-core basis and private MiB include the main and guard processes.

| Scenario | CPU old / OFF / ON | Private MiB old / OFF / ON |
|---|---|---|
| Realtime active | 12.82 / 14.26 / 14.52% | 39.61 / 39.62 / 41.31 |
| Realtime idle | 3.45 / 2.15 / 3.13% | 41.43 / 41.56 / 43.29 |
| Baked active | 10.29 / 13.67 / 13.80% | 30.82 / 30.28 / 32.73 |
| Baked idle | 0 / 0.78 / 0.13% | 31.53 / 31.11 / 33.18 |

Theme ON vs OFF adds 1.70/1.73 MiB in realtime active/idle and 2.44/2.07 MiB in baked active/idle; realtime idle CPU rises 0.98 percentage points. Some engineering targets remain unmet (2 MiB increment, 0.5pp increment, warm private memory around 25 MiB). The actual old version on this host also exceeded 30 MiB in the baked scenario, so the historical 11.61 MiB from a different context must not be treated as the paired baseline. Realtime position proxy OFF/ON 59.83/59.83 Hz, baked 57.58/57.91 Hz; built-in System benchmark old58.197/new59.697 FPS does not equal physical screen FPS. Guard CPU time was below sampling quantization, not absolute zero. [Raw measured job](https://github.com/snowmanwa/CatCursor-Windows-rust/actions/runs/53162234326/job/164625311008).

**Pending physical validation:** 68 real clicks at 100/125/150/200% DPI, mixed-monitor DPI, actual animation timing/CPU, physical restore/uninstall/kill and ARM desktop behavior. [Physical QA tool & guide](https://github.com/snowmanwa/CatCursor-Windows-rust/actions/runs/53164356207/artifacts/18410674498) requires GitHub Actions access. Hosted evidence is not physical acceptance. No overall performance speedup is claimed.

Original cat character and animation engine by [@bitan_builds](https://x.com/bitan_builds). Support the [official CatCursor website](https://www.catcursor.space/). This is an independent community Rust port, not an official release.
