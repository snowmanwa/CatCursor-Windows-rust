# Notices and attribution

CatCursor Windows 原生版及其规范、工具与派生验收真值遵循 MIT 许可证（见 `LICENSE`）。

- 原项目与 Windows 实现来源：[SpaceX-Vision/CatCursor](https://github.com/SpaceX-Vision/CatCursor)（MIT）。
- v1.8.0 的三只新猫（银渐层、三花德文、蓝灰英长）、重做的休息周期、推球四档步态、紧密跟随及相关上游脚本与数据来自 [ICLiuLi/CatCursor4Win](https://github.com/ICLiuLi/CatCursor4Win)（MIT）。
- 金毛模型（上游 `animals.js`）与动物音效素材来自上游 v1.3.0（MIT）。
- 更新包解压使用 [miniz](https://github.com/richgel999/miniz) 的 `tinfl`（MIT，见 `src/third_party/miniz-LICENSE.txt`）。

本规范包内的最小夹具、schema、validator、参考转换器与生成的测试向量/黄金帧为派生/原创测试真值；其来源与上游许可继续适用上述署名。完整 15 款资产的生成验收产物（含 `.ccpack` 与 `.rgba.gz` 黄金帧）不得脱离上游许可单独再分发，且不进入发行 zip；发行包使用根 [`NOTICE.md`](../NOTICE.md) 的完整署名说明。
