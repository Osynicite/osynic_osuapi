## 摘要

<!-- 这个 PR 解决了什么问题？有哪些关键实现选择？ -->

## 关联 Issue

<!-- 使用 Fixes #123 / Closes #123 让合并后自动关闭。 -->

Fixes #

## 改动类型

- [ ] Bug 修复
- [ ] 新功能
- [ ] 测试或开发基础设施
- [ ] 文档 / Agent 适配
- [ ] 依赖或构建更新

## 验证

- [ ] `cargo fmt --all -- --check`
- [ ] `cargo clippy --all-targets --all-features --locked -- -D warnings`
- [ ] `cargo test --all-features --locked`
- [ ] `cargo test --doc --all-features --locked`
- [ ] `cargo +1.85.0 test --all-features --locked`（修改依赖或 MSRV 相关内容时必选）
- [ ] `cargo check --manifest-path wasm/Cargo.toml --locked --target wasm32-unknown-unknown`（修改 WASM 时必选）
- [ ] `wasm-pack build --release --target bundler --out-dir pkg --scope osynicite` 及
      `wasm/examples` 的 `npm ci && npm run build`（修改 WASM 代码或示例时必选）
- [ ] 已为行为变化补充或更新离线测试

补充验证或无法运行的项目：

## 兼容性与文档

- [ ] 已说明公共 API、MSRV、WASM 类型或请求 wire 行为的影响
- [ ] 已同步相关 README / rustdoc / `CHANGELOG.md`
- [ ] 没有提交 `.env`、token、真实玩家数据、`target/`、`wasm/pkg/`、`node_modules/` 或其他生成物
