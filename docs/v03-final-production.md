# v0.3 最终源码生产复验

- 精确数学修复源代码：qa/v0.3-realtime-source @ 2abcee236d0c7fb35fc33716f3590174b2231ef1；[严验 run 52556128856](https://github.com/snowmanwa/CatCursor-Windows-rust/actions/runs/52556128856)，四个 job 162610922732 / 162610922777 / 162610922348 / 162610923021：1516/1516 命令 + BGRA + crop 三项完全相同。完整逐样本 SHA [CSV](windows-msvc-1516-final.csv)。
- 最终当前源码生产复验 bad6f1b1c2c924353ec0ca9a5ee3feb32f4d1d80：[run 52556933075 job 162613756719](https://github.com/snowmanwa/CatCursor-Windows-rust/actions/runs/52556933075/job/162613756719)，所有步骤成功，其中 DPI 540/540、黑猫烘焙1698/1698。兔子历史依赖15/15，独立列为已知限制。数据：[DPI](windows-final-source-dpi-540.csv) · [缓存](windows-final-source-cache-1698.csv) · [兔子历史依赖](windows-final-source-cache-rabbit.csv) · [性能](windows-final-source-performance.json)。
- Win32 真实分层窗口/桌面合成：[run 52555720840 job 162609508031](https://github.com/snowmanwa/CatCursor-Windows-rust/actions/runs/52555720840/job/162609508031)；180矩阵、240次实际ULW、完整 BGRA / HWND 记录同 SHA。真实监视器为96 DPI；其它DPI是参数测试，不是实体屏幕切换。
- 同一 Windows Server 2025 主机性能（非实体 Win11）：

|指标|v0.1混合版|v0.3当前MSVC源码|
|---|---:|---:|
|实时fps|58.4135|58.7041|
|p95实时帧间隔(ms)|17.3392|17.3181|
|p99(ms)|17.3911|17.3878|
|实时最大间隔(ms)|61.6365|17.6075|
|实时峰值RSS(MiB)|30.184|29.148|
|休眠平均RSS(MiB)|17.561|19.848|
|休眠窗口整机CPU|0.0%|0.0%|
|烘焙fps|57.8170|58.2233|
|烘焙p95(ms)|17.3595|17.3186|

测试范围限制：真实 Win11、音效触发行为、兔子任意前驱缓存，以及全部 19,672×DPI×尺寸 Windows 像素矩阵未声称通过。公开预览版由相同生产源文件独立构建，[打包 run 52557403860 job 162615392370](https://github.com/snowmanwa/CatCursor-Windows-rust/actions/runs/52557403860/job/162615392370)。打包 EXE 3,875,840 字节 SHA-256 7e4214c62686fbe25d0eb1454da928195c799f05b34693c0569f9bc54c206e60；性能作业独立编译的 EXE SHA 35b67c9b6b11becbb30f12c859c7d48aadb1081e6f3b7c67b3d961c9e83ae2a3。两者源文件一致，但独立构建产物不声称二进制相同。ZIP 2,776,347 bytes SHA-256 02079952fcd6575c8e98e97cdb494a99c6e3885bdc3adab4cac9380adcfb0c1f。

预览图来自上述逐像素通过的实际 Windows 原始 BGRA 文件：12皮肤坐姿 frame9，实际 API scale=1 / opacity 100%；合成白底只用于展示。原始 .bgra 没有重采样，样本 ZIP 分片已完整导出。
