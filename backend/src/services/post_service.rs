use crate::error::AppError;
use crate::models::*;
use slug::slugify;
use sqlx::PgPool;
use uuid::Uuid;

pub struct PostService {
    pool: PgPool,
}

impl PostService {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }

    pub async fn get_posts(
        &self,
        page: i32,
        per_page: i32,
        _category: Option<String>,
        _tag: Option<String>,
    ) -> Result<PaginatedResponse<PostWithRelations>, AppError> {
        let offset = (page - 1) * per_page;

        // 简化查询，先获取基本文章信息
        let posts = sqlx::query_as!(
            Post,
            r#"
            SELECT id, title, slug, content, summary, author, status, created_at, updated_at, published_at
            FROM posts 
            WHERE status = 'published'
            ORDER BY created_at DESC 
            LIMIT $1 OFFSET $2
            "#,
            per_page as i64,
            offset as i64
        )
        .fetch_all(&self.pool)
        .await?;

        // 为每篇文章手动添加分类和标签（简化版本）
        let mut posts_with_relations = Vec::new();
        for post in posts {
            let categories = sqlx::query_as!(
                Category,
                "SELECT c.id, c.name, c.slug, c.description, c.created_at, c.updated_at 
                 FROM categories c 
                 JOIN post_category pc ON c.id = pc.category_id 
                 WHERE pc.post_id = $1",
                post.id
            )
            .fetch_all(&self.pool)
            .await?;

            let tags = sqlx::query_as!(
                Tag,
                "SELECT t.id, t.name, t.slug, t.created_at, t.updated_at 
                 FROM tags t 
                 JOIN post_tag pt ON t.id = pt.tag_id 
                 WHERE pt.post_id = $1",
                post.id
            )
            .fetch_all(&self.pool)
            .await?;

            posts_with_relations.push(PostWithRelations {
                post,
                categories,
                tags,
            });
        }

        let total = sqlx::query!("SELECT COUNT(*) as count FROM posts WHERE status = 'published'")
            .fetch_one(&self.pool)
            .await?;

        let total_pages = (total.count.unwrap_or(0) + per_page as i64 - 1) / per_page as i64;

        Ok(PaginatedResponse {
            items: posts_with_relations,
            total: total.count.unwrap_or(0),
            page,
            per_page,
            total_pages: total_pages as i32,
        })
    }

    pub async fn get_post(&self, id: Uuid) -> Result<PostWithRelations, AppError> {
        let post = sqlx::query_as!(
            Post,
            "SELECT id, title, slug, content, summary, author, status, created_at, updated_at, published_at 
             FROM posts WHERE id = $1",
            id
        )
        .fetch_optional(&self.pool)
        .await?;

        let post = post.ok_or_else(|| AppError::NotFound("Post not found".to_string()))?;

        let categories = sqlx::query_as!(
            Category,
            "SELECT c.id, c.name, c.slug, c.description, c.created_at, c.updated_at 
             FROM categories c 
             JOIN post_category pc ON c.id = pc.category_id 
             WHERE pc.post_id = $1",
            id
        )
        .fetch_all(&self.pool)
        .await?;

        let tags = sqlx::query_as!(
            Tag,
            "SELECT t.id, t.name, t.slug, t.created_at, t.updated_at 
             FROM tags t 
             JOIN post_tag pt ON t.id = pt.tag_id 
             WHERE pt.post_id = $1",
            id
        )
        .fetch_all(&self.pool)
        .await?;

        Ok(PostWithRelations {
            post,
            categories,
            tags,
        })
    }

    pub async fn get_post_by_slug(&self, slug: &str) -> Result<PostWithRelations, AppError> {
        let post = sqlx::query_as!(
            Post,
            "SELECT id, title, slug, content, summary, author, status, created_at, updated_at, published_at 
             FROM posts WHERE slug = $1",
            slug
        )
        .fetch_optional(&self.pool)
        .await?;

        let post = post.ok_or_else(|| AppError::NotFound("Post not found".to_string()))?;

        let post_id = post.id;

        let categories = sqlx::query_as!(
            Category,
            "SELECT c.id, c.name, c.slug, c.description, c.created_at, c.updated_at 
             FROM categories c 
             JOIN post_category pc ON c.id = pc.category_id 
             WHERE pc.post_id = $1",
            post_id
        )
        .fetch_all(&self.pool)
        .await?;

        let tags = sqlx::query_as!(
            Tag,
            "SELECT t.id, t.name, t.slug, t.created_at, t.updated_at 
             FROM tags t 
             JOIN post_tag pt ON t.id = pt.tag_id 
             WHERE pt.post_id = $1",
            post_id
        )
        .fetch_all(&self.pool)
        .await?;

        Ok(PostWithRelations {
            post,
            categories,
            tags,
        })
    }

    pub async fn create_post(&self, req: CreatePostRequest) -> Result<PostWithRelations, AppError> {
        let slug = slugify(&req.title);
        let published_at = if req.status == "published" {
            Some(chrono::Utc::now())
        } else {
            None
        };

        let post_id = sqlx::query!(
            r#"
            INSERT INTO posts (title, slug, content, summary, author, status, published_at)
            VALUES ($1, $2, $3, $4, $5, $6, $7)
            RETURNING id
            "#,
            req.title,
            slug,
            req.content,
            req.summary,
            req.author,
            req.status,
            published_at
        )
        .fetch_one(&self.pool)
        .await?
        .id;

        if let Some(category_ids) = &req.category_ids {
            for category_id in category_ids {
                sqlx::query!(
                    "INSERT INTO post_category (post_id, category_id) VALUES ($1, $2)",
                    post_id,
                    category_id
                )
                .execute(&self.pool)
                .await?;
            }
        }

        if let Some(tag_ids) = &req.tag_ids {
            for tag_id in tag_ids {
                sqlx::query!(
                    "INSERT INTO post_tag (post_id, tag_id) VALUES ($1, $2)",
                    post_id,
                    tag_id
                )
                .execute(&self.pool)
                .await?;
            }
        }

        self.get_post(post_id).await
    }

    pub async fn update_post(
        &self,
        id: Uuid,
        req: UpdatePostRequest,
    ) -> Result<PostWithRelations, AppError> {
        let mut title = None;
        let mut content = None;
        let mut summary = None;
        let mut author = None;
        let mut status = None;
        let mut published_at = None;

        if let Some(t) = &req.title {
            title = Some(t);
        }
        if let Some(c) = &req.content {
            content = Some(c);
        }
        if let Some(s) = &req.summary {
            summary = Some(s);
        }
        if let Some(a) = &req.author {
            author = Some(a);
        }
        if let Some(s) = &req.status {
            status = Some(s);
            if s == "published" {
                published_at = Some(chrono::Utc::now());
            }
        }

        sqlx::query!(
            r#"
            UPDATE posts 
            SET title = COALESCE($1, title),
                content = COALESCE($2, content),
                summary = COALESCE($3, summary),
                author = COALESCE($4, author),
                status = COALESCE($5, status),
                published_at = CASE WHEN $6::timestamptz IS NOT NULL THEN $6::timestamptz ELSE published_at END,
                updated_at = CURRENT_TIMESTAMP
            WHERE id = $7
            "#,
            title,
            content,
            summary,
            author,
            status,
            published_at,
            id
        )
        .execute(&self.pool)
        .await?;

        if let Some(category_ids) = &req.category_ids {
            sqlx::query!("DELETE FROM post_category WHERE post_id = $1", id)
                .execute(&self.pool)
                .await?;

            for category_id in category_ids {
                sqlx::query!(
                    "INSERT INTO post_category (post_id, category_id) VALUES ($1, $2)",
                    id,
                    category_id
                )
                .execute(&self.pool)
                .await?;
            }
        }

        if let Some(tag_ids) = &req.tag_ids {
            sqlx::query!("DELETE FROM post_tag WHERE post_id = $1", id)
                .execute(&self.pool)
                .await?;

            for tag_id in tag_ids {
                sqlx::query!(
                    "INSERT INTO post_tag (post_id, tag_id) VALUES ($1, $2)",
                    id,
                    tag_id
                )
                .execute(&self.pool)
                .await?;
            }
        }

        self.get_post(id).await
    }

    pub async fn delete_post(&self, id: Uuid) -> Result<(), AppError> {
        let result = sqlx::query!("DELETE FROM posts WHERE id = $1", id)
            .execute(&self.pool)
            .await?;

        if result.rows_affected() == 0 {
            return Err(AppError::NotFound("Post not found".to_string()));
        }

        Ok(())
    }

    pub async fn export_posts(&self) -> Result<Vec<PostWithRelations>, AppError> {
        let posts = sqlx::query_as!(
            Post,
            "SELECT id, title, slug, content, summary, author, status, created_at, updated_at, published_at 
             FROM posts ORDER BY created_at DESC"
        )
        .fetch_all(&self.pool)
        .await?;

        let mut posts_with_relations = Vec::new();
        for post in posts {
            let categories = sqlx::query_as!(
                Category,
                "SELECT c.id, c.name, c.slug, c.description, c.created_at, c.updated_at 
                 FROM categories c 
                 JOIN post_category pc ON c.id = pc.category_id 
                 WHERE pc.post_id = $1",
                post.id
            )
            .fetch_all(&self.pool)
            .await?;

            let tags = sqlx::query_as!(
                Tag,
                "SELECT t.id, t.name, t.slug, t.created_at, t.updated_at 
                 FROM tags t 
                 JOIN post_tag pt ON t.id = pt.tag_id 
                 WHERE pt.post_id = $1",
                post.id
            )
            .fetch_all(&self.pool)
            .await?;

            posts_with_relations.push(PostWithRelations {
                post,
                categories,
                tags,
            });
        }

        Ok(posts_with_relations)
    }
}
