use rusqlite::Connection;
use bcrypt::{hash, DEFAULT_COST};
use uuid::Uuid;
use chrono::Utc;

pub fn seed_data(conn: &Connection) {
    let count: i64 = conn.query_row("SELECT COUNT(*) FROM users", [], |row| row.get(0)).unwrap_or(0);
    if count > 0 {
        return;
    }

    let now = Utc::now().to_rfc3339();

    let users = vec![
        ("admin", "admin@example.com", "admin123", "管理员", "admin"),
        ("zhangsan", "zhangsan@example.com", "user123", "张三", "user"),
        ("lisi", "lisi@example.com", "user123", "李四", "user"),
        ("wangwu", "wangwu@example.com", "user123", "王五", "user"),
    ];

    let mut user_ids: Vec<String> = Vec::new();

    for (username, email, pwd, display, role) in &users {
        let id = Uuid::new_v4().to_string();
        let password_hash = hash(pwd, DEFAULT_COST).unwrap();
        conn.execute(
            "INSERT INTO users (id, username, email, password_hash, display_name, role, created_at) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
            rusqlite::params![id, username, email, password_hash, display, role, now],
        ).expect("Failed to insert user");
        user_ids.push(id);
    }

    let documents = vec![
        ("项目需求文档", "本文档描述了项目的核心需求，包括用户管理、文档编辑、协作功能等模块的详细说明。\n\n## 1. 用户管理\n系统需要支持用户注册、登录、权限管理等功能。\n\n## 2. 文档编辑\n支持富文本编辑、实时保存、版本管理。\n\n## 3. 协作功能\n支持多人同时编辑、评论、批注。", "draft", "需求文档"),
        ("技术架构设计", "本文档描述了系统的技术架构设计，采用 Rust + Actix-web 作为后端框架。\n\n## 技术栈\n- 后端：Rust / Actix-web\n- 数据库：SQLite\n- 模板引擎：Tera\n\n## 架构图\n前端 -> Actix-web -> SQLite", "published", "技术文档"),
        ("API 接口文档", "本文档列出了所有 REST API 接口的详细说明。\n\n## 用户接口\n- POST /login\n- POST /register\n- GET /logout\n\n## 文档接口\n- GET /documents\n- POST /documents/create\n- GET /documents/:id", "draft", "技术文档"),
        ("会议纪要 - 2024Q1", "2024年第一季度项目会议纪要。\n\n## 参会人员\n张三、李四、王五\n\n## 会议内容\n1. 确认项目时间线\n2. 分配开发任务\n3. 讨论技术选型", "published", "会议记录"),
        ("产品发布计划", "产品发布计划和时间线安排。\n\n## V1.0 目标\n- 基础文档编辑功能\n- 用户认证\n- 权限管理\n\n## V2.0 目标\n- 实时协作\n- 评论批注\n- 版本对比", "draft", "计划文档"),
        ("测试报告 - 第一轮", "第一轮功能测试报告。\n\n## 测试范围\n- 用户注册登录\n- 文档创建编辑\n- 权限控制\n\n## 测试结果\n- 通过: 45\n- 失败: 3\n- 待修复: 3", "published", "测试文档"),
        ("团队协作规范", "团队协作开发规范文档。\n\n## 代码规范\n- 使用 Rust 2021 Edition\n- 遵循 clippy 建议\n\n## Git 规范\n- 分支命名: feature/xxx, fix/xxx\n- 提交信息格式: type(scope): message", "published", "规范文档"),
        ("数据库设计文档", "数据库表结构设计说明。\n\n## users 表\n- id: TEXT PRIMARY KEY\n- username: TEXT UNIQUE\n- email: TEXT UNIQUE\n\n## documents 表\n- id: TEXT PRIMARY KEY\n- title: TEXT\n- content: TEXT\n- owner_id: TEXT FK", "draft", "技术文档"),
    ];

    let mut doc_ids: Vec<String> = Vec::new();
    let owner_indices = [0usize, 0, 1, 1, 2, 2, 0, 1];

    for (i, (title, content, status, category)) in documents.iter().enumerate() {
        let id = Uuid::new_v4().to_string();
        let owner_id = &user_ids[owner_indices[i]];
        conn.execute(
            "INSERT INTO documents (id, title, content, owner_id, status, category, created_at, updated_at) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)",
            rusqlite::params![id, title, content, owner_id, status, category, now, now],
        ).expect("Failed to insert document");
        doc_ids.push(id);
    }

    let comments_data: Vec<(usize, usize, &str, i32)> = vec![
        (0, 1, "需求文档的第二部分需要补充更多细节", 50),
        (0, 2, "建议增加性能需求章节", 120),
        (1, 2, "架构图建议使用 Mermaid 语法", 80),
        (1, 3, "是否需要考虑微服务架构？", 150),
        (2, 1, "API 文档需要补充请求和响应示例", 200),
        (2, 3, "建议增加错误码说明", 300),
        (3, 2, "会议纪要缺少下次会议时间", 100),
        (4, 1, "V2.0 的时间节点需要确认", 180),
        (4, 3, "建议增加 V3.0 规划", 250),
        (5, 2, "失败的测试用例需要详细说明", 160),
        (5, 1, "建议增加性能测试部分", 220),
        (6, 3, "Git 规范可以参考 Conventional Commits", 140),
        (6, 2, "代码规范部分可以更详细", 90),
        (7, 1, "建议增加索引设计说明", 170),
        (7, 3, "是否需要考虑数据迁移方案？", 230),
    ];

    for (doc_idx, user_idx, content, position) in &comments_data {
        let id = Uuid::new_v4().to_string();
        conn.execute(
            "INSERT INTO comments (id, document_id, user_id, content, position, resolved, created_at) VALUES (?1, ?2, ?3, ?4, ?5, 0, ?6)",
            rusqlite::params![id, doc_ids[*doc_idx], user_ids[*user_idx], content, position, now],
        ).expect("Failed to insert comment");
    }

    for (i, doc_id) in doc_ids.iter().enumerate() {
        let doc_content: String = conn.query_row(
            "SELECT content FROM documents WHERE id = ?1",
            rusqlite::params![doc_id],
            |row| row.get(0),
        ).unwrap_or_default();

        let versions_data: Vec<(usize, &str)> = if i < 4 {
            vec![
                (0, "初始创建文档"),
                (owner_indices[i], "更新文档内容"),
                (1, "补充章节内容"),
            ]
        } else {
            vec![
                (owner_indices[i], "初始创建文档"),
                (owner_indices[i], "更新文档内容"),
            ]
        };

        for (vi, (user_idx, summary)) in versions_data.iter().enumerate() {
            let id = Uuid::new_v4().to_string();
            let version_num = (vi + 1) as i32;
            let content = if vi == 0 { doc_content.clone() } else { format!("{}\n\n[版本{}更新内容]", doc_content, version_num) };
            conn.execute(
                "INSERT INTO versions (id, document_id, content, version_number, created_by, change_summary, created_at) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
                rusqlite::params![id, doc_id, content, version_num, user_ids[*user_idx], summary, now],
            ).expect("Failed to insert version");
        }
    }

    let permissions_data: Vec<(usize, usize, &str)> = vec![
        (0, 1, "editor"),
        (0, 2, "viewer"),
        (1, 2, "editor"),
        (1, 3, "viewer"),
        (2, 0, "viewer"),
        (2, 3, "editor"),
        (3, 0, "viewer"),
        (4, 1, "editor"),
        (5, 0, "editor"),
        (6, 3, "editor"),
    ];

    for (doc_idx, user_idx, role) in &permissions_data {
        let id = Uuid::new_v4().to_string();
        conn.execute(
            "INSERT INTO permissions (id, document_id, user_id, role, created_at) VALUES (?1, ?2, ?3, ?4, ?5)",
            rusqlite::params![id, doc_ids[*doc_idx], user_ids[*user_idx], role, now],
        ).expect("Failed to insert permission");
    }
}
