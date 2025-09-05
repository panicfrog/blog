use crate::error::AppError;
use crate::services::{CategoryService, TagService};
use crate::{models::*, services::PostService};
use axum::{
    extract::{Path, Query},
    response::Json,
};
use std::sync::Arc;
use uuid::Uuid;

pub async fn get_posts(
    Query(params): Query<PaginationParams>,
    axum::Extension(post_service): axum::Extension<Arc<PostService>>,
) -> Result<Json<ApiResponse<PaginatedResponse<PostWithRelations>>>, AppError> {
    let page = params.page.unwrap_or(1);
    let per_page = params.per_page.unwrap_or(10);

    let posts = post_service.get_posts(page, per_page, None, None).await?;

    Ok(Json(ApiResponse::success(posts)))
}

pub async fn get_post(
    Path(id): Path<Uuid>,
    axum::Extension(post_service): axum::Extension<Arc<PostService>>,
) -> Result<Json<ApiResponse<PostWithRelations>>, AppError> {
    let post = post_service.get_post(id).await?;
    Ok(Json(ApiResponse::success(post)))
}

pub async fn get_post_by_slug(
    Path(slug): Path<String>,
    axum::Extension(post_service): axum::Extension<Arc<PostService>>,
) -> Result<Json<ApiResponse<PostWithRelations>>, AppError> {
    let post = post_service.get_post_by_slug(&slug).await?;
    Ok(Json(ApiResponse::success(post)))
}

pub async fn create_post(
    axum::Extension(post_service): axum::Extension<Arc<PostService>>,
    axum::Json(req): axum::Json<CreatePostRequest>,
) -> Result<Json<ApiResponse<PostWithRelations>>, AppError> {
    let post = post_service.create_post(req).await?;
    Ok(Json(ApiResponse::success(post)))
}

pub async fn update_post(
    axum::Extension(post_service): axum::Extension<Arc<PostService>>,
    Path(id): Path<Uuid>,
    axum::Json(req): axum::Json<UpdatePostRequest>,
) -> Result<Json<ApiResponse<PostWithRelations>>, AppError> {
    let post = post_service.update_post(id, req).await?;
    Ok(Json(ApiResponse::success(post)))
}

pub async fn delete_post(
    Path(id): Path<Uuid>,
    axum::Extension(post_service): axum::Extension<Arc<PostService>>,
) -> Result<Json<ApiResponse<()>>, AppError> {
    post_service.delete_post(id).await?;
    Ok(Json(ApiResponse::message(
        "Post deleted successfully".to_string(),
    )))
}

pub async fn export_posts(
    axum::Extension(post_service): axum::Extension<Arc<PostService>>,
) -> Result<Json<ApiResponse<Vec<PostWithRelations>>>, AppError> {
    let posts = post_service.export_posts().await?;
    Ok(Json(ApiResponse::success(posts)))
}

pub async fn get_categories(
    axum::Extension(category_service): axum::Extension<Arc<CategoryService>>,
) -> Result<Json<ApiResponse<Vec<Category>>>, AppError> {
    let categories = category_service.get_categories().await?;
    Ok(Json(ApiResponse::success(categories)))
}

pub async fn create_category(
    axum::Extension(category_service): axum::Extension<Arc<CategoryService>>,
    axum::Json(req): axum::Json<CreateCategoryRequest>,
) -> Result<Json<ApiResponse<Category>>, AppError> {
    let category = category_service.create_category(req).await?;
    Ok(Json(ApiResponse::success(category)))
}

pub async fn get_tags(
    axum::Extension(tag_service): axum::Extension<Arc<TagService>>,
) -> Result<Json<ApiResponse<Vec<Tag>>>, AppError> {
    let tags = tag_service.get_tags().await?;
    Ok(Json(ApiResponse::success(tags)))
}

pub async fn create_tag(
    axum::Extension(tag_service): axum::Extension<Arc<TagService>>,
    axum::Json(req): axum::Json<CreateTagRequest>,
) -> Result<Json<ApiResponse<Tag>>, AppError> {
    let tag = tag_service.create_tag(req).await?;
    Ok(Json(ApiResponse::success(tag)))
}
