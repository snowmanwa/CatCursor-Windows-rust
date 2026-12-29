# v0.3 严格实时纯 Rust 移植验收 — QA only

**不是回放，也不是已发布的精确移植。** main 保持 00eadcc5ded0f371af9f1c5668b5870b8291c101，未合并、未发 release。原版 C++ 固定提交 96d3ba0cdf69181f7e100f278c1098d9a8d170eb。

## 1. 源码与复现环境

- 源码分支：`qa/v0.3-realtime-source`，第一轮实时源码与 Windows MSVC 独立参考：`12ca7d42388625fd7d989acfb74c070d0345060f`。三参数 hypot 数学顺序修复候选：`2abcee236d0c7fb35fc33716f3590174b2231ef1`。
- 生产验证分支：`qa/v0.3-d2d-pixel`，v6 矩阵/黑猫缓存/性能提交 `6d96fa80b9b389c02dfeeb25b781d74fe7f111bd`；分层窗口元数据复测提交 `bd7f277f70e2783b9541930a838a5ba20f71583b`。
- 姿态、骨骼、物种 hooks、draw command、yarn 全在 Rust 源码（`src/pose.rs`, `rig_engine.rs`, `rig_draw.rs`, `dog_exact.rs`, `retriever_exact.rs`, `panda_hooks.rs`, `small_exact.rs`, `yarn_draw.rs` 等）。原版 C++ 仅用于独立 QA oracle，不在生产链接中。f64 命令规范化为 CCCMD001；没有通过 f32/阈值蒙混。
- Linux 独立命令生成：19,672 / 19,672 全字节一致；108 黄金帧 ×12 + Loading 216 + 特殊动作 4 = 1,516 / 1,516。另有 3,304 多尺度及 384 持续序列一致证据。不同工具链不混称为 Windows。
- Windows Server 2025 GitHub-hosted CI：Rust x86_64-pc-windows-msvc 1.100.1 (20ddd0171), MSVC x64 cl.exe 19.52.37032.0, /O2 /std:c++17 /utf-8 /MT /fp:precise。构建信息和完整 headers/binary SHA 见原生 CI artifacts。
- CI 复现：checkout QA branch, `pwsh -File qa/native/run-ci.ps1 -RustProject . -Manifest qa/native/golden108.csv -OutDir native-results -Start 0 -Count 379 -Jobs 2`，四个 start = 0,379,758,1137。Rust 默认 MSVC 编译；实际生产命令生成/Direct2D raster 在不同于 oracle 的 Rust 进程中完成。

## 2. 第一次 Windows/MSVC严格结果（修复三参数 hypot 前）

Run [52555112627](https://github.com/snowmanwa/CatCursor-Windows-rust/actions/runs/52555112627)，四个 job 均执行全部 379 样本，因严格零差异门槛未通过而标红（不是测试未执行）。每行命令流、独立 600×600 BGRA、实际裁剪 SHA 见 [windows-msvc-1516.csv](windows-msvc-1516.csv) (SHA-256 c00efea9bc1d3aaa04487e1b10673fe6f30eb1f5bb0ba93cc675e7dc544bc50b)。
 
| 分组 | 样本 | C++/Rust 双 SHA 与裁剪全部一致 | 命令未过 |
|---|---:|---:|---:|
| 原108黄金帧 ×12 | 1296 | 1204 | 92 |
| Loading 扩展 | 216 | 209 | 7 |
| high-meow/stretch/yarn/yarnflip | 4 | 4 | 0 |
| 总计 | 1516 | 1417 | 99 |

第一个分叉：样本 0，black walk，dir=0/16，frame=3/24，0.09s，yaw=0°，API scale=1（绘制scale=2），opacity=100%，命令索引 4450（零基），stroke.lineWidth，C++ 1.492001760896216, Rust 1.4920017608962157，abs diff 2.220446049250313e-16。双方 4566 条命令、14096 标量、0 images。
C++ SHA 47cfda70bdf2376a62236374d4c94bfb35e9ab1413f48bba1535852293286dc7
Rust SHA 05964642c0b7a3bf8776861a2d05feeb8d2acfea286b3b8e0875404aa363fbab
99 个分叉首字段全部是 f64（58 lineWidth，41 move/line/curve坐标）；首差最大 7.105427357601002e-15。均不得用四舍五入作通过。99 个样本 `SKIPPED: command mismatch`，故这些像素未测。已证明其余1417全部像素/裁剪相同（不推测漏测）。
 
诊断：MSVC STL `_Hypot3` 将最大分量交换到第一分量再计算 `x*sqrt(1+(y/x)^2+(z/x)^2)`，libstdc++ 保留原分量相加顺序。三处 Rust 3参 helper 采用前者的 Windows cfg 分支，不改变 pose、比例、颜色、二参数 hypot 或序列化值；保留 Linux 算法。依据 [MSVC STL 固定版本源码](https://github.com/microsoft/STL/blob/vs-2022-17.14/stl/src/special_math.cpp)。实际修复是否成立仅由第二轮 CI 验证。

原始导出：每个通过样本各有两份 600×600、1,440,000 bytes、top-down BGRA 文件，按样本索引命名 `raw/NNNN.cpp.bgra`、`raw/NNNN.rust.bgra`，不是合成预览。未过的命令样本原始选择性保留在 first-failures（含首差 JSON 和 CCCMD001），未进行像素比较。完整日志直接输出每一项 JSON 和 CSV。
- [0–378 job 162607366989](https://github.com/snowmanwa/CatCursor-Windows-rust/actions/runs/52555112627/job/162607366989) | [原始文件](https://github.com/snowmanwa/CatCursor-Windows-rust/actions/runs/52555112627/artifacts/18159746577)
- [379–757 job 162607366408](https://github.com/snowmanwa/CatCursor-Windows-rust/actions/runs/52555112627/job/162607366408) | [原始文件](https://github.com/snowmanwa/CatCursor-Windows-rust/actions/runs/52555112627/artifacts/18157783672)
- [758–1136 job 162607366835](https://github.com/snowmanwa/CatCursor-Windows-rust/actions/runs/52555112627/job/162607366835) | [原始文件](https://github.com/snowmanwa/CatCursor-Windows-rust/actions/runs/52555112627/artifacts/18159980454)
- [1137–1515 job 162607366911](https://github.com/snowmanwa/CatCursor-Windows-rust/actions/runs/52555112627/job/162607366911) | [原始文件](https://github.com/snowmanwa/CatCursor-Windows-rust/actions/runs/52555112627/artifacts/18157998087)

## 3. 生产 v6 路径（数学修复前的冻结版本，Windows Server CI）

[Run 52554993679](https://github.com/snowmanwa/CatCursor-Windows-rust/actions/runs/52554993679)
- [DPI job 162606955125](https://github.com/snowmanwa/CatCursor-Windows-rust/actions/runs/52554993679/job/162606955125)，12皮肤×5 DPI×3大小 (55%、78%、116%)，3透明度10/55/100%=540，全部通过。独立原 C++ LLVM-MinGW 原生命令、实时 Rust 与实际 production FrameCache 裁剪完全相同，SourceConstantAlpha 原始层计算完全相同；138/180 odd crop origin。从 100% 到 200% 的实际输出每样本宽高记录在 [windows-dpi-540.csv](windows-dpi-540.csv)。以下范围为12皮肤 pose=Sit d0 f4，不是固定 600×600：
 
| DPI | 小档 w×h | 默认 w×h | 大档 w×h |
|---|---|---|---|
|100%|38–52×44–59|53–74×62–83|79–110×92–123|
|125%|47–66×55–74|66–93×77–105|98–138×115–155|
|150%|56–79×65–88|79–111×93–125|118–165×137–185|
|175%|65–91×76–103|92–130×108–146|137–193×160–216|
|200%|75–105×87–118|106–148×123–167|157–219×182–246|
 
[实际裁剪原件+表格](https://github.com/snowmanwa/CatCursor-Windows-rust/actions/runs/52554993679/artifacts/18158094718)；Windows UI 真机不同 DPI 搬屏待测。每个 DPI 为软件有效 scale，非实际监视器重设。
- [缓存 job 162606955863](https://github.com/snowmanwa/CatCursor-Windows-rust/actions/runs/52554993679/job/162606955863)：黑猫 1698/1698 全部 realtime / 独立磁盘 PNG / cache API、暖重启、新旧留存全相同，29,348,236 BGRA bytes，7337059 pixels，pixel=0、metadata=0。v6 cache SHA 6caf5de24181f93123360094f1071b37e66d0396176e39d7abf16519ed593767。实际取消橘猫/切换黑猫，零残留；旧 v3/v5 合成哨兵不被修改，错误 magic 被重建。额外72 scale样本。详见 [windows-cache-1698.csv](windows-cache-1698.csv) 与 [缓存 artifacts](https://github.com/snowmanwa/CatCursor-Windows-rust/actions/runs/52554993679/artifacts/18158123044)。
- **未过项**：原版兔子前一帧 fold 参与同一目标姿态。实际 Windows 15/15 对照都不同，具体每行几何和差异像素见 [windows-cache-rabbit.csv](windows-cache-rabbit.csv)，例如 target 0x0000b000 前驱 fold -0.41564547333905844 与 1.3，20 像素不一致。不能以黑猫或冷帧通过宣称所有动物任何前驱均缓存等价。保留原版缺陷，不擅改。
- [性能 job 162606955640](https://github.com/snowmanwa/CatCursor-Windows-rust/actions/runs/52554993679/job/162606955640)，同一服务器 4逻辑CPU，旧新EXE SHA核验，通过。对比数据 [JSON](windows-same-host-performance.json) | [全部日志/采样](https://github.com/snowmanwa/CatCursor-Windows-rust/actions/runs/52554993679/artifacts/18158057941)。
 
|指标|v0.1 hybrid|v0.3 v6 realtime|
|---|---:|---:|
|10秒实时 fps|58.7997|58.9043|
|实时 p95/ms|17.2704|17.1949|
|实时 p99/ms|17.3487|17.3161|
|实时最大间隔/ms|25.7726|17.3626|
|实时采样峰值RSS MiB|30.332|28.840|
|休眠10–17秒 CPU 单逻辑核/整机|0.0% / 0.0%|0.0% / 0.0%|
|休眠平均RSS MiB|17.421|19.660|
|烘焙 fps|58.6453|58.7282|
|烘焙 p95/ms|17.2619|17.3116|
|烘焙峰值RSS MiB|33.023|33.359|

CPU是采样窗口观测值，不代表绝对0功耗；非实体 Win11，非真实长时交互、DPI硬件测试。

## 4. Win32 分层窗口复测

[Run 52555720840 / job 162609508031](https://github.com/snowmanwa/CatCursor-Windows-rust/actions/runs/52555720840/job/162609508031)，实际 UpdateLayeredWindow 180 矩阵样本/240 calls 每侧、180次同帧 no-call、60 hide/re-show；72,357 BGRA pixels /289,428 bytes 原始底图、315,364 字节完整窗记录两边 SHA 一致 `1790223d1bff102c11ccf4c1e17b18201f6229cde1574f869b5ee3aa70a4ed27`。首次 GetObject 元数据高度符号断言失败；复测证实 Win32 回报正数 7，但逐像素 GDI logical scanline 与正序原始内存一致，修测试器不改窗口逻辑。实际服务器 monitor DPI 96，指定 96/120/144/168/192 DPI 矩阵为软件比例。独立 32×24 synthetic backdrop desktop composition 10/55/100 三档逐字节等同（2304像素，原版/移植与独立合成公式最大RGB误差1；两边实际RGB完全一样）。[原始窗口/桌面文件](https://github.com/snowmanwa/CatCursor-Windows-rust/actions/runs/52555720840/artifacts/18160150255)。

## 5. 未覆盖与停止条件

- 原版 99 个 Windows 失配帧：修复后严格重跑，若仍不通过则报告首差而不调比例/阈值，也不发布。1,417＋99 不虚报为1,516。
- 完整黄金帧是原版抽样，非 Windows 全部 19,672 帧逐帧；未测全动作×所有DPI×尺寸×透明度交叉组合；DPI 180 针对代表帧。
- 新 math 候选需独立复验版本化缓存、窗口、性能，再决定发布；历史 v6 CI 不能自动挪作新commit的结果。未测实体 Win11 100–200% 真正系统DPI、实际混合DPI两屏切换、真实用户拖动鼠标、长时间预热内存/声音/托盘，须用户确认后。

## 6. 一轮数值修复的独立定位证据
从原版真实 skeleton/pose/surface 数组独立重算 black walk d0/f3 FaceSampler（26点）：唯一更换三参数 hypot 运算顺序，左眼线宽从 Linux/Rust 原值 1.4920017608962157 (little-endian f64 81fa093d3ddff73f) 精确转为 MSVC 1.492001760896216 (82fa093d3ddff73f)。独立隔离副本直接比较整个命令流也在第4450条命中该值。未更改生产比例、图形或序列化。全1,516隔离 Linux预测数学变更影响91帧，尚非Windows实际结果。Linux 37/37 Rust 单元测试通过。重测 [52556128856](https://github.com/snowmanwa/CatCursor-Windows-rust/actions/runs/52556128856)。

## 7. 第二轮 Windows/MSVC 严格验收（最终命令生成候选）

**1,516 / 1,516，命令流、600×600 BGRA 与实际裁剪三项零差异。** 原版 1,296 黄金样本 +216 Loading +4 特殊动作全部通过；修复前 99 个失败全部清零。无容差，无图像回放，所有样本均经命令 SHA 门后独立渲染，逐行完整原始双 SHA、固定600与裁剪元数据见 [windows-msvc-1516-final.csv](windows-msvc-1516-final.csv)。表 SHA-256 `2bff16b84f2fa85593eb737e8bd0fb26023408509260312063f6713d4d17f372`。实际修复源代码 [2abcee236d0c7fb35fc33716f3590174b2231ef1](https://github.com/snowmanwa/CatCursor-Windows-rust/commit/2abcee236d0c7fb35fc33716f3590174b2231ef1)。

|分片|全部样本|CI job（每项 SHA 直接在日志中）|两套独立原始 600×600 BGRA 文件|
|---|---:|---|---|
|0–378|379/379|[162610922732](https://github.com/snowmanwa/CatCursor-Windows-rust/actions/runs/52556128856/job/162610922732)|[18160180713](https://github.com/snowmanwa/CatCursor-Windows-rust/actions/runs/52556128856/artifacts/18160180713)|
|379–757|379/379|[162610922777](https://github.com/snowmanwa/CatCursor-Windows-rust/actions/runs/52556128856/job/162610922777)|[18159546822](https://github.com/snowmanwa/CatCursor-Windows-rust/actions/runs/52556128856/artifacts/18159546822)|
|758–1136|379/379|[162610922348](https://github.com/snowmanwa/CatCursor-Windows-rust/actions/runs/52556128856/job/162610922348)|[18160615663](https://github.com/snowmanwa/CatCursor-Windows-rust/actions/runs/52556128856/artifacts/18160615663)|
|1137–1515|379/379|[162610923021](https://github.com/snowmanwa/CatCursor-Windows-rust/actions/runs/52556128856/job/162610923021)|[18159836334](https://github.com/snowmanwa/CatCursor-Windows-rust/actions/runs/52556128856/artifacts/18159836334)|

每个 raw 文件为 600×600×4=1,440,000 字节，top-down BGRA，按样本索引四位数命名。合成图不替代原件。仅证明明确的独立黄金帧与扩展样本全部精确；兔子历史依赖、实机 Win11、Windows 全19,672帧及全动作全DPI组合未验证或失败，不能据此宣布所有生产功能无缺陷。

