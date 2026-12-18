# Contributing

Thanks for helping maintain `osynic_osuapi`. This document covers the development environment,
the required checks and the rules for test data and security-sensitive changes.

## Environment

- Rust **1.85.0 or newer** (the crate's `rust-version`; edition 2024). CI runs an MSRV job on
  1.85.0 and a stable Clippy/format job.
- `rustfmt` and `clippy` components: `rustup component add rustfmt clippy`.
- For the WASM crate: `rustup target add wasm32-unknown-unknown` and
  [wasm-pack](https://rustwasm.github.io/wasm-pack/) (`cargo install wasm-pack`).
- For the example application: Node.js 22+ and npm (the committed lockfile is the reference).
- On Windows, compiling the native client needs a working MSVC C toolchain (or use WSL/Linux):
  `reqwest`'s rustls backend builds `aws-lc-sys` with `cl`.

## Required commands

```bash
cargo fmt --all -- --check
cargo clippy --all-targets --all-features --locked -- -D warnings
cargo test --all-features --locked
cargo test --locked
cargo test --doc --all-features --locked

# MSRV
cargo +1.85.0 test --all-features --locked

# WASM
cargo check --manifest-path wasm/Cargo.toml --locked --target wasm32-unknown-unknown
cargo check --no-default-features --features "v1,v2,wasm,export" --locked --target wasm32-unknown-unknown
```

WASM package + example (the example needs `wasm/pkg` to exist):

```bash
cd wasm
wasm-pack build --release --target bundler --out-dir pkg --scope osynicite
cd examples
npm ci
npm run build
```

CI runs the same commands in separate jobs (stable, MSRV 1.85.0, wasm32). Do not add a global
`-A` for a lint to make CI pass. If a signature is constrained by the JS ABI, put a narrowly
scoped, commented `#[allow(...)]` on that item.

## Test fixtures and offline policy

- All tests under `tests/` and unit tests must be **offline**. Do not read `.env`, call
  `osu.ppy.sh`, depend on the current date, or require a real account.
- Build synthetic fixtures: fixed strings, explicit `Some`/`None`, the version or enum
  boundaries you are testing, and malformed inputs for negative cases.
- Existing coverage: query builders and OAuth form payloads (unit tests), wire values for
  `Mode` / `RankingType` / `ScoreType` / `Scope`, `OToken`, difficulty attributes and
  `WikiPage` (`tests/serde_contract.rs`).
- A read-only smoke test against a real local response may be run by hand to gain confidence,
  but never commit its data and never present it as a general compatibility guarantee.

## Reporting bugs securely

- Never paste `client_secret`, access/refresh tokens, authorization codes, `.env` contents, or
  full real API responses into an Issue or PR. Replace them with `REDACTED`.
- For an API/deserialization bug, include the endpoint, request parameters (without secrets),
  the error message, the crate version, and the smallest **synthetic** JSON that reproduces it.
- For a token/log leak, redact the value and say which field/line printed it.

## Pull request checklist

- [ ] Linked Issue(s) with `Fixes #N`; the change stays within the Issue's scope.
- [ ] Tests added/updated for the behavior (or a reason why none are possible).
- [ ] `cargo fmt --all -- --check` passes.
- [ ] `cargo clippy --all-targets --all-features --locked -- -D warnings` passes.
- [ ] `cargo test --all-features --locked` and default-feature tests pass.
- [ ] MSRV 1.85.0 and wasm32 checks pass if dependencies or WASM code changed.
- [ ] `CHANGELOG.md` (and `wasm/CHANGELOG.md` if the wrapper is affected) has an Unreleased entry.
- [ ] Wire-level compatibility changes are called out in the PR description.
- [ ] No `.env`, token, real player data, or generated file (`target/`, `wasm/pkg/`,
      `node_modules/`, `dist/`) is staged.
- [ ] `git diff --check` is clean.

## Code conventions

- Conventional Commits, e.g. `fix(client): use cursor_string for events pagination`.
- Prefer shared pure builders in `src/v2/client/query.rs` / `oauth_request.rs` over duplicating
  request logic between native and gloo clients.
- Keep trait and `wasm-bindgen` method names stable; the generated
  `wasm/pkg/osynic_osuapi.d.ts` is part of the public surface.
- Use `Mode::to_ruleset()` (or serde) for API values, never `Mode::to_string()` in requests.

## License

By contributing you agree that your contributions are licensed under the repository's MIT
license.
