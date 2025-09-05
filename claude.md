# 代码风格指南

## Rust 代码风格

- 使用内联文件模块（不使用 mod.rs 文件系统组织方式）
- 使用 Rust 2024 版本
- 遵循 Rust 官方 clippy 建议
- 使用 `cargo fmt` 进行代码格式化
- 优先使用 `Result<T, E>` 进行错误处理
- 使用 `Option<T>` 处理可能为空的值
- 遵循 Rust 命名约定（snake_case 用于变量和函数，PascalCase 用于类型）

## 前端代码风格

- 使用 TypeScript 进行类型安全
- 遵循 ESLint 和 Prettier 配置
- 使用函数式组件和 React Hooks
- 优先使用 Tailwind CSS 进行样式设计
- 组件命名使用 PascalCase
- 文件名使用 kebab-case

## 通用开发规范

- 提交信息使用英文，格式：`type(scope): description`
- 代码注释使用中文
- 优先使用有意义的变量和函数名
- 保持函数简洁，单一职责原则
