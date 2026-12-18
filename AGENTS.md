# AGENTS.md

本文件面向在该仓库中工作的编码 Agent 和自动维护工具。开始修改前先读完本文件；
面向人的贡献流程见 [CONTRIBUTING.md](CONTRIBUTING.md)。

## 项目概览

- `src/v1/`、`src/v2/`：interface trait、请求/响应模型与两套传输实现。
- `src/v2/client/query.rs`：native 与 WASM 共用的纯函数查询参数构建器。
- `src/v2/client/oauth_request.rs`：共享的 OAuth 表单负载与脱敏 `Debug` 实现。
- `src/v2/client/request/`：native（`reqwest` + `tokio`）客户端，特性 `not-wasm`（默认）。
- `src/v2/client/gloo/`：WASM（`gloo-net`）客户端，特性 `wasm`。
- `src/wasm.rs`：`wasm-bindgen` 包装类与 TS 类型，特性 `export`。
- `wasm/`：同一 Cargo workspace 的 cdylib 成员（`publish = false`），供 wasm-pack 构建 npm
  包；版本继承 `[workspace.package]`，整个 workspace 共用根 `Cargo.lock`。
- `wasm/examples/`：Vue 3 + Vite 示例，通过 `file:../pkg` 依赖本地构建的 `wasm/pkg`。
- `examples/`：native 示例，从环境变量读取凭据。
- `tests/`：离线集成测试与合成夹具。
- `src/main.rs`：只读原生命令行工具 `osynic-osuapi-cli`；`tests/cli.rs` 用真实子进程测试它的
  契约。`clap` 只在 `[target.'cfg(not(target_arch = "wasm32"))'.dependencies]`，bin 设
  `required-features = ["not-wasm"]`，不得进入 wasm32 依赖图。

## 必须遵守的不变量

1. **两种传输只有一份 wire 契约。** 参数名、数组编码、ruleset 名与 JSON body 放在
   `src/v2/client/query.rs`（或 model builder），native 与 gloo 共用；同一调用两边生成不同
   请求即 bug。新增参数要加纯函数测试。
2. **OAuth 负载必须经过 `TokenRequest`。** 两个传输都是 `application/x-www-form-urlencoded`，
   不是 JSON；scope 用空格分隔；`Debug` 必须脱敏 `client_secret`、`code`、`refresh_token`；
   不要在任何地方打印 token 或 token 请求。
3. **wire 值：** `Mode` 的 serde 名与 `to_ruleset()` 是 `osu`、`taiko`、`mania`、`fruits`；
   `RankingType`、`ScoreType` 的 serde 名小写；`Scope::to_string()` / `to_param()` / `as_str()`
   返回 OAuth scope 字符串；`Scope::Delegrate` 是历史变体拼写，必须格式化/序列化为 `delegate`。
4. **可选请求字段省略，不发 `null`。** `None` 表示不发送参数或 JSON 字段；缺 secret/token
   不得 `unwrap_or_default()`。`from_bytes` 若存在也必须完整消费输入并拒绝截断/尾随。
5. **不吞 HTTP 错误。** `check_res` 只把成功状态当成功，错误保留响应；请求构建代码不加
   `unwrap`/`expect`。
6. **公共 API 兼容。** 没有 Issue 明确允许不得改 trait 或 wrapper 方法签名；wire 级行为变化
   写入 `CHANGELOG.md`。
7. **不提交私人数据或生成物。** `.env`、API key、OAuth token、`dump/`、`~`、真实 osu! 数据和
   响应转储不进 Git；`target/`、`wasm/pkg/`、`wasm/examples/node_modules/`、`dist/`、
   `*.tsbuildinfo` 不提交。`wasm/examples/package-lock.json` 要提交并与 `package.json` 同步。
8. **文档按统一规范。** README/AGENTS/CONTRIBUTING/CHANGELOG/Issue/PR 模板为中文、纯 Markdown、
   无装饰性 emoji/HTML 居中；README 中英文同序镜像。`README_EN.md` 的 Rust 示例必须是
   `rust,no_run` 且能编译（它通过 `#![doc = include_str!]` 成为 crate 文档）。
9. **CLI 契约。** `--json` 时 stdout 只能是单个合法 JSON 值，提示/错误写 stderr；退出码
   0 成功、1 请求/输入错误、2 clap 用法错误。凭据只从 `ACCESS_TOKEN` / `API_KEY` 环境变量读取，
   不打印 token、不把 token 放 argv；`--from-json` 与 live 路径共用同一套摘要渲染；
   `--limit 0` 表示窗口内全部，越界 `--offset` 不得 panic；`interactive` 只在 stdin/stdout 都是
   TTY 时运行，其他带参调用从不提问。库的请求路径不得 `println!` 到 stdout（用 stderr 日志或
   不打印），否则会破坏 CLI 的 JSON 契约。

## 常用命令

```bash
cargo fmt --all -- --check
cargo clippy --all-targets --all-features --locked -- -D warnings
cargo test --all-features --locked
cargo test --locked
cargo test --doc --all-features --locked
cargo +1.85.0 test --all-features --locked
cargo check --manifest-path wasm/Cargo.toml --locked --target wasm32-unknown-unknown
cargo check --no-default-features --features "v1,v2,wasm,export" --locked --target wasm32-unknown-unknown
cargo test --locked --test cli
node --test scripts/release-tools.test.mjs
```

- `--locked` 必须保留；依赖变化时重建根 `Cargo.lock`（workspace 共用，不要再创建 `wasm/Cargo.lock`）。
- `#[allow(clippy::too_many_arguments)]` 只允许在 `src/wasm.rs` 的 `get_ranking` JS ABI 边界，
  并写明原因；不要在 CI 加全局 allow。
- Windows 没有可用 C 工具链时，`reqwest` 的 `aws-lc-sys` 会编译失败，这是环境问题；用 WSL/Linux
  或安装可用的 MSVC 工具链。
- WASM 从源码构建：`cd wasm && wasm-pack build --release --target bundler --out-dir pkg --scope osynicite`，
  再在 `wasm/examples` 运行 `npm ci && npm run build`。
- wasm 依赖图检查：`cargo tree --target wasm32-unknown-unknown -p osynic-osuapi` 的输出中不能
  出现 `clap`。安装验证用临时 `--root`：`cargo install --path . --locked --bin osynic-osuapi-cli --root <temp-root>`。

## 测试策略

- 查询/OAuth 单元测试与代码放在一起；`tests/serde_contract.rs` 是合成模型夹具，覆盖缺失/null
  可选字段与错误 JSON 的负向用例。
- 不读 `.env`、不访问 osu.ppy.sh、不依赖当前日期、不依赖真实用户名或响应；真实数据只用于本地
  只读冒烟，不能提交。
- 修 wire bug 时先写能失败的纯函数断言，再改实现；README_EN 的 Rust 示例保持 `no_run`（本地
  `.env` 曾让执行型 doctest 访问真实 API）。
- 新开启 `--all-targets` 时会检查 `examples/`；示例里的 `let_unit_value`、`int_plus_one` 等要
  修根因。
- CLI 由 `tests/cli.rs` 的真实子进程断言；成功路径用合成 JSON + `--from-json`，不依赖网络或
  真实凭据。覆盖 help/version、每条命令的 JSON 与人类输出、`None` → `null`、`limit 0` /
  `offset` 越界、模式别名、退出码与 stdout/stderr 分流、非 TTY 的 no-args/interactive 快速失败。

## 工作方式

- 先检查 `git status`；不要覆盖用户未提交的改动；只 stage 本任务文件。
- 一个逻辑改动一个提交（Conventional Commits），提交/PR 写 `Refs: #N` / `Fixes #N`。
- 提交前运行 `git diff --check`、完整质量命令与 `cargo test --doc`；推送后确认 CI 结果。
- CI 运行 fmt、严格 Clippy、all-features/default-features 测试、MSRV 1.85.0 与 wasm32 检查；
  “success”之外还要确认 annotations 为 0。
- 文档以实际 API 和可复现命令为准；不要加入未经测量的性能数字、绝对兼容性声明或失效链接。
- 不要手改 `wasm/pkg/` 等生成物，通过 wasm-pack 重新生成。
- 版本发布只能走人工确认的 [发布流程](RELEASING.md)：先合并版本 PR，再由维护者在 GitHub
  Actions 手动指定版本并批准 `release` environment；不要在本地手动 `cargo publish` /
  `npm publish` 绕过审核、Tag 与可恢复性检查。`scripts/trigger-release.mjs` 默认 dry-run，
  只有显式 `--live` 才请求真实发布，且不会自动批准 environment。
