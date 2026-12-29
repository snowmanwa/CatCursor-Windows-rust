# 原生 C++ 动物移植指南

`Windows/native/rig/` 是 Windows 原生实时矢量渲染器的模块目录。目标是把上游
JS 动物数据里的**数值**自动导出，把每个物种独有的**行为**按钩子家族（hook
family）只翻译一次，再用黄金帧回归验证视觉一致性。

## 快速命令

```powershell
# 1. 重新导出数据（修改 Resources 里的动物/毛色/钩子后必须运行）
node Windows\native\rig\tools\export_animals.cjs
# 检查生成文件是否最新、是否出现未登记的钩子家族（适合 CI）
node Windows\native\rig\tools\export_animals.cjs --check

# 2. 构建测试程序（输出 rig\tests\build\rig_test.exe）
cmd /c Windows\native\rig\tests\build_test.cmd
Windows\native\rig\tests\build\rig_test.exe --list-skins

# 3. 黄金帧回归：以 JS CatRig 实时渲染为真值，对比 C++ 原生输出
node Windows\native\rig\tools\golden_regress.cjs --quick
node Windows\native\rig\tools\golden_regress.cjs --skin black --json dist\golden.json
```

当前 12 款皮肤（`black/orange/calico/golden/panda/maodie/dog/pug/dachshund/retriever/hamster/rabbit`）
的全量 108 样本基线均已通过，回归阈值在 `golden_regress.cjs` 里（默认
`avgMAE<=1.5`、`avgPSNR>=34`、`worstMAE<=3.0`）：

| 皮肤 | avgMAE | avgPSNR | worstMAE |
|---|---:|---:|---:|
| black | 0.945 | 36.04 | 1.338 |
| orange | 0.852 | 37.18 | 1.166 |
| calico | 0.773 | 37.44 | 1.163 |
| golden | 0.861 | 38.02 | 1.231 |
| panda | 0.874 | 36.73 | 1.330 |
| maodie | 0.853 | 37.18 | 1.159 |
| dog | 0.885 | 36.70 | 1.255 |
| pug | 0.849 | 36.92 | 1.209 |
| dachshund | 1.133 | 34.67 | 1.814 |
| retriever | 0.773 | 37.33 | 1.067 |
| hamster | 0.864 | 36.48 | 2.117 |
| rabbit | 0.923 | 35.20 | 1.485 |

## 数据流

```
Resources/cat.js + calico.js + golden.js + native/skins.cjs ─┐
Resources/animals.js (VM, 上游金毛) ────────────────────────┤
rig/skins.json (12 款皮肤的 key/title/rig/coat/animal) ─────┤
                                                            ▼
                                      tools/export_animals.cjs
                                           │              │
                                           ▼              ▼
                         rig/animals_gen.h        rig/port-manifest.json
                         (AnimalSpec + SkinDef)   (钩子指纹/家族/状态清单)
                                           │
                                           ▼
                         rig/rig_animals.h + rig/animal_hooks.h
                         (按 family 取适配器、判断 skin 是否可原生渲染)
```

- `rig/skins.json` 是皮肤清单的唯一来源；`Windows/native/bake.cjs` 和老烘焙
  流程也读取它，避免两处硬编码皮肤顺序。
- `animals_gen.h` 里的 `SkinDef` 已经包含 `AnimalSpec` 全部尺寸/骨架/体块/
  毛色字段和 `jsHooks` 掩码（与 `HookBit` 一致），新动物不需要手抄数值。
- `port-manifest.json` 记录每只动物每个 JS 钩子函数源码的 SHA1 指纹，以及
  按“核心钩子签名”（不含可选的 `lumps`）合并出的家族。毛色变体/同族犬种自动
  归到同一个家族，不需要重复写适配器。

### 钩子家族匹配规则

`tools/known_hooks.json` 把当前已知的 JS 钩子指纹签名映射到 C++ 家族名、
`cppStatus` 与 `cppSupports`。当上游更新导致某个钩子函数源码变化时：

- 导出器会给出 `unmapped_xxx` / `--check` 失败；
- 此时看 `port-manifest.json` 里该动物的 `hooks` 哈希，判断是已有家族的小改动
  还是新家族；
- 移植/更新对应适配器后，把新的签名加进 `known_hooks.json` 并把
  `cppStatus` 改为 `implemented`，再把实际实现的位写进 `cppSupports`。

这样能明确知道“上游改了哪个钩子、影响哪些皮肤”，而不是靠手工比对。

## 家族级 AnimalHooks

接口在 `rig/animal_hooks.h`（声明在 `rig/rig_engine.h`），一个家族只实现一次：

| JS 钩子 | C++ 成员 | 说明 |
|---|---|---|
| `pose` | `pose(Pose&, const AnimalSpec&)` | 骨架求解前改姿态（如仓鼠/兔子比例、犬类耳朵） |
| `ears` | `ears(side, earPose, hi, spec, out)` | 返回 true 时用 `HookEar` 列表替换标准耳形循环 |
| `skull` | `skull(pose, spec, out)` | 返回 true 时按组添加头骨/额头凸包；标准头骨已由 `spec.skull` 生成 |
| `lumps` | `lumps(sk, pose, spec, out)` | 身体附加椭圆体（如兔子尾巴） |
| `paint` | `paint(engine, sink, pose, hi)` | 毛色绘制（渐变/像素图案/贴花） |
| `faceUnder` | `faceUnder(engine, sink, pose, F, hi)` | 标准眼睛之前的脸部贴花 |
| `face` | `face(engine, sink, pose, F, hi)` | 标准眼睛之后、嘴巴之前的自定义脸 |

`supports()` 返回该适配器真正实现的位掩码；`rig_animals.h::hooksForSkin`
要求 `skin.jsHooks` 的每一位都被适配器覆盖，否则该皮肤不会被视为可原生渲染。
标准条纹/白袜等基础绘制已由公共绘制管线处理，不再需要单独拒绝。

### 适配器模板（以 dog/pug/dachshund 共用的 `dog_exact.h` 为例）

```cpp
struct CanineHooks final : AnimalHooks {
    const char* family() const override { return "canine"; }
    uint32_t supports() const override {
        return HK_EARS | HK_SKULL | HK_PAINT | HK_POSE;
    }
    void pose(Pose& p, const AnimalSpec& s) const override { /* ... */ }
    bool ears(int side, const Pose::Ear& e, bool hi, const AnimalSpec& s,
              std::vector<HookEar>& out) const override { /* ... */ }
    // skull / paint 同理
};
```

实现后在 `animal_hooks.h` 的 `allFamilySlots()` 里把 `"canine"` 槽位的
`hooks` 指向单例、`provides` 填实际位掩码；`tools/known_hooks.json` 的
`canine` 条目改为 `cppStatus: "implemented"` 并填 `cppSupports`。

## 当前落地状态（2026-12-29）

| 家族 | 皮肤 | 需要的钩子位 | 状态 |
|---|---|---|---|
| `standard` | black, orange | 无 | 内置标准管线；含橘猫标准条纹，full golden 通过 |
| `calico` | calico | paint | 精确移植（3D 表面像素图案），full golden 通过 |
| `golden_shaded` | golden | paint | 精确移植（线性/径向渐变毛色），full golden 通过 |
| `panda` | panda | face/ears/skull/paint | 精确移植（像素涂层 + 贴花脸 + 耳朵/额头凸包 + stylePose） |
| `maodie` | maodie | face/ears/paint | 精确移植（像素涂层 + 贴花脸 + 折叠耳 + stylePose） |
| `canine` | dog, pug, dachshund | ears/skull/paint/pose | 共享精确犬类模块（垂耳、口鼻凸包、毛色块、姿态曲线逐钩子对齐） |
| `canine_upstream` | retriever | ears/skull/paint/pose/lumps | 上游金毛精确模块（含尾簇/鬃毛 lumps 与姿态曲线） |
| `hamster` | hamster | face/ears/skull/paint/pose | 精确移植（驼背姿态、圆耳、腮囊凸包、脸颊/鼻子贴花、奶油肚皮） |
| `rabbit` | rabbit | face/ears/skull/lumps/paint/pose | 精确移植（长耳、尾球、门牙/粉鼻贴花、浅色胸腹、动作曲线） |

说明：12 款皮肤现在全部由 `rig_test --list-skins` 标记为 `renderable=1`，并通过
全量 108 样本 golden 回归（逐钩子/动作曲线与 JS 真值对齐）。桌面程序 `Windows/native/main.cpp`
现已默认使用该 C++ 实时矢量渲染器（`graphics.h` 调用 `rig_renderer.h` + `rig_engine.h`），
发行包不内嵌预烘焙帧；低占用模式按需把帧写入 `%LOCALAPPDATA%\CatCursor\frame-cache` 复用。
`rig_test` 与 `golden_regress.cjs` 继续用于验证视觉一致性和新动物移植。
`golden_regress.cjs --artifacts <dir>` 会同时写出 `<sample>.truth.png`，便于人工核对差异。

## 给后续开发者的提示

- `AnimalSpec` 已经覆盖 `dim`、`body`、`head/headPull`、`earMelt`、`earLoose`、
  `bubble`、`eyes/mouth`、`scale` 以及所有毛色字段（含 `hasPupil`、`hasStripe`、
  `socks`、`ear/tan/cream/pink/light/nose/tongue/back/tip/spin0/spin1`）；
  新增字段时同步改 `AnimalSpec`/`ColorSpec` 和导出器的 `emitSpec`。
- 物种差异姿态优先放进对应家族的 `pose` 钩子；只有动作曲线本身不同才把曲线
  加到 `pose_clips.h` 并在 `makePose` 中按 `styleCoat` 分派。
- 上游更新 JS 动物数据时，先跑 `export_animals.cjs --check`，再按家族回归，
  不要手工抄写数值。
- 桌面程序已接入实时渲染；修改渲染器或动物数据后请重跑对应皮肤的 golden
  回归与 `rig_test`，再运行 `Windows\native\measure.ps1` 确认性能没有明显退化。
  新增或更新皮肤后还需检查 `Windows/native/clips.h` 的皮肤顺序与 `skins.json`
  一致、`graphics.h` 中的 `styleName` 映射完整。
