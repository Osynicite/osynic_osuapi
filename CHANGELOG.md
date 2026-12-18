# CHANGELOG

## Unreleased

### Fixed

- Native (reqwest) V2 client query parameters now match the osu! API: `legacy_only`
  (was `legacy`), `cursor_string` (was `cursor`) for events / matches / multiplayer /
  news / scores / beatmap packs, repeated `includes[]`, `message_formats[]` and `ids[]`
  (was comma-joined single values), and beatmap attributes are sent as a JSON body by
  both transports.
- WASM (gloo-net) V2 client: beatmapsets search uses the API parameter names (`q`, `c`,
  `m`, ...) instead of the Rust field names; rulesets are sent as `osu` / `taiko` /
  `fruits` / `mania` (not `Osu` / ...); beatmap and user id lists are sent as repeated
  `ids[]` parameters.
- OAuth: token refresh is sent as `application/x-www-form-urlencoded` on both
  transports (native used JSON), scopes are space-separated, and WASM form bodies are
  URL-encoded. WASM refresh now returns an error when the stored token has no
  refresh token. The client-credentials exchange keeps a `refresh_token` if the server
  returns one.
- OAuth: removed the debug print of the token request (it contained `client_secret`,
  `code`, `refresh_token`); the request's `Debug` output is redacted. Token examples no
  longer print the full token.
- Native and WASM clients now share pure query builders (`v2::client::query`) and a
  shared OAuth form payload (`v2::client::oauth_request`), preventing the transports
  from drifting apart again.

### Changed

- `changelog` listing / lookup no longer force `message_formats=html,markdown`; when the
  argument is `None` the field is omitted and the server uses its documented default
  (both formats).
- Native beatmap attributes requests omit unset body fields instead of sending `null`.
- Removed unused dependencies `chrono` and `urlencoding`; both `Cargo.lock` files were
  regenerated.
- Updated locked runtime dependencies for open Dependabot alerts: `rustls` 0.23.46,
  `rustls-webpki` 0.103.17, `quinn-proto` 0.11.15 and `rand` 0.9.3 (with the corresponding
  `aws-lc-rs` / `aws-lc-sys` transitive updates).
- Examples: deleted the debug-only `e.rs` / `ee.rs` scripts, stripped embedded real API
  response dumps from 72 examples, and fixed the remaining `clippy` findings so that
  `cargo clippy --all-targets` can run as a gate.
- CI now runs `cargo test --all-features --locked`, default-feature tests, strict
  `cargo clippy --all-targets --all-features --locked -- -D warnings`, an MSRV 1.85.0
  job and a wasm32 check. The global `too_many_arguments` clippy suppression was
  replaced by a scoped allow on the JS-ABI wrapper method.

### Added

- Offline unit tests for query builders and OAuth form encoding, and `tests/`
  wire-format fixtures for `Mode`, `RankingType`, `ScoreType`, `Scope`, `OToken`,
  difficulty attributes and wiki pages.
- `AGENTS.md`, `CONTRIBUTING.md`, GitHub issue forms and a pull request template.
- Support matrix, feature documentation and known limitations in both READMEs; the
  WASM READMEs now use the methods that are actually exported by `wasm-bindgen`.
- `wasm/examples` depends on the locally built `file:../pkg` package and has a committed
  `package-lock.json`; its build no longer imports removed/missing Rollup plugins.

### Compatibility

- No public Rust method signatures were changed. `OToken` additionally derives
  `PartialEq`.
- `message_formats` defaults and null-vs-omitted optional fields in the native beatmap
  attributes request are wire-level behavior changes described above.
- `Scope::Delegrate` remains the Rust/TypeScript variant name for the `delegate` scope.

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
