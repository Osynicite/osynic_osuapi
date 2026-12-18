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
  A Rust client for the osu! API v1 and v2, with native (<code>reqwest</code>) and WebAssembly (<code>gloo-net</code>) transports.
</p>

<p align="center">
  <a href="README.md">中文</a> · <a href="README_EN.md">English</a> · <a href="wasm/README_EN.md">WASM bindings</a> · <a href="CONTRIBUTING.md">Contributing</a> · <a href="AGENTS.md">Agent guide</a>
</p>

<hr />

## Contents

- [Overview](#overview)
- [Support matrix](#support-matrix)
- [Install](#install)
- [Rust usage](#rust-usage)
- [WASM usage](#wasm-usage)
- [Feature flags](#feature-flags)
- [Development and verification](#development-and-verification)
- [Known limitations](#known-limitations)
- [License and acknowledgements](#license-and-acknowledgements)

## Overview

`osynic_osuapi` is a client library for the osu! API:

- typed request parameter builders and response models for API v1 and v2;
- the same interface traits implemented by two transports: `reqwest` (native, feature
  `not-wasm`) and `gloo-net` (browser/WASM, feature `wasm`);
- optional `tsify`-generated TypeScript types and `wasm-bindgen` wrapper classes
  (`feature = "export"`) for JavaScript consumers.

This is a community project, not an official osu! product. The osu! API is not frozen: its
response models change over time, so a response that used to deserialize may start failing
until the model is updated. Bug reports with the endpoint and a redacted response are welcome.

## Support matrix

| Target | Cargo feature set | Transport | Verified by CI |
| --- | --- | --- | --- |
| Native (Rust 1.85.0+) | default: `v1`, `v2`, `not-wasm` | `reqwest` + rustls | `cargo fmt`, strict Clippy, `cargo test` (all features and default features), MSRV 1.85.0 check/test |
| Browser / WASM (Rust side) | `default-features = false`, `v1`, `v2`, `wasm`, `export` | `gloo-net` | `cargo check` for `wasm32-unknown-unknown` on the `wasm` crate and the library feature set |
| Models / query builders only | `default-features = false`, `v1`, `v2` | none | builds; pure helper unit tests |

The WASM test job compiles the code; it does not run a browser integration test against the
live osu! API. Native doctests and unit tests are offline.

### API coverage (implemented modules)

| Area | Rust interface modules | Notes |
| --- | --- | --- |
| API v1 | `v1::interface::{beatmap, user, multiplayer, replay, scores}` | Legacy API: beatmaps, user, best/recent scores, match, scores, replay |
| OAuth | `v2::interface::oauth` | authorization code, client credentials, refresh, revoke |
| Beatmaps / Beatmapsets | `v2::interface::{beatmaps, beatmapsets}` | packs, lookup, scores, attributes, search, beatmapset, download |
| Changelog | `v2::interface::changelog` | build, listing, lookup |
| Chat / Comments / Forum | `v2::interface::{chat, comments, forum}` | chat and forum need the corresponding OAuth scopes |
| Events / Matches / Multiplayer / News | `v2::interface::{events, matches, multiplayer, news}` | cursor pagination via `cursor_string` |
| Notifications / Friends | `v2::interface::{notifications, friends}` | authorization code tokens need the relevant scopes |
| Rankings / Scores / Users / Wiki | `v2::interface::{ranking, scores, users, wiki}` | typed response models |

Some endpoints require OAuth scopes or privileged accounts and were therefore only type-checked,
not exercised against the live service. The method-level source of truth is the interface
traits under `src/v2/interface/` (and their `Reqwest*` / `Gloo*` implementations).

## Install

```toml
[dependencies]
osynic_osuapi = "0.1.11"
tokio = { version = "1", features = ["macros", "rt-multi-thread"] }
```

For WASM, disable default features and enable the `wasm` transport (the `export` feature adds
the JavaScript wrapper classes and TypeScript types):

```toml
[dependencies]
osynic_osuapi = { version = "0.1.11", default-features = false, features = ["v1", "v2", "wasm", "export"] }
```

The npm package `@osynicite/osynic-osuapi` is built from the nested `wasm/` crate. See
[WASM usage](#wasm-usage) and the [WASM README](wasm/README_EN.md).

## Rust usage

Create a `.env` file in your project root (do not commit it):

```env
CLIENT_ID="your_client_id"
CLIENT_SECRET="your_client_secret"
API_KEY="your_v1_api_key"
```

### V2: client credentials and a user lookup

```rust,no_run
// Same flow as examples/peppy.rs.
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

    // Store the token in the client; it is reused by the following call.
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

### V1: look up a beatmap by hash

```rust,no_run
// Same flow as examples/gb.rs.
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

More examples live in `examples/` (one per endpoint area). They read credentials from
environment variables and print only summaries. Never paste a real `.env`, access token, or a
response containing private data into an issue.

## WASM usage

Build the package from this repository first:

```bash
cd wasm
wasm-pack build --release --target bundler --out-dir pkg --scope osynicite
```

The generated package is named `@osynicite/osynic-osuapi` and lands in `wasm/pkg`.
JavaScript/TypeScript wrappers take the `OToken` returned by OAuth (or built from a stored
token) and expose the API methods directly on the client object:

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

A browser cannot call `https://osu.ppy.sh` directly because of CORS; pass the base URL of a
CORS proxy that forwards to osu! (`setProxyUrl` / the Rust `set_proxy_url` method). The
client constructor argument, method names and TypeScript types above match the generated
`wasm/pkg/osynic_osuapi.d.ts`; see [wasm/README_EN.md](wasm/README_EN.md) for the V1 example
and the authorization-code flow. The example application under `wasm/examples/` consumes the
locally built `wasm/pkg` through `file:../pkg` and can be built with `npm ci && npm run build`
after the `wasm-pack` command above.

## Feature flags

| Feature | Enables | Notes |
| --- | --- | --- |
| `v1` | API v1 modules | default |
| `v2` | API v2 modules | default |
| `not-wasm` | `tokio`, `reqwest` based clients | default; use on native targets |
| `wasm` | `gloo-net` based clients | browser/WASM transport |
| `export` | `tsify` derives and `wasm-bindgen` wrapper module | requires `v1`, `v2`, `wasm` |

Enable exactly one transport for a given build (`not-wasm` or `wasm`). Enabling both compiles
(the CI "all features" job does that), but is not a meaningful runtime configuration.

## Development and verification

```bash
cargo fmt --all -- --check
cargo clippy --all-targets --all-features --locked -- -D warnings
cargo test --all-features --locked
cargo test --doc --all-features --locked

# MSRV (rust-version = "1.85.0")
cargo +1.85.0 test --all-features --locked

# WASM target (install the target once: rustup target add wasm32-unknown-unknown)
cargo check --manifest-path wasm/Cargo.toml --locked --target wasm32-unknown-unknown
cargo check --no-default-features --features "v1,v2,wasm,export" --locked --target wasm32-unknown-unknown
```

Unit tests for query/form builders live next to the code; offline model fixtures are in
`tests/`. Tests never read `.env`, never contact the network, and never use real profile data.
See [CONTRIBUTING.md](CONTRIBUTING.md) for the full workflow and
[AGENTS.md](AGENTS.md) for the invariants an automated contributor must preserve.

## Known limitations

- **No automatic token management.** `OToken::expires_in` is not compared against a clock;
  refresh or re-authenticate yourself and call `set_o_token` / `set_api_key` as needed.
- **No retries, rate limiting, or configurable timeouts.** The underlying HTTP client uses
  its defaults.
- **No live integration test suite.** Tests cover pure wire-format and builder logic; some
  endpoints (especially privileged chat/forum/notification ones) are only type-checked.
- **API drift.** New or renamed response fields can cause deserialization errors; models
  reflect the documented response shapes known when they were written.
- **CORS proxy required for browser WASM.** `set_proxy_url` prepends a URL prefix to every
  osu! request.
- **WASM `download` does not return file bytes.** On the gloo transport `download` performs
  the request and status check but discards the body; the native transport writes
  `<beatmapset_id>.osz` in the current working directory.
- **`Scope::Delegrate`** is the Rust and TypeScript variant name for the `delegate` OAuth
  scope; the spelling is kept for compatibility and serializes/formats as `delegate`.
- **No performance claims.** There are no benchmarks in the repository; the `reqwest` and
  `gloo-net` transports are thin wrappers around their respective clients.

## License and acknowledgements

Licensed under the [MIT License](LICENSE).

The interface design and some type choices were inspired by
[rosu-v2](https://crates.io/crates/rosu-v2); its MIT license text is kept in
[licenses/LICENSE-rosu-v2](licenses/LICENSE-rosu-v2).
