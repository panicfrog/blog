import React, { useState, useEffect } from 'react';
import { Link } from 'react-router-dom';
import type { Category } from '../types';
import { categoryApi } from '../services/api';
import { staticDataService } from '../data/static';
import Layout from '../components/Layout/Layout';

const CategoriesPage: React.FC = () => {
  const [categories, setCategories] = useState<Category[]>([]);
  const [loading, setLoading] = useState(true);
  const [error, setError] = useState<string | null>(null);
  const [useStaticData, setUseStaticData] = useState(false);

  useEffect(() => {
    const fetchCategories = async () => {
      try {
        setLoading(true);
        setError(null);

        if (useStaticData) {
          setCategories(staticDataService.getCategories());
        } else {
          const fetchedCategories = await categoryApi.getCategories();
          setCategories(fetchedCategories);
        }
      } catch (err) {
        setError('获取分类失败');
        console.error('Error fetching categories:', err);
        
        // 如果API失败，尝试使用静态数据
        if (!useStaticData) {
          setUseStaticData(true);
        }
      } finally {
        setLoading(false);
      }
    };

    fetchCategories();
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
          文章分类
        </h1>
        <p className="text-gray-600">
          按主题浏览文章
        </p>
      </div>

      {categories.length === 0 ? (
        <div className="text-center py-8">
          <div className="text-gray-500 text-lg">暂无分类</div>
        </div>
      ) : (
        <div className="grid grid-cols-1 md:grid-cols-2 lg:grid-cols-3 gap-6">
          {categories.map((category) => (
            <Link
              key={category.id}
              to={`/category/${category.slug}`}
              className="block bg-white rounded-lg shadow-md hover:shadow-lg transition-shadow duration-200 p-6"
            >
              <h3 className="text-xl font-semibold text-gray-900 mb-2">
                {category.name}
              </h3>
              {category.description && (
                <p className="text-gray-600 text-sm">
                  {category.description}
                </p>
              )}
            </Link>
          ))}
        </div>
      )}
    </Layout>
  );
};

export default CategoriesPage;