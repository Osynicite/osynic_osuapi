# Osynic Osuapi for WebAssembly

[![npm](https://img.shields.io/npm/v/@osynicite/osynic-osuapi)](https://www.npmjs.com/package/@osynicite/osynic-osuapi)
[![MIT License](https://img.shields.io/badge/license-MIT-green.svg)](../LICENSE)

[English](README_EN.md) · 中文 · [Rust 文档](../README.md)

这是 `osynic_osuapi` 的 WebAssembly 绑定。它通过 `gloo-net` 在浏览器中调用 osu! API v1 / v2；
浏览器受 CORS 限制，必须给 client 设置一个转发到 `https://osu.ppy.sh` 的代理前缀。

## 能力

| 导出 / 类 | 输入 | 结果 |
| --- | --- | --- |
| `OsynicOsuApiV1GlooClient` | API key | `getBeatmaps`、`getUser` 等方法返回 Promise |
| `OsynicOsuApiV2GlooClient` | `OToken` 对象 | OAuth、beatmaps、users 等方法返回 Promise |
| `toObject()` | 无 | client 状态：`api_key`/`proxy_url`，或 `o_token`/`proxy_url` |

方法直接挂在 wrapper 上，名称是 camelCase（如 `getUserByUsername`、`setProxyUrl`）；没有
`client.oauth` / `client.users` 这样的命名空间。CI 只做 wasm32 编译与生成类型检查，不在浏览器里
对线上 API 做集成测试；部分端点需要对应 OAuth scope 或账号权限。

## 安装

```bash
npm install @osynicite/osynic-osuapi
```

## 使用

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

V1：

```ts
import { OsynicOsuApiV1GlooClient } from '@osynicite/osynic-osuapi'

const client = new OsynicOsuApiV1GlooClient('YOUR_V1_API_KEY')
client.setProxyUrl('https://your-cors-proxy.example/')
const beatmaps = await client.getBeatmaps({
  hash: '69f77b0dfe67d288c1bf748f91ceb133',
})
console.log(beatmaps.length)
client.free()
```

### 获取或刷新 token

`OToken` 可以来自 `getTokenWithCode`、`getTokenWithoutCode` 或 `refreshToken`；token 会写回 client
供后续调用使用。`client_secret` 对加载页面的人可见，不要在公开的浏览器应用里内置它，应在服务端
完成 token 交换后把得到的 token 对象交给浏览器。

```ts
const client = new OsynicOsuApiV2GlooClient({
  access_token: '',
  expires_in: 0,
  refresh_token: null,
  token_type: '',
})
client.setProxyUrl('https://your-cors-proxy.example/')

const token = await client.getTokenWithoutCode(
  BigInt('YOUR_CLIENT_ID'),
  'YOUR_CLIENT_SECRET',
)
const refreshed = await client.refreshToken(
  BigInt('YOUR_CLIENT_ID'),
  'YOUR_CLIENT_SECRET',
  undefined,
)
console.log(token.token_type, refreshed.expires_in)
```

没有自动刷新：请自行检查 `expires_in`，再调用 `refreshToken` 或重新认证。缺少 refresh token 时
`refreshToken` 会抛出错误。

## 数据与类型约定

- TypeScript 类型由 `tsify` 生成：`Mode` 是 `"osu" | "taiko" | "fruits" | "mania"`，
  `RankingType` 是 `"charts" | "country" | "performance" | "score"`。
- Rust 的 `Option<T>` 字段表现为 `T | null`（键存在）；日期与时间戳是字符串，不是 `Date` 对象。
- 返回的模型是普通 JavaScript 对象；`toObject()` 是导出 client 序列化状态的入口，包含凭据，不要
  打印日志。
- 用完调用 `free()`（或使用 JavaScript 的 `using` 声明）。
- WASM 的 `download` 只检查请求状态并丢弃响应体，没有浏览器下载辅助。

## 从源码构建

```bash
cd wasm
wasm-pack build --release --target bundler --out-dir pkg --scope osynicite
```

`wasm/pkg/` 是忽略的生成目录，不要提交或手工修改。`wasm/examples/` 使用 `file:../pkg`；构建好
`pkg` 后在 `wasm/examples` 运行 `npm ci && npm run build`。

## 相关链接

- [Rust 文档](../README.md)
- [English README](README_EN.md)
- [贡献指南](../CONTRIBUTING.md)
- [变更记录](../CHANGELOG.md)
- [osu! API 文档](https://osu.ppy.sh/docs/index.html)

本项目以 [MIT License](../LICENSE) 开源。
