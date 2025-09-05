import type { Post, Category, Tag } from '../types';

// 静态数据 - 这些数据将在构建时从后端API获取
export const staticPosts: Post[] = [
  {
    id: 1,
    title: '欢迎来到我的博客',
    slug: 'welcome-to-my-blog',
    content: `# 欢迎来到我的博客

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

感谢您的访问！`,
    summary: '欢迎来到我的个人博客，这里会分享技术文章和生活感悟。',
    author: '博主',
    status: 'published',
    created_at: '2024-01-01T00:00:00Z',
    updated_at: '2024-01-01T00:00:00Z',
    published_at: '2024-01-01T00:00:00Z',
    categories: [
      { id: 1, name: '技术', slug: 'tech', description: '技术相关文章' }
    ],
    tags: [
      { id: 1, name: '博客', slug: 'blog' },
      { id: 2, name: 'React', slug: 'react' },
      { id: 3, name: 'Rust', slug: 'rust' }
    ]
  }
];

export const staticCategories: Category[] = [
  { id: 1, name: '技术', slug: 'tech', description: '技术相关文章' },
  { id: 2, name: '生活', slug: 'life', description: '生活感悟' },
  { id: 3, name: '学习', slug: 'learning', description: '学习笔记' }
];

export const staticTags: Tag[] = [
  { id: 1, name: '博客', slug: 'blog' },
  { id: 2, name: 'React', slug: 'react' },
  { id: 3, name: 'Rust', slug: 'rust' },
  { id: 4, name: 'TypeScript', slug: 'typescript' },
  { id: 5, name: 'PostgreSQL', slug: 'postgresql' }
];

// 静态数据服务
export const staticDataService = {
  getPosts: () => staticPosts,
  getPost: (id: number) => staticPosts.find(post => post.id === id),
  getPostBySlug: (slug: string) => staticPosts.find(post => post.slug === slug),
  getCategories: () => staticCategories,
  getTags: () => staticTags,
  getPostsByCategory: (categorySlug: string) => 
    staticPosts.filter(post => 
      post.categories.some(cat => cat.slug === categorySlug)
    ),
  getPostsByTag: (tagSlug: string) => 
    staticPosts.filter(post => 
      post.tags.some(tag => tag.slug === tagSlug)
    ),
  searchPosts: (query: string) =>
    staticPosts.filter(post =>
      post.title.toLowerCase().includes(query.toLowerCase()) ||
      post.content.toLowerCase().includes(query.toLowerCase()) ||
      post.summary.toLowerCase().includes(query.toLowerCase())
    )
};