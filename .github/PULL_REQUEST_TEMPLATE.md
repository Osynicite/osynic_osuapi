## Summary

<!-- What problem does this PR solve, and why is this the right scope? -->

Closes #<!-- issue number -->

## Changes

<!-- Group the important changes; mention wire/API compatibility changes explicitly. -->

## Verification

- [ ] `cargo fmt --all -- --check`
- [ ] `cargo clippy --all-targets --all-features --locked -- -D warnings`
- [ ] `cargo test --all-features --locked` (and `cargo test --locked` when relevant)
- [ ] `cargo +1.85.0 test --all-features --locked` (when dependencies / MSRV must be checked)
- [ ] `cargo check --manifest-path wasm/Cargo.toml --locked --target wasm32-unknown-unknown`
- [ ] `wasm-pack build --release --target bundler --out-dir pkg --scope osynicite` and
      `npm ci && npm run build` in `wasm/examples` (when WASM code or the example changed)
- [ ] Added/updated offline tests for the behavior change
- [ ] `CHANGELOG.md` (and `wasm/CHANGELOG.md` if applicable) has an Unreleased entry

## Checklist

- [ ] Scope is limited to the linked issue(s); unrelated cleanup is in a separate PR.
- [ ] No `.env`, token, secret, real player data, `target/`, `wasm/pkg/`, `node_modules/` or
      other generated file is included.
- [ ] Wire-level behavior changes and migration notes are described above.
- [ ] Any new CI annotations were inspected and are zero (or explained).
