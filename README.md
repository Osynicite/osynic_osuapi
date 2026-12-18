<!-- markdownlint-disable MD033 MD041 MD045 MD026 -->
<p align="center" dir="auto">
    <img width="128" height="128" src="https://s2.loli.net/2025/03/10/GSsjOcHqdtBkyu9.png" alt="OsynicOsuapi logo"/>
</p>

<h1 align="center">OsynicOsuapi</h1>

<p align="center">
  <a href="https://www.rust-lang.org/"><img src="https://img.shields.io/badge/Rust-1.85%2B-blue" alt="Rust 1.85+"/></a>
  <a href="https://crates.io/crates/osynic_osuapi"><img src="https://img.shields.io/crates/v/osynic_osuapi" alt="crates.io"/></a>
  <a href="https://docs.rs/osynic_osuapi"><img src="https://img.shields.io/docsrs/osynic_osuapi" alt="docs.rs"/></a>
  <a href="https://www.npmjs.com/package/@osynicite/osynic-osuapi"><img src="https://img.shields.io/npm/v/@osynicite/osynic-osuapi" alt="npm"/></a>
  <a href="https://github.com/Osynicite/osynic_osuapi/blob/master/LICENSE"><img src="https://img.shields.io/badge/License-MIT-green.svg" alt="MIT license"/></a>
</p>

<p align="center">
  面向 osu! API v1 / v2 的 Rust 客户端，提供 native（<code>reqwest</code>）与 WebAssembly（<code>gloo-net</code>）两种传输实现。
</p>

<p align="center">
  <a href="README.md">中文</a> · <a href="README_EN.md">English</a> · <a href="wasm/README.md">WASM 绑定</a> · <a href="CONTRIBUTING.md">贡献指南</a> · <a href="AGENTS.md">Agent 指引</a>
</p>

<hr />

## 目录

- [概述](#概述)
- [支持矩阵](#支持矩阵)
- [安装](#安装)
- [Rust 用法](#rust-用法)
- [WASM 用法](#wasm-用法)
- [特性开关](#特性开关)
- [开发与验证](#开发与验证)
- [已知限制](#已知限制)
- [协议与致谢](#协议与致谢)

## 概述

`osynic_osuapi` 是 osu! API 的 Rust 客户端库：

- 为 API v1 和 v2 提供类型化的请求参数构建器与响应模型；
- 同一组接口 trait 有两套传输实现：`reqwest`（native，特性 `not-wasm`）与
  `gloo-net`（浏览器/WASM，特性 `wasm`）；
- 可选的 `tsify` TypeScript 类型与 `wasm-bindgen` 包装类（特性 `export`），供 JavaScript 使用。

这是社区项目，不是 osu! 官方产品。osu! API 并非冻结不变：响应结构可能调整，
原本能反序列化的响应可能在某次更新后失败，需要同步更新模型。欢迎附上端点与脱敏响应提交 Issue。

## 支持矩阵

| 目标 | Cargo 特性 | 传输 | CI 验证方式 |
| --- | --- | --- | --- |
| Native（Rust 1.85.0+） | 默认：`v1`、`v2`、`not-wasm` | `reqwest` + rustls | `cargo fmt`、严格 Clippy、`cargo test`（all-features 与默认特性）、MSRV 1.85.0 check/test |
| 浏览器 / WASM（Rust 侧） | `default-features = false`，`v1`、`v2`、`wasm`、`export` | `gloo-net` | 在 `wasm32-unknown-unknown` 上对 `wasm` crate 与库特性组合执行 `cargo check` |
| 仅模型 / 查询参数构建 | `default-features = false`，`v1`、`v2` | 无 | 可编译；纯函数单元测试 |

WASM 作业只做编译验证，不在浏览器里对真实 osu! API 跑集成测试；native 单元测试与 doctest 均离线。

### 已实现的 API 模块

| 领域 | Rust interface 模块 | 备注 |
| --- | --- | --- |
| API v1 | `v1::interface::{beatmap, user, multiplayer, replay, scores}` | 旧版 API：谱面、用户、best/recent 成绩、比赛、成绩、回放 |
| OAuth | `v2::interface::oauth` | authorization code、client credentials、refresh、revoke |
| Beatmaps / Beatmapsets | `v2::interface::{beatmaps, beatmapsets}` | packs、lookup、scores、attributes、search、beatmapset、download |
| Changelog | `v2::interface::changelog` | build、listing、lookup |
| Chat / Comments / Forum | `v2::interface::{chat, comments, forum}` | chat 与 forum 需要对应的 OAuth scope |
| Events / Matches / Multiplayer / News | `v2::interface::{events, matches, multiplayer, news}` | 使用 `cursor_string` 翻页 |
| Notifications / Friends | `v2::interface::{notifications, friends}` | 需要授权的 token 与对应 scope |
| Rankings / Scores / Users / Wiki | `v2::interface::{ranking, scores, users, wiki}` | 类型化响应模型 |

部分端点需要 OAuth scope 或特定账号权限，因此只做了类型检查，没有对线上服务实际调用。
方法级的事实来源是 `src/v2/interface/` 下的 interface trait 及其 `Reqwest*` / `Gloo*` 实现。

## 安装

```toml
[dependencies]
osynic_osuapi = "0.1.11"
tokio = { version = "1", features = ["macros", "rt-multi-thread"] }
```

WASM 需要关闭默认特性并启用 `wasm` 传输（`export` 会额外生成 JavaScript 包装类与 TypeScript 类型）：

```toml
[dependencies]
osynic_osuapi = { version = "0.1.11", default-features = false, features = ["v1", "v2", "wasm", "export"] }
```

npm 包 `@osynicite/osynic-osuapi` 由仓库内的嵌套 crate `wasm/` 构建，详见
[WASM 用法](#wasm-用法) 与 [wasm/README.md](wasm/README.md)。

## Rust 用法

在项目根目录创建 `.env`（不要提交）：

```env
CLIENT_ID="your_client_id"
CLIENT_SECRET="your_client_secret"
API_KEY="your_v1_api_key"
```

### V2：client credentials 获取 token 并查询用户

```rust,no_run
// 与 examples/peppy.rs 相同的流程
use osynic_osuapi::error::Result;
use osynic_osuapi::v2::client::request::client::OsynicOsuApiV2Client;
use osynic_osuapi::v2::interface::oauth::IOauth;
use osynic_osuapi::v2::interface::users::IUsers;

#[tokio::main]
async fn main() -> Result<()> {
    dotenvy::dotenv().ok();
    let client_id = std::env::var("CLIENT_ID").map_err(|_| "CLIENT_ID is not set")?;
    let client_secret =
        std::env::var("CLIENT_SECRET").map_err(|_| "CLIENT_SECRET is not set")?;

    let client = OsynicOsuApiV2Client::default();

    // token 会写回 client，后续请求直接复用。
    let token = client
        .oauth
        .get_token_without_code(client_id.parse()?, &client_secret)
        .await?;
    println!("token_type={} expires_in={}", token.token_type, token.expires_in);

    let user = client
        .users
        .get_user_by_username("peppy", None, None)
        .await?;
    println!("id={} username={}", user.id, user.username);

    Ok(())
}
```

### V1：按 hash 查询谱面

```rust,no_run
// 与 examples/gb.rs 相同的流程
use osynic_osuapi::error::Result;
use osynic_osuapi::v1::client::request::client::OsynicOsuApiV1Client;
use osynic_osuapi::v1::interface::beatmap::IBeatmap;
use osynic_osuapi::v1::model::beatmap::GetBeatmapsParams;

#[tokio::main]
async fn main() -> Result<()> {
    dotenvy::dotenv().ok();
    let api_key = std::env::var("API_KEY").map_err(|_| "API_KEY is not set")?;
    let client = OsynicOsuApiV1Client::new(api_key);

    let params = GetBeatmapsParams::default()
        .hash("69f77b0dfe67d288c1bf748f91ceb133".to_string());
    let beatmaps = client.beatmap.get_beatmaps(params).await?;
    println!("got {} beatmap(s)", beatmaps.len());

    Ok(())
}
```

更多示例在 `examples/` 下（按端点领域各有一个）。示例从环境变量读取凭据，只打印摘要。
请不要把真实的 `.env`、access token 或带私人数据的响应粘贴到 Issue 中。

## WASM 用法

先在仓库里构建 WASM 包：

```bash
cd wasm
wasm-pack build --release --target bundler --out-dir pkg --scope osynicite
```

生成的包名为 `@osynicite/osynic-osuapi`，位于 `wasm/pkg`。JavaScript/TypeScript 包装类接收
OAuth 返回的 `OToken`（或由本地存储的 token 构造），API 方法直接挂在 client 对象上：

```ts
import { OsynicOsuApiV2GlooClient } from '@osynicite/osynic-osuapi'

const client = new OsynicOsuApiV2GlooClient({
  access_token: 'YOUR_ACCESS_TOKEN',
  expires_in: 3600,
  refresh_token: null,
  token_type: 'Bearer',
})
client.setProxyUrl('https://your-cors-proxy.example/')

const user = await client.getUserByUsername('peppy')
console.log(user.username, user.id)
client.free()
```

浏览器因 CORS 不能直接访问 `https://osu.ppy.sh`，需要通过 `setProxyUrl`（Rust 侧为
`set_proxy_url`）传入一个转发到 osu! 的代理前缀。上面的构造函数参数、方法名与 TypeScript
类型与生成的 `wasm/pkg/osynic_osuapi.d.ts` 一致；V1 示例与 authorization code 流程见
[wasm/README.md](wasm/README.md)。`wasm/examples/` 下的示例应用通过 `file:../pkg` 使用本地
构建的 `wasm/pkg`，执行上面的 `wasm-pack` 命令后即可 `npm ci && npm run build`。

## 特性开关

| 特性 | 作用 | 说明 |
| --- | --- | --- |
| `v1` | API v1 模块 | 默认开启 |
| `v2` | API v2 模块 | 默认开启 |
| `not-wasm` | 基于 `tokio`、`reqwest` 的客户端 | 默认开启；用于 native 目标 |
| `wasm` | 基于 `gloo-net` 的客户端 | 浏览器/WASM 传输 |
| `export` | `tsify` derive 与 `wasm-bindgen` 包装模块 | 需要同时启用 `v1`、`v2`、`wasm` |

同一次构建只应启用一种传输（`not-wasm` 或 `wasm`）。同时启用可以编译（CI 的 all-features
作业就是这样），但不是有意义的运行配置。

## 开发与验证

```bash
cargo fmt --all -- --check
cargo clippy --all-targets --all-features --locked -- -D warnings
cargo test --all-features --locked
cargo test --doc --all-features --locked

# MSRV（rust-version = "1.85.0"）
cargo +1.85.0 test --all-features --locked

# WASM 目标（首次需要 rustup target add wasm32-unknown-unknown）
cargo check --manifest-path wasm/Cargo.toml --locked --target wasm32-unknown-unknown
cargo check --no-default-features --features "v1,v2,wasm,export" --locked --target wasm32-unknown-unknown
```

查询参数/表单构建器的单元测试与代码放在一起；离线模型夹具位于 `tests/`。测试不读取 `.env`、
不访问网络、不使用真实用户数据。完整流程见 [CONTRIBUTING.md](CONTRIBUTING.md)，自动化贡献者
必须保持的不变量见 [AGENTS.md](AGENTS.md)。

## 已知限制

- **不自动管理 token。** `OToken::expires_in` 不会与时钟比较；需要自行 refresh 或重新认证，
  再调用 `set_o_token` / `set_api_key`。
- **没有重试、限流与可配置超时。** 使用底层 HTTP 客户端的默认行为。
- **没有联网集成测试。** 测试覆盖纯 wire-format 与构建器逻辑；部分端点（尤其是需要权限的
  chat / forum / notifications）只做了类型检查。
- **API 漂移。** 新增或改名的响应字段可能导致反序列化失败；模型反映的是编写时所知的文档结构。
- **浏览器 WASM 需要 CORS 代理。** `set_proxy_url` 会给每个 osu! 请求加上前缀。
- **WASM 的 `download` 不返回文件内容。** gloo 传输中 `download` 只发起请求并检查状态，丢弃
  响应体；native 传输会在当前工作目录写入 `<beatmapset_id>.osz`。
- **`Scope::Delegrate`** 是 `delegate` OAuth scope 在 Rust/TypeScript 中的变体名；为了兼容保留
  该拼写，格式化/序列化时输出 `delegate`。
- **没有性能结论。** 仓库没有基准测试；`reqwest` 与 `gloo-net` 传输只是对应客户端的薄封装。

## 协议与致谢

基于 [MIT License](LICENSE) 开源。

接口设计与部分类型选择参考了 [rosu-v2](https://crates.io/crates/rosu-v2)；其 MIT 许可证文本保留在
[licenses/LICENSE-rosu-v2](licenses/LICENSE-rosu-v2)。
