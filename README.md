# 个人博客系统

使用 React + Rust + PostgreSQL 开发的个人博客系统。

## 技术栈

- **前端**: React 18 + TypeScript + Vite + Tailwind CSS
- **后端**: Rust + Axum + SQLx + serde
- **数据库**: PostgreSQL 15
- **部署**: Docker + Docker Compose

## 功能特性

- 📝 文章管理（创建、编辑、删除、发布）
- 🏷️ 分类和标签系统
- 🌐 双模式运行（静态预打包 + 动态API）
- 📱 响应式设计
- 🔍 搜索功能
- 👨‍💻 管理后台

## 项目结构

```
blog/
├── frontend/          # React前端应用
├── backend/           # Rust后端API
├── database/          # 数据库schema和种子数据
├── docker-compose.yml # Docker容器编排
└── README.md
```

## 快速开始

### 使用Docker（推荐）

```bash
# 克隆项目
git clone <repository-url>
cd blog

# 启动所有服务
docker-compose up -d

# 访问应用
# 前端: http://localhost:3000
# 后端API: http://localhost:8080
```

### 本地开发

1. **后端开发**
```bash
cd backend
cargo run
```

2. **前端开发**
```bash
cd frontend
npm install
npm run dev
```

## API文档

### 文章API
- `GET /api/posts` - 获取文章列表
- `GET /api/posts/{id}` - 获取单篇文章
- `POST /api/posts` - 创建文章
- `PUT /api/posts/{id}` - 更新文章
- `DELETE /api/posts/{id}` - 删除文章

### 分类API
- `GET /api/categories` - 获取分类列表

### 标签API
- `GET /api/tags` - 获取标签列表

## 贡献

欢迎提交Issue和Pull Request！

## 许可证

MIT License