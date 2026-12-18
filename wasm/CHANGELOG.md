# Changelog

## [Unreleased]

### Fixed

- 修正 WASM 传输的查询与表单编码：OAuth 表单值做 URL 编码；没有 refresh token 时
  `refreshToken` 报错；beatmapsets 搜索使用 API 参数名；beatmap attributes 改为 JSON body；
  ruleset 使用小写名称；id 列表改为重复的 `ids[]` 参数。
- wrapper 方法与生成的 TypeScript 类型名称未变；完整修复与兼容性说明见根目录
  [CHANGELOG.md](../CHANGELOG.md)。

### Changed

- WASM README 改为中文主文档 + 英文同序镜像，示例与生成的 `.d.ts` 对齐。

## 0.1.9

- Fixed Rank struct to have an optional country field.
- Added UserAccountHistory struct and included it in the User struct as an optional field.
- Added Banner struct and included it in the User struct as optional fields.
- Added Badge struct and included it in the User struct as an optional field.

## 0.1.8

- Fixed Group struct to have an optional colour field.

## 0.1.7

- Fixed Team struct to have an optional flag_url field.
