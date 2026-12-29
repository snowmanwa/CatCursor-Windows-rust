# CatCursor v0.3 Windows Direct2D QA · 17 样本证据

## 代码提交与执行信息

- GitHub QA 分支：qa/v0.3-d2d-pixel（独立验证分支，未替换 main / v0.2）。
- 对应提交： https://github.com/snowmanwa/CatCursor-Windows-rust/commit/efd72bab6747627b0c9fe2fb1fb3068d12f9dc62
- Windows CI： https://github.com/snowmanwa/CatCursor-Windows-rust/actions/runs/52551002590/job/162593023624
- 主机：Microsoft Windows Server 2025；原版 C++ vs 纯 Rust Direct2D，输入同一原版绘制指令流；每个输出为 600×600×4 = 1,440,000 字节的预乘 Alpha BGRA。
- 结论：17/17 完全一致；没有用 PNG 截图相似度冒充逐像素一致。此轮是固定画布的后端回放，不等同于生产自适应画布、整个桌面程序、所有 DPI 或输入设备的验收。

## 一、样本清单

| 序号 | 文件 | 角色/内容 | 动作姿态 | 方向（0起） | 帧（0起） | API 比例 |
|---:|---|---|---|---|---|---:|
| 1 | all-op-synthetic.ccg | 合成绘图QA（非动物） | 20类指令、曲线、旋转、奇偶裁剪、渐变、图像 | — | — | 0.39 |
| 2 | coat-0.ccg | 黑猫 | Walk（步行中） | 2/16；45° | 4/24 | 0.39 |
| 3 | coat-1.ccg | 橘猫 | Walk（步行中） | 2/16；45° | 4/24 | 0.39 |
| 4 | coat-10.ccg | 金丝熊 | Walk（步行中） | 2/16；45° | 4/24 | 0.39 |
| 5 | coat-11.ccg | 灰兔 | Walk（步行中） | 2/16；45° | 4/24 | 0.39 |
| 6 | coat-2.ccg | 三花猫 | Walk（步行中） | 2/16；45° | 4/24 | 0.39 |
| 7 | coat-3.ccg | 金渐层 | Walk（步行中） | 2/16；45° | 4/24 | 0.39 |
| 8 | coat-4.ccg | 熊喵喵 | Walk（步行中） | 2/16；45° | 4/24 | 0.39 |
| 9 | coat-5.ccg | 耄耋 | Walk（步行中） | 2/16；45° | 4/24 | 0.39 |
| 10 | coat-6.ccg | 小狗 | Walk（步行中） | 2/16；45° | 4/24 | 0.39 |
| 11 | coat-7.ccg | 巴哥犬 | Walk（步行中） | 2/16；45° | 4/24 | 0.39 |
| 12 | coat-8.ccg | 腊肠犬 | Walk（步行中） | 2/16；45° | 4/24 | 0.39 |
| 13 | coat-9.ccg | 金毛犬 | Walk（步行中） | 2/16；45° | 4/24 | 0.39 |
| 14 | high-meow.ccg | 黑猫 | Meow（叫声/嘴部表情） | 固定 −45° | 16/28 | 1.8 |
| 15 | stretch.ccg | 黑猫 | Stretch（伸展） | 3/16；67.5° | 3/8 | 0.58 |
| 16 | yarn.ccg | 共享毛线球 | 正向滚动 | 固定 | 15/32 | 0.39 |
| 17 | yarnflip.ccg | 共享毛线球 | 反向镜像滚动 | 固定 | 15/32 | 0.39 |

## 二、SHA-256 完整对照表

以下哈希来自实际 Windows CI 原始 BGRA 文件，不是源代码或压缩包哈希。

| 序号 | 样本 | 原版 C++ BGRA SHA-256 | Rust BGRA SHA-256 | 结果 |
|---:|---|---|---|---|
| 1 | all-op-synthetic.ccg | dabf32c6705a8cbd602ca97f49d1813a62f61f85ce180b4e13a7e6f75449f2ac | dabf32c6705a8cbd602ca97f49d1813a62f61f85ce180b4e13a7e6f75449f2ac | 一致 |
| 2 | coat-0.ccg | 027dbbd57c86adfbafcd3bf86189852ead609a229fe7acfda5789eb14704e4f5 | 027dbbd57c86adfbafcd3bf86189852ead609a229fe7acfda5789eb14704e4f5 | 一致 |
| 3 | coat-1.ccg | 40f57880a2d61ff03962f7f649a4fe8e526ced920b752382e7e55796bde972f7 | 40f57880a2d61ff03962f7f649a4fe8e526ced920b752382e7e55796bde972f7 | 一致 |
| 4 | coat-10.ccg | 9f87dcdab5ceae7aae0f9343cd6245d226912c5514a9b7e2383d1456ddb4785d | 9f87dcdab5ceae7aae0f9343cd6245d226912c5514a9b7e2383d1456ddb4785d | 一致 |
| 5 | coat-11.ccg | da11f51139bfde35365fe59cc0e5f46af6e79ace63e6046871b0fbbfcacbccf0 | da11f51139bfde35365fe59cc0e5f46af6e79ace63e6046871b0fbbfcacbccf0 | 一致 |
| 6 | coat-2.ccg | 70a8724638bb4adfa73626c0633f9fe9cb9c590be1d6e3c1dd2ead14c67a177a | 70a8724638bb4adfa73626c0633f9fe9cb9c590be1d6e3c1dd2ead14c67a177a | 一致 |
| 7 | coat-3.ccg | 17eeb42fd9e54094099c5cd0dca812695ec50efe1f19731e8429228c16fc8a50 | 17eeb42fd9e54094099c5cd0dca812695ec50efe1f19731e8429228c16fc8a50 | 一致 |
| 8 | coat-4.ccg | b1c6943c5de99dbb3b280bbd00c086a206c4ed8271c377112e241f7b24618a39 | b1c6943c5de99dbb3b280bbd00c086a206c4ed8271c377112e241f7b24618a39 | 一致 |
| 9 | coat-5.ccg | ac6005c941bd3daa4b5887dbeb72aa406e271b17ec3115da06c59e1e3b63cc50 | ac6005c941bd3daa4b5887dbeb72aa406e271b17ec3115da06c59e1e3b63cc50 | 一致 |
| 10 | coat-6.ccg | 2c6fe3d318d121b9164b4d3b4e7c5975bb4c9884650c4cffed3cc4fd7d775f59 | 2c6fe3d318d121b9164b4d3b4e7c5975bb4c9884650c4cffed3cc4fd7d775f59 | 一致 |
| 11 | coat-7.ccg | a267c99887016a8cced175b57a442357529265c72a88e066e62c755900612e70 | a267c99887016a8cced175b57a442357529265c72a88e066e62c755900612e70 | 一致 |
| 12 | coat-8.ccg | 5d425d53870a7b1d5c6174e004b0635001912202a5204aa22ea2fc546a6c5073 | 5d425d53870a7b1d5c6174e004b0635001912202a5204aa22ea2fc546a6c5073 | 一致 |
| 13 | coat-9.ccg | a8562330c6aad33180b6a37023a6c65046ea32bb041fe157bf0cc493fbe98e87 | a8562330c6aad33180b6a37023a6c65046ea32bb041fe157bf0cc493fbe98e87 | 一致 |
| 14 | high-meow.ccg | 54f8b67b4d573e6abfa6c1781406378272d3d898a79d13a9009bf07fd1a7fdd8 | 54f8b67b4d573e6abfa6c1781406378272d3d898a79d13a9009bf07fd1a7fdd8 | 一致 |
| 15 | stretch.ccg | 66165d67313a48201860f4e7e6daa5e18f5b093069624990490e6e37bc393959 | 66165d67313a48201860f4e7e6daa5e18f5b093069624990490e6e37bc393959 | 一致 |
| 16 | yarn.ccg | aa4aeaf61ec08bd6c32a821d523e139c1e6cd8d92c4a8ccf029e01f0fc6409aa | aa4aeaf61ec08bd6c32a821d523e139c1e6cd8d92c4a8ccf029e01f0fc6409aa | 一致 |
| 17 | yarnflip.ccg | 02ddbb52558a28e9434487f240463d6aa5feacf247453ef26dcabac5290c83db | 02ddbb52558a28e9434487f240463d6aa5feacf247453ef26dcabac5290c83db | 一致 |

## 三、验收边界

- 固定 600×600 画布同一命令流回放：17/17 通过。
- 生产 Rust 实时骨架/动作/SDF/绘制指令：默认尺寸全 19,672 帧，四尺度分层 3,304 帧，原版指令与内嵌像素均逐位相同（独立 Linux C++ 与 Rust 数学对照）。
- Windows 自适应裁剪及真实生产调用路由在另一个 QA 阶段单独验证；未用本表冒充其通过。
