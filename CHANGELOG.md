# Changelog

## [Unreleased]

## [0.1.13] - 2026-12-19

### Fixed

- 移除 native 请求方法中的 `println!` 调试输出（81 处），库调用不再向 stdout 写日志，
  使 CLI 的 `--json` 单值输出契约在 live 路径同样成立。

### Added

- 新增只读原生命令行工具 `osynic-osuapi-cli`（`user`、`beatmap`、`user-best`、`user-recent`、
  `interactive`）：`--json` 单个 JSON stdout、`--from-json` 离线响应、`--mode` / `--limit` /
  `--offset`、退出码 0/1/2、仅 TTY 的交互菜单；`clap` 只在非 wasm32 目标编译。
  0.1.13 起随 crate 发布，可用 `cargo install osynic_osuapi --locked --bin osynic-osuapi-cli` 安装。

## [0.1.12] - 2026-12-19

### Fixed

- 原生（reqwest）V2 客户端查询参数对齐官方 API：`legacy_only`（原 `legacy`）；
  events / matches / multiplayer / news / scores / beatmap packs 使用 `cursor_string`
  （原 `cursor`）；`includes[]`、`message_formats[]`、`ids[]` 改为重复的多值参数（原为逗号拼接）；
  beatmap attributes 在两种传输中都改为 JSON body。
- WASM（gloo-net）V2 客户端：beatmapsets 搜索使用 API 参数名（`q`、`c`、`m` 等）而不是 Rust
  字段名；ruleset 发送 `osu` / `taiko` / `fruits` / `mania`（不是 `Osu` 等）；beatmap 与 user 的
  id 列表改为重复的 `ids[]` 参数。
- OAuth：两种传输的 token refresh 都使用 `application/x-www-form-urlencoded`（native 原用
  JSON），scope 用空格分隔，WASM 表单值做 URL 编码；WASM 在存储的 token 没有 refresh token
  时返回错误；client-credentials 响应若带 `refresh_token` 会保留。
- OAuth：移除 token 请求的调试打印（其中含 `client_secret`、`code`、`refresh_token`），
  `TokenRequest` 的 `Debug` 已脱敏；示例不再打印完整 token。
- 原生与 WASM 共用纯函数查询构建器（`v2::client::query`）与 OAuth 表单负载
  （`v2::client::oauth_request`），避免两种传输再次漂移。
- 清理 `examples/`：删除调试脚本 `e.rs` / `ee.rs`，移除 72 个示例末尾内嵌的真实 API 响应
  转储，并修复示例中的 Clippy 错误。

### Changed

- `changelog` listing / lookup 不再强制 `message_formats=html,markdown`；参数为 `None` 时省略
  该字段，由服务端使用文档默认值（两种格式都返回）。
- 原生 beatmap attributes 请求省略未设置的 body 字段，不再发送 `null`。
- 移除未使用的依赖 `chrono` 与 `urlencoding`，并重建根与 `wasm/` 的 `Cargo.lock`。
- 更新锁定的运行时依赖以关闭 Dependabot 告警：`rustls` 0.23.46、`rustls-webpki` 0.103.17、
  `quinn-proto` 0.11.15、`rand` 0.9.3（含 `aws-lc-rs` / `aws-lc-sys` 的传递更新）。
- CI 现在运行 `cargo test --all-features --locked`、default-features 测试、严格的
  `cargo clippy --all-targets --all-features --locked -- -D warnings`、MSRV 1.85.0 作业与
  wasm32 检查；全局的 `too_many_arguments` 压制改为 JS ABI wrapper 方法上的窄范围 allow。
- 按 `Osynicite/.github` 文档规范与 `osynic_osudb` 的参照风格统一文档：README 改为纯 Markdown
  （无 HTML 居中、装饰性 emoji 与目录），中英文同序；AGENTS/CONTRIBUTING、Issue 表单、PR 模板
  与 CHANGELOG 改为中文同结构。
- 删除不被引用且已过时的架构文档 `plantuml.md`（英文、emoji、“所有端点已实现和测试”等不实声明）。
- 兼容性说明：未修改公共 Rust 方法签名，`OToken` 额外 derive `PartialEq`；`message_formats`
  默认行为与 attributes 的 `null` → 省略是 wire 级行为变化；`Scope::Delegrate` 仍是
  `delegate` scope 的 Rust/TypeScript 变体名。

### Added

- 新增 crates.io + npm 的人工可控 OIDC 发布流水线：单一 Cargo workspace 版本源、
  `publish.yml` 仅 `workflow_dispatch`、`dry_run` 默认 true、受保护 `release`
  environment、crates.io Trusted Publishing 与 npm provenance；提供默认 dry-run 的
  `scripts/trigger-release.mjs` 和发布状态/校验/恢复脚本（见 `RELEASING.md`）。
- 查询构建器与 OAuth 表单编码的离线单元测试；`tests/` 下的 wire-format 合成夹具覆盖 `Mode`、
  `RankingType`、`ScoreType`、`Scope`、`OToken`、difficulty attributes 与 wiki page。
- `AGENTS.md`、`CONTRIBUTING.md`、GitHub Issue 表单与 PR 模板。
- 中英文 README 的支持范围矩阵、特性说明与已知限制；WASM README 使用 `wasm-bindgen` 实际导出
  的方法名。
- `wasm/examples` 依赖本地构建的 `file:../pkg` 包并提交 `package-lock.json`；构建不再引入
  已移除或缺失的 Rollup 插件。

## 0.1.11

- Fix statistics types and add an example.

## 0.1.10

- Update dependencies, WASM configuration and PlantUML documentation.

## 0.1.9

- Fixed Rank struct to have an optional country field.
- Added UserAccountHistory struct and included it in the User struct as an optional field.
- Added Banner struct and included it in the User struct as optional fields.
- Added Badge struct and included it in the User struct as an optional field.

## 0.1.8

- Fixed Group struct to have an optional colour field.

## 0.1.7

- Fixed Team struct to have an optional flag_url field.
