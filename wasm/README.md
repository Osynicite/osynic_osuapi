<!-- markdownlint-disable MD033 MD041 MD045 MD026 -->
<p align="center" dir="auto">
    <img width="128" height="128" src="https://s2.loli.net/2025/03/10/GSsjOcHqdtBkyu9.png" alt="OsynicOsuapi logo"/>
</p>

<h1 align="center">OsynicOsuapi · WASM 绑定</h1>

<p align="center">
  <a href="https://www.npmjs.com/package/@osynicite/osynic-osuapi"><img src="https://img.shields.io/npm/v/@osynicite/osynic-osuapi" alt="npm"/></a>
  <a href="https://github.com/Osynicite/osynic_osuapi/blob/master/LICENSE"><img src="https://img.shields.io/badge/License-MIT-green.svg" alt="MIT license"/></a>
</p>

<p align="center">
  <a href="README.md">中文</a> · <a href="README_EN.md">English</a> · <a href="../README.md">Rust 客户端</a>
</p>

<hr />

本包用 `wasm-bindgen` 包装 Rust 的 `osynic_osuapi` 客户端。API 方法直接挂在导出的 client 类上，
没有 `client.oauth` 或 `client.users` 这类命名空间。成员名与 TypeScript 类型以生成的
`pkg/osynic_osuapi.d.ts` 为准。

## 安装

```bash
npm install @osynicite/osynic-osuapi
```

或者从仓库构建：

```bash
cd wasm
wasm-pack build --release --target bundler --out-dir pkg --scope osynicite
```

生成的 `wasm/pkg` 包名为 `@osynicite/osynic-osuapi`。`wasm/examples` 示例工程通过
`"@osynicite/osynic-osuapi": "file:../pkg"` 依赖该目录：

```bash
cd wasm/examples
npm ci
npm run build
```

## V2：用 token 调用 API

```ts
import { OsynicOsuApiV2GlooClient } from '@osynicite/osynic-osuapi'

// 构造函数接收 OToken 对象；日期类字段都是普通字符串。
const client = new OsynicOsuApiV2GlooClient({
  access_token: 'YOUR_ACCESS_TOKEN',
  expires_in: 3600,
  refresh_token: null,
  token_type: 'Bearer',
})

// 浏览器受 CORS 限制不能直连 osu.ppy.sh，这里传入代理前缀。
client.setProxyUrl('https://your-cors-proxy.example/')

const user = await client.getUserByUsername('peppy')
console.log(user.username, user.id, user.join_date)

// wasm-bindgen 对象在 WASM 线性内存中持有资源，用完释放。
client.free()
```

`getOwnData(mode?, key?)` 等方法的可选参数可以传 `undefined` 或 `null`。方法名是 camelCase
（`getUserByUsername`、`getBeatmapAttributes` 等），与包内声明一致。

### 获取或刷新 token

```ts
const client = new OsynicOsuApiV2GlooClient({
  access_token: '',
  expires_in: 0,
  refresh_token: null,
  token_type: '',
})
client.setProxyUrl('https://your-cors-proxy.example/')

// Client credentials grant；token 会写回 client 供后续调用使用。
const token = await client.getTokenWithoutCode(
  BigInt('YOUR_CLIENT_ID'),
  'YOUR_CLIENT_SECRET',
)
console.log(token.token_type, token.expires_in)

// 刷新（需要 authorization code 流程得到的 refresh_token）。
const refreshed = await client.refreshToken(
  BigInt('YOUR_CLIENT_ID'),
  'YOUR_CLIENT_SECRET',
  undefined,
)
```

`client_secret` 对任何加载浏览器应用的人都可见。不要在公开的 Web 应用里内置它；请在服务端完成
authorization code / client credentials 交换（或使用服务端 token 端点），再把得到的 token 对象
交给浏览器。库不会自动刷新：请自行检查 `expires_in`，调用 `refreshToken` 或重新认证。

## V1：查询谱面

```ts
import { OsynicOsuApiV1GlooClient } from '@osynicite/osynic-osuapi'

const client = new OsynicOsuApiV1GlooClient('YOUR_V1_API_KEY')
client.setProxyUrl('https://your-cors-proxy.example/')

const beatmaps = await client.getBeatmaps({
  hash: '69f77b0dfe67d288c1bf748f91ceb133',
})
console.log(beatmaps.length, beatmaps[0]?.title)

client.free()
```

## 类型与运行时说明

- TypeScript 类型由 `tsify` 生成：`Mode` 是 `"osu" | "taiko" | "fruits" | "mania"`，
  `RankingType` 是 `"charts" | "country" | "performance" | "score"`，依此类推。
- Rust 的 `Option<T>` 字段表现为 `T | null`（键存在）。日期与时间戳是字符串，不是 `Date` 对象。
- 返回的模型是普通 JavaScript 对象，不是类实例；client 上的 `toObject()` 是导出 Rust client
  序列化状态的逃生口（包含凭据，不要打印日志）。
- 用完后调用 `free()`（或使用 JavaScript 的 `using` 声明）。
- WASM 中 `downloadBeatmapset` / `download` 只发起请求并检查状态，丢弃响应体，没有浏览器下载辅助。
- CI 对 wasm32 目标做构建与类型检查，但不在浏览器里对线上 osu! API 跑集成测试；端点支持是
  “已实现且通过类型检查”，不是“对所有服务端响应都已验证”。
- 部分端点需要 OAuth scope（chat、forum、notifications）或特定账号权限。

## 相关链接

- [Rust 客户端 README](../README.md)
- [English README](README_EN.md)
- [osu! API 文档](https://osu.ppy.sh/docs/index.html)
- [贡献指南](../CONTRIBUTING.md)

## 许可证

MIT，见 [LICENSE](LICENSE)。
