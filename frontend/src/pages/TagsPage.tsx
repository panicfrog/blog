import React, { useState, useEffect } from 'react';
import { Link } from 'react-router-dom';
import type { Tag } from '../types';
import { tagApi } from '../services/api';
import { staticDataService } from '../data/static';
import Layout from '../components/Layout/Layout';

const TagsPage: React.FC = () => {
  const [tags, setTags] = useState<Tag[]>([]);
  const [loading, setLoading] = useState(true);
  const [error, setError] = useState<string | null>(null);
  const [useStaticData, setUseStaticData] = useState(false);

  useEffect(() => {
    const fetchTags = async () => {
      try {
        setLoading(true);
        setError(null);

        if (useStaticData) {
          setTags(staticDataService.getTags());
        } else {
          const fetchedTags = await tagApi.getTags();
          setTags(fetchedTags);
        }
      } catch (err) {
        setError('获取标签失败');
        console.error('Error fetching tags:', err);
        
        // 如果API失败，尝试使用静态数据
        if (!useStaticData) {
          setUseStaticData(true);
        }
      } finally {
        setLoading(false);
      }
    };

    fetchTags();
  }, [useStaticData]);

  if (loading) {
    return (
      <Layout>
        <div className="flex justify-center items-center h-64">
          <div className="animate-spin rounded-full h-12 w-12 border-b-2 border-blue-600"></div>
        </div>
      </Layout>
    );
  }

  if (error) {
    return (
      <Layout>
        <div className="text-center py-8">
          <div className="text-red-600 mb-4">{error}</div>
          <button 
            onClick={() => window.location.reload()} 
            className="px-4 py-2 bg-blue-600 text-white rounded hover:bg-blue-700 transition-colors"
          >
            重试
          </button>
        </div>
      </Layout>
    );
  }

  return (
    <Layout>
      <div className="mb-8">
        <h1 className="text-3xl font-bold text-gray-900 mb-4">
          文章标签
        </h1>
        <p className="text-gray-600">
          按标签浏览文章
        </p>
      </div>

      {tags.length === 0 ? (
        <div className="text-center py-8">
          <div className="text-gray-500 text-lg">暂无标签</div>
        </div>
      ) : (
        <div className="flex flex-wrap gap-3">
          {tags.map((tag) => (
            <Link
              key={tag.id}
              to={`/tag/${tag.slug}`}
              className="inline-flex items-center px-4 py-2 rounded-full text-sm font-medium bg-gray-100 text-gray-800 hover:bg-gray-200 transition-colors"
            >
              #{tag.name}
            </Link>
          ))}
        </div>
      )}
    </Layout>
  );
};

export default TagsPage;