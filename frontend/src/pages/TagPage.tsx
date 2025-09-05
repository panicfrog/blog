import React from 'react';
import { useParams } from 'react-router-dom';
import PostList from '../components/Blog/PostList';
import Layout from '../components/Layout/Layout';

const TagPage: React.FC = () => {
  const { tag } = useParams<{ tag: string }>();

  return (
    <Layout>
      <div className="mb-8">
        <h1 className="text-3xl font-bold text-gray-900 mb-4">
          标签: #{tag}
        </h1>
        <p className="text-gray-600">
          查看所有标记为 "{tag}" 的文章
        </p>
      </div>
      
      <PostList tag={tag} useStaticData={true} />
    </Layout>
  );
};

export default TagPage;