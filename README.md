# Osynic Osuapi

[![CI](https://github.com/Osynicite/osynic_osuapi/actions/workflows/ci.yml/badge.svg)](https://github.com/Osynicite/osynic_osuapi/actions/workflows/ci.yml)
[![crates.io](https://img.shields.io/crates/v/osynic_osuapi)](https://crates.io/crates/osynic_osuapi)
[![docs.rs](https://img.shields.io/docsrs/osynic_osuapi)](https://docs.rs/osynic_osuapi)
[![npm](https://img.shields.io/npm/v/@osynicite/osynic-osuapi)](https://www.npmjs.com/package/@osynicite/osynic-osuapi)
[![MIT License](https://img.shields.io/badge/license-MIT-green.svg)](LICENSE)

[English](README_EN.md) · 中文

`osynic_osuapi` 是一个用于调用 osu! API v1 / v2 的 Rust 客户端，提供 native（`reqwest`）与
WebAssembly（`gloo-net`）两种传输实现。这是社区项目，不是 osu! 官方产品。

## 支持范围

| 能力 | Rust | WebAssembly | 说明 |
| --- | --- | --- | --- |
| API v1 | 支持 | 支持 | beatmaps、user、best/recent 成绩、match、scores、replay |
| API v2 | 支持 | 支持 | oauth、beatmaps、beatmapsets、changelog、chat、comments、events、forum、matches、multiplayer、news、notifications、rankings、scores、users、wiki、friends |
| OAuth | 获取 / 刷新 / 撤销 | 获取 / 刷新 / 撤销 | token 端点使用 form-urlencoded；浏览器场景建议在服务端完成 token 交换 |
| 浏览器 WASM | 不适用 | 支持 | 需要 CORS 代理前缀；CI 只做 wasm32 编译与类型检查 |

要求 Rust 1.85.0 及以上（edition 2024）。CI 在 stable 与 1.85.0 上运行 fmt、严格 Clippy 和
all-features/default-features 测试，并对 wasm32 目标做编译检查；没有联网集成测试。部分端点需要
OAuth scope 或更高的账号权限，未对线上服务实际调用。响应模型遵循编写时已知的官方结构，API 变动
可能需要同步更新模型。

## 安装

```toml
[dependencies]
osynic_osuapi = "0.1.12"
tokio = { version = "1", features = ["macros", "rt-multi-thread"] }
```

默认特性为 `v1`、`v2`、`not-wasm`。WASM 构建需关闭默认特性并启用 `v1`、`v2`、`wasm`；
JavaScript 包装类还需要 `export`。

## Rust 快速开始

从环境变量读取凭据（本地可使用 `.env` + `dotenvy`）：

```rust,no_run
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

可运行示例位于 `examples/`（如 `peppy.rs`、`gb.rs`）；它们从环境变量读取凭据，只打印摘要。
真实的 `.env`、access token 或带私人数据的响应不要提交，也不要粘贴到 Issue 中。

## WebAssembly 快速开始

npm 包名为 `@osynicite/osynic-osuapi`，当前生成的包面向 Vite 等 bundler 目标：

```bash
npm install @osynicite/osynic-osuapi
```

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

浏览器因 CORS 不能直接访问 `https://osu.ppy.sh`，需要通过 `setProxyUrl` 传入转发到 osu! 的代理前缀。
完整绑定、OAuth 获取/刷新与从源码构建见 [WASM 文档](wasm/README.md)。

## 使用约定

- 查询参数以官方 API 文档为准：`legacy_only`、`cursor_string`、`ids[]`、`includes[]`、
  `message_formats[]` 等；native 与 WASM 共用同一套纯函数构建器。
- 非成功 HTTP 状态返回错误，错误中保留响应；`check_res` 不接受 4xx/5xx。
- OAuth token 存放在 client 内部；`expires_in` 不会自动与时钟比较，也不自动刷新。库不提供重试、
  限流或可配置超时；需要时由调用方处理。
- WASM 的 `download` 只检查请求状态并丢弃响应体；native 的 `download` 会在当前工作目录写入
  `<beatmapset_id>.osz`。
- `Scope::Delegrate` 是为兼容保留的变体名，格式化/序列化时输出 `delegate`。
- 未覆盖的边界：没有线上 API 集成测试；模型可能随 osu! API 更新而漂移；部分需要权限的端点只做过
  类型检查。

## 开发

```bash
cargo fmt --all -- --check
cargo clippy --all-targets --all-features --locked -- -D warnings
cargo test --all-features --locked
cargo test --doc --all-features --locked
cargo +1.85.0 test --all-features --locked
cargo check --manifest-path wasm/Cargo.toml --locked --target wasm32-unknown-unknown
cargo check --no-default-features --features "v1,v2,wasm,export" --locked --target wasm32-unknown-unknown
```

- 贡献流程：[CONTRIBUTING.md](CONTRIBUTING.md)
- 编码 Agent 指引：[AGENTS.md](AGENTS.md)
- 发布流程：[RELEASING.md](RELEASING.md)
- 变更记录：[CHANGELOG.md](CHANGELOG.md)
- WASM 绑定：[wasm/README.md](wasm/README.md)
- Rust API：[docs.rs/osynic_osuapi](https://docs.rs/osynic_osuapi)

## 致谢与许可

接口设计与部分类型选择参考了 [rosu-v2](https://crates.io/crates/rosu-v2)；其 MIT 许可证文本保留在
[licenses/LICENSE-rosu-v2](licenses/LICENSE-rosu-v2)。

本项目以 [MIT License](LICENSE) 开源。
