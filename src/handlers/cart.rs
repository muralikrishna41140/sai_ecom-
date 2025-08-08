use actix_web::{web, HttpResponse, Result};
use sqlx::PgPool;
use uuid::Uuid;
use chrono::Utc;

use crate::models::cart::{CartItem, AddToCart, UpdateCartItem, CartItemResponse, CartResponse};
use crate::models::product::Product;

pub async fn add_to_cart(
    pool: web::Data<PgPool>,
    cart_data: web::Json<AddToCart>,
    user_id: web::ReqData<Uuid>,
) -> Result<HttpResponse> {
    let user_id = user_id.into_inner();

    // First, check if product exists and has enough stock
    let product = match sqlx::query_as::<_, Product>(
        "SELECT * FROM products WHERE id = $1"
    )
    .bind(cart_data.product_id)
    .fetch_optional(pool.get_ref())
    .await
    {
        Ok(Some(product)) => product,
        Ok(None) => {
            return Ok(HttpResponse::NotFound().json(serde_json::json!({
                "error": "Product not found"
            })));
        }
        Err(e) => {
            eprintln!("Database error: {}", e);
            return Ok(HttpResponse::InternalServerError().json(serde_json::json!({
                "error": "Failed to check product"
            })));
        }
    };

    if product.stock < cart_data.quantity {
        return Ok(HttpResponse::BadRequest().json(serde_json::json!({
            "error": "Insufficient stock available"
        })));
    }

    // Check if item already exists in cart
    match sqlx::query_as::<_, CartItem>(
        "SELECT * FROM cart_items WHERE user_id = $1 AND product_id = $2"
    )
    .bind(user_id)
    .bind(cart_data.product_id)
    .fetch_optional(pool.get_ref())
    .await
    {
        Ok(Some(existing_item)) => {
            // Update existing item quantity
            let new_quantity = existing_item.quantity + cart_data.quantity;
            
            if product.stock < new_quantity {
                return Ok(HttpResponse::BadRequest().json(serde_json::json!({
                    "error": "Insufficient stock for requested quantity"
                })));
            }

            match sqlx::query_as::<_, CartItem>(
                "UPDATE cart_items SET quantity = $1, updated_at = $2 WHERE id = $3 RETURNING *"
            )
            .bind(new_quantity)
            .bind(Utc::now())
            .bind(existing_item.id)
            .fetch_one(pool.get_ref())
            .await
            {
                Ok(updated_item) => {
                    Ok(HttpResponse::Ok().json(serde_json::json!({
                        "message": "Cart item quantity updated",
                        "item": updated_item
                    })))
                }
                Err(e) => {
                    eprintln!("Database error: {}", e);
                    Ok(HttpResponse::InternalServerError().json(serde_json::json!({
                        "error": "Failed to update cart item"
                    })))
                }
            }
        }
        Ok(None) => {
            // Create new cart item
            let cart_item_id = Uuid::new_v4();
            let now = Utc::now();

            match sqlx::query_as::<_, CartItem>(
                r#"
                INSERT INTO cart_items (id, user_id, product_id, quantity, created_at, updated_at)
                VALUES ($1, $2, $3, $4, $5, $6)
                RETURNING *
                "#
            )
            .bind(cart_item_id)
            .bind(user_id)
            .bind(cart_data.product_id)
            .bind(cart_data.quantity)
            .bind(now)
            .bind(now)
            .fetch_one(pool.get_ref())
            .await
            {
                Ok(cart_item) => {
                    Ok(HttpResponse::Created().json(serde_json::json!({
                        "message": "Item added to cart successfully",
                        "item": cart_item
                    })))
                }
                Err(e) => {
                    eprintln!("Database error: {}", e);
                    Ok(HttpResponse::InternalServerError().json(serde_json::json!({
                        "error": "Failed to add item to cart"
                    })))
                }
            }
        }
        Err(e) => {
            eprintln!("Database error: {}", e);
            Ok(HttpResponse::InternalServerError().json(serde_json::json!({
                "error": "Failed to check existing cart items"
            })))
        }
    }
}

pub async fn get_cart(
    pool: web::Data<PgPool>,
    user_id: web::ReqData<Uuid>,
) -> Result<HttpResponse> {
    let user_id = user_id.into_inner();

    // Get cart items with product details
    match sqlx::query!(
        r#"
        SELECT 
            ci.id as cart_item_id,
            ci.quantity,
            ci.created_at as added_at,
            p.id as product_id,
            p.name as product_name,
            p.description,
            p.price,
            p.image_url,
            p.stock
        FROM cart_items ci
        JOIN products p ON ci.product_id = p.id
        WHERE ci.user_id = $1
        ORDER BY ci.created_at DESC
        "#,
        user_id
    )
    .fetch_all(pool.get_ref())
    .await
    {
        Ok(rows) => {
            let mut items = Vec::new();
            let mut total_items = 0;
            let mut total_price = 0i64;

            for row in rows {
                let item_total = row.price * row.quantity as i64;
                total_items += row.quantity;
                total_price += item_total;

                items.push(CartItemResponse {
                    id: row.cart_item_id,
                    product_id: row.product_id,
                    product_name: row.product_name,
                    product_description: row.description,
                    product_image_url: row.image_url,
                    price: row.price,
                    quantity: row.quantity,
                    item_total,
                    available_stock: row.stock,
                    added_at: row.added_at.unwrap_or_else(|| Utc::now()),
                });
            }

            let response = CartResponse {
                items,
                total_items,
                total_price,
                total_price_formatted: format!("${:.2}", total_price as f64 / 100.0),
            };

            Ok(HttpResponse::Ok().json(response))
        }
        Err(e) => {
            eprintln!("Database error: {}", e);
            Ok(HttpResponse::InternalServerError().json(serde_json::json!({
                "error": "Failed to retrieve cart"
            })))
        }
    }
}

pub async fn update_cart_item(
    pool: web::Data<PgPool>,
    path: web::Path<Uuid>,
    update_data: web::Json<UpdateCartItem>,
    user_id: web::ReqData<Uuid>,
) -> Result<HttpResponse> {
    let cart_item_id = path.into_inner();
    let user_id = user_id.into_inner();

    // First, verify the cart item belongs to the user and get product info
    let cart_item = match sqlx::query!(
        r#"
        SELECT ci.*, p.stock
        FROM cart_items ci
        JOIN products p ON ci.product_id = p.id
        WHERE ci.id = $1 AND ci.user_id = $2
        "#,
        cart_item_id,
        user_id
    )
    .fetch_optional(pool.get_ref())
    .await
    {
        Ok(Some(item)) => item,
        Ok(None) => {
            return Ok(HttpResponse::NotFound().json(serde_json::json!({
                "error": "Cart item not found"
            })));
        }
        Err(e) => {
            eprintln!("Database error: {}", e);
            return Ok(HttpResponse::InternalServerError().json(serde_json::json!({
                "error": "Failed to find cart item"
            })));
        }
    };

    // Check if requested quantity is available
    if update_data.quantity > cart_item.stock {
        return Ok(HttpResponse::BadRequest().json(serde_json::json!({
            "error": "Insufficient stock available"
        })));
    }

    // Update the cart item
    match sqlx::query_as::<_, CartItem>(
        "UPDATE cart_items SET quantity = $1, updated_at = $2 WHERE id = $3 RETURNING *"
    )
    .bind(update_data.quantity)
    .bind(Utc::now())
    .bind(cart_item_id)
    .fetch_one(pool.get_ref())
    .await
    {
        Ok(updated_item) => {
            Ok(HttpResponse::Ok().json(serde_json::json!({
                "message": "Cart item updated successfully",
                "item": updated_item
            })))
        }
        Err(e) => {
            eprintln!("Database error: {}", e);
            Ok(HttpResponse::InternalServerError().json(serde_json::json!({
                "error": "Failed to update cart item"
            })))
        }
    }
}

pub async fn remove_cart_item(
    pool: web::Data<PgPool>,
    path: web::Path<Uuid>,
    user_id: web::ReqData<Uuid>,
) -> Result<HttpResponse> {
    let cart_item_id = path.into_inner();
    let user_id = user_id.into_inner();

    match sqlx::query(
        "DELETE FROM cart_items WHERE id = $1 AND user_id = $2"
    )
    .bind(cart_item_id)
    .bind(user_id)
    .execute(pool.get_ref())
    .await
    {
        Ok(result) => {
            if result.rows_affected() > 0 {
                Ok(HttpResponse::Ok().json(serde_json::json!({
                    "message": "Cart item removed successfully"
                })))
            } else {
                Ok(HttpResponse::NotFound().json(serde_json::json!({
                    "error": "Cart item not found"
                })))
            }
        }
        Err(e) => {
            eprintln!("Database error: {}", e);
            Ok(HttpResponse::InternalServerError().json(serde_json::json!({
                "error": "Failed to remove cart item"
            })))
        }
    }
}

pub async fn clear_cart(
    pool: web::Data<PgPool>,
    user_id: web::ReqData<Uuid>,
) -> Result<HttpResponse> {
    let user_id = user_id.into_inner();

    match sqlx::query("DELETE FROM cart_items WHERE user_id = $1")
        .bind(user_id)
        .execute(pool.get_ref())
        .await
    {
        Ok(result) => {
            Ok(HttpResponse::Ok().json(serde_json::json!({
                "message": "Cart cleared successfully",
                "items_removed": result.rows_affected()
            })))
        }
        Err(e) => {
            eprintln!("Database error: {}", e);
            Ok(HttpResponse::InternalServerError().json(serde_json::json!({
                "error": "Failed to clear cart"
            })))
        }
    }
}
