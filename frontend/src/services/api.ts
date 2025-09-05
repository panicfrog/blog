import axios from 'axios';
import type { Post, Category, Tag, PaginatedResponse, PostCreateRequest, PostUpdateRequest } from '../types';

const API_BASE_URL = import.meta.env.VITE_API_BASE_URL || 'http://localhost:8080/api';

const api = axios.create({
  baseURL: API_BASE_URL,
  headers: {
    'Content-Type': 'application/json',
  },
});

// Posts API
export const postApi = {
  getPosts: async (page = 1, perPage = 10, category?: string, tag?: string): Promise<PaginatedResponse<Post>> => {
    const params = new URLSearchParams({
      page: page.toString(),
      per_page: perPage.toString(),
    });
    
    if (category) params.append('category', category);
    if (tag) params.append('tag', tag);
    
    const response = await api.get(`/posts?${params}`);
    return response.data;
  },

  getPost: async (id: number): Promise<Post> => {
    const response = await api.get(`/posts/${id}`);
    return response.data;
  },

  getPostBySlug: async (slug: string): Promise<Post> => {
    const response = await api.get(`/posts/slug/${slug}`);
    return response.data;
  },

  createPost: async (post: PostCreateRequest): Promise<Post> => {
    const response = await api.post('/posts', post);
    return response.data;
  },

  updatePost: async (id: number, post: PostUpdateRequest): Promise<Post> => {
    const response = await api.put(`/posts/${id}`, post);
    return response.data;
  },

  deletePost: async (id: number): Promise<void> => {
    await api.delete(`/posts/${id}`);
  },

  exportPosts: async (): Promise<Post[]> => {
    const response = await api.get('/posts/export');
    return response.data;
  },
};

// Categories API
export const categoryApi = {
  getCategories: async (): Promise<Category[]> => {
    const response = await api.get('/categories');
    return response.data;
  },

  createCategory: async (category: Omit<Category, 'id'>): Promise<Category> => {
    const response = await api.post('/categories', category);
    return response.data;
  },
};

// Tags API
export const tagApi = {
  getTags: async (): Promise<Tag[]> => {
    const response = await api.get('/tags');
    return response.data;
  },

  createTag: async (tag: Omit<Tag, 'id'>): Promise<Tag> => {
    const response = await api.post('/tags', tag);
    return response.data;
  },
};

export default api;