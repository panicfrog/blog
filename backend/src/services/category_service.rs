use crate::models::*;
use crate::AppError;
use sqlx::PgPool;
use slug::slugify;

pub struct CategoryService {
    pool: PgPool,
}

impl CategoryService {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }

    pub async fn get_categories(&self) -> Result<Vec<Category>, AppError> {
        let categories = sqlx::query_as!(
            Category,
            "SELECT id, name, slug, description, created_at, updated_at FROM categories ORDER BY name"
        )
        .fetch_all(&self.pool)
        .await?;

        Ok(categories)
    }

    pub async fn create_category(&self, req: CreateCategoryRequest) -> Result<Category, AppError> {
        let slug = slugify(&req.name);
        
        let category = sqlx::query_as!(
            Category,
            "INSERT INTO categories (name, slug, description) VALUES ($1, $2, $3) RETURNING *",
            req.name,
            slug,
            req.description
        )
        .fetch_one(&self.pool)
        .await?;

        Ok(category)
    }
}

pub struct TagService {
    pool: PgPool,
}

impl TagService {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }

    pub async fn get_tags(&self) -> Result<Vec<Tag>, AppError> {
        let tags = sqlx::query_as!(
            Tag,
            "SELECT id, name, slug, created_at, updated_at FROM tags ORDER BY name"
        )
        .fetch_all(&self.pool)
        .await?;

        Ok(tags)
    }

    pub async fn create_tag(&self, req: CreateTagRequest) -> Result<Tag, AppError> {
        let slug = slugify(&req.name);
        
        let tag = sqlx::query_as!(
            Tag,
            "INSERT INTO tags (name, slug) VALUES ($1, $2) RETURNING *",
            req.name,
            slug
        )
        .fetch_one(&self.pool)
        .await?;

        Ok(tag)
    }
}