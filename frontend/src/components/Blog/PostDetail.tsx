import React, { useState, useEffect } from 'react';
import { useParams, Link } from 'react-router-dom';
import type { Post } from '../../types';
import { postApi } from '../../services/api';
import { staticDataService } from '../../data/static';

const PostDetail: React.FC = () => {
  const { slug } = useParams<{ slug: string }>();
  const [post, setPost] = useState<Post | null>(null);
  const [loading, setLoading] = useState(true);
  const [error, setError] = useState<string | null>(null);
  const [useStaticData, setUseStaticData] = useState(false);

  useEffect(() => {
    const fetchPost = async () => {
      if (!slug) return;

      try {
        setLoading(true);
        setError(null);

        if (useStaticData) {
          const staticPost = staticDataService.getPostBySlug(slug);
          if (staticPost) {
            setPost(staticPost);
          } else {
            setError('文章不存在');
          }
        } else {
          const fetchedPost = await postApi.getPostBySlug(slug);
          setPost(fetchedPost);
        }
      } catch (err) {
        setError('获取文章失败');
        console.error('Error fetching post:', err);
        
        // 如果API失败，尝试使用静态数据
        if (!useStaticData) {
          setUseStaticData(true);
        }
      } finally {
        setLoading(false);
      }
    };

    fetchPost();
  }, [slug, useStaticData]);

  const formatDate = (dateString: string) => {
    return new Date(dateString).toLocaleDateString('zh-CN', {
      year: 'numeric',
      month: 'long',
      day: 'numeric',
    });
  };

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
        <Link 
          to="/" 
          className="inline-block px-4 py-2 bg-blue-600 text-white rounded hover:bg-blue-700 transition-colors"
        >
          返回首页
        </Link>
      </div>
    );
  }

  if (!post) {
    return (
      <div className="text-center py-8">
        <div className="text-gray-500 text-lg mb-4">文章不存在</div>
        <Link 
          to="/" 
          className="inline-block px-4 py-2 bg-blue-600 text-white rounded hover:bg-blue-700 transition-colors"
        >
          返回首页
        </Link>
      </div>
    );
  }

  return (
    <article className="max-w-4xl mx-auto">
      <div className="mb-8">
        <div className="flex items-center justify-between mb-4">
          <span className="text-sm text-gray-500">
            {formatDate(post.published_at || post.created_at)}
          </span>
          <span className="text-sm text-gray-500">
            作者: {post.author}
          </span>
        </div>
        
        <h1 className="text-3xl font-bold text-gray-900 mb-4">
          {post.title}
        </h1>
        
        <div className="flex items-center justify-between mb-6">
          <div className="flex flex-wrap gap-2">
            {post.categories.map((category) => (
              <Link
                key={category.id}
                to={`/category/${category.slug}`}
                className="inline-flex items-center px-3 py-1 rounded-full text-sm font-medium bg-blue-100 text-blue-800 hover:bg-blue-200 transition-colors"
              >
                {category.name}
              </Link>
            ))}
          </div>
          
          <div className="flex flex-wrap gap-2">
            {post.tags.map((tag) => (
              <Link
                key={tag.id}
                to={`/tag/${tag.slug}`}
                className="inline-flex items-center px-3 py-1 rounded-full text-sm font-medium bg-gray-100 text-gray-800 hover:bg-gray-200 transition-colors"
              >
                #{tag.name}
              </Link>
            ))}
          </div>
        </div>
        
        {post.status === 'draft' && (
          <div className="mb-4">
            <span className="inline-flex items-center px-3 py-1 rounded-full text-sm font-medium bg-yellow-100 text-yellow-800">
              草稿
            </span>
          </div>
        )}
      </div>
      
      <div className="prose prose-lg max-w-none">
        <div 
          dangerouslySetInnerHTML={{ __html: post.content.replace(/\n/g, '<br />') }} 
          className="whitespace-pre-wrap"
        />
      </div>
      
      <div className="mt-8 pt-6 border-t">
        <Link 
          to="/" 
          className="inline-flex items-center text-blue-600 hover:text-blue-800 transition-colors"
        >
          ← 返回首页
        </Link>
      </div>
    </article>
  );
};

export default PostDetail;