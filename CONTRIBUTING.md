# Contributing to Osynic Osuapi

感谢你愿意改进这个项目。本文覆盖开发环境、质量门禁和提交要求；使用编码 Agent 时也请先读
[AGENTS.md](AGENTS.md)。

## 开发环境

- Rust 1.85.0 或更高版本（项目 MSRV 为 1.85.0，edition 2024）。
- 可选：`wasm32-unknown-unknown` target 与 `wasm-pack`，用于构建 WASM。
- 可选：Node.js 与 npm，用于运行 `wasm/examples/` 示例。

```bash
git clone https://github.com/Osynicite/osynic_osuapi.git
cd osynic_osuapi
git switch -c fix/short-description
```

## 提交前检查

在仓库根目录执行，CI 使用同一组命令：

```bash
cargo fmt --all -- --check
cargo clippy --all-targets --all-features --locked -- -D warnings
cargo test --all-features --locked
cargo test --doc --all-features --locked
```

MSRV 与 WASM 目标（安装工具链/后执行）：

```bash
cargo +1.85.0 test --all-features --locked
cargo check --manifest-path wasm/Cargo.toml --locked --target wasm32-unknown-unknown
cargo check --no-default-features --features "v1,v2,wasm,export" --locked --target wasm32-unknown-unknown
```

如果修改了 `wasm/README*.md`、`src/wasm.rs` 或示例，还应构建 WASM 包并检查生成的类型定义：

```bash
rustup target add wasm32-unknown-unknown
# 仅在未安装时运行：cargo install wasm-pack
cd wasm
wasm-pack build --release --target bundler --out-dir pkg --scope osynicite
cd examples
npm ci
npm run build
```

`wasm/pkg/` 是忽略的生成目录，不要提交其中文件或手工修改 `.d.ts`。

修改 CLI（`src/main.rs`）后，`--all-targets` 的 Clippy/测试会编译它。安装验证使用临时 root，
不要污染本机 Cargo bin 目录：

```bash
cargo test --locked --test cli
cargo install --path . --locked --bin osynic-osuapi-cli --root <temp-root>
<temp-root>/bin/osynic-osuapi-cli --help
```

## 测试与夹具

- 新功能或 bug 修复必须带测试；unit 测试与查询/OAuth 构建器放在一起，离线模型夹具位于 `tests/`。
- 优先使用合成 JSON/参数，不依赖真实 API 响应、网络、当前日期、`.env` 或游戏安装。
- 真实响应可能包含玩家名、成绩、简介等个人信息，**不要**把它作为 Issue 附件、测试夹具或提交内容。
- 报告请求编码/解析问题时，提供最小参数或手写合成 JSON，并说明预期与实际结果。
- README_EN 被 `#![doc = include_str!]` 引入，其中 Rust 示例必须是可编译的 `rust,no_run`；
  不要改回执行型 doctest（本地 `.env` 会让它访问真实 API）。
- 改 wire 行为时覆盖：None 选项省略、多值参数、特殊字符编码、枚举 wire 值、错误状态。
- CLI 测试在 `tests/cli.rs`，用真实子进程和合成 API JSON 夹具（`--from-json`），不依赖网络或
  真实凭据；断言 JSON 的固定 key、退出码以及 stdout/stderr 分流。非 TTY 的 `interactive` 与
  无参数调用必须立即失败，不能等待输入。

## 报告 Issue

使用仓库的 Issue 表单，尽量包含：

1. 复现所用的 crate 版本 / commit、Rust 或浏览器环境；
2. 受影响的端点或模块、请求参数（已脱敏）；
3. 最小输入、复现步骤、预期结果与实际错误信息；
4. 已尝试的排查方式。不要提供 access token、client_secret、`.env` 或真实玩家数据。

安全敏感问题如果涉及凭据处理或未公开的个人数据，请只描述必要信息，避免公开可利用细节。

## Pull Request

- 一个 PR 聚焦一个主题，并在描述中写 `Fixes #<issue>` / `Closes #<issue>`。
- 说明行为变化、兼容性影响以及你执行过的验证命令。
- 涉及请求编码/模型时，确认 native 与 gloo 两侧、测试和文档一起更新。
- 保持现有公共 API 的兼容性；如必须破坏兼容，明确写在 PR 描述和 `CHANGELOG.md` 中。
- 等待 CI 的 `Format, Clippy and Tests`、`MSRV 1.85.0` 和 `WASM (wasm32-unknown-unknown)` 任务
  通过后再合并。

## 代码风格

- 运行 `cargo fmt`；保持 `clippy -D warnings` 通过，不加全局 allow（JS ABI 边界可在函数上窄范围
  允许并说明原因）。
- 查询/表单/JSON body 用共享纯函数构建器，不在 native 与 gloo 各写一份。
- 不在请求构建或不可信输入路径使用 `unwrap`/`expect`；错误返回 `Error`。
- 新增公开类型/函数应有简洁 rustdoc；注释解释原因而非复述代码。
- 不提交性能数字，除非附带可复现的基准方法和环境说明。
- 文档遵循仓库的统一风格：中文、纯 Markdown、无装饰性 emoji/HTML；README 中英文同序同步。

## 发布版本

发布必须由维护者人工指定版本并经过 `release` environment 审批，**普通 PR 合并不会发布**。
版本准备、`workflow_dispatch` 试跑/正式发布、Trusted Publishing 配置与失败恢复步骤见
[RELEASING.md](RELEASING.md)。不要直接在本地执行 `cargo publish` 或 `npm publish`。
修改 `scripts/release-tools.mjs` 或相关脚本后请运行 `node --test scripts/release-tools.test.mjs`。

## License

提交贡献即表示你同意按仓库的 [MIT License](LICENSE) 授权你的贡献。接口设计参考的 `rosu-v2`
许可证文本位于 [licenses/LICENSE-rosu-v2](licenses/LICENSE-rosu-v2)。
