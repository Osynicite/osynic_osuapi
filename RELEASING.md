# Releasing

本项目把一次发布定义为：**一个明确指定的稳定版本号，同时进入 crates.io 的
`osynic_osuapi` 与 npm 的 `@osynicite/osynic-osuapi`，并在同一个提交上创建
`vX.Y.Z` Tag 与 GitHub Release。**

自动化的目标不是取消人工控制，而是把人工控制集中到两个清晰的动作：

1. 维护者通过 PR 确定“要发布哪个版本”；
2. 维护者在 GitHub Actions 手动指定该版本，并在 `release` environment 中批准发布。

**任何推送、合并、打 Tag 或普通 CI 都不会直接触发 crates.io / npm 发布。**
真实发布工作流只有 `workflow_dispatch` 一个入口。

## 一次发布如何运作

```text
版本 PR（Cargo.toml version + CHANGELOG + Cargo.lock）→ CI → 人工合并到 master
                                      │
                                      ▼
维护者手动运行 “Publish release” workflow：version=0.1.12, dry_run=true
                                      │
                                      ▼
preflight：SemVer / 版本一致 / CHANGELOG / 注册表状态 / fmt / clippy / test /
           crate 打包 dry-run / wasm-pack 构建 / npm 包元数据检查
                                      │
                                      ▼
维护者再次手动运行：version=0.1.12, dry_run=false
                                      │
                                      ▼
publish job 进入 `release` environment → **必须由配置的 Reviewer 批准**
                                      │
                    ┌─────────────────┴─────────────────┐
                    ▼                                   ▼
   rust-lang/crates-io-auth-action(OIDC)        wasm-pack build
   cargo publish --locked -p osynic_osuapi       npm publish --provenance --access public
                    └─────────────────┬─────────────────┘
                                      ▼
finalize：确认两个 registry 都存在 → 创建 vX.Y.Z Tag → 用 CHANGELOG 创建 GitHub Release
```

### 人工闸门

- `Publish release` 的 `version` 是**必填**的精确版本号，必须已经写入 workspace 的
  `Cargo.toml` 与 `CHANGELOG.md`；preflight 不一致会直接失败。
- `publish` job 使用受保护的 GitHub Environment `release`。该 environment 必须配置
  **Required reviewers**，并限制为仅允许从 `master` 部署。没有 Reviewer 批准，OIDC
  token 不会被请求，也不会执行 `cargo publish` / `npm publish`。
- `dry_run` 默认为 `true`：只做校验、打包 dry-run 和 WASM 构建，不等待发布审批，也不写入
  registry、不创建 Tag 或 GitHub Release。真实发布必须由人显式设为 `false` 并批准环境。
- 只有 `master` 上的 workflow_dispatch 能通过预检。

### 为什么没有自动 Release PR / 推送即发布

版本由维护者显式指定，而不是由提交历史或 Release PR 自动推导，因此不会在合并普通
功能 PR 后意外发布。没有长期 `CARGO_REGISTRY_TOKEN` / `NPM_TOKEN`；两个发布 job 都用
GitHub Actions OIDC 与短期凭证。`wasm/` 是同一 Cargo workspace 的成员，`publish = false`，
其版本通过 `[workspace.package]` 与根 crate 同步，但只作为 npm 包的构建来源。

## 首次/管理员配置

以下设置无法由代码仓库本身代替，需要仓库管理员在 GitHub、crates.io 与 npm 各确认一次：

1. **GitHub Environment `release`（仓库已配置）**
   - 当前已配置：Required reviewers 为 `@Islatri`，Deployment branches 自定义策略仅允许
     `master`。可在 Settings → Environments → `release` 查看或增减 Reviewer。
   - 不要在这里填写 registry Token；本工作流不需要。
2. **crates.io Trusted Publishing**
   - 打开 <https://crates.io/crates/osynic_osuapi/settings>，添加 GitHub Actions Trusted Publisher。
   - Repository owner/name：`Osynicite` / `osynic_osuapi`。
   - Workflow filename：`publish.yml`。
   - Environment：`release`（如果设置项可留空，必须与工作流里实际 environment 一致）。
   - 权限至少允许发布该 crate。`osynic_osuapi` 的 `0.1.11` 已发布过，所以无需首次手动发布。
3. **npm Trusted Publishing**
   - 在 <https://www.npmjs.com/package/@osynicite/osynic-osuapi/access> 配置 Trusted Publisher：
     GitHub Actions、仓库 `Osynicite/osynic_osuapi`、workflow `publish.yml`、environment `release`。
   - **Allowed actions 必须勾选 `Allow npm publish`**（允许直接 `npm publish`）。npm 在
     2026-09 之后创建的 Trusted Publisher 默认可能只允许 staged publishing；不勾选时
     `npm publish` 会失败并返回 `403 OIDC permission denied for this action`，即使
     repository、workflow 和 environment 都填对了。
   - provenance 校验要求生成的 `package.json` 的 `repository.url` 使用仓库的规范大小写
     `https://github.com/Osynicite/osynic_osuapi`；小写 owner 会触发
     `422 ... Failed to validate repository information`。工作流会在 wasm-pack 构建后运行
     `scripts/normalize-npm-package.mjs` 归一化该字段，源码里的 Cargo repository 也应保持规范大小写。
   - 保持 2FA/维护者权限在 npm 侧受控。npm CLI 需要支持 Trusted Publishing；工作流使用
     Node.js 24，发布时会自动生成 provenance。
4. **清理旧凭证（迁移完成后）**
   - 不再需要 `NPM_TOKEN`、`CARGO_REGISTRY_TOKEN` 或旧的手动发布 Token；删除对应
     GitHub Secrets，并在 crates.io/npm 撤销不再使用的长期 Token。
   - 常规发布不需要 `RELEASE_TAG_TOKEN`。只有在恢复**旧发布提交且其 workflow 文件与
     master 不一致**时才可能需要它（见失败恢复第 6 点）：创建仅限本仓库的 fine-grained
     PAT，权限为 Contents: Read and write、Workflows: Read and write，保存为环境 secret
     `RELEASE_TAG_TOKEN`。没有它时也可由维护者在原始发布提交手动创建 Tag 后重跑 finalize。
5. **基线 Tag**
   - 仓库已回填 `v0.1.11` 到当时发布 `0.1.11` 的提交 `1f088ca`。之后所有正式发布均由工作流创建
     `vX.Y.Z`，必须以该 Tag 为发布提交的准确来源。

> 没有配置 `release` environment 的 Required reviewers 之前，请只运行 `dry_run=true`；
> 否则 OIDC 仍会工作，但不会有人工审批这一道闸门。

## 准备一个版本

1. 从最新的 `master` 新建分支，例如 `release/v0.1.12`。
2. 在根 `Cargo.toml` 的 `[workspace.package]` 修改唯一版本号；`wasm/Cargo.toml` 通过
   `version.workspace = true` 自动继承，不要在两处手改。
3. 将 `CHANGELOG.md` 的待发布内容改成带日期的精确版本标题，例如
   `## [0.1.12] - 2026-12-19`。发布前检查会提取该标题到下一个 `##` 之间的内容作为
   GitHub Release notes，标题不存在或正文为空会失败。
4. 更新 README 安装示例中的版本号（如果使用固定版本）。
5. 运行并提交锁文件变化：

   ```bash
   cargo check --workspace --all-features
   cargo check --workspace --all-features --locked
   node --test scripts/release-tools.test.mjs
   node scripts/verify-release.mjs 0.1.12
   ```

6. 提交版本变更（例如 `chore(release): v0.1.12`），创建 PR，等待 CI 通过后由人合并到
   `master`。不要在这一步运行发布命令。

只需要维护一个版本源；不要再创建 `wasm/Cargo.lock`，也不要把版本写回 `wasm/Cargo.toml`。

## 试跑（不发布）

### 推荐：使用手动触发脚本

在干净、位于 `master` 且已与 `origin/master` 同步的仓库中运行：

```bash
# 默认只 dry-run：校验、测试、打包检查与 WASM 构建；不会写入 registry / Tag / Release
node scripts/trigger-release.mjs 0.1.12

# 真实发布请求：必须显式加 --live；仍会停在 release environment 等待 Reviewer 批准
node scripts/trigger-release.mjs 0.1.12 --live

# 可选：提交后等待 workflow 结束（真实发布时可能长时间等待人工审批）
node scripts/trigger-release.mjs 0.1.12 --live --watch
```

脚本行为：

- 要求当前分支为 `master`、工作区干净、与 `origin/master` 同步；
- 先调用 `verify-release.mjs` 验证指定版本与 Cargo / CHANGELOG 一致；
- **默认 `dry_run=true`**；只有显式 `--live` 才发送 `dry_run=false`；
- 只是调用 `gh workflow run publish.yml --ref master ...` 并打印 run URL；
- **不会自动批准 `release` environment**。真实发布必须由 Reviewer 在 GitHub 中人工 Approve。
- 需要已登录且有 workflow 权限的 `gh`，或通过 `GH_TOKEN` 提供当前进程凭据；脚本不会读取/打印 Token。

### 等价的手动方式

在 GitHub Actions 页面选择 **Publish release** → **Run workflow**：

- Branch：`master`
- version：`0.1.12`
- dry_run：保持勾选（`true`）

不使用脚本时，等价 CLI：

```bash
gh workflow run publish.yml --repo Osynicite/osynic_osuapi --ref master \
  -f version=0.1.12 -f dry_run=true
gh run list --repo Osynicite/osynic_osuapi --workflow publish.yml --limit 5
```

预期：`Validate release candidate` 成功；`Publish crate and npm package` 与
`Tag and create GitHub Release` **不运行**（被 `dry_run` 条件跳过）。这一步会运行
格式、Clippy、全 workspace 测试、WASM 目标检查、`cargo publish --dry-run`、构建 npm 包并
检查包内容，但不会请求发布审批。

## 正式发布

确认试跑成功、Cargo/CHANGELOG 版本与预期一致后，再手动触发同一 workflow，**取消勾选
dry_run**（`false`）：

```bash
gh workflow run publish.yml --repo Osynicite/osynic_osuapi --ref master \
  -f version=0.1.12 -f dry_run=false
```

随后：

1. `preflight` 必须成功；失败则不会进入 publish。
2. `Publish crate and npm package` 会停在 `release` environment 等待批准。
3. **指定的 Reviewer 必须在 GitHub Actions / Environments 中人工 Approve**。只有批准后
   才会执行 OIDC 认证、`cargo publish` 和 `npm publish`。
4. `Tag and create GitHub Release` 在两个 registry 都确认收到该版本后创建/核对 `vX.Y.Z`
   Tag 和 GitHub Release。没有批准，不得通过修改 workflow、直接本地 publish 或绕过环境
   规则来发布。

### 发布后检查

```bash
cargo info osynic_osuapi@0.1.12
npm view @osynicite/osynic-osuapi@0.1.12 version dist.integrity dist.attestations
gh release view v0.1.12 --repo Osynicite/osynic_osuapi
git ls-remote --tags origin refs/tags/v0.1.12
```

并查看 GitHub Actions 最新一次运行：`preflight`、`publish`、`finalize` 都成功，没有
未解释的注解或失败。

## 失败恢复与幂等

发布可能在中途失败（例如 crate 已成功而 npm 暂时失败）。**不要**手工再 publish，也不要
删除或重打 Tag 来“修复”。处理方式：

1. 修复外部原因（registry 故障、npm 配置错误等）并确认所需提交仍是目标版本所在提交；
   如果日志是 `403 OIDC permission denied for this action`，先检查 npm Trusted Publisher
   的 workflow/environment 是否与 `publish.yml` / `release` 完全一致，再确认 Allowed
   actions 中已勾选 `Allow npm publish`。
   如果日志是 `422 ... Error verifying sigstore provenance bundle: Failed to validate
   repository information`，比较报错中 package.json 的 `repository.url` 与 provenance 的
   仓库 URL（尤其是 owner 大小写）；运行 `scripts/normalize-npm-package.mjs` 并核对
   Cargo workspace 的 repository 字段后重跑，同样不要重发已成功的 crate。
2. 从 `master` 重新手动触发同一个 `Publish release` workflow，version 仍填同一个，`dry_run=false`；
   如果要恢复的是较早的发布提交（例如失败后 `master` 又合入了纯文档 PR），在干净且已同步的
   `master` 上使用 `--commit <发布时的完整 40 位提交 SHA>`：

   ```bash
   node scripts/trigger-release.mjs 0.1.12 --live --commit <full-40-char-release-commit>
   ```

   或给 `gh workflow run` 加 `-f release_commit=<sha>`。该提交必须是 `master` 的祖先；workflow
   会 checkout 该提交，重新按它的 Cargo / CHANGELOG 预检，并让 Tag 指向**原始发布提交**，
   不会把部分完成的版本错标到后来的提交上。
3. `preflight`/`publish` 中的 `scripts/release-status.mjs` 会查询两个 registry：
   - 已存在的 channel 会被跳过，不会重复发布；
   - 只对缺失的 channel 执行发布；
   - 两个都已存在但 Tag/Release 缺失时，可以再次运行，由 `finalize` 补齐 Tag/Release；
4. 如果 `vX.Y.Z` Tag 已存在，但它指向的不是本次发布提交，或者 Tag 存在而 registry 缺包，
   `release-status.mjs` 会失败并拒绝继续，交由维护者人工核对，不会自动移动 Tag。
5. npm 在发布成功后可能返回 “Your package is being processed and may take a few minutes
   to become available”；此时 npm registry 短暂仍为 404。finalize 会每 10 秒查询一次、最多
   等待约 5 分钟，直到两个 registry 都能查到该版本才创建 Tag/Release；不要因为短暂 404
   就重发 npm 或手工打 Tag。若等待超时，等 npm 可见后从原始 `release_commit` 再跑一次，
   publish job 会跳过两端已有版本，finalize 完成收尾。
6. finalize 通过 GitHub Git Data API 创建 annotated Tag object 与 ref（避免 runner 无 Git
   committer identity 的问题）。但默认 `GITHUB_TOKEN` 是 GitHub App token，**仍然不能获得
   独立的 `workflows` 权限**：当 Tag 目标提交的 `.github/workflows/*` 与默认分支最新提交
   不一致时，git push 会报 `refusing to allow a GitHub App to create or update workflow ...
   without workflows permission`，API 创建 ref 会报 `Resource not accessible by integration
   (HTTP 403)`。常规发布从 master 当前提交打 Tag 时 workflow 文件一致，用默认
   `GITHUB_TOKEN` 即可；恢复旧发布提交时，二选一：
   - 在 `release` environment（或仓库 secrets）配置可选的 `RELEASE_TAG_TOKEN`（fine-grained
     PAT：本仓库 Contents: RW + Workflows: RW）；工作流优先使用它，没有则回退 GITHUB_TOKEN；
   - 或由有 workflows 权限的维护者在原始发布提交创建 annotated Tag（不得移动已有 Tag），
     然后从原始 `release_commit` 重跑 workflow；finalize 会核对已有 Tag 的目标并继续创建
     GitHub Release。不要临时改 workflow 绕过权限或把 Tag 打到别的提交。

`concurrency` 使用相同 version 的组且 `cancel-in-progress: false`，避免两个发布任务同时
写 registry。若版本号已经正式发布过，请准备一个新版本，不要试图覆盖 registry 中已有的
不可变版本。

## 本地辅助命令

```bash
# 只读查询 crates.io / npm / 远端 Tag 是否已有该版本并输出状态
node scripts/release-status.mjs 0.1.12

# 校验 workspace 与 CHANGELOG 版本，并可选校验生成的 npm package
node scripts/verify-release.mjs 0.1.12 --npm-package wasm/pkg/package.json

# 提取 CHANGELOG 中该版本的正文；可写入文件
node scripts/release-notes.mjs 0.1.12
```

工具仅允许稳定 SemVer（`X.Y.Z`，不含预发布后缀）作为本次自动化流水线的发布版本。要发布
预发布版本，应先扩展脚本、npm dist-tag 策略与审批/回滚方案，而不是临时绕过检查。
