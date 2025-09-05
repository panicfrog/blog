import { BrowserRouter as Router, Routes, Route } from 'react-router-dom';
import HomePage from './pages/HomePage';
import PostDetail from './components/Blog/PostDetail';
import CategoriesPage from './pages/CategoriesPage';
import TagsPage from './pages/TagsPage';
import CategoryPage from './pages/CategoryPage';
import TagPage from './pages/TagPage';
import AdminPage from './pages/AdminPage';

function App() {
  return (
    <Router>
      <Routes>
        <Route path="/" element={<HomePage />} />
        <Route path="/post/:slug" element={<PostDetail />} />
        <Route path="/categories" element={<CategoriesPage />} />
        <Route path="/category/:category" element={<CategoryPage />} />
        <Route path="/tags" element={<TagsPage />} />
        <Route path="/tag/:tag" element={<TagPage />} />
        <Route path="/admin" element={<AdminPage />} />
      </Routes>
    </Router>
  );
}

export default App;
