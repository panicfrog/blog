use crate::handlers::*;
use crate::services::{CategoryService, PostService, TagService};
#[allow(unused_imports)]
use axum::{
    Router,
    routing::{delete, get, post, put},
};
use std::sync::Arc;

pub fn create_routes(
    post_service: Arc<PostService>,
    category_service: Arc<CategoryService>,
    tag_service: Arc<TagService>,
) -> Router {
    Router::new()
        .route("/posts", get(get_posts).post(create_post))
        .route("/posts/export", get(export_posts))
        .route(
            "/posts/:id",
            get(get_post).put(update_post).delete(delete_post),
        )
        .route("/posts/slug/:slug", get(get_post_by_slug))
        .route("/categories", get(get_categories).post(create_category))
        .route("/tags", get(get_tags).post(create_tag))
        .layer(axum::extract::Extension(post_service))
        .layer(axum::extract::Extension(category_service))
        .layer(axum::extract::Extension(tag_service))
}
