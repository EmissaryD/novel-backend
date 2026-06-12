# Novel API

本文按前端实际对接顺序整理：**路由 -> 请求 -> 响应**。所有响应默认是 JSON。

## 通用

每个资源小节都按路由写：

1. 请求 path/query/body。
2. 响应 `data`。
3. 本资源的完整响应字段表。

同一资源的列表、详情、创建、更新通常返回同一种对象。为避免同一张字段表在相邻路由里重复粘贴，文档会写“字段同列表”或“字段见本节响应字段”，含义都是引用当前资源小节内已经展开的完整字段表。

### 鉴权

除下列接口外，其他接口都需要同时带上 Bearer token 和 session cookie：

- `GET /health`
- `POST /api/v1/auth/register`
- `POST /api/v1/auth/login`
- `POST /api/v1/auth/refresh`
- `POST /api/v1/auth/logout`
- `GET /api/v1/settings/{key}`

```http
Authorization: Bearer <access_token>
Cookie: <session cookie>
```

浏览器请求需要：

```ts
fetch(url, { credentials: "include" })
```

### 成功响应

有 `data`：

```json
{
  "code": 200,
  "message": "获取成功",
  "data": {}
}
```

无 `data`，例如删除、退出登录：

```json
{
  "code": 200,
  "message": "删除成功"
}
```

### 错误响应

```json
{
  "code": 400,
  "message": "错误信息",
  "data": null
}
```

常见状态码：

| 状态码 | 含义 |
| --- | --- |
| `200` | 成功 |
| `201` | 创建成功 |
| `400` | 参数错误或校验失败 |
| `401` | 未登录、token 过期、token 与 session 不匹配 |
| `403` | 无权限 |
| `404` | 资源不存在 |
| `409` | 唯一约束冲突或任务状态冲突 |
| `500` | 服务端错误 |

### 分页

请求 query：

| 字段 | 类型 | 必填 | 说明 |
| --- | --- | --- | --- |
| `page` | number | 否 | 默认 `1`，小于 `1` 按 `1` 处理 |
| `per_page` | number | 否 | 默认 `20`，服务端限制 `1-100` |

分页响应 `data`：

| 字段 | 类型 | 说明 |
| --- | --- | --- |
| `data` | array | 当前页数据 |
| `pagination.page` | number | 当前页 |
| `pagination.per_page` | number | 每页数量 |
| `pagination.total` | number | 总数量 |
| `pagination.total_pages` | number | 总页数 |

### Patch 更新

更新接口里标注为 Patch 的字段：

| JSON 写法 | 含义 |
| --- | --- |
| 字段缺省 | 不修改 |
| `"field": null` | 清空字段 |
| `"field": value` | 更新字段 |

未标注 Patch 的可选字段：字段缺省表示不修改，不能通过 `null` 清空。

### 类型约定

| 类型 | JSON 类型 | 说明 |
| --- | --- | --- |
| `ID` | number | 数据库整型 id |
| `UUID` | string | 用户 id |
| `DateTime` | string | RFC3339 时间字符串 |
| `JsonValue` | any | 任意 JSON |

## 健康检查

### `GET /health`

请求：无。

响应 `data`：

| 字段 | 类型 | 说明 |
| --- | --- | --- |
| `app` | string | 应用名 |
| `env` | string | 环境名 |
| `status` | string | 固定为 `"ok"` |

## 认证与用户

### `POST /api/v1/auth/register`

请求 body：

| 字段 | 类型 | 必填 | 说明 |
| --- | --- | --- | --- |
| `username` | string | 是 | trim 后长度 `3-32` |
| `email` | string | 是 | 邮箱格式 |
| `password` | string | 是 | 长度 `8-72` |

响应 `data`：`UserProfile`。

| 字段 | 类型 | 说明 |
| --- | --- | --- |
| `id` | UUID | 用户 id |
| `username` | string | 用户名 |
| `email` | string | 邮箱 |
| `is_active` | boolean | 是否启用 |
| `is_admin` | boolean | 是否管理员 |
| `created_at` | DateTime | 创建时间 |
| `updated_at` | DateTime | 更新时间 |

### `POST /api/v1/auth/login`

请求 body：

| 字段 | 类型 | 必填 | 说明 |
| --- | --- | --- | --- |
| `email` | string | 是 | 邮箱格式 |
| `password` | string | 是 | 长度 `8-72` |

响应 `data`：

| 字段 | 类型 | 说明 |
| --- | --- | --- |
| `access_token` | string | Bearer token |
| `token_type` | string | 固定为 `"Bearer"` |
| `expires_in` | number | token 有效秒数 |
| `user` | UserProfile | 当前用户资料 |

### `POST /api/v1/auth/refresh`

请求：无 body，依赖 session cookie。

响应 `data`：同登录接口。

### `POST /api/v1/auth/logout`

请求：无 body，依赖 session cookie。

响应：无 `data`。

### `GET /api/v1/me`

请求：无。

响应 `data`：`UserProfile`，字段见注册接口。

## 系统设置

### `GET /api/v1/settings/{key}`

请求 path：

| 字段 | 类型 | 说明 |
| --- | --- | --- |
| `key` | string | 设置 key，例如 `allow_registration` |

响应 `data`：

| 字段 | 类型 | 说明 |
| --- | --- | --- |
| `key` | string | 设置 key |
| `value` | string | 设置值 |
| `description` | string \| null | 描述 |

### `PUT /api/v1/settings/{key}`

权限：管理员。

请求 path：

| 字段 | 类型 | 说明 |
| --- | --- | --- |
| `key` | string | 设置 key |

请求 body：

| 字段 | 类型 | 必填 | 说明 |
| --- | --- | --- | --- |
| `value` | string | 是 | `allow_registration` 只能是 `"true"` 或 `"false"` |

响应 `data`：同 `GET /api/v1/settings/{key}`。

## 小说

### `GET /api/v1/novels`

请求 query：分页参数。

响应 `data`：分页对象，`data[]` 每项字段：

| 字段 | 类型 | 说明 |
| --- | --- | --- |
| `id` | ID | 小说 id |
| `user_id` | UUID | 所属用户 |
| `name` | string | 书名 |
| `description` | string \| null | 简介 |
| `genre` | string \| null | 类型 |
| `status` | string | 状态 |
| `total_chapters` | number | 总章节数 |
| `created_at` | DateTime | 创建时间 |
| `updated_at` | DateTime | 更新时间 |

### `POST /api/v1/novels`

请求 body：

| 字段 | 类型 | 必填 | 说明 |
| --- | --- | --- | --- |
| `name` | string | 是 | 长度 `1-200` |
| `description` | string \| null | 否 | 简介 |
| `genre` | string \| null | 否 | 类型 |
| `topic` | string \| null | 否 | 主题 |
| `worldview` | string \| null | 否 | 世界观 |
| `outline` | string \| null | 否 | 总纲 |
| `total_chapters` | number \| null | 否 | `>= 0`，默认 `0` |

响应 `data`：

| 字段 | 类型 | 说明 |
| --- | --- | --- |
| `id` | ID | 小说 id |
| `user_id` | UUID | 所属用户 |
| `name` | string | 书名 |
| `description` | string \| null | 简介 |
| `genre` | string \| null | 类型 |
| `topic` | string \| null | 主题 |
| `worldview` | string \| null | 世界观 |
| `outline` | string \| null | 总纲 |
| `protagonist_id` | ID \| null | 主角角色 id |
| `status` | string | 状态 |
| `total_chapters` | number | 总章节数 |
| `created_at` | DateTime | 创建时间 |
| `updated_at` | DateTime | 更新时间 |

### `GET /api/v1/novels/{id}`

请求 path：

| 字段 | 类型 | 说明 |
| --- | --- | --- |
| `id` | ID | 小说 id |

响应 `data`：同创建小说响应。

### `PUT /api/v1/novels/{id}`

请求 path：`id` 小说 id。

请求 body：

| 字段 | 类型 | 必填 | 说明 |
| --- | --- | --- | --- |
| `name` | string | 否 | 长度 `1-200` |
| `description` | string \| null | 否 | Patch |
| `genre` | string \| null | 否 | Patch |
| `topic` | string \| null | 否 | Patch |
| `worldview` | string \| null | 否 | Patch |
| `outline` | string \| null | 否 | Patch |
| `protagonist_id` | ID \| null | 否 | Patch，角色必须属于当前小说 |
| `status` | string | 否 | 状态 |
| `total_chapters` | number | 否 | `>= 0` |

响应 `data`：同创建小说响应。

### `DELETE /api/v1/novels/{id}`

请求 path：`id` 小说 id。

响应：无 `data`。

### `GET /api/v1/novels/{id}/writing-config`

请求 path：`id` 小说 id。

响应 `data`：

| 字段 | 类型 | 说明 |
| --- | --- | --- |
| `id` | ID | 配置 id |
| `novel_id` | ID | 小说 id |
| `language` | string | 语言 |
| `style` | string \| null | 文风 |
| `tense` | string \| null | 时态 |
| `perspective` | string \| null | 视角 |
| `target_words_per_chapter` | number | 目标单章字数 |
| `model_name` | string \| null | 模型名 |
| `temperature` | string \| null | 温度，Decimal 序列化值 |
| `extra_prompt` | string \| null | 全局补充提示 |
| `created_at` | DateTime | 创建时间 |
| `updated_at` | DateTime | 更新时间 |

### `PUT /api/v1/novels/{id}/writing-config`

请求 path：`id` 小说 id。

请求 body：

| 字段 | 类型 | 必填 | 说明 |
| --- | --- | --- | --- |
| `language` | string \| null | 否 | 创建时默认 `zh-CN`；更新时缺省不改 |
| `style` | string \| null | 否 | Patch |
| `tense` | string \| null | 否 | Patch |
| `perspective` | string \| null | 否 | Patch |
| `target_words_per_chapter` | number \| null | 否 | `>= 1`，创建时默认 `3000` |
| `model_name` | string \| null | 否 | Patch |
| `temperature` | string \| number \| null | 否 | Patch |
| `extra_prompt` | string \| null | 否 | Patch |

响应 `data`：同获取写作配置响应。

## 大纲

Base：`/api/v1/novels/{novel_id}/outlines`

### `GET /api/v1/novels/{novel_id}/outlines`

请求 path：`novel_id` 小说 id。请求 query：分页参数。

响应 `data`：分页对象，`data[]` 每项为 Outline：

| 字段 | 类型 | 说明 |
| --- | --- | --- |
| `id` | ID | 大纲 id |
| `novel_id` | ID | 小说 id |
| `chapter_index` | number | 章节序号 |
| `title` | string \| null | 标题 |
| `summary` | string \| null | 摘要 |
| `goal` | string \| null | 目标 |
| `conflict` | string \| null | 冲突 |
| `turning_point` | string \| null | 转折 |
| `result` | string \| null | 结果 |
| `foreshadowing` | string \| null | 伏笔摘要 |
| `created_at` | DateTime | 创建时间 |
| `updated_at` | DateTime | 更新时间 |

### `POST /api/v1/novels/{novel_id}/outlines`

请求 body：

| 字段 | 类型 | 必填 | 说明 |
| --- | --- | --- | --- |
| `chapter_index` | number | 是 | `>= 1`，同一本小说内唯一 |
| `title` | string \| null | 否 | 标题 |
| `summary` | string \| null | 否 | 摘要 |
| `goal` | string \| null | 否 | 目标 |
| `conflict` | string \| null | 否 | 冲突 |
| `turning_point` | string \| null | 否 | 转折 |
| `result` | string \| null | 否 | 结果 |
| `foreshadowing` | string \| null | 否 | 伏笔摘要 |

响应 `data`：Outline，字段同列表。

### `GET /api/v1/novels/{novel_id}/outlines/{id}`

请求 path：`novel_id` 小说 id，`id` 大纲 id。

响应 `data`：Outline，字段同列表。

### `PUT /api/v1/novels/{novel_id}/outlines/{id}`

请求 body：

| 字段 | 类型 | 必填 | 说明 |
| --- | --- | --- | --- |
| `chapter_index` | number | 否 | `>= 1` |
| `title` | string \| null | 否 | Patch |
| `summary` | string \| null | 否 | Patch |
| `goal` | string \| null | 否 | Patch |
| `conflict` | string \| null | 否 | Patch |
| `turning_point` | string \| null | 否 | Patch |
| `result` | string \| null | 否 | Patch |
| `foreshadowing` | string \| null | 否 | Patch |

响应 `data`：Outline，字段同列表。

### `DELETE /api/v1/novels/{novel_id}/outlines/{id}`

请求 path：`novel_id` 小说 id，`id` 大纲 id。

响应：无 `data`。

## 章节

Base：`/api/v1/novels/{novel_id}/chapters`

### `GET /api/v1/novels/{novel_id}/chapters`

请求 path：`novel_id` 小说 id。请求 query：分页参数。

响应 `data`：分页对象，`data[]` 每项为章节摘要：

| 字段 | 类型 | 说明 |
| --- | --- | --- |
| `id` | ID | 章节 id |
| `novel_id` | ID | 小说 id |
| `chapter_index` | number | 章节序号 |
| `title` | string \| null | 标题 |
| `summary` | string \| null | 摘要 |
| `word_count` | number | 正文字数 |
| `status` | string | 状态 |
| `version` | number | 版本号 |
| `created_at` | DateTime | 创建时间 |
| `updated_at` | DateTime | 更新时间 |

### `POST /api/v1/novels/{novel_id}/chapters`

请求 body：

| 字段 | 类型 | 必填 | 说明 |
| --- | --- | --- | --- |
| `chapter_index` | number | 是 | `>= 1`，同一本小说内唯一 |
| `outline_id` | ID \| null | 否 | 大纲 id，必须属于当前小说 |
| `title` | string \| null | 否 | 标题 |
| `summary` | string \| null | 否 | 摘要 |
| `main_text` | string \| null | 否 | 正文 |
| `status` | string \| null | 否 | 默认 `draft` |

响应 `data`：章节详情：

| 字段 | 类型 | 说明 |
| --- | --- | --- |
| `id` | ID | 章节 id |
| `novel_id` | ID | 小说 id |
| `outline_id` | ID \| null | 大纲 id |
| `chapter_index` | number | 章节序号 |
| `title` | string \| null | 标题 |
| `summary` | string \| null | 摘要 |
| `main_text` | string \| null | 正文 |
| `word_count` | number | 正文字数 |
| `status` | string | 状态 |
| `version` | number | 版本号 |
| `created_at` | DateTime | 创建时间 |
| `updated_at` | DateTime | 更新时间 |

### `GET /api/v1/novels/{novel_id}/chapters/{id}`

请求 path：`novel_id` 小说 id，`id` 章节 id。

响应 `data`：章节详情，字段同创建章节响应。

### `PUT /api/v1/novels/{novel_id}/chapters/{id}`

请求 body：

| 字段 | 类型 | 必填 | 说明 |
| --- | --- | --- | --- |
| `chapter_index` | number | 否 | `>= 1` |
| `outline_id` | ID \| null | 否 | Patch，必须属于当前小说 |
| `title` | string \| null | 否 | Patch |
| `summary` | string \| null | 否 | Patch；变更会新增章节版本 |
| `main_text` | string \| null | 否 | Patch；变更会重算字数并新增章节版本 |
| `status` | string | 否 | 状态 |

响应 `data`：章节详情，字段同创建章节响应。

### `DELETE /api/v1/novels/{novel_id}/chapters/{id}`

请求 path：`novel_id` 小说 id，`id` 章节 id。

响应：无 `data`。

### `GET /api/v1/novels/{novel_id}/chapters/{id}/versions`

请求 path：`novel_id` 小说 id，`id` 章节 id。

响应 `data[]`：

| 字段 | 类型 | 说明 |
| --- | --- | --- |
| `id` | ID | 版本 id |
| `chapter_id` | ID | 章节 id |
| `version` | number | 版本号 |
| `main_text` | string \| null | 正文快照 |
| `summary` | string \| null | 摘要快照 |
| `change_note` | string \| null | 变更说明 |
| `model_name` | string \| null | 模型名 |
| `prompt` | string \| null | 提示词 |
| `created_at` | DateTime | 创建时间 |

### `GET /api/v1/novels/{novel_id}/chapters/{id}/versions/{version}`

请求 path：`novel_id` 小说 id，`id` 章节 id，`version` 版本号。

响应 `data`：章节版本，字段同版本列表。

## 角色

Base：`/api/v1/novels/{novel_id}/characters`

### `GET /api/v1/novels/{novel_id}/characters`

请求 path：`novel_id` 小说 id。请求 query：分页参数。

响应 `data`：分页对象，`data[]` 每项为角色：

| 字段 | 类型 | 说明 |
| --- | --- | --- |
| `id` | ID | 角色 id |
| `novel_id` | ID | 小说 id |
| `name` | string | 角色名 |
| `gender` | string \| null | 性别 |
| `age` | number \| null | 年龄 |
| `identity` | string \| null | 身份 |
| `nickname` | string \| null | 别名 |
| `personality` | string \| null | 性格 |
| `appearance` | string \| null | 外貌 |
| `background` | string \| null | 背景 |
| `goal` | string \| null | 目标 |
| `secret` | string \| null | 秘密 |
| `ability` | string \| null | 能力 |
| `level` | string \| null | 境界 |
| `force_id` | ID \| null | 所属势力 |
| `attitude_to_protagonist` | string \| null | 对主角态度 |
| `position` | string \| null | 定位 |
| `is_protagonist` | boolean | 是否主角 |
| `is_important` | boolean | 是否重要 |
| `created_at` | DateTime | 创建时间 |
| `updated_at` | DateTime | 更新时间 |

### `POST /api/v1/novels/{novel_id}/characters`

请求 body：

| 字段 | 类型 | 必填 | 说明 |
| --- | --- | --- | --- |
| `name` | string | 是 | 长度 `1-100`，同一本小说内唯一 |
| `gender` | string \| null | 否 | 性别 |
| `age` | number \| null | 否 | 年龄 |
| `identity` | string \| null | 否 | 身份 |
| `nickname` | string \| null | 否 | 别名 |
| `personality` | string \| null | 否 | 性格 |
| `appearance` | string \| null | 否 | 外貌 |
| `background` | string \| null | 否 | 背景 |
| `goal` | string \| null | 否 | 目标 |
| `secret` | string \| null | 否 | 秘密 |
| `ability` | string \| null | 否 | 能力 |
| `level` | string \| null | 否 | 境界 |
| `force_id` | ID \| null | 否 | 必须属于当前小说 |
| `attitude_to_protagonist` | string \| null | 否 | 对主角态度 |
| `position` | string \| null | 否 | 定位 |
| `is_protagonist` | boolean \| null | 否 | 默认 `false` |
| `is_important` | boolean \| null | 否 | 默认 `false` |

响应 `data`：角色，字段同列表。

### `GET /api/v1/novels/{novel_id}/characters/{id}`

请求 path：`novel_id` 小说 id，`id` 角色 id。

响应 `data`：角色，字段同列表。

### `PUT /api/v1/novels/{novel_id}/characters/{id}`

请求 body：

| 字段 | 类型 | 必填 | 说明 |
| --- | --- | --- | --- |
| `name` | string | 否 | 长度 `1-100` |
| `gender` | string \| null | 否 | Patch |
| `age` | number \| null | 否 | Patch |
| `identity` | string \| null | 否 | Patch |
| `nickname` | string \| null | 否 | Patch |
| `personality` | string \| null | 否 | Patch |
| `appearance` | string \| null | 否 | Patch |
| `background` | string \| null | 否 | Patch |
| `goal` | string \| null | 否 | Patch |
| `secret` | string \| null | 否 | Patch |
| `ability` | string \| null | 否 | Patch |
| `level` | string \| null | 否 | Patch |
| `force_id` | ID \| null | 否 | Patch，必须属于当前小说 |
| `attitude_to_protagonist` | string \| null | 否 | Patch |
| `position` | string \| null | 否 | Patch |
| `is_protagonist` | boolean | 否 | 是否主角 |
| `is_important` | boolean | 否 | 是否重要 |

响应 `data`：角色，字段同列表。

### `DELETE /api/v1/novels/{novel_id}/characters/{id}`

请求 path：`novel_id` 小说 id，`id` 角色 id。

响应：无 `data`。

### `GET /api/v1/novels/{novel_id}/characters/{character_id}/relationships`

请求 path：`novel_id` 小说 id，`character_id` 角色 id。

响应 `data[]`：

| 字段 | 类型 | 说明 |
| --- | --- | --- |
| `id` | ID | 关系 id |
| `novel_id` | ID | 小说 id |
| `character_id` | ID | 主角色 id |
| `related_character_id` | ID | 关联角色 id |
| `relation_type` | string \| null | 关系类型 |
| `description` | string \| null | 描述 |
| `intimacy` | number | 亲密度 |
| `created_at` | DateTime | 创建时间 |
| `updated_at` | DateTime | 更新时间 |

### `POST /api/v1/novels/{novel_id}/characters/{character_id}/relationships`

请求 body：

| 字段 | 类型 | 必填 | 说明 |
| --- | --- | --- | --- |
| `related_character_id` | ID | 是 | 必须属于当前小说，且不能等于 `character_id` |
| `relation_type` | string \| null | 否 | 关系类型 |
| `description` | string \| null | 否 | 描述 |
| `intimacy` | number \| null | 否 | 默认 `0` |

响应 `data`：角色关系，字段同关系列表。

### `PUT /api/v1/novels/{novel_id}/characters/{character_id}/relationships/{rel_id}`

请求 body：

| 字段 | 类型 | 必填 | 说明 |
| --- | --- | --- | --- |
| `relation_type` | string | 否 | 关系类型 |
| `description` | string | 否 | 描述 |
| `intimacy` | number | 否 | 亲密度 |

响应 `data`：角色关系，字段同关系列表。

### `DELETE /api/v1/novels/{novel_id}/characters/{character_id}/relationships/{rel_id}`

请求 path：`novel_id` 小说 id，`character_id` 角色 id，`rel_id` 关系 id。

响应：无 `data`。

## 势力

Base：`/api/v1/novels/{novel_id}/forces`

### `GET /api/v1/novels/{novel_id}/forces`

请求 path：`novel_id` 小说 id。请求 query：分页参数。

响应 `data`：分页对象，`data[]` 每项为势力：

| 字段 | 类型 | 说明 |
| --- | --- | --- |
| `id` | ID | 势力 id |
| `novel_id` | ID | 小说 id |
| `name` | string | 势力名 |
| `description` | string \| null | 描述 |
| `ideology` | string \| null | 理念 |
| `attitude` | string \| null | 态度 |
| `position` | string \| null | 定位 |
| `leader_character_id` | ID \| null | 领袖角色 id |
| `created_at` | DateTime | 创建时间 |
| `updated_at` | DateTime | 更新时间 |

### `POST /api/v1/novels/{novel_id}/forces`

请求 body：

| 字段 | 类型 | 必填 | 说明 |
| --- | --- | --- | --- |
| `name` | string | 是 | 长度 `1-100`，同一本小说内唯一 |
| `description` | string \| null | 否 | 描述 |
| `ideology` | string \| null | 否 | 理念 |
| `attitude` | string \| null | 否 | 态度 |
| `position` | string \| null | 否 | 定位 |
| `leader_character_id` | ID \| null | 否 | 必须属于当前小说 |

响应 `data`：势力，字段同列表。

### `GET /api/v1/novels/{novel_id}/forces/{id}`

请求 path：`novel_id` 小说 id，`id` 势力 id。

响应 `data`：势力，字段同列表。

### `PUT /api/v1/novels/{novel_id}/forces/{id}`

请求 body：

| 字段 | 类型 | 必填 | 说明 |
| --- | --- | --- | --- |
| `name` | string | 否 | 长度 `1-100` |
| `description` | string \| null | 否 | Patch |
| `ideology` | string \| null | 否 | Patch |
| `attitude` | string \| null | 否 | Patch |
| `position` | string \| null | 否 | Patch |
| `leader_character_id` | ID \| null | 否 | Patch，必须属于当前小说 |

响应 `data`：势力，字段同列表。

### `DELETE /api/v1/novels/{novel_id}/forces/{id}`

请求 path：`novel_id` 小说 id，`id` 势力 id。

响应：无 `data`。

## 世界设定

Base：`/api/v1/novels/{novel_id}/world-settings`

### `GET /api/v1/novels/{novel_id}/world-settings`

请求 path：`novel_id` 小说 id。请求 query：分页参数。

响应 `data`：分页对象，`data[]` 每项为世界设定：

| 字段 | 类型 | 说明 |
| --- | --- | --- |
| `id` | ID | 设定 id |
| `novel_id` | ID | 小说 id |
| `category` | string \| null | 分类 |
| `name` | string | 名称 |
| `content` | string \| null | 内容 |
| `created_at` | DateTime | 创建时间 |
| `updated_at` | DateTime | 更新时间 |

### `POST /api/v1/novels/{novel_id}/world-settings`

请求 body：

| 字段 | 类型 | 必填 | 说明 |
| --- | --- | --- | --- |
| `name` | string | 是 | 长度 `1-100`；同一本小说同分类下唯一 |
| `category` | string \| null | 否 | 分类 |
| `content` | string \| null | 否 | 内容 |

响应 `data`：世界设定，字段同列表。

### `GET /api/v1/novels/{novel_id}/world-settings/{id}`

请求 path：`novel_id` 小说 id，`id` 设定 id。

响应 `data`：世界设定，字段同列表。

### `PUT /api/v1/novels/{novel_id}/world-settings/{id}`

请求 body：

| 字段 | 类型 | 必填 | 说明 |
| --- | --- | --- | --- |
| `name` | string | 否 | 长度 `1-100` |
| `category` | string \| null | 否 | Patch |
| `content` | string \| null | 否 | Patch |

响应 `data`：世界设定，字段同列表。

### `DELETE /api/v1/novels/{novel_id}/world-settings/{id}`

请求 path：`novel_id` 小说 id，`id` 设定 id。

响应：无 `data`。

## 地点

Base：`/api/v1/novels/{novel_id}/locations`

### `GET /api/v1/novels/{novel_id}/locations`

请求 path：`novel_id` 小说 id。请求 query：分页参数。

响应 `data`：分页对象，`data[]` 每项为地点：

| 字段 | 类型 | 说明 |
| --- | --- | --- |
| `id` | ID | 地点 id |
| `novel_id` | ID | 小说 id |
| `name` | string | 地点名 |
| `parent_location_id` | ID \| null | 父地点 id |
| `description` | string \| null | 描述 |
| `faction_id` | ID \| null | 关联势力 id |
| `created_at` | DateTime | 创建时间 |
| `updated_at` | DateTime | 更新时间 |

### `POST /api/v1/novels/{novel_id}/locations`

请求 body：

| 字段 | 类型 | 必填 | 说明 |
| --- | --- | --- | --- |
| `name` | string | 是 | 长度 `1-100`，同一本小说内唯一 |
| `parent_location_id` | ID \| null | 否 | 必须属于当前小说 |
| `description` | string \| null | 否 | 描述 |
| `faction_id` | ID \| null | 否 | 势力 id，必须属于当前小说 |

响应 `data`：地点，字段同列表。

### `GET /api/v1/novels/{novel_id}/locations/{id}`

请求 path：`novel_id` 小说 id，`id` 地点 id。

响应 `data`：地点，字段同列表。

### `PUT /api/v1/novels/{novel_id}/locations/{id}`

请求 body：

| 字段 | 类型 | 必填 | 说明 |
| --- | --- | --- | --- |
| `name` | string | 否 | 长度 `1-100` |
| `parent_location_id` | ID \| null | 否 | Patch，必须属于当前小说 |
| `description` | string \| null | 否 | Patch |
| `faction_id` | ID \| null | 否 | Patch，势力必须属于当前小说 |

响应 `data`：地点，字段同列表。

### `DELETE /api/v1/novels/{novel_id}/locations/{id}`

请求 path：`novel_id` 小说 id，`id` 地点 id。

响应：无 `data`。

## 道具

Base：`/api/v1/novels/{novel_id}/items`

### `GET /api/v1/novels/{novel_id}/items`

请求 path：`novel_id` 小说 id。请求 query：分页参数。

响应 `data`：分页对象，`data[]` 每项为道具：

| 字段 | 类型 | 说明 |
| --- | --- | --- |
| `id` | ID | 道具 id |
| `novel_id` | ID | 小说 id |
| `name` | string | 名称 |
| `category` | string \| null | 分类 |
| `rarity` | string \| null | 稀有度 |
| `description` | string \| null | 描述 |
| `origin` | string \| null | 来源 |
| `ability` | string \| null | 能力 |
| `usage_rule` | string \| null | 使用规则 |
| `side_effect` | string \| null | 副作用 |
| `current_owner_character_id` | ID \| null | 当前持有角色 |
| `current_owner_force_id` | ID \| null | 当前所属势力 |
| `current_location_id` | ID \| null | 当前地点 |
| `status` | string | 状态 |
| `cooldown_remaining` | number | 剩余冷却 |
| `max_cooldown` | number | 最大冷却 |
| `durability` | number | 当前耐久 |
| `max_durability` | number | 最大耐久 |
| `level` | string \| null | 等级 |
| `is_plot_item` | boolean | 是否关键道具 |
| `first_appearance_chapter_id` | ID \| null | 首次登场章节 |
| `notes` | string \| null | 备注 |
| `created_at` | DateTime | 创建时间 |
| `updated_at` | DateTime | 更新时间 |

### `POST /api/v1/novels/{novel_id}/items`

请求 body：

| 字段 | 类型 | 必填 | 说明 |
| --- | --- | --- | --- |
| `name` | string | 是 | 长度 `1-100`，同一本小说内唯一 |
| `category` | string \| null | 否 | 分类 |
| `rarity` | string \| null | 否 | 稀有度 |
| `description` | string \| null | 否 | 描述 |
| `origin` | string \| null | 否 | 来源 |
| `ability` | string \| null | 否 | 能力 |
| `usage_rule` | string \| null | 否 | 使用规则 |
| `side_effect` | string \| null | 否 | 副作用 |
| `current_owner_character_id` | ID \| null | 否 | 必须属于当前小说 |
| `current_owner_force_id` | ID \| null | 否 | 必须属于当前小说 |
| `current_location_id` | ID \| null | 否 | 必须属于当前小说 |
| `status` | string \| null | 否 | 默认 `idle` |
| `cooldown_remaining` | number \| null | 否 | `>= 0`，默认 `0` |
| `max_cooldown` | number \| null | 否 | `>= 0`，默认 `0` |
| `durability` | number \| null | 否 | `>= 0`，默认 `100` |
| `max_durability` | number \| null | 否 | `>= 0`，默认 `100` |
| `level` | string \| null | 否 | 等级 |
| `is_plot_item` | boolean \| null | 否 | 默认 `false` |
| `first_appearance_chapter_id` | ID \| null | 否 | 必须属于当前小说 |
| `notes` | string \| null | 否 | 备注 |

响应 `data`：道具，字段同列表。

### `GET /api/v1/novels/{novel_id}/items/{id}`

请求 path：`novel_id` 小说 id，`id` 道具 id。

响应 `data`：道具，字段同列表。

### `PUT /api/v1/novels/{novel_id}/items/{id}`

请求 body：

| 字段 | 类型 | 必填 | 说明 |
| --- | --- | --- | --- |
| `name` | string | 否 | 长度 `1-100` |
| `category` | string \| null | 否 | Patch |
| `rarity` | string \| null | 否 | Patch |
| `description` | string \| null | 否 | Patch |
| `origin` | string \| null | 否 | Patch |
| `ability` | string \| null | 否 | Patch |
| `usage_rule` | string \| null | 否 | Patch |
| `side_effect` | string \| null | 否 | Patch |
| `current_owner_character_id` | ID \| null | 否 | Patch，必须属于当前小说 |
| `current_owner_force_id` | ID \| null | 否 | Patch，必须属于当前小说 |
| `current_location_id` | ID \| null | 否 | Patch，必须属于当前小说 |
| `status` | string | 否 | 状态 |
| `cooldown_remaining` | number | 否 | `>= 0` |
| `max_cooldown` | number | 否 | `>= 0` |
| `durability` | number | 否 | `>= 0` |
| `max_durability` | number | 否 | `>= 0` |
| `level` | string \| null | 否 | Patch |
| `is_plot_item` | boolean | 否 | 是否关键道具 |
| `first_appearance_chapter_id` | ID \| null | 否 | Patch，必须属于当前小说 |
| `notes` | string \| null | 否 | Patch |
| `state_change_chapter_id` | ID \| null | 否 | 仅用于状态日志关联章节 |

响应 `data`：道具，字段同列表。

当 `status`、持有角色、所属势力、地点、剩余冷却、耐久任一字段变化时，服务端会写入 `item_state_logs`。`state_change_chapter_id` 只影响日志，不会写入 `items` 表。

### `DELETE /api/v1/novels/{novel_id}/items/{id}`

请求 path：`novel_id` 小说 id，`id` 道具 id。

响应：无 `data`。

## 剧情点

Base：`/api/v1/novels/{novel_id}/plot-points`

### `GET /api/v1/novels/{novel_id}/plot-points`

请求 path：`novel_id` 小说 id。请求 query：分页参数。

响应 `data`：分页对象，`data[]` 每项为剧情点：

| 字段 | 类型 | 说明 |
| --- | --- | --- |
| `id` | ID | 剧情点 id |
| `novel_id` | ID | 小说 id |
| `chapter_id` | ID \| null | 章节 id |
| `outline_id` | ID \| null | 大纲 id |
| `title` | string | 标题 |
| `type` | string \| null | 类型 |
| `content` | string \| null | 内容 |
| `status` | string | 状态 |
| `related_character_id` | ID \| null | 关联角色 |
| `created_at` | DateTime | 创建时间 |
| `updated_at` | DateTime | 更新时间 |

### `POST /api/v1/novels/{novel_id}/plot-points`

请求 body：

| 字段 | 类型 | 必填 | 说明 |
| --- | --- | --- | --- |
| `title` | string | 是 | 长度 `1-200` |
| `chapter_id` | ID \| null | 否 | 必须属于当前小说 |
| `outline_id` | ID \| null | 否 | 必须属于当前小说 |
| `type` | string \| null | 否 | 类型 |
| `content` | string \| null | 否 | 内容 |
| `status` | string \| null | 否 | 默认 `planned` |
| `related_character_id` | ID \| null | 否 | 必须属于当前小说 |

响应 `data`：剧情点，字段同列表。

### `GET /api/v1/novels/{novel_id}/plot-points/{id}`

请求 path：`novel_id` 小说 id，`id` 剧情点 id。

响应 `data`：剧情点，字段同列表。

### `PUT /api/v1/novels/{novel_id}/plot-points/{id}`

请求 body：

| 字段 | 类型 | 必填 | 说明 |
| --- | --- | --- | --- |
| `title` | string | 否 | 长度 `1-200` |
| `chapter_id` | ID \| null | 否 | Patch，必须属于当前小说 |
| `outline_id` | ID \| null | 否 | Patch，必须属于当前小说 |
| `type` | string \| null | 否 | Patch |
| `content` | string \| null | 否 | Patch |
| `status` | string | 否 | 状态 |
| `related_character_id` | ID \| null | 否 | Patch，必须属于当前小说 |

响应 `data`：剧情点，字段同列表。

### `DELETE /api/v1/novels/{novel_id}/plot-points/{id}`

请求 path：`novel_id` 小说 id，`id` 剧情点 id。

响应：无 `data`。

## 伏笔

Base：`/api/v1/novels/{novel_id}/foreshadowings`

### `GET /api/v1/novels/{novel_id}/foreshadowings`

请求 path：`novel_id` 小说 id。请求 query：分页参数。

响应 `data`：分页对象，`data[]` 每项为伏笔：

| 字段 | 类型 | 说明 |
| --- | --- | --- |
| `id` | ID | 伏笔 id |
| `novel_id` | ID | 小说 id |
| `title` | string | 标题 |
| `content` | string | 内容 |
| `category` | string \| null | 分类 |
| `importance` | string | 重要性 |
| `source_outline_id` | ID \| null | 埋设大纲 |
| `source_chapter_id` | ID \| null | 埋设章节 |
| `source_text_excerpt` | string \| null | 原文片段 |
| `expected_payoff` | string \| null | 预期回收 |
| `payoff_outline_id` | ID \| null | 回收大纲 |
| `payoff_chapter_id` | ID \| null | 回收章节 |
| `actual_payoff_text` | string \| null | 实际回收文本 |
| `status` | string | 状态 |
| `related_character_id` | ID \| null | 关联角色 |
| `related_item_id` | ID \| null | 关联道具 |
| `notes` | string \| null | 备注 |
| `created_at` | DateTime | 创建时间 |
| `updated_at` | DateTime | 更新时间 |

### `POST /api/v1/novels/{novel_id}/foreshadowings`

请求 body：

| 字段 | 类型 | 必填 | 说明 |
| --- | --- | --- | --- |
| `title` | string | 是 | 长度 `1-200` |
| `content` | string | 是 | 非空 |
| `category` | string \| null | 否 | 分类 |
| `importance` | string \| null | 否 | 默认 `medium` |
| `source_outline_id` | ID \| null | 否 | 必须属于当前小说 |
| `source_chapter_id` | ID \| null | 否 | 必须属于当前小说 |
| `source_text_excerpt` | string \| null | 否 | 原文片段 |
| `expected_payoff` | string \| null | 否 | 预期回收 |
| `payoff_outline_id` | ID \| null | 否 | 必须属于当前小说 |
| `payoff_chapter_id` | ID \| null | 否 | 必须属于当前小说 |
| `actual_payoff_text` | string \| null | 否 | 实际回收文本 |
| `status` | string \| null | 否 | 默认 `planted` |
| `related_character_id` | ID \| null | 否 | 必须属于当前小说 |
| `related_item_id` | ID \| null | 否 | 必须属于当前小说 |
| `notes` | string \| null | 否 | 备注 |

响应 `data`：伏笔，字段同列表。

### `GET /api/v1/novels/{novel_id}/foreshadowings/{id}`

请求 path：`novel_id` 小说 id，`id` 伏笔 id。

响应 `data`：伏笔，字段同列表。

### `PUT /api/v1/novels/{novel_id}/foreshadowings/{id}`

请求 body：

| 字段 | 类型 | 必填 | 说明 |
| --- | --- | --- | --- |
| `title` | string | 否 | 长度 `1-200` |
| `content` | string | 否 | 普通更新字段，不支持 `null` 清空 |
| `category` | string \| null | 否 | Patch |
| `importance` | string | 否 | 重要性 |
| `source_outline_id` | ID \| null | 否 | Patch |
| `source_chapter_id` | ID \| null | 否 | Patch |
| `source_text_excerpt` | string \| null | 否 | Patch |
| `expected_payoff` | string \| null | 否 | Patch |
| `payoff_outline_id` | ID \| null | 否 | Patch |
| `payoff_chapter_id` | ID \| null | 否 | Patch |
| `actual_payoff_text` | string \| null | 否 | Patch |
| `status` | string | 否 | 状态 |
| `related_character_id` | ID \| null | 否 | Patch |
| `related_item_id` | ID \| null | 否 | Patch |
| `notes` | string \| null | 否 | Patch |

响应 `data`：伏笔，字段同列表。

### `DELETE /api/v1/novels/{novel_id}/foreshadowings/{id}`

请求 path：`novel_id` 小说 id，`id` 伏笔 id。

响应：无 `data`。

## 生成日志

Base：`/api/v1/novels/{novel_id}/generation-logs`

### `GET /api/v1/novels/{novel_id}/generation-logs`

请求 path：`novel_id` 小说 id。请求 query：分页参数。

响应 `data`：分页对象，`data[]` 每项为生成日志：

| 字段 | 类型 | 说明 |
| --- | --- | --- |
| `id` | ID | 日志 id |
| `novel_id` | ID | 小说 id |
| `chapter_id` | ID \| null | 章节 id |
| `outline_id` | ID \| null | 大纲 id |
| `action` | string \| null | 动作 |
| `input_prompt` | string \| null | 输入提示 |
| `output_text` | string \| null | 输出文本 |
| `model_name` | string \| null | 模型名 |
| `status` | string \| null | 状态 |
| `error_message` | string \| null | 错误信息 |
| `created_at` | DateTime | 创建时间 |

### `POST /api/v1/novels/{novel_id}/generation-logs`

请求 body：

| 字段 | 类型 | 必填 | 说明 |
| --- | --- | --- | --- |
| `chapter_id` | ID \| null | 否 | 章节 id |
| `outline_id` | ID \| null | 否 | 大纲 id |
| `action` | string \| null | 否 | 动作 |
| `input_prompt` | string \| null | 否 | 输入提示 |
| `output_text` | string \| null | 否 | 输出文本 |
| `model_name` | string \| null | 否 | 模型名 |
| `status` | string \| null | 否 | 状态 |
| `error_message` | string \| null | 否 | 错误信息 |

响应 `data`：生成日志，字段同列表。

### `GET /api/v1/novels/{novel_id}/generation-logs/{id}`

请求 path：`novel_id` 小说 id，`id` 日志 id。

响应 `data`：生成日志，字段同列表。

## 蓝图与概念对话

Base：`/api/v1/novels/{novel_id}/blueprints`

蓝图响应字段：

| 字段 | 类型 | 说明 |
| --- | --- | --- |
| `id` | ID | 蓝图 id |
| `novel_id` | ID | 小说 id |
| `status` | string | 状态 |
| `title` | string \| null | 标题 |
| `initial_spark` | string \| null | 核心火花 |
| `genre` | string \| null | 类型 |
| `tone` | string \| null | 基调 |
| `prose_style` | string \| null | 文风 |
| `protagonist_name` | string \| null | 主角名 |
| `protagonist_drive` | string \| null | 主角驱动力 |
| `protagonist_flaw` | string \| null | 主角缺陷 |
| `central_conflict` | string \| null | 核心冲突 |
| `antagonist` | string \| null | 对立面 |
| `inciting_incident` | string \| null | 催化事件 |
| `core_theme` | string \| null | 核心主题 |
| `working_titles` | string[] \| null | 备选标题 |
| `expected_chapters` | number \| null | 预期章节 |
| `final_blueprint` | string \| null | 最终蓝图 |
| `created_at` | DateTime | 创建时间 |
| `updated_at` | DateTime | 更新时间 |

消息响应字段：

| 字段 | 类型 | 说明 |
| --- | --- | --- |
| `id` | ID | 消息 id |
| `blueprint_id` | ID | 蓝图 id |
| `role` | string | `user`、`assistant` 等 |
| `content` | string | 内容 |
| `checklist_snapshot` | JsonValue \| null | 清单快照 |
| `created_at` | DateTime | 创建时间 |

### `GET /api/v1/novels/{novel_id}/blueprints`

请求 path：`novel_id` 小说 id。

响应 `data[]`：蓝图，字段见蓝图响应字段。

### `POST /api/v1/novels/{novel_id}/blueprints`

请求 body：

| 字段 | 类型 | 必填 | 说明 |
| --- | --- | --- | --- |
| `initial_message` | string \| null | 否 | 用户初始消息；传入后会立即进行一次概念对话 |

响应 `data`：二元数组 `[Blueprint, ConceptMessage]`。

### `GET /api/v1/novels/{novel_id}/blueprints/{blueprint_id}`

请求 path：`novel_id` 小说 id，`blueprint_id` 蓝图 id。

响应 `data`：蓝图，字段见蓝图响应字段。

### `PUT /api/v1/novels/{novel_id}/blueprints/{blueprint_id}`

请求 body：

| 字段 | 类型 | 必填 | 说明 |
| --- | --- | --- | --- |
| `title` | string \| null | 否 | Patch |
| `initial_spark` | string \| null | 否 | Patch |
| `genre` | string \| null | 否 | Patch |
| `tone` | string \| null | 否 | Patch |
| `prose_style` | string \| null | 否 | Patch |
| `protagonist_name` | string \| null | 否 | Patch |
| `protagonist_drive` | string \| null | 否 | Patch |
| `protagonist_flaw` | string \| null | 否 | Patch |
| `central_conflict` | string \| null | 否 | Patch |
| `antagonist` | string \| null | 否 | Patch |
| `inciting_incident` | string \| null | 否 | Patch |
| `core_theme` | string \| null | 否 | Patch |
| `working_titles` | string[] \| null | 否 | Patch |
| `expected_chapters` | number \| null | 否 | Patch；传数字时必须 `>= 1` |
| `final_blueprint` | string \| null | 否 | Patch |
| `status` | string | 否 | 状态 |

响应 `data`：蓝图，字段见蓝图响应字段。

### `DELETE /api/v1/novels/{novel_id}/blueprints/{blueprint_id}`

请求 path：`novel_id` 小说 id，`blueprint_id` 蓝图 id。

响应：无 `data`。

### `GET /api/v1/novels/{novel_id}/blueprints/{blueprint_id}/completion-status`

请求 path：`novel_id` 小说 id，`blueprint_id` 蓝图 id。

响应 `data`：

| 字段 | 类型 | 说明 |
| --- | --- | --- |
| `is_complete` | boolean | 是否完成 |
| `completion_percentage` | number | 完成百分比 |
| `completed_items` | string[] | 已完成项 |
| `missing_items` | string[] | 未完成项 |
| `checklist.initial_spark` | boolean | 核心火花是否完成 |
| `checklist.genre` | boolean | 类型是否完成 |
| `checklist.tone` | boolean | 基调是否完成 |
| `checklist.prose_style` | boolean | 文风是否完成 |
| `checklist.protagonist` | boolean | 主角是否完成 |
| `checklist.central_conflict` | boolean | 核心冲突是否完成 |
| `checklist.antagonist` | boolean | 对立面是否完成 |
| `checklist.inciting_incident` | boolean | 催化事件是否完成 |
| `checklist.core_theme` | boolean | 核心主题是否完成 |
| `checklist.working_titles` | boolean | 备选标题是否完成 |
| `checklist.expected_chapters` | boolean | 预期章节是否完成 |

### `GET /api/v1/novels/{novel_id}/blueprints/{blueprint_id}/messages`

请求 path：`novel_id` 小说 id，`blueprint_id` 蓝图 id。

响应 `data[]`：消息，字段见消息响应字段。

### `POST /api/v1/novels/{novel_id}/blueprints/{blueprint_id}/messages`

请求 body：

| 字段 | 类型 | 必填 | 说明 |
| --- | --- | --- | --- |
| `content` | string | 是 | 用户消息 |

响应 `data`：二元数组 `[userMessage, assistantMessage]`，消息字段见消息响应字段。

### `POST /api/v1/novels/{novel_id}/blueprints/{blueprint_id}/messages/stream`

请求 body：同发送消息。

响应：`text/event-stream`。每个事件 `data` 是文本片段，结束时发送 `[DONE]`。

### `POST /api/v1/novels/{novel_id}/blueprints/{blueprint_id}/generate`

请求 body：

| 字段 | 类型 | 必填 | 说明 |
| --- | --- | --- | --- |
| `extra_instructions` | string \| null | 否 | 生成最终蓝图的额外要求 |

响应 `data`：蓝图，字段见蓝图响应字段。

### `POST /api/v1/novels/{novel_id}/blueprints/{blueprint_id}/generate/stream`

请求：无 body。

响应：`text/event-stream`。每个事件 `data` 是文本片段，结束时发送 `[DONE]`。

### `POST /api/v1/novels/{novel_id}/blueprints/{blueprint_id}/apply-to-novel`

请求 body：

| 字段 | 类型 | 必填 | 说明 |
| --- | --- | --- | --- |
| `custom_name` | string \| null | 否 | 应用到小说时优先使用的小说名 |

响应：`text/event-stream`，每个事件 `data` 是 JSON：

| `type` | 字段 |
| --- | --- |
| `Started` | `blueprint_id: ID`, `novel_id: ID` |
| `Processing` | `progress: number`, `message: string` |
| `Parsing` | `progress: number` |
| `Saving` | `progress: number` |
| `Completed` | `progress: number`, `result: { novel_id, novel_name, genre, total_chapters, protagonist_name, updated_fields }` |
| `Error` | `message: string` |

结束时发送 `[DONE]`。

## AI 创作 Agent

Base：`/api/v1/novels/{novel_id}/agents/creation`

可用创作阶段：

`novel`、`world`、`cast`、`locations`、`items`、`outline`、`plot_points`、`foreshadowings`、`chapter_draft`、`chapter_qa`、`chapter_state`、`chapter_revision`

通用嵌套响应：

| 类型 | 字段 |
| --- | --- |
| `AgentRecord` | `kind: string`, `id: ID`, `name: string \| null`, `action: string` |
| `AgentStageResult` | `stage: string`, `status: string`, `summary: string`, `records: AgentRecord[]` |
| `BatchStepResult` | `step: string`, `status: string`, `message: string`, `chapter_id: ID \| null`, `version: number \| null`, `generation_log_id: ID \| null` |
| `BatchChapterResult` | `chapter_index: number`, `steps: BatchStepResult[]` |
| `NovelQaIssue` | `category`, `severity`, `message`, `chapter_index`, `related_entity`, `evidence`, `suggestion` |
| `ChapterQaIssue` | `category`, `severity`, `message`, `evidence`, `suggestion` |

### `GET /api/v1/novels/{novel_id}/agents/creation/plan`

请求 path：`novel_id` 小说 id。

响应 `data`：

| 字段 | 类型 | 说明 |
| --- | --- | --- |
| `novel_id` | ID | 小说 id |
| `stages[]` | array | 阶段列表 |
| `stages[].stage` | string | 阶段 |
| `stages[].title` | string | 标题 |
| `stages[].description` | string | 描述 |
| `stages[].writes` | string[] | 写入内容 |
| `stages[].dependencies` | string[] | 依赖阶段 |
| `stages[].approval_gate` | boolean | 是否需要人工确认 |

### `POST /api/v1/novels/{novel_id}/agents/creation/run`

请求 body：

| 字段 | 类型 | 必填 | 说明 |
| --- | --- | --- | --- |
| `stages` | string[] \| null | 否 | 为空则使用默认基础创作阶段 |
| `chapter_count` | number \| null | 否 | 章节数量 |
| `extra_instructions` | string \| null | 否 | 额外要求 |

响应 `data`：

| 字段 | 类型 | 说明 |
| --- | --- | --- |
| `novel_id` | ID | 小说 id |
| `stages` | AgentStageResult[] | 执行结果 |
| `generation_log_id` | ID \| null | 生成日志 id |

### `GET /api/v1/novels/{novel_id}/agents/creation/export`

请求 query：

| 字段 | 类型 | 必填 | 说明 |
| --- | --- | --- | --- |
| `format` | string | 否 | `markdown` 或 `plain_text`，默认 `markdown` |
| `status` | string | 否 | 按章节状态过滤 |
| `include_empty` | boolean | 否 | 是否包含空章节，默认 `false` |
| `include_metadata` | boolean | 否 | 是否包含元信息，默认 `false` |
| `start_chapter_index` | number | 否 | 起始章节 |
| `end_chapter_index` | number | 否 | 结束章节 |

响应 `data`：

| 字段 | 类型 | 说明 |
| --- | --- | --- |
| `novel_id` | ID | 小说 id |
| `title` | string | 小说名 |
| `format` | string | 导出格式 |
| `chapter_count` | number | 章节数 |
| `word_count` | number | 字数 |
| `content` | string | 导出内容 |

### `POST /api/v1/novels/{novel_id}/agents/creation/qa`

请求 body：

| 字段 | 类型 | 必填 | 说明 |
| --- | --- | --- | --- |
| `focus` | string[] \| null | 否 | QA 关注点 |
| `extra_instructions` | string \| null | 否 | 额外要求 |
| `start_chapter_index` | number \| null | 否 | 起始章节 |
| `end_chapter_index` | number \| null | 否 | 结束章节 |
| `max_chapters` | number \| null | 否 | 默认 `80`，限制 `1-120` |

响应 `data`：

| 字段 | 类型 | 说明 |
| --- | --- | --- |
| `novel_id` | ID | 小说 id |
| `checked_chapters` | number | 检查章节数 |
| `word_count` | number | 字数 |
| `overall_score` | number | 总评分 |
| `summary` | string | 总结 |
| `issues` | NovelQaIssue[] | 问题列表 |
| `suggestions` | string[] | 建议 |
| `generation_log_id` | ID \| null | 生成日志 id |

### `POST /api/v1/novels/{novel_id}/agents/creation/revision-plan`

请求 body：

| 字段 | 类型 | 必填 | 说明 |
| --- | --- | --- | --- |
| `focus` | string[] \| null | 否 | 修订关注点 |
| `extra_instructions` | string \| null | 否 | 额外要求 |
| `start_chapter_index` | number \| null | 否 | 起始章节 |
| `end_chapter_index` | number \| null | 否 | 结束章节 |
| `max_chapters` | number \| null | 否 | 默认 `80`，限制 `1-120` |
| `qa_summary` | string \| null | 否 | QA 总结 |
| `qa_issues` | NovelQaIssue[] \| null | 否 | QA 问题 |

响应 `data`：

| 字段 | 类型 | 说明 |
| --- | --- | --- |
| `novel_id` | ID | 小说 id |
| `planned_chapters` | number | 计划章节数 |
| `summary` | string | 计划总结 |
| `tasks[]` | array | 修订任务 |
| `tasks[].chapter_index` | number | 章节序号 |
| `tasks[].priority` | string | 优先级 |
| `tasks[].category` | string | 分类 |
| `tasks[].problem` | string | 问题 |
| `tasks[].revision_goal` | string | 修订目标 |
| `tasks[].constraints` | string[] | 约束 |
| `tasks[].depends_on_chapters` | number[] | 依赖章节 |
| `generation_log_id` | ID \| null | 生成日志 id |

### `POST /api/v1/novels/{novel_id}/agents/creation/revision-plan/run`

请求 body：

| 字段 | 类型 | 必填 | 说明 |
| --- | --- | --- | --- |
| `tasks` | NovelRevisionTask[] | 是 | 修订任务数组，字段同上 |
| `continue_on_error` | boolean \| null | 否 | 出错是否继续 |
| `state_update_after_revision` | boolean \| null | 否 | 修订后是否回写状态 |
| `target_words` | number \| null | 否 | 目标字数 |
| `revision_focus` | string[] \| null | 否 | 修订关注点 |
| `revision_extra_instructions` | string \| null | 否 | 修订额外要求 |
| `state_extra_instructions` | string \| null | 否 | 状态回写额外要求 |

响应 `data`：

| 字段 | 类型 | 说明 |
| --- | --- | --- |
| `novel_id` | ID | 小说 id |
| `planned_chapters` | number | 计划章节数 |
| `task_count` | number | 任务数 |
| `completed_steps` | number | 完成步骤 |
| `failed_steps` | number | 失败步骤 |
| `chapters` | BatchChapterResult[] | 分章节结果 |

### `POST /api/v1/novels/{novel_id}/agents/creation/chapters/{chapter_index}/draft`

请求 body：

| 字段 | 类型 | 必填 | 说明 |
| --- | --- | --- | --- |
| `extra_instructions` | string \| null | 否 | 额外要求 |
| `target_words` | number \| null | 否 | 目标字数 |
| `overwrite` | boolean \| null | 否 | 是否覆盖，默认 `true` |

响应 `data`：

| 字段 | 类型 | 说明 |
| --- | --- | --- |
| `novel_id` | ID | 小说 id |
| `chapter_id` | ID | 章节 id |
| `chapter_index` | number | 章节序号 |
| `title` | string \| null | 标题 |
| `word_count` | number | 字数 |
| `status` | string | 状态 |
| `version` | number | 版本 |
| `generation_log_id` | ID \| null | 生成日志 id |

### `POST /api/v1/novels/{novel_id}/agents/creation/chapters/{chapter_index}/qa`

请求 body：

| 字段 | 类型 | 必填 | 说明 |
| --- | --- | --- | --- |
| `focus` | string[] \| null | 否 | QA 关注点 |
| `extra_instructions` | string \| null | 否 | 额外要求 |

响应 `data`：

| 字段 | 类型 | 说明 |
| --- | --- | --- |
| `novel_id` | ID | 小说 id |
| `chapter_id` | ID | 章节 id |
| `chapter_index` | number | 章节序号 |
| `overall_score` | number | 评分 |
| `summary` | string | 总结 |
| `issues` | ChapterQaIssue[] | 问题 |
| `suggestions` | string[] | 建议 |
| `generation_log_id` | ID \| null | 生成日志 id |

### `POST /api/v1/novels/{novel_id}/agents/creation/chapters/{chapter_index}/state-update`

请求 body：

| 字段 | 类型 | 必填 | 说明 |
| --- | --- | --- | --- |
| `extra_instructions` | string \| null | 否 | 额外要求 |

响应 `data`：

| 字段 | 类型 | 说明 |
| --- | --- | --- |
| `novel_id` | ID | 小说 id |
| `chapter_id` | ID | 章节 id |
| `chapter_index` | number | 章节序号 |
| `updates` | AgentStageResult[] | 回写结果 |
| `generation_log_id` | ID \| null | 生成日志 id |

### `POST /api/v1/novels/{novel_id}/agents/creation/chapters/{chapter_index}/revise`

请求 body：

| 字段 | 类型 | 必填 | 说明 |
| --- | --- | --- | --- |
| `focus` | string[] \| null | 否 | 修订关注点 |
| `extra_instructions` | string \| null | 否 | 额外要求 |
| `target_words` | number \| null | 否 | 目标字数 |

响应 `data`：

| 字段 | 类型 | 说明 |
| --- | --- | --- |
| `novel_id` | ID | 小说 id |
| `chapter_id` | ID | 章节 id |
| `chapter_index` | number | 章节序号 |
| `title` | string \| null | 标题 |
| `word_count` | number | 字数 |
| `status` | string | 状态 |
| `version` | number | 版本 |
| `change_note` | string \| null | 变更说明 |
| `generation_log_id` | ID \| null | 生成日志 id |

### `POST /api/v1/novels/{novel_id}/agents/creation/chapters/batch`

请求 body：

| 字段 | 类型 | 必填 | 说明 |
| --- | --- | --- | --- |
| `start_chapter_index` | number | 是 | 起始章节 |
| `end_chapter_index` | number | 是 | 结束章节 |
| `draft` | boolean \| null | 否 | 是否生成草稿，默认 `true` |
| `qa` | boolean \| null | 否 | 是否 QA，默认 `false` |
| `state_update` | boolean \| null | 否 | 是否状态回写，默认 `true` |
| `revise` | boolean \| null | 否 | 是否修订，默认 `false` |
| `state_update_after_revision` | boolean \| null | 否 | 修订后状态回写，默认 `false` |
| `continue_on_error` | boolean \| null | 否 | 出错是否继续，默认 `false` |
| `overwrite` | boolean \| null | 否 | 草稿是否覆盖 |
| `target_words` | number \| null | 否 | 目标字数 |
| `draft_extra_instructions` | string \| null | 否 | 草稿额外要求 |
| `qa_focus` | string[] \| null | 否 | QA 关注点 |
| `qa_extra_instructions` | string \| null | 否 | QA 额外要求 |
| `state_extra_instructions` | string \| null | 否 | 状态回写额外要求 |
| `revision_focus` | string[] \| null | 否 | 修订关注点 |
| `revision_extra_instructions` | string \| null | 否 | 修订额外要求 |

响应 `data`：

| 字段 | 类型 | 说明 |
| --- | --- | --- |
| `novel_id` | ID | 小说 id |
| `start_chapter_index` | number | 起始章节 |
| `end_chapter_index` | number | 结束章节 |
| `completed_steps` | number | 完成步骤 |
| `failed_steps` | number | 失败步骤 |
| `chapters` | BatchChapterResult[] | 分章节结果 |

### `POST /api/v1/novels/{novel_id}/agents/creation/chapters/batch/stream`

请求 body：同批量章节接口。

响应：`text/event-stream`。每个事件 `data` 是 JSON：

| `type` | 字段 |
| --- | --- |
| `started` | `novel_id`, `start_chapter_index`, `end_chapter_index` |
| `chapter_started` | `chapter_index` |
| `step_finished` | `chapter_index`, `result: BatchStepResult` |
| `chapter_finished` | `chapter_index`, `steps: BatchStepResult[]` |
| `error` | `chapter_index: number \| null`, `step: string \| null`, `message` |
| `finished` | `completed_steps`, `failed_steps` |

### 后台任务接口

后台任务状态：`queued`、`running`、`cancel_requested`、`cancelled`、`succeeded`、`completed_with_errors`、`failed`。

任务详情响应字段：

| 字段 | 类型 | 说明 |
| --- | --- | --- |
| `id` | ID | 任务 id |
| `novel_id` | ID | 小说 id |
| `user_id` | UUID | 用户 id |
| `job_type` | string | 任务类型 |
| `status` | string | 状态 |
| `progress_completed` | number | 已完成进度 |
| `progress_total` | number | 总进度 |
| `request_payload` | JsonValue | 请求快照 |
| `result_payload` | JsonValue \| null | 结果快照 |
| `error_message` | string \| null | 错误信息 |
| `started_at` | DateTime \| null | 开始时间 |
| `finished_at` | DateTime \| null | 完成时间 |
| `created_at` | DateTime | 创建时间 |
| `updated_at` | DateTime | 更新时间 |

#### `GET /api/v1/novels/{novel_id}/agents/creation/jobs`

请求 query：

| 字段 | 类型 | 必填 | 说明 |
| --- | --- | --- | --- |
| `page` | number | 否 | 分页 |
| `per_page` | number | 否 | 分页 |
| `status` | string | 否 | 状态过滤 |
| `job_type` | string | 否 | 类型过滤 |

响应 `data`：分页对象，`data[]` 每项字段等同任务详情，但没有 `request_payload/result_payload`，改为：

| 字段 | 类型 | 说明 |
| --- | --- | --- |
| `has_result_payload` | boolean | 是否有结果 payload |

其他字段：`id`、`novel_id`、`user_id`、`job_type`、`status`、`progress_completed`、`progress_total`、`error_message`、`started_at`、`finished_at`、`created_at`、`updated_at`。

#### `GET /api/v1/novels/{novel_id}/agents/creation/jobs/{job_id}`

请求 path：`job_id` 任务 id。

响应 `data`：任务详情。

#### `POST /api/v1/novels/{novel_id}/agents/creation/jobs/{job_id}/cancel`

请求：无 body。

响应 `data`：任务详情。

#### `POST /api/v1/novels/{novel_id}/agents/creation/jobs/{job_id}/retry`

请求：无 body。

响应 `data`：新任务详情。

#### `GET /api/v1/novels/{novel_id}/agents/creation/jobs/{job_id}/resume-preview`

请求：无 body。

响应 `data`：

| 字段 | 类型 | 说明 |
| --- | --- | --- |
| `job_id` | ID | 原任务 id |
| `job_type` | string | 原任务类型 |
| `status` | string | 原任务状态 |
| `resumable` | boolean | 是否可续跑 |
| `reason` | string \| null | 不可续跑原因 |
| `resume_job_type` | string \| null | 续跑任务类型 |
| `resume_endpoint` | string \| null | 推荐续跑接口 |
| `request_payload` | JsonValue \| null | 续跑请求 |
| `completed_stages` | string[] | 已完成阶段 |
| `completed_chapters` | number[] | 已完成章节 |

#### `POST /api/v1/novels/{novel_id}/agents/creation/jobs/{job_id}/resume`

请求：无 body。

响应 `data`：新任务详情。

#### `GET /api/v1/novels/{novel_id}/agents/creation/jobs/{job_id}/events`

请求 query：

| 字段 | 类型 | 必填 | 说明 |
| --- | --- | --- | --- |
| `after_event_id` | number | 否 | 默认 `0` |
| `limit` | number | 否 | 默认 `100`，限制 `1-500` |

响应 `data`：

| 字段 | 类型 | 说明 |
| --- | --- | --- |
| `job_id` | ID | 任务 id |
| `after_event_id` | number | 本次查询游标 |
| `limit` | number | 本次查询限制 |
| `next_after_event_id` | number | 下一次查询游标 |
| `has_more` | boolean | 是否还有更多 |
| `events[].id` | ID | 事件 id |
| `events[].job_id` | ID | 任务 id |
| `events[].event_type` | string | 事件类型 |
| `events[].payload` | JsonValue | 事件内容 |
| `events[].created_at` | DateTime | 创建时间 |

#### `GET /api/v1/novels/{novel_id}/agents/creation/jobs/{job_id}/events/stream`

请求 query：同任务事件列表。

响应：`text/event-stream`。SSE event 名为 `event_type`，每个 `data` 是任务事件 JSON。

#### 创建后台任务

| 路由 | 请求 body | 响应 |
| --- | --- | --- |
| `POST /api/v1/novels/{novel_id}/agents/creation/jobs/creation-run` | 同 `/run` | 任务详情 |
| `POST /api/v1/novels/{novel_id}/agents/creation/jobs/chapter-batch` | 同 `/chapters/batch` | 任务详情 |
| `POST /api/v1/novels/{novel_id}/agents/creation/jobs/novel-qa` | 同 `/qa` | 任务详情 |
| `POST /api/v1/novels/{novel_id}/agents/creation/jobs/revision-plan` | 同 `/revision-plan` | 任务详情 |
| `POST /api/v1/novels/{novel_id}/agents/creation/jobs/revision-run` | 同 `/revision-plan/run` | 任务详情 |

#### `POST /api/v1/novels/{novel_id}/agents/creation/jobs/full-pipeline/preview`

请求 body：

| 字段 | 类型 | 必填 | 说明 |
| --- | --- | --- | --- |
| `creation_run` | boolean \| null | 否 | 是否执行基础创作，默认 `true` |
| `chapter_batch` | boolean \| null | 否 | 是否执行章节批处理，默认 `true` |
| `novel_qa` | boolean \| null | 否 | 是否执行整书 QA，默认 `true` |
| `revision_plan` | boolean \| null | 否 | 是否生成修订计划，默认 `true` |
| `revision_run` | boolean \| null | 否 | 是否执行修订 |
| `export` | boolean \| null | 否 | 是否导出，默认 `true` |
| `continue_on_error` | boolean \| null | 否 | 出错是否继续 |
| `creation_run_request` | object \| null | 否 | 同 `/run` body |
| `chapter_batch_request` | object \| null | 否 | 同 `/chapters/batch` body |
| `novel_qa_request` | object \| null | 否 | 同 `/qa` body |
| `revision_plan_request` | object \| null | 否 | 同 `/revision-plan` body |
| `revision_run_request` | object \| null | 否 | 同 `/revision-plan/run` body |
| `export_query` | object \| null | 否 | 同 `/export` query |

响应 `data`：

| 字段 | 类型 | 说明 |
| --- | --- | --- |
| `novel_id` | ID | 小说 id |
| `start_chapter_index` | number | 起始章节 |
| `end_chapter_index` | number | 结束章节 |
| `continue_on_error` | boolean | 出错是否继续 |
| `progress_total` | number | 总进度 |
| `stages[].step` | string | 步骤 |
| `stages[].title` | string | 标题 |
| `stages[].progress_weight` | number | 进度权重 |
| `stages[].status` | string | 状态 |
| `stages[].message` | string | 信息 |
| `stages[].request` | JsonValue \| null | 请求 |

#### `POST /api/v1/novels/{novel_id}/agents/creation/jobs/full-pipeline`

请求 body：同完整流水线预览。

响应 `data`：任务详情。

## AI 工具

Base：`/api/v1/tools`

工具响应字段：

| 字段 | 类型 | 说明 |
| --- | --- | --- |
| `id` | ID | 工具 id |
| `name` | string | 工具名 |
| `description` | string | 描述 |
| `parameters` | JsonValue | JSON Schema 参数 |
| `is_builtin` | boolean | 是否内置 |
| `is_enabled` | boolean | 是否启用 |
| `created_at` | DateTime | 创建时间 |
| `updated_at` | DateTime | 更新时间 |

### `GET /api/v1/tools`

请求：无。

响应 `data[]`：工具，字段见工具响应字段。

### `POST /api/v1/tools`

权限：管理员。

请求 body：

| 字段 | 类型 | 必填 | 说明 |
| --- | --- | --- | --- |
| `name` | string | 是 | 长度 `1-100`，创建后不可修改 |
| `description` | string | 是 | 长度 `1-500` |
| `parameters` | JsonValue | 是 | JSON Schema 参数定义 |

响应 `data`：工具，字段见工具响应字段。

### `GET /api/v1/tools/{tool_id}`

请求 path：`tool_id` 工具 id。

响应 `data`：工具，字段见工具响应字段。

### `PUT /api/v1/tools/{tool_id}`

权限：管理员。

请求 body：

| 字段 | 类型 | 必填 | 说明 |
| --- | --- | --- | --- |
| `description` | string | 否 | 长度 `1-500` |
| `parameters` | JsonValue | 否 | JSON Schema 参数定义 |
| `is_enabled` | boolean | 否 | 是否启用 |

响应 `data`：工具，字段见工具响应字段。

### `DELETE /api/v1/tools/{tool_id}`

权限：管理员。内置工具不能删除。

请求 path：`tool_id` 工具 id。

响应：无 `data`。

## 前端校验建议

| 约束 | 建议 |
| --- | --- |
| `chapter_index` | 大纲和章节从 `1` 开始 |
| `total_chapters` | 允许 `0`，不允许负数 |
| `target_words_per_chapter` | 必须大于 `0` |
| 道具冷却、耐久 | 不允许负数 |
| `characters.name`、`locations.name`、`items.name` | 同一本小说内唯一 |
| `forces.name` | 同一本小说内唯一 |
| 引用 id | 角色、势力、地点、章节、大纲、道具引用都必须属于当前小说 |
| `allow_registration` | 管理端用开关控件，提交字符串 `"true"` 或 `"false"` |
