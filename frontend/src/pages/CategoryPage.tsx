import React from 'react';
import { useParams } from 'react-router-dom';
import PostList from '../components/Blog/PostList';
import Layout from '../components/Layout/Layout';

const CategoryPage: React.FC = () => {
  const { category } = useParams<{ category: string }>();

  return (
    <Layout>
      <div className="mb-8">
        <h1 className="text-3xl font-bold text-gray-900 mb-4">
          分类: {category}
        </h1>
        <p className="text-gray-600">
          查看所有关于 "{category}" 的文章
        </p>
      </div>
      
      <PostList category={category} useStaticData={true} />
    </Layout>
  );
};

export default CategoryPage;