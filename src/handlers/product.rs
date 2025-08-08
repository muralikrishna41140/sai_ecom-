use actix_web::{web, HttpResponse, Result};
use sqlx::PgPool;
use uuid::Uuid;
use chrono::Utc;

use crate::models::product::{Product, Category, CreateProduct, UpdateProduct, CreateCategory, ProductQuery, ProductResponse};

pub async fn get_products(
    pool: web::Data<PgPool>,
    query: web::Query<ProductQuery>,
) -> Result<HttpResponse> {
    let page = query.page.unwrap_or(1);
    let limit = query.limit.unwrap_or(20);
    let offset = (page - 1) * limit;

    // For now, use a simple query without complex filtering
    let products = match sqlx::query_as::<_, Product>(
        "SELECT * FROM products WHERE is_active = true ORDER BY created_at DESC LIMIT $1 OFFSET $2"
    )
    .bind(limit as i64)
    .bind(offset as i64)
    .fetch_all(pool.get_ref())
    .await
    {
        Ok(products) => products,
        Err(e) => {
            eprintln!("Database error: {}", e);
            return Ok(HttpResponse::InternalServerError().json(serde_json::json!({
                "error": "Failed to retrieve products"
            })));
        }
    };

    // Convert to response format
    let product_responses: Vec<ProductResponse> = products.into_iter().map(ProductResponse::from).collect();

    // Get total count for pagination
    let total_count = match sqlx::query_scalar::<_, i64>("SELECT COUNT(*) FROM products WHERE is_active = true")
        .fetch_one(pool.get_ref())
        .await
    {
        Ok(count) => count,
        Err(_) => 0,
    };

    Ok(HttpResponse::Ok().json(serde_json::json!({
        "products": product_responses,
        "page": page,
        "limit": limit,
        "total": total_count,
        "total_pages": (total_count + limit as i64 - 1) / limit as i64
    })))
}

pub async fn get_product(
    pool: web::Data<PgPool>,
    path: web::Path<Uuid>,
) -> Result<HttpResponse> {
    let product_id = path.into_inner();
    
    match sqlx::query_as::<_, Product>(
        "SELECT * FROM products WHERE id = $1"
    )
    .bind(product_id)
    .fetch_optional(pool.get_ref())
    .await
    {
        Ok(Some(product)) => {
            let response = ProductResponse::from(product);
            Ok(HttpResponse::Ok().json(response))
        }
        Ok(None) => {
            Ok(HttpResponse::NotFound().json(serde_json::json!({
                "error": "Product not found"
            })))
        }
        Err(e) => {
            eprintln!("Database error: {}", e);
            Ok(HttpResponse::InternalServerError().json(serde_json::json!({
                "error": "Failed to retrieve product"
            })))
        }
    }
}

pub async fn create_product(
    pool: web::Data<PgPool>,
    product_data: web::Json<CreateProduct>,
    user_role: web::ReqData<String>,
) -> Result<HttpResponse> {
    // Check if user is admin
    if user_role.as_str() != "admin" {
        return Ok(HttpResponse::Forbidden().json(serde_json::json!({
            "error": "Admin access required"
        })));
    }

    let product_id = Uuid::new_v4();
    let now = Utc::now();

    match sqlx::query_as::<_, Product>(
        r#"
        INSERT INTO products (id, name, description, price, stock, image_url, category_id, created_at, updated_at)
        VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9)
        RETURNING *
        "#
    )
    .bind(product_id)
    .bind(&product_data.name)
    .bind(&product_data.description)
    .bind(product_data.price)
    .bind(product_data.stock)
    .bind(&product_data.image_url)
    .bind(product_data.category_id)
    .bind(now)
    .bind(now)
    .fetch_one(pool.get_ref())
    .await
    {
        Ok(product) => {
            let response = ProductResponse::from(product);
            Ok(HttpResponse::Created().json(response))
        }
        Err(e) => {
            eprintln!("Database error: {}", e);
            Ok(HttpResponse::InternalServerError().json(serde_json::json!({
                "error": "Failed to create product"
            })))
        }
    }
}

pub async fn update_product(
    pool: web::Data<PgPool>,
    path: web::Path<Uuid>,
    product_data: web::Json<UpdateProduct>,
    user_role: web::ReqData<String>,
) -> Result<HttpResponse> {
    // Check if user is admin
    if user_role.as_str() != "admin" {
        return Ok(HttpResponse::Forbidden().json(serde_json::json!({
            "error": "Admin access required"
        })));
    }

    let product_id = path.into_inner();
    let now = Utc::now();

    // Build dynamic update query
    let mut updates = Vec::new();
    let mut param_count = 1;

    if product_data.name.is_some() {
        param_count += 1;
        updates.push(format!("name = ${}", param_count));
    }
    if product_data.description.is_some() {
        param_count += 1;
        updates.push(format!("description = ${}", param_count));
    }
    if product_data.price.is_some() {
        param_count += 1;
        updates.push(format!("price = ${}", param_count));
    }
    if product_data.stock.is_some() {
        param_count += 1;
        updates.push(format!("stock = ${}", param_count));
    }
    if product_data.image_url.is_some() {
        param_count += 1;
        updates.push(format!("image_url = ${}", param_count));
    }
    if product_data.category_id.is_some() {
        param_count += 1;
        updates.push(format!("category_id = ${}", param_count));
    }

    if updates.is_empty() {
        return Ok(HttpResponse::BadRequest().json(serde_json::json!({
            "error": "No fields to update"
        })));
    }

    param_count += 1;
    updates.push(format!("updated_at = ${}", param_count));

    let sql = format!(
        "UPDATE products SET {} WHERE id = $1 RETURNING *",
        updates.join(", ")
    );

    let mut query = sqlx::query_as::<_, Product>(&sql).bind(product_id);

    // Bind parameters in the same order as the updates
    if let Some(name) = &product_data.name {
        query = query.bind(name);
    }
    if let Some(description) = &product_data.description {
        query = query.bind(description);
    }
    if let Some(price) = product_data.price {
        query = query.bind(price);
    }
    if let Some(stock) = product_data.stock {
        query = query.bind(stock);
    }
    if let Some(image_url) = &product_data.image_url {
        query = query.bind(image_url);
    }
    if let Some(category_id) = product_data.category_id {
        query = query.bind(category_id);
    }

    query = query.bind(now);

    match query.fetch_optional(pool.get_ref()).await {
        Ok(Some(product)) => {
            let response = ProductResponse::from(product);
            Ok(HttpResponse::Ok().json(response))
        }
        Ok(None) => {
            Ok(HttpResponse::NotFound().json(serde_json::json!({
                "error": "Product not found"
            })))
        }
        Err(e) => {
            eprintln!("Database error: {}", e);
            Ok(HttpResponse::InternalServerError().json(serde_json::json!({
                "error": "Failed to update product"
            })))
        }
    }
}

pub async fn delete_product(
    pool: web::Data<PgPool>,
    path: web::Path<Uuid>,
    user_role: web::ReqData<String>,
) -> Result<HttpResponse> {
    // Check if user is admin
    if user_role.as_str() != "admin" {
        return Ok(HttpResponse::Forbidden().json(serde_json::json!({
            "error": "Admin access required"
        })));
    }

    let product_id = path.into_inner();

    match sqlx::query("DELETE FROM products WHERE id = $1")
        .bind(product_id)
        .execute(pool.get_ref())
        .await
    {
        Ok(result) => {
            if result.rows_affected() > 0 {
                Ok(HttpResponse::Ok().json(serde_json::json!({
                    "message": "Product deleted successfully",
                    "product_id": product_id
                })))
            } else {
                Ok(HttpResponse::NotFound().json(serde_json::json!({
                    "error": "Product not found"
                })))
            }
        }
        Err(e) => {
            eprintln!("Database error: {}", e);
            Ok(HttpResponse::InternalServerError().json(serde_json::json!({
                "error": "Failed to delete product"
            })))
        }
    }
}

pub async fn get_categories(pool: web::Data<PgPool>) -> Result<HttpResponse> {
    match sqlx::query_as::<_, Category>("SELECT * FROM categories ORDER BY name")
        .fetch_all(pool.get_ref())
        .await
    {
        Ok(categories) => {
            Ok(HttpResponse::Ok().json(serde_json::json!({
                "categories": categories
            })))
        }
        Err(e) => {
            eprintln!("Database error: {}", e);
            Ok(HttpResponse::InternalServerError().json(serde_json::json!({
                "error": "Failed to retrieve categories"
            })))
        }
    }
}

pub async fn create_category(
    pool: web::Data<PgPool>,
    category_data: web::Json<CreateCategory>,
    user_role: web::ReqData<String>,
) -> Result<HttpResponse> {
    // Check if user is admin
    if user_role.as_str() != "admin" {
        return Ok(HttpResponse::Forbidden().json(serde_json::json!({
            "error": "Admin access required"
        })));
    }

    let category_id = Uuid::new_v4();
    let now = Utc::now();

    match sqlx::query_as::<_, Category>(
        r#"
        INSERT INTO categories (id, name, description, created_at, updated_at)
        VALUES ($1, $2, $3, $4, $5)
        RETURNING *
        "#
    )
    .bind(category_id)
    .bind(&category_data.name)
    .bind(&category_data.description)
    .bind(now)
    .bind(now)
    .fetch_one(pool.get_ref())
    .await
    {
        Ok(category) => {
            Ok(HttpResponse::Created().json(category))
        }
        Err(e) => {
            eprintln!("Database error: {}", e);
            Ok(HttpResponse::InternalServerError().json(serde_json::json!({
                "error": "Failed to create category"
            })))
        }
    }
}
