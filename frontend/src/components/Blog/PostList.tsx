import React, { useState, useEffect } from 'react';
import PostCard from './PostCard';
import type { Post } from '../../types';
import { postApi } from '../../services/api';
import { staticDataService } from '../../data/static';

interface PostListProps {
  category?: string;
  tag?: string;
  useStaticData?: boolean;
}

const PostList: React.FC<PostListProps> = ({ 
  category, 
  tag, 
  useStaticData = false 
}) => {
  const [posts, setPosts] = useState<Post[]>([]);
  const [loading, setLoading] = useState(true);
  const [error, setError] = useState<string | null>(null);

  useEffect(() => {
    const fetchPosts = async () => {
      try {
        setLoading(true);
        setError(null);

        if (useStaticData) {
          let staticPosts = staticDataService.getPosts();
          
          if (category) {
            staticPosts = staticDataService.getPostsByCategory(category);
          }
          
          if (tag) {
            staticPosts = staticDataService.getPostsByTag(tag);
          }
          
          setPosts(staticPosts);
        } else {
          const response = await postApi.getPosts(1, 100, category, tag);
          setPosts(response.items);
        }
      } catch (err) {
        setError('获取文章列表失败');
        console.error('Error fetching posts:', err);
      } finally {
        setLoading(false);
      }
    };

    fetchPosts();
  }, [category, tag, useStaticData]);

  if (loading) {
    return (
      <div className="flex justify-center items-center h-64">
        <div className="animate-spin rounded-full h-12 w-12 border-b-2 border-blue-600"></div>
      </div>
    );
  }

  if (error) {
    return (
      <div className="text-center py-8">
        <div className="text-red-600 mb-4">{error}</div>
        <button 
          onClick={() => window.location.reload()} 
          className="px-4 py-2 bg-blue-600 text-white rounded hover:bg-blue-700 transition-colors"
        >
          重试
        </button>
      </div>
    );
  }

  if (posts.length === 0) {
    return (
      <div className="text-center py-8">
        <div className="text-gray-500 text-lg">暂无文章</div>
      </div>
    );
  }

  return (
    <div className="space-y-6">
      {posts.map((post) => (
        <PostCard key={post.id} post={post} />
      ))}
    </div>
  );
};

export default PostList;