# ChasePaw 仓库地址过渡（v1.3.0，计划）

**状态：仅迁移方案与候选改动；没有执行改名，也没有发布 v1.3.0。**  
现有正式发行 v1.2.0 位于 [原发行地址](https://github.com/snowmanwa/CatCursor-Windows-rust/releases)。

## 身份与范围

- 现仓库：`snowmanwa/CatCursor-Windows-rust`；拟迁移名：`snowmanwa/ChasePaw`；不变的 GitHub repository ID 为 `1516715242`。
- 改名之前的实际 API 元数据：该仓库是 [libook/CatCursor-Windows](https://github.com/libook/CatCursor-Windows) 的 fork（父仓库 ID `1514932398`），没有 GitHub Pages。保留 fork 关系和致谢，不 detach，不创建替代仓库。新地址当时未能读取（404），正式改名前需由管理员确认名称可用。
- GitHub [官方改名规则](https://docs.github.com/en/repositories/creating-and-managing-repositories/renaming-a-repository)说明原网页及 git 路径会重定向；不能在同账号再次使用旧名，否则原重定向失效。Pages 和由本仓库托管的 action 是例外；当前没有 Pages，也未发现项目发布可复用 action。
- 维持原 AppId `CatCursor.Rust`、`CatCursorRust.exe`、安装目录、卸载记录、启动项、互斥、设置与缓存路径，以及 `CatCursor-Rust-vVERSION-Windows-ARCH.exe` 旧 EXE 别名。别名与 ChasePaw EXE 必须逐字相同。不改变已发布 tag、历史资产、原始校验和或历史 QA 证据。
- 旧历史固定版发布 workflow 的名称/版本条件不放宽。通用候选打包校验 GitHub.com、实际 repository ID 和两个白名单仓库名；只构建测试候选，不发布。Inno Setup 从实际官方 CI 的同 ID 仓库名生成 Publisher/Updates/Support URL；桥接版旧 URL 有效，未来在新地址构建的 Setup 写入新 URL。旧安装登记的 URL 通过 GitHub 重定向继续使用，不为改名修改用户注册表。

## 切换顺序（每一步通过再继续）

1. 在**旧地址仍有效时**完成 v1.3.0 双地址 updater 与打包验收。保留独立 x64/ARM64 EXE、ZIP、Setup 和两个逐字相同的旧 EXE 别名；继续提供原 `build-manifest.json`、`SHA256SUMS.txt`。冻结候选与原始 SHA，不改主分支或发行物直至获准。
2. 获准发行后，先在旧仓库发布 v1.3.0 正式过渡版。检查真实 `releases/latest`、版本 tag、manifest、每个旧别名和官方下载地址；验证一个已发布旧版可从仍有效的旧地址识别并安装过渡版。旧版解析器的 synthetic 结果不等于真实网络/安装成功。
3. 通知用户先升级 v1.3.0；未升级的早期固定旧路径更新器在改名后可能拒绝重定向或新地址返回的元数据，不能保证无人值守跨越。仍提供 [原发行页](https://github.com/snowmanwa/CatCursor-Windows-rust/releases)（改名后依赖 GitHub 重定向）和手动下载指引。不得复用旧名建镜像或 fork。
4. 确认过渡版与旧客户端升级已验证，且管理员确认新名可用，才在原仓库 Settings 中重命名。**不要创建新仓库或重建旧仓库。** 这一步未在候选 QA 中执行。
5. 改名后分别检查旧、新仓库 API 及稳定 ID，确认 ID `1516715242`、canonical 名称 `snowmanwa/ChasePaw`、fork 父仓库保持一致；旧网页与下载路径可重定向，两个名称不能被误认为两个不同仓库。逐项核对过渡 release/tag/资产 SHA 与改名前证据；运行 v1.3 updater 的真实新地址检查和官方资产下载。若任何一步失败，停止后续自动更新或发行，先报告问题，不扩大 URL 白名单，不重建旧名。
6. 只有确认新地址已生效且 ID 一致后，把当前 README 的发行、校验文件及 About 链接换为新 canonical URL，更新贡献者 git remote，例如 `git remote set-url origin https://github.com/snowmanwa/ChasePaw.git`。保留历史文档的原链接与证据；第三方原作品许可、作者致谢和官网链接不变。

## 对外信息草稿（改名后才采用）

GitHub About：**ChasePaw（原 CatCursor Rust）｜Rust + Win32 原生 Windows 桌宠：15 款动物、17 款可选猫系指针，x64 / ARM64。独立社区移植。**  
主页建议指向改名后已有效的 `https://github.com/snowmanwa/ChasePaw/releases/latest`。在地址切换完成前不修改已有下载页面链接，不宣称新版已发布。

## 本地可复验的打包路径

- `python -B -m unittest discover -s qa/release -p 'test_candidate.py' -v`：检查同 ID 的两个官方名称、拒绝其他 ID/域名/名称、两个 synthetic 发行 envelope 仅 URL 不同而实际候选字节/旧别名/manifest/checksum 一致。
- `qa/release/repo_identity.py` 从实际 GitHub Actions 的 `GITHUB_SERVER_URL`、`GITHUB_REPOSITORY_ID` 与 `GITHUB_REPOSITORY` 校验官方身份。[GitHub 默认变量参考](https://docs.github.com/en/actions/reference/workflows-and-actions/variables)。
- `assemble.py --verify --out ... --source ... --fixture ... --fixture-repository snowmanwa/CatCursor-Windows-rust`：旧 parser 固定旧 metadata；可显式选择 `snowmanwa/ChasePaw` 生成新地址 **synthetic** fixture。它不是实际 GitHub 网络响应，更不是实际改名证据。
- `installer/Test-PublisherRepository.ps1`：只在独立进程模拟两名同 ID、本地默认旧名与拒绝错误配置。实际官方 Setup 构建单独使用真实 Actions 环境，不可伪造环境变量当作正式发布证据。

## English

**Planned transition, not an announcement that the repository has been renamed or v1.3 released.** The present official location is [snowmanwa/CatCursor-Windows-rust](https://github.com/snowmanwa/CatCursor-Windows-rust/releases). After a verified bridge release at the original location, rename that very repository (ID `1516715242`, an existing fork of `libook/CatCursor-Windows`) to `snowmanwa/ChasePaw`. Never recreate the former name. Existing GitHub web and Git endpoints normally redirect, but a pre-bridge updater with an old-name-only policy cannot be guaranteed to traverse the rename automatically: update to the bridge first or manually download later from the redirected official release page.

Keep the installed identity, old EXE aliases, all existing release assets/SHAs, settings/cache, upstream attribution and recovery guarantees. The official CI uses actual GitHub.com repository ID and an explicit two-name allowlist. The bridge installer still writes the working old URL when compiled before rename; future official Setup builds at the renamed location write the canonical new URL. Synthetic release envelopes are useful for parser tests, but do not constitute real network, rename or upgrade proof.

Before a rename, verify the real old-location bridge release and old-client upgrade; afterwards verify both API/web paths, immutable ID, canonical name, unchanged parent and exact manifest/assets before further releases. Update current README/About links and contributor remotes only after the new address is verified. The legacy fixed-version release workflows and historical evidence stay untouched.
