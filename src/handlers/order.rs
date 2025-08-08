use actix_web::{web, HttpResponse, Result};
use sqlx::PgPool;
use uuid::Uuid;
use chrono::{DateTime, Utc};
use serde::Serialize;

use crate::models::order::{Order, CreateOrder, UpdateOrderStatus, OrderStatus};

#[derive(Debug, Serialize, sqlx::FromRow)]
pub struct OrderItemDetail {
    pub id: Uuid,
    pub product_id: Uuid,
    pub quantity: i32,
    pub price: i64,
    pub product_name: String,
    pub product_description: Option<String>,
    pub product_image_url: Option<String>,
}

#[derive(Debug, Serialize, sqlx::FromRow)]
pub struct OrderWithUser {
    pub id: Uuid,
    pub user_id: Uuid,
    pub status: OrderStatus,
    pub total_amount: i64,
    pub shipping_address: String,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    pub user_name: String,
    pub user_email: String,
}

pub async fn create_order(
    pool: web::Data<PgPool>,
    order_data: web::Json<CreateOrder>,
    user_id: web::ReqData<Uuid>,
) -> Result<HttpResponse> {
    let user_id = user_id.into_inner();

    // Start a transaction
    let mut tx = match pool.begin().await {
        Ok(tx) => tx,
        Err(e) => {
            eprintln!("Failed to start transaction: {}", e);
            return Ok(HttpResponse::InternalServerError().json(serde_json::json!({
                "error": "Failed to process order"
            })));
        }
    };

    // Get cart items for the user
    let cart_items = match sqlx::query!(
        r#"
        SELECT 
            ci.product_id,
            ci.quantity,
            p.name,
            p.price,
            p.stock
        FROM cart_items ci
        JOIN products p ON ci.product_id = p.id
        WHERE ci.user_id = $1
        "#,
        user_id
    )
    .fetch_all(&mut *tx)
    .await
    {
        Ok(items) => items,
        Err(e) => {
            eprintln!("Database error: {}", e);
            return Ok(HttpResponse::InternalServerError().json(serde_json::json!({
                "error": "Failed to retrieve cart items"
            })));
        }
    };

    if cart_items.is_empty() {
        return Ok(HttpResponse::BadRequest().json(serde_json::json!({
            "error": "Cart is empty"
        })));
    }

    // Check stock availability and calculate total
    let mut total_amount = 0i64;
    for item in &cart_items {
        if item.stock < item.quantity {
            return Ok(HttpResponse::BadRequest().json(serde_json::json!({
                "error": format!("Insufficient stock for product: {}", item.name)
            })));
        }
        total_amount += item.price * item.quantity as i64;
    }

    // Create the order
    let order_id = Uuid::new_v4();
    let now = Utc::now();

    let order = match sqlx::query_as::<_, Order>(
        r#"
        INSERT INTO orders (id, user_id, status, total_amount, shipping_address, created_at, updated_at)
        VALUES ($1, $2, $3, $4, $5, $6, $7)
        RETURNING *
        "#
    )
    .bind(order_id)
    .bind(user_id)
    .bind(OrderStatus::Pending)
    .bind(total_amount)
    .bind(&order_data.shipping_address)
    .bind(now)
    .bind(now)
    .fetch_one(&mut *tx)
    .await
    {
        Ok(order) => order,
        Err(e) => {
            eprintln!("Database error: {}", e);
            return Ok(HttpResponse::InternalServerError().json(serde_json::json!({
                "error": "Failed to create order"
            })));
        }
    };

    // Create order items and update product stock
    for item in cart_items {
        // Create order item
        let order_item_id = Uuid::new_v4();
        if let Err(e) = sqlx::query!(
            r#"
            INSERT INTO order_items (id, order_id, product_id, quantity, price, created_at)
            VALUES ($1, $2, $3, $4, $5, $6)
            "#,
            order_item_id,
            order_id,
            item.product_id,
            item.quantity,
            item.price,
            now
        )
        .execute(&mut *tx)
        .await
        {
            eprintln!("Database error: {}", e);
            return Ok(HttpResponse::InternalServerError().json(serde_json::json!({
                "error": "Failed to create order items"
            })));
        }

        // Update product stock
        if let Err(e) = sqlx::query!(
            "UPDATE products SET stock = stock - $1 WHERE id = $2",
            item.quantity,
            item.product_id
        )
        .execute(&mut *tx)
        .await
        {
            eprintln!("Database error: {}", e);
            return Ok(HttpResponse::InternalServerError().json(serde_json::json!({
                "error": "Failed to update product stock"
            })));
        }
    }

    // Clear the user's cart
    if let Err(e) = sqlx::query!("DELETE FROM cart_items WHERE user_id = $1", user_id)
        .execute(&mut *tx)
        .await
    {
        eprintln!("Database error: {}", e);
        return Ok(HttpResponse::InternalServerError().json(serde_json::json!({
            "error": "Failed to clear cart"
        })));
    }

    // Commit the transaction
    if let Err(e) = tx.commit().await {
        eprintln!("Failed to commit transaction: {}", e);
        return Ok(HttpResponse::InternalServerError().json(serde_json::json!({
            "error": "Failed to complete order"
        })));
    }

    Ok(HttpResponse::Created().json(serde_json::json!({
        "message": "Order created successfully",
        "order": order
    })))
}

pub async fn get_user_orders(
    pool: web::Data<PgPool>,
    user_id: web::ReqData<Uuid>,
) -> Result<HttpResponse> {
    let user_id = user_id.into_inner();

    match sqlx::query_as::<_, Order>(
        "SELECT * FROM orders WHERE user_id = $1 ORDER BY created_at DESC"
    )
    .bind(user_id)
    .fetch_all(pool.get_ref())
    .await
    {
        Ok(orders) => {
            Ok(HttpResponse::Ok().json(serde_json::json!({
                "orders": orders
            })))
        }
        Err(e) => {
            eprintln!("Database error: {}", e);
            Ok(HttpResponse::InternalServerError().json(serde_json::json!({
                "error": "Failed to retrieve orders"
            })))
        }
    }
}

pub async fn get_order(
    pool: web::Data<PgPool>,
    path: web::Path<Uuid>,
    user_id: web::ReqData<Uuid>,
) -> Result<HttpResponse> {
    let order_id = path.into_inner();
    let user_id = user_id.into_inner();

    // Get order details
    let order = match sqlx::query_as::<_, Order>(
        "SELECT * FROM orders WHERE id = $1 AND user_id = $2"
    )
    .bind(order_id)
    .bind(user_id)
    .fetch_optional(pool.get_ref())
    .await
    {
        Ok(Some(order)) => order,
        Ok(None) => {
            return Ok(HttpResponse::NotFound().json(serde_json::json!({
                "error": "Order not found"
            })));
        }
        Err(e) => {
            eprintln!("Database error: {}", e);
            return Ok(HttpResponse::InternalServerError().json(serde_json::json!({
                "error": "Failed to retrieve order"
            })));
        }
    };

    // Get order items
    let order_items = match sqlx::query_as::<_, OrderItemDetail>(
        r#"
        SELECT 
            oi.id,
            oi.product_id,
            oi.quantity,
            oi.price,
            p.name as product_name,
            p.description as product_description,
            p.image_url as product_image_url
        FROM order_items oi
        JOIN products p ON oi.product_id = p.id
        WHERE oi.order_id = $1
        "#
    )
    .bind(order_id)
    .fetch_all(pool.get_ref())
    .await
    {
        Ok(items) => items,
        Err(e) => {
            eprintln!("Database error: {}", e);
            return Ok(HttpResponse::InternalServerError().json(serde_json::json!({
                "error": "Failed to retrieve order items"
            })));
        }
    };

    Ok(HttpResponse::Ok().json(serde_json::json!({
        "order": order,
        "items": order_items
    })))
}

pub async fn get_all_orders(
    pool: web::Data<PgPool>,
    user_role: web::ReqData<String>,
) -> Result<HttpResponse> {
    // Check if user is admin
    if user_role.as_str() != "admin" {
        return Ok(HttpResponse::Forbidden().json(serde_json::json!({
            "error": "Admin access required"
        })));
    }

    match sqlx::query_as::<_, OrderWithUser>(
        r#"
        SELECT 
            o.id,
            o.user_id,
            o.status,
            o.total_amount,
            o.shipping_address,
            o.created_at,
            o.updated_at,
            u.name as user_name,
            u.email as user_email
        FROM orders o
        JOIN users u ON o.user_id = u.id
        ORDER BY o.created_at DESC
        "#
    )
    .fetch_all(pool.get_ref())
    .await
    {
        Ok(orders) => {
            Ok(HttpResponse::Ok().json(serde_json::json!({
                "orders": orders
            })))
        }
        Err(e) => {
            eprintln!("Database error: {}", e);
            Ok(HttpResponse::InternalServerError().json(serde_json::json!({
                "error": "Failed to retrieve orders"
            })))
        }
    }
}

pub async fn update_order_status(
    pool: web::Data<PgPool>,
    path: web::Path<Uuid>,
    status_data: web::Json<UpdateOrderStatus>,
    user_role: web::ReqData<String>,
) -> Result<HttpResponse> {
    // Check if user is admin
    if user_role.as_str() != "admin" {
        return Ok(HttpResponse::Forbidden().json(serde_json::json!({
            "error": "Admin access required"
        })));
    }

    let order_id = path.into_inner();

    match sqlx::query_as::<_, Order>(
        "UPDATE orders SET status = $1, updated_at = $2 WHERE id = $3 RETURNING *"
    )
    .bind(&status_data.status)
    .bind(Utc::now())
    .bind(order_id)
    .fetch_optional(pool.get_ref())
    .await
    {
        Ok(Some(order)) => {
            Ok(HttpResponse::Ok().json(serde_json::json!({
                "message": "Order status updated successfully",
                "order": order
            })))
        }
        Ok(None) => {
            Ok(HttpResponse::NotFound().json(serde_json::json!({
                "error": "Order not found"
            })))
        }
        Err(e) => {
            eprintln!("Database error: {}", e);
            Ok(HttpResponse::InternalServerError().json(serde_json::json!({
                "error": "Failed to update order status"
            })))
        }
    }
}
