# eCommerce Backend - Rust + Actix-Web + PostgreSQL

A complete, production-ready eCommerce backend built with Rust, Actix-Web, and PostgreSQL.

## 🚀 Features

- **Authentication & Authorization**: JWT-based auth with role-based access control
- **User Management**: Registration, login, profile management
- **Product Management**: CRUD operations for products (coming soon)
- **Shopping Cart**: Add, remove, update cart items (coming soon)
- **Order Management**: Place and track orders (coming soon)
- **Database**: PostgreSQL with SQLx ORM
- **Security**: Password hashing with bcrypt, JWT tokens

## 📋 Prerequisites

- Rust (latest stable version)
- PostgreSQL (version 12+)
- SQLx CLI for migrations

## 🛠 Setup Instructions

### 1. Install Rust Dependencies

```bash
cargo build
```

### 2. Install SQLx CLI

```bash
cargo install sqlx-cli --no-default-features --features native-tls,postgres
```

### 3. Setup PostgreSQL Database

1. Create a new PostgreSQL database:
```sql
CREATE DATABASE ecommerce_db;
```

2. Update the `.env` file with your database credentials:
```env
DATABASE_URL=postgresql://your_username:your_password@localhost:5432/ecommerce_db
SECRET_KEY=your-super-secret-jwt-key-here
HOST=127.0.0.1
PORT=8080
```

### 4. Run Database Migrations

```bash
sqlx migrate run
```

### 5. Start the Server

```bash
cargo run
```

The server will start on `http://127.0.0.1:8080`

## 📡 API Endpoints

### Authentication

- **POST** `/api/v1/auth/register` - Register a new user
- **POST** `/api/v1/auth/login` - Login user
- **GET** `/api/v1/auth/profile` - Get user profile (requires auth)

## 🧪 Testing the API

### Register a New User

```bash
curl -X POST http://localhost:8080/api/v1/auth/register \
  -H "Content-Type: application/json" \
  -d '{
    "name": "John Doe",
    "email": "john@example.com",
    "password": "password123"
  }'
```

### Login

```bash
curl -X POST http://localhost:8080/api/v1/auth/login \
  -H "Content-Type: application/json" \
  -d '{
    "email": "john@example.com",
    "password": "password123"
  }'
```

### Get Profile (requires JWT token)

```bash
curl -X GET http://localhost:8080/api/v1/auth/profile \
  -H "Authorization: Bearer YOUR_JWT_TOKEN_HERE"
```

## 📁 Project Structure

```
src/
├── main.rs               # App entry point
├── config.rs             # Configuration management
├── db.rs                 # Database connection
├── routes/               # Route definitions
│   ├── mod.rs
│   └── user.rs
├── models/               # Data models
│   ├── mod.rs
│   └── user.rs
├── handlers/             # Business logic
│   ├── mod.rs
│   └── user.rs
└── utils/                # Utilities
    └── jwt.rs            # JWT handling
```

## 🔄 Next Steps

This is the initial setup with user authentication. The following features will be added:

1. **Product Management**: Create, read, update, delete products
2. **Categories & Tags**: Organize products
3. **Shopping Cart**: Cart management for users
4. **Order System**: Place and track orders
5. **Payment Integration**: Simulate payment flow
6. **Admin Panel**: Administrative endpoints
7. **API Documentation**: Swagger/OpenAPI docs

## 🚫 Notes

- This is a backend-only implementation
- Frontend will be created separately when requested
- JWT tokens expire after 24 hours
- Passwords are hashed using bcrypt
- CORS is enabled for development
