# CatCursor Rust v0.8.0 · 多线程烘焙 / Parallel Baking

同步 upstream v1.8.1 / v1.8.2，固定 `c85768424807b92f77076855cda4f920c4a88ca2`。Rust 版本为 **0.8.0**。

## 中文更新

- 自适应最多 6 个低优先级独立渲染 worker，动态领帧、顺序有界写盘，完成校验后原子提交；支持取消、切换目标、已完成缓存复用。
- Direct2D 软件渲染、逐帧重置画布、灰兔折耳状态移入姿态，保证同一帧不依赖渲染历史。
- 稳定休息清理旧缓存并收紧至 8 MiB / 128 项，唤醒恢复；保留烘焙 16 MiB 预算及工作线程资源释放。
- 保留原 v0.7 的 15 款动物、紧密跟随、新休息动作、系统明暗毛玻璃、设置滚动修复、更新提醒和旧设置兼容。新版缓存独立，首次新尺寸/皮肤/DPI 重新生成一次，旧 v7 不覆盖或删除。

### 实测性能（Windows Server 四逻辑核、生产默认三 worker、size78 / scale .39）

| 动物 | v0.7 → v0.8 首次烘焙 | 完成后 v0.8 60秒私有内存均值 |
|---|---:|---:|
| 黑猫 5192 帧 | 18.83 → **9.33 s** | 14.56 MiB |
| 蓝灰英长 5520 帧 | 42.10 → **20.14 s** | 13.63 MiB |
| 熊喵喵 1698 帧 | 14.63 → **7.35 s** | 15.59 MiB |
| 耄耋 1698 帧 | 14.69 → **7.31 s** | 16.73 MiB |

约 1.99–2.09 倍实际进程提速；独立强制 4 worker 测试最高 2.46 倍，16/19 样本达绝对耗时目标。维护者实际体验报告首次烘焙从约 2–3 分钟改善到十几秒，未记录完整皮肤、尺寸、DPI 及精确计时。独立深睡 A/B 私有内存 15.91→9.10 MiB，首帧唤醒 12.61 ms。

### 验证与已知边界
- [严格新上游像素](https://github.com/snowmanwa/CatCursor-Windows-rust/actions/runs/52711813489) 3,630/3,630 命令、原始 BGRA、生产裁剪 SHA 一致，灰兔两档各 1698 完整帧正逆序一致。
- [多线程矩阵](https://github.com/snowmanwa/CatCursor-Windows-rust/actions/runs/52711813645) 19/19，232,308 条逐帧解码记录、完整缓存 SHA 一致；10 次切换、取消、失败恢复、旧缓存保存及复用通过。最初两个前台脚本失败是 QA 路径识别错误，[修正后黑猫/长毛](https://github.com/snowmanwa/CatCursor-Windows-rust/actions/runs/52712625057) 与 [熊喵喵/耄耋](https://github.com/snowmanwa/CatCursor-Windows-rust/actions/runs/52712879697) 4/4 通过。
- [最终应用](https://github.com/snowmanwa/CatCursor-Windows-rust/actions/runs/52711813612) 103/103 单测、168 滚动重绘检查零差异。实际活动 59.90 FPS。
- 多线程会增加烘焙期间瞬时 CPU 与内存。四款实际前台冷峰值最高 81 MiB，强制六线程模块峰值约 123 MiB；四款完成后均值低于25 MiB，但部分强制六线程累计模块稳态样本超过25 MiB。部分实时 CPU 测量上升，不宣称全面 CPU 非回退。实体 20 分钟内存、混合 DPI、真实声卡测试仍待补测。

## English

v0.8 introduces adaptive parallel local baking with up to six independent low-priority render contexts, ordered bounded staging and atomic complete-pack publication. It follows upstream v1.8.2's software Direct2D, fresh per-frame canvas and deterministic rabbit ear pose, and v1.8.1's deep-rest cache lifecycle. All previous 15 pets, acrylic settings and scroll fixes remain. Old v7 caches are preserved; v8 rebuilds each new target once.

Same-host actual app cold baking was about twice as fast (black 18.83→9.33 s, longhair 42.10→20.14 s, panda 14.63→7.35 s, maodie 14.69→7.31 s). Four 60s steady private-memory means were below 25 MiB. The owner observed about ten-plus seconds on real Windows, down from 2–3 minutes, with exact test conditions uninstrumented. All 3,630 strict new-upstream samples, 232,308 multi-worker decoded records, 19/19 matrix jobs, 103 units and 168 scroll checkpoints passed. Cold peak and CPU tradeoffs are documented above; long physical acceptance remains pending.

## Downloads & credits

Windows x64 standalone EXE and portable ZIP contain the identical tested application binary. Verify using SHA256SUMS.txt and the build manifest. Exit old app first. Thanks to [libook/CatCursor-Windows](https://github.com/libook/CatCursor-Windows), [ICLiuLi/CatCursor4Win](https://github.com/ICLiuLi/CatCursor4Win), and all contributors (MIT). Independent Rust port.
