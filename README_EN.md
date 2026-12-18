# Osynic Osuapi

[![CI](https://github.com/Osynicite/osynic_osuapi/actions/workflows/ci.yml/badge.svg)](https://github.com/Osynicite/osynic_osuapi/actions/workflows/ci.yml)
[![crates.io](https://img.shields.io/crates/v/osynic_osuapi)](https://crates.io/crates/osynic_osuapi)
[![docs.rs](https://img.shields.io/docsrs/osynic_osuapi)](https://docs.rs/osynic_osuapi)
[![npm](https://img.shields.io/npm/v/@osynicite/osynic-osuapi)](https://www.npmjs.com/package/@osynicite/osynic-osuapi)
[![MIT License](https://img.shields.io/badge/license-MIT-green.svg)](LICENSE)

English · [中文](README.md)

`osynic_osuapi` is a Rust client for the osu! API v1 and v2, with native (`reqwest`) and
WebAssembly (`gloo-net`) transports. It is a community project, not an official osu! product.

## Supported scope

| Capability | Rust | WebAssembly | Notes |
| --- | --- | --- | --- |
| API v1 | Supported | Supported | beatmaps, user, best/recent scores, match, scores, replay |
| API v2 | Supported | Supported | oauth, beatmaps, beatmapsets, changelog, chat, comments, events, forum, matches, multiplayer, news, notifications, rankings, scores, users, wiki, friends |
| OAuth | Token / refresh / revoke | Token / refresh / revoke | The token endpoint uses form-urlencoded; prefer exchanging tokens on a server for browser apps |
| Browser WASM | Not applicable | Supported | Needs a CORS proxy prefix; CI only compiles and type-checks for wasm32 |
| Command-line tool (read-only) | Supported (native) | Not applicable | `osynic-osuapi-cli`; the published 0.1.12 does not include it yet, see "Command line tool" |

Rust 1.85.0 or newer is required (edition 2024). CI runs fmt, strict Clippy and
all-features/default-features tests on stable and 1.85.0, and checks that the wasm32 target
compiles; there are no live integration tests. Some endpoints need OAuth scopes or higher
account privileges and have not been called against the live service. Response models follow
the official shapes known when they were written and may need updates when the API changes.

## Installation

```toml
[dependencies]
osynic_osuapi = "0.1.12"
tokio = { version = "1", features = ["macros", "rt-multi-thread"] }
```

The default features are `v1`, `v2`, `not-wasm`. For a WASM build, disable default features and
enable `v1`, `v2`, `wasm`; JavaScript wrapper classes additionally need `export`.

## Rust quick start

Read credentials from the environment (locally you can use `.env` with `dotenvy`):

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

    // The token is stored in the client and reused by later calls.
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

Runnable examples live in `examples/` (such as `peppy.rs` and `gb.rs`); they read credentials
from environment variables and print only summaries. Never commit a real `.env`, access token,
or response with private data, and do not paste them into an Issue.

## Command line tool

The repository ships a read-only native CLI, `osynic-osuapi-cli`. The published 0.1.12 crate
on crates.io does **not** include this binary yet; until a release that contains it, install
from source:

```bash
cargo install --path . --locked --bin osynic-osuapi-cli
osynic-osuapi-cli --help
```

Only after such a release can you use
`cargo install osynic_osuapi --locked --bin osynic-osuapi-cli`. Credentials are read from
environment variables, never from command-line arguments: the API v2 `user` and `beatmap`
commands use `ACCESS_TOKEN`, and the API v1 `user-best` and `user-recent` commands use
`API_KEY`.

```bash
export ACCESS_TOKEN=...        # never commit or log this
osynic-osuapi-cli --json user peppy
osynic-osuapi-cli --json beatmap 75
export API_KEY=...
osynic-osuapi-cli --json user-best peppy --mode osu --limit 5 --offset 0
osynic-osuapi-cli user-recent peppy --mode taiko --limit 20
```

- With `--json`, stdout contains exactly one JSON value and notices/errors go to stderr.
  Exit codes: 0 success, 1 request/input error, 2 usage error.
- `user-best` / `user-recent` default to `--limit 20`; `0` means every entry in the API window
  (the v1 limits are 100 and 50). `--offset` is applied locally; past the end it returns an
  empty `items` array and clamps `offset` to `total`. `total` is the size of the fetched
  window, not a claim about the server-side total.
- `--mode` accepts `osu` (alias `standard`), `taiko`, `catch` (alias `fruits`) and `mania`.
- Every command accepts `--from-json FILE`: a saved API response is deserialized with the
  library's models and rendered through the same summary code without network access.
- Running with no arguments in a terminal, or using `osynic-osuapi-cli interactive`, starts a
  guided menu; both require a TTY, non-TTY calls fail immediately and `--json interactive` is
  rejected. Commands with arguments never prompt.
- The CLI performs read-only queries. A `null` value in `--json` means the API did not provide
  that optional field.

## WebAssembly quick start

The npm package is `@osynicite/osynic-osuapi`. The generated package currently targets bundlers
such as Vite:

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

Browsers cannot call `https://osu.ppy.sh` directly because of CORS; pass a proxy prefix that
forwards to osu! via `setProxyUrl`. See the [WASM documentation](wasm/README_EN.md) for the
exported bindings, OAuth token flows and building from source.

## Usage conventions

- Query parameters follow the official API documentation: `legacy_only`, `cursor_string`,
  `ids[]`, `includes[]`, `message_formats[]`, and so on. The native and WASM clients share one
  set of pure-function builders.
- Non-success HTTP statuses return an error that keeps the response; `check_res` does not accept
  4xx/5xx.
- The OAuth token is stored inside the client. `expires_in` is not compared against a clock and
  is not refreshed automatically. The library provides no retries, rate limiting or configurable
  timeouts; handle those at the call site when needed.
- In WASM, `download` only checks the request status and discards the body; in native builds it
  writes `<beatmapset_id>.osz` into the current working directory.
- `Scope::Delegrate` is a compatibility-preserving variant name; it formats/serializes as
  `delegate`.
- Uncovered boundaries: there are no live API integration tests; models may drift as the osu!
  API changes; some endpoints that require privileges are only type-checked.

## Development

```bash
cargo fmt --all -- --check
cargo clippy --all-targets --all-features --locked -- -D warnings
cargo test --all-features --locked
cargo test --doc --all-features --locked
cargo +1.85.0 test --all-features --locked
cargo check --manifest-path wasm/Cargo.toml --locked --target wasm32-unknown-unknown
cargo check --no-default-features --features "v1,v2,wasm,export" --locked --target wasm32-unknown-unknown
```

- Contribution workflow: [CONTRIBUTING.md](CONTRIBUTING.md)
- Coding-agent guide: [AGENTS.md](AGENTS.md)
- Release process: [RELEASING.md](RELEASING.md)
- Release notes: [CHANGELOG.md](CHANGELOG.md)
- WASM bindings: [wasm/README_EN.md](wasm/README_EN.md)
- Rust API docs: [docs.rs/osynic_osuapi](https://docs.rs/osynic_osuapi)

## Credits and license

The interface design and some type choices were inspired by
[rosu-v2](https://crates.io/crates/rosu-v2); its MIT license text is kept in
[licenses/LICENSE-rosu-v2](licenses/LICENSE-rosu-v2).

This project is licensed under the [MIT License](LICENSE).
