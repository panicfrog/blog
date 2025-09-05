-- 插入示例数据

-- 插入示例用户（密码: password123）
INSERT INTO users (username, email, password_hash, role) VALUES
('admin', 'admin@example.com', '$2b$12$LQv3c1yqBWVHxkd0LHAkCOYz6TtxMQJqhN8/LeZeUfkZMBs9kYZP6', 'admin')
ON CONFLICT (email) DO NOTHING;

-- 插入示例文章
INSERT INTO posts (title, slug, content, summary, author, status, published_at) VALUES
('欢迎来到我的博客', 'welcome-to-my-blog', '# 欢迎来到我的博客

这是我的个人博客，我会在这里分享技术文章、生活感悟和各种有趣的内容。

## 关于这个博客

这个博客使用以下技术栈构建：
- **前端**: React + TypeScript + Tailwind CSS
- **后端**: Rust + Axum
- **数据库**: PostgreSQL

## 功能特性

- 📝 文章管理
- 🏷️ 分类和标签系统
- 🌐 响应式设计
- 🔍 搜索功能
- 💾 静态预打包和动态API双模式

感谢您的访问！', '欢迎来到我的个人博客，这里会分享技术文章和生活感悟。', '博主', 'published', CURRENT_TIMESTAMP),
('Rust入门教程', 'rust-getting-started', '# Rust入门教程

Rust是一门系统编程语言，专注于安全、并发和性能。

## 为什么选择Rust？

1. **内存安全**: Rust的所有权系统确保内存安全
2. **高性能**: 与C/C++相当的性能
3. **并发性**: 内置的并发支持
4. **现代化**: 语法简洁，工具链完善

## 安装Rust

```bash
curl --proto ''=https'' --tlsv1.2 -sSf https://sh.rustup.rs | sh
```

## 第一个Rust程序

```rust
fn main() {
    println!("Hello, World!");
}
```

运行：
```bash
rustc main.rs
./main
```

## 基础语法

### 变量
```rust
let x = 5; // 不可变变量
let mut y = 10; // 可变变量
```

### 函数
```rust
fn add(a: i32, b: i32) -> i32 {
    a + b
}
```

### 结构体
```rust
struct Person {
    name: String,
    age: u32,
}
```

## 总结

Rust是一门强大的编程语言，适合系统级编程。虽然学习曲线较陡，但掌握后会受益匪浅。', 'Rust编程语言入门教程，涵盖基础语法和特性。', '博主', 'published', CURRENT_TIMESTAMP),
('React Hooks最佳实践', 'react-hooks-best-practices', '# React Hooks最佳实践

React Hooks是React 16.8引入的新特性，让我们在函数组件中使用状态和其他React特性。

## 常用Hooks

### useState
```javascript
import React, { useState } from 'react';

function Counter() {
    const [count, setCount] = useState(0);
    
    return (
        <div>
            <p>Count: {count}</p>
            <button onClick={() => setCount(count + 1)}>
                Increment
            </button>
        </div>
    );
}
```

### useEffect
```javascript
import React, { useState, useEffect } from 'react';

function DataFetcher() {
    const [data, setData] = useState(null);
    
    useEffect(() => {
        fetch('https://api.example.com/data')
            .then(response => response.json())
            .then(data => setData(data));
    }, []); // 空依赖数组表示只在组件挂载时运行
    
    return <div>{data ? JSON.stringify(data) : 'Loading...'}</div>;
}
```

### useContext
```javascript
import React, { createContext, useContext } from 'react';

const ThemeContext = createContext('light');

function ThemedButton() {
    const theme = useContext(ThemeContext);
    
    return <button className={theme}>Click me</button>;
}
```

## 最佳实践

1. **自定义Hooks**: 将逻辑提取到自定义Hooks中
2. **依赖数组**: 正确使用useEffect的依赖数组
3. **性能优化**: 使用useCallback和useMemo优化性能
4. **错误处理**: 在useEffect中处理错误

## 总结

React Hooks让函数组件更加强大，掌握Hooks是现代React开发的必备技能。', 'React Hooks使用指南和最佳实践分享。', '博主', 'published', CURRENT_TIMESTAMP)
ON CONFLICT (slug) DO NOTHING;

-- 关联文章和分类
INSERT INTO post_category (post_id, category_id)
SELECT p.id, c.id
FROM posts p, categories c
WHERE p.slug = 'welcome-to-my-blog' AND c.slug = 'tech'
ON CONFLICT DO NOTHING;

INSERT INTO post_category (post_id, category_id)
SELECT p.id, c.id
FROM posts p, categories c
WHERE p.slug = 'rust-getting-started' AND c.slug = 'tech'
ON CONFLICT DO NOTHING;

INSERT INTO post_category (post_id, category_id)
SELECT p.id, c.id
FROM posts p, categories c
WHERE p.slug = 'react-hooks-best-practices' AND c.slug = 'tech'
ON CONFLICT DO NOTHING;

-- 关联文章和标签
INSERT INTO post_tag (post_id, tag_id)
SELECT p.id, t.id
FROM posts p, tags t
WHERE p.slug = 'welcome-to-my-blog' AND t.slug IN ('blog', 'react', 'rust')
ON CONFLICT DO NOTHING;

INSERT INTO post_tag (post_id, tag_id)
SELECT p.id, t.id
FROM posts p, tags t
WHERE p.slug = 'rust-getting-started' AND t.slug IN ('rust')
ON CONFLICT DO NOTHING;

INSERT INTO post_tag (post_id, tag_id)
SELECT p.id, t.id
FROM posts p, tags t
WHERE p.slug = 'react-hooks-best-practices' AND t.slug IN ('react', 'typescript')
ON CONFLICT DO NOTHING;