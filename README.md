# 文档协作系统

## 项目简介

文档协作系统是一个基于 Rust / Actix-web 构建的全功能文档协作平台，支持多人协作编辑、评论批注、版本管理和权限控制。系统采用 SQLite 作为存储引擎，Tera 作为模板引擎，提供完整的 Web 界面。

## 适用场景

- 团队内部文档协作与知识管理
- 技术文档的版本追踪与评审
- 项目需求文档的多人协作编写
- 会议纪要、计划文档的统一管理
- 需要权限控制的文档共享场景

## 核心功能

1. **文档管理**：创建、编辑、删除文档，支持分类和状态管理（草稿/已发布/已归档）
2. **协作编辑**：多人可同时参与文档编辑，支持按位置添加评论和批注
3. **评论批注**：对文档特定位置添加评论，支持标记已解决/待处理状态
4. **版本管理**：自动保存文档版本历史，支持版本对比（diff）和版本回溯
5. **权限控制**：基于角色的权限管理（所有者/编辑者/查看者），文档所有者可分配协作者权限
6. **仪表盘**：展示文档统计、评论统计、待处理事项等概览信息
7. **搜索过滤**：支持按关键词和分类搜索文档

## 技术栈

- **后端框架**：Rust / Actix-web 4.x
- **数据库**：SQLite（通过 rusqlite）
- **模板引擎**：Tera
- **身份认证**：actix-identity + actix-session（Cookie-based）
- **密码加密**：bcrypt
- **前端**：原生 HTML/CSS/JavaScript

## 目录结构

```
repo/
├── Cargo.toml
├── src/
│   ├── main.rs              # 服务器入口，路由配置
│   ├── config/
│   │   ├── mod.rs
│   │   ├── app.rs           # 应用配置
│   │   ├── database.rs      # 数据库初始化与建表
│   │   └── seed.rs          # 种子数据
│   ├── middleware/
│   │   ├── mod.rs
│   │   └── auth.rs          # Cookie 认证中间件
│   ├── models/
│   │   ├── mod.rs
│   │   ├── user.rs          # 用户模型
│   │   ├── document.rs      # 文档模型
│   │   ├── comment.rs       # 评论模型
│   │   ├── version.rs       # 版本模型
│   │   └── permission.rs    # 权限模型
│   ├── services/
│   │   ├── mod.rs
│   │   ├── user_service.rs      # 用户服务
│   │   ├── document_service.rs  # 文档服务
│   │   ├── comment_service.rs   # 评论服务
│   │   ├── version_service.rs   # 版本服务
│   │   └── permission_service.rs # 权限服务
│   └── handlers/
│       ├── mod.rs
│       ├── home.rs          # 仪表盘处理器
│       ├── auth.rs          # 认证处理器
│       ├── document.rs      # 文档处理器
│       ├── comment.rs       # 评论处理器
│       ├── version.rs       # 版本处理器
│       └── permission.rs    # 权限处理器
├── templates/
│   ├── base.html
│   ├── index.html
│   ├── auth/
│   │   ├── login.html
│   │   └── register.html
│   ├── documents/
│   │   ├── list.html
│   │   ├── detail.html
│   │   ├── create.html
│   │   └── edit.html
│   ├── comments/
│   │   └── list.html
│   ├── versions/
│   │   ├── list.html
│   │   └── detail.html
│   └── partials/
│       ├── header.html
│       └── footer.html
└── static/
    ├── css/style.css
    └── js/main.js
```

## Docker 启动方式

```bash
# 构建镜像
docker build -t pub-doc-collab .

# 运行容器
docker run -d -p 8080:8080 -p 2222:22 pub-doc-collab

# 访问应用
# 浏览器打开 http://localhost:8080
```

## 本地启动方式

```bash
# 进入项目目录
cd repo

# 构建并运行
cargo run --release

# 或开发模式
cargo run
```

应用将在 `http://localhost:8080` 启动。

## 默认账号

| 用户名 | 密码 | 角色 | 显示名称 |
|--------|------|------|----------|
| admin | admin123 | 管理员 | 管理员 |
| zhangsan | user123 | 普通用户 | 张三 |
| lisi | user123 | 普通用户 | 李四 |
| wangwu | user123 | 普通用户 | 王五 |

## 种子数据

系统启动时自动初始化以下种子数据：

- 4 个用户（含 1 个管理员）
- 8 篇文档（涵盖需求文档、技术文档、会议记录等多种分类）
- 15 条评论（含已解决和待处理状态）
- 20 个版本记录
- 10 条权限记录

## 可扩展方向

- 实时协作编辑（WebSocket 支持）
- Markdown 渲染与预览
- 文档导出（PDF/Word）
- 全文搜索（集成 Tantivy 或类似引擎）
- 文件附件上传与管理
- 操作审计日志
- 邮件通知与消息推送
- API 接口开放（RESTful API）
- 移动端适配优化
- Docker Compose 多服务编排
