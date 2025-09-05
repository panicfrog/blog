import React from 'react';
import PostList from '../components/Blog/PostList';
import Layout from '../components/Layout/Layout';

const HomePage: React.FC = () => {
  return (
    <Layout>
      <div className="mb-8">
        <h1 className="text-3xl font-bold text-gray-900 mb-4">
          欢迎来到我的博客
        </h1>
        <p className="text-gray-600">
          这里分享技术文章、生活感悟和各种有趣的内容。
        </p>
      </div>
      
      <div className="mb-6">
        <h2 className="text-2xl font-semibold text-gray-900 mb-4">最新文章</h2>
      </div>
      
      <PostList useStaticData={true} />
    </Layout>
  );
};

export default HomePage;