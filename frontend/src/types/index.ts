export interface Post {
  id: number;
  title: string;
  slug: string;
  content: string;
  summary: string;
  author: string;
  status: 'draft' | 'published';
  created_at: string;
  updated_at: string;
  published_at: string | null;
  categories: Category[];
  tags: Tag[];
}

export interface Category {
  id: number;
  name: string;
  slug: string;
  description: string | null;
}

export interface Tag {
  id: number;
  name: string;
  slug: string;
}

export interface User {
  id: number;
  username: string;
  email: string;
  role: 'admin' | 'user';
}

export interface PostCreateRequest {
  title: string;
  content: string;
  summary: string;
  author: string;
  status: 'draft' | 'published';
  category_ids?: number[];
  tag_ids?: number[];
}

export interface PostUpdateRequest extends Partial<PostCreateRequest> {
  id: number;
}

export interface ApiResponse<T> {
  success: boolean;
  data?: T;
  error?: string;
  message?: string;
}

export interface PaginatedResponse<T> {
  items: T[];
  total: number;
  page: number;
  per_page: number;
  total_pages: number;
}