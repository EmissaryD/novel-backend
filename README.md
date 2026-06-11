# Novel - AI 小说创作后端

基于 Rust + Axum 的 AI 辅助小说创作平台后端服务。

## 功能特性

### 核心模块

| 模块 | 说明 |
|------|------|
| **Novels** | 小说管理，包含基本信息、世界观、大纲概述 |
| **Outlines** | 章节大纲管理，规划每章的目标、冲突、转折 |
| **Chapters** | 章节正文管理，支持多版本历史 |
| **Characters** | 角色管理，包含性格、背景、能力等详细设定 |
| **Forces** | 势力/组织管理 |
| **Locations** | 地点管理，支持层级关系 |
| **Items** | 道具管理，包含状态、稀有度等属性 |
| **Plot Points** | 剧情点管理，追踪主线/支线发展 |
| **Foreshadowings** | 伏笔管理，记录埋设与回收 |
| **World Settings** | 世界观设定，分类管理各类设定 |
| **Generation Logs** | AI 生成日志，记录每次生成内容 |
| **Creation Agents** | AI 创作编排，串联蓝图、设定、人物、章节纲和正文生成 |


## 技术栈

- **Web 框架**: [Axum](https://github.com/tokio-rs/axum) 0.8
- **数据库**: PostgreSQL + [SQLx](https://github.com/launchbadge/sqlx)
- **会话存储**: Redis (tower-sessions-redis-store)
- **异步运行时**: [Tokio](https://tokio.rs/)
- **日志**: tracing + tracing-subscriber

## 快速开始

### 环境要求

- Rust 1.85+ (edition 2024)
- PostgreSQL 15+
- Redis 7+

### 配置环境变量

创建 `.env` 文件：

```env
# 应用配置
APP_NAME=novel
APP_ENV=development
APP_LOG_LEVEL=info
APP_HOST=127.0.0.1
APP_PORT=3000

# 数据库
DATABASE_URL=postgresql://user:password@localhost:5432/novel
DATABASE_MAX_CONNECTIONS=10

# Redis
REDIS_URL=redis://127.0.0.1:6379
REDIS_POOL_SIZE=10

# JWT 认证
JWT_SECRET=your-secret-key
JWT_ISSUER=novel-api
JWT_AUDIENCE=novel-client
JWT_ACCESS_TTL_SECS=3600
SESSION_TTL_SECS=86400
SESSION_COOKIE_NAME=novel_session

# CORS
APP_ALLOW_ORIGINS=http://localhost:3000|http://localhost:5173
APP_ALLOW_HEADERS=content-type|authorization

# AI 配置
OPENAI_API_KEY=your-api-key
OPENAI_BASE_URL=https://api.openai.com/v1
OPENAI_MODEL=gpt-4o
```

### 运行服务

```bash
# 安装依赖并运行
cargo run

# 或使用 Docker Compose
docker-compose up -d
```

服务启动后访问 http://127.0.0.1:3000/health 检查状态。

## API 文档

### 认证接口

| 方法 | 路径 | 说明 |
|------|------|------|
| POST | `/api/v1/auth/register` | 用户注册 |
| POST | `/api/v1/auth/login` | 用户登录 |
| POST | `/api/v1/auth/refresh` | 刷新令牌 |
| POST | `/api/v1/auth/logout` | 退出登录 |

### 小说接口

| 方法 | 路径 | 说明 |
|------|------|------|
| GET | `/api/v1/novels` | 获取小说列表（分页） |
| POST | `/api/v1/novels` | 创建小说 |
| GET | `/api/v1/novels/{id}` | 获取小说详情 |
| PUT | `/api/v1/novels/{id}` | 更新小说 |
| DELETE | `/api/v1/novels/{id}` | 删除小说 |
| GET | `/api/v1/novels/{id}/writing-config` | 获取写作配置 |
| PUT | `/api/v1/novels/{id}/writing-config` | 更新写作配置 |

### 子资源接口

所有子资源都遵循相同的 RESTful 风格：

```
GET    /api/v1/novels/{novel_id}/{resource}          # 列表（分页）
POST   /api/v1/novels/{novel_id}/{resource}          # 创建
GET    /api/v1/novels/{novel_id}/{resource}/{id}     # 详情
PUT    /api/v1/novels/{novel_id}/{resource}/{id}     # 更新
DELETE /api/v1/novels/{novel_id}/{resource}/{id}     # 删除
```

支持的子资源：
- `outlines` - 大纲
- `chapters` - 章节
- `characters` - 角色
- `forces` - 势力
- `world-settings` - 世界观设定
- `locations` - 地点
- `items` - 道具
- `plot-points` - 剧情点
- `foreshadowings` - 伏笔
- `generation-logs` - 生成日志

### AI 创作 Agent

| 方法 | 路径 | 说明 |
|------|------|------|
| GET | `/api/v1/novels/{novel_id}/agents/creation/plan` | 获取创作流程、依赖和人工确认点 |
| POST | `/api/v1/novels/{novel_id}/agents/creation/run` | 生成并落库作品定位、世界设定、人物势力、地点、物品、章节纲、剧情点、伏笔 |
| POST | `/api/v1/novels/{novel_id}/agents/creation/qa` | 对已生成章节进行整书连续性、伏笔、人物、物品和节奏 QA |
| POST | `/api/v1/novels/{novel_id}/agents/creation/revision-plan` | 基于整书 QA 和章节样本生成逐章修订任务计划，不直接改写正文 |
| POST | `/api/v1/novels/{novel_id}/agents/creation/revision-plan/run` | 按逐章修订任务计划执行正文修订，可选修订后状态回写 |
| GET | `/api/v1/novels/{novel_id}/agents/creation/export` | 按章节范围汇编已生成章节，导出 `markdown` 或 `plain_text` 内容，可附带章节元数据 |
| POST | `/api/v1/novels/{novel_id}/agents/creation/chapters/batch` | 批量执行章节草稿、QA、状态回写、修订等流水线步骤 |
| POST | `/api/v1/novels/{novel_id}/agents/creation/chapters/batch/stream` | 以 SSE 输出批量章节流水线进度 |
| POST | `/api/v1/novels/{novel_id}/agents/creation/jobs/creation-run` | 创建可查询的后台基础创作任务 |
| POST | `/api/v1/novels/{novel_id}/agents/creation/jobs/full-pipeline/preview` | 预览完整创作流水线的派生配置、阶段顺序和预计进度，不创建任务 |
| POST | `/api/v1/novels/{novel_id}/agents/creation/jobs/full-pipeline` | 创建可查询的完整创作流水线任务，串联基础创作、章节生成、整书 QA、修订计划和修订执行 |
| POST | `/api/v1/novels/{novel_id}/agents/creation/jobs/chapter-batch` | 创建可查询的后台章节批处理任务 |
| POST | `/api/v1/novels/{novel_id}/agents/creation/jobs/novel-qa` | 创建可查询的后台整书 QA 任务 |
| POST | `/api/v1/novels/{novel_id}/agents/creation/jobs/revision-plan` | 创建可查询的后台整书修订计划任务 |
| POST | `/api/v1/novels/{novel_id}/agents/creation/jobs/revision-run` | 创建可查询的后台整书修订执行任务 |
| GET | `/api/v1/novels/{novel_id}/agents/creation/jobs` | 分页查询后台任务，可按 `job_type`、`status` 过滤 |
| GET | `/api/v1/novels/{novel_id}/agents/creation/jobs/{job_id}` | 查询后台任务状态、进度和结果 |
| POST | `/api/v1/novels/{novel_id}/agents/creation/jobs/{job_id}/cancel` | 取消排队中或运行中的后台任务 |
| POST | `/api/v1/novels/{novel_id}/agents/creation/jobs/{job_id}/retry` | 基于原请求重试失败、部分失败或已取消的后台任务 |
| POST | `/api/v1/novels/{novel_id}/agents/creation/jobs/{job_id}/resume` | 基于续跑预览创建只覆盖未完成阶段/章节的新后台任务 |
| GET | `/api/v1/novels/{novel_id}/agents/creation/jobs/{job_id}/resume-preview` | 预览失败、部分失败或已取消任务的续跑请求，不创建新任务 |
| GET | `/api/v1/novels/{novel_id}/agents/creation/jobs/{job_id}/events` | 查询后台任务事件流，可用 `after_event_id` 增量拉取，并返回 `next_after_event_id` / `has_more` 游标元数据 |
| GET | `/api/v1/novels/{novel_id}/agents/creation/jobs/{job_id}/events/stream` | 以 SSE 实时推送后台任务事件，任务结束后自动关闭 |
| POST | `/api/v1/novels/{novel_id}/agents/creation/chapters/{chapter_index}/draft` | 基于当前 story bible 和章节纲生成单章正文 |
| POST | `/api/v1/novels/{novel_id}/agents/creation/chapters/{chapter_index}/qa` | 检查章节连续性、人物动机、物品状态、剧情点、伏笔和文风一致性 |
| POST | `/api/v1/novels/{novel_id}/agents/creation/chapters/{chapter_index}/state-update` | 从章节正文抽取事实变化并回写人物、物品、剧情点、伏笔 |
| POST | `/api/v1/novels/{novel_id}/agents/creation/chapters/{chapter_index}/revise` | 审校并修订章节正文，写入章节版本 |

后台任务由当前服务进程执行。服务启动时会自动将上次进程遗留的 `queued`、`running` 或 `cancel_requested` 任务恢复到 `failed` 或 `cancelled` 终态，并写入任务事件；需要继续执行时可调用 retry 接口按原请求重新创建任务，或调用 resume-preview / resume 预览并创建只覆盖未完成阶段/章节的续跑任务。任务列表接口只返回摘要和 `has_result_payload` 标记，完整 `request_payload` / `result_payload` 通过任务详情接口获取。同一本小说同一时间只允许一个写入型后台任务运行，包括基础创作、章节批处理、修订执行和完整流水线。基础创作会逐阶段写入进度和事件，完整流水线的基础创作阶段会额外写入 `bootstrap_stage_finished` 子事件。章节批处理和修订执行会在章节步骤之间响应取消请求，并保留已完成步骤的进度、事件和可查询的部分结果。

完整流水线默认启用基础创作、章节流水线、整书 QA、修订计划，并随修订计划启用修订执行；导出默认关闭。显式提供 `revision_run_request` 或 `export_query` 会启用对应阶段，除非 `revision_run` 或 `export` 明确设置为 `false`。

`run` 默认执行完整基础阶段，可通过 `stages` 限定：

```json
{
  "chapter_count": 30,
  "stages": ["novel", "world", "cast", "outline"],
  "extra_instructions": "偏群像叙事，节奏紧凑"
}
```

### 分页参数

列表接口支持分页查询：

```
GET /api/v1/novels?page=1&per_page=20
```

响应格式：

```json
{
  "code": 200,
  "message": "获取成功",
  "data": {
    "data": [...],
    "pagination": {
      "page": 1,
      "per_page": 20,
      "total": 100,
      "total_pages": 5
    }
  }
}
```

## 项目结构

```
src/
├── main.rs              # 入口点
├── app.rs               # 应用构建
├── state.rs             # 应用状态
├── config/              # 配置管理
├── common/              # 公共模块
│   ├── error.rs         # 错误处理
│   ├── extractor.rs     # 自定义提取器
│   ├── pagination.rs    # 分页工具
│   └── response.rs      # 响应格式
├── features/            # 业务模块
│   ├── auth/            # 认证
│   ├── novels/          # 小说
│   ├── chapters/        # 章节
│   ├── characters/      # 角色
│   ├── forces/          # 势力
│   ├── outlines/        # 大纲
│   ├── locations/       # 地点
│   ├── items/           # 道具
│   ├── plot_points/     # 剧情点
│   ├── foreshadowings/  # 伏笔
│   ├── world_settings/  # 世界观
│   ├── generation_logs/ # 生成日志
│   └── users/           # 用户
├── middleware/          # 中间件
│   └── cors.rs          # CORS 配置
└── pkg/                 # 工具包
    ├── ai.rs            # AI 调用
    ├── crypto.rs        # 密码加密
    └── jwt.rs           # JWT 处理
```

## 数据库迁移

```bash
# 运行迁移
sqlx migrate run

# 创建新迁移
sqlx migrate add <migration_name>
```

## 测试

使用 VS Code REST Client 测试 API，详见 `api.http` 文件。

## License

MIT
