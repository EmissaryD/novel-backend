# novel

快速创建一个集成Axum + sqlx + Postgres + Redis的后端脚手架模板。


## 模板使用

1. 安装 `cargo-generate`

```bash
cargo install cargo-generate
```

2. 使用模板生成项目

```bash
cargo generate --git <template-repo-url> --name my-service
```

如果你已经在本地有模板目录，也可以直接：

```bash
cargo generate --path . --name my-service
```

生成后，以下内容会自动替换为你的项目名：

- `Cargo.toml` 中的包名
- `.env.example` 中的 `APP_NAME`、JWT 默认值、数据库名
- `Dockerfile` 中的二进制名
- `compose.yaml` 中的镜像名、容器名、数据库名

## 设计目标

- 以 `features/auth`、`features/users`、`features/system` 为核心的 feature-based 结构
- 使用 `sqlx` 连接 PostgreSQL，并通过 `migrations/` 管理结构变更
- 使用 Redis 托管 `tower-sessions` 会话
- 使用 JWT 作为访问令牌，访问令牌与 Redis Session 绑定
- 提供统一响应体、统一错误处理、基础认证流与用户流

## 目录结构

```text
src
├─app.rs                  # 应用装配
├─common                  # 通用响应、错误、提取器
├─config                  # 环境变量配置
├─features
│ ├─auth                  # 登录、注册、JWT/Session 鉴权
│ ├─system                # 健康检查等系统接口
│ └─users                 # 用户资料与 users 表访问
├─middleware              # CORS 等中间件构建
├─pkg                     # JWT、密码学等基础能力
└─state.rs                # 全局应用状态
migrations                # sqlx migrations
sql                       # 结构预览 SQL
```

## 已提供接口

- `GET /health`
- `POST /api/v1/auth/register`
- `POST /api/v1/auth/login`
- `POST /api/v1/auth/refresh`
- `POST /api/v1/auth/logout`
- `GET /api/v1/me`

## 认证设计

1. 登录成功后：
   - Redis 中写入 Session
   - 响应返回 JWT access token
   - 浏览器获得 Session Cookie
2. 访问受保护接口时：
   - Header 传 `Authorization: Bearer <token>`
   - 同时带上 Session Cookie
   - 服务端校验 JWT 与 Session 是否属于同一用户、同一会话
3. 登出后：
   - Redis Session 被删除
   - 旧 JWT 因失去会话绑定而失效

## 快速开始

1. 复制环境变量文件
   - `.env.example` → `.env`
2. 准备 PostgreSQL 与 Redis
3. 启动服务

```bash
cargo run
```

## 容器化

- 生产/部署镜像定义在 [Dockerfile](Dockerfile)
- 本地一键启动开发依赖与应用的编排文件在 [docker-compose.yaml](docker-compose.yaml)
- 模板元数据定义在 [cargo-generate.toml](cargo-generate.toml)
- Docker 构建上下文忽略规则在 [.dockerignore](.dockerignore)

`docker-compose.yaml` 默认会启动：

- `app`
- `postgres`
- `redis`

其中应用容器会自动使用容器内网络地址：

- PostgreSQL: `postgres:5432`
- Redis: `redis:6379`

如果你要直接用容器编排启动，优先使用 `docker compose`。
