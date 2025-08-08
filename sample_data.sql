-- Sample data for eCommerce application

-- First, let's create some categories
INSERT INTO categories (id, name, description, created_at, updated_at) VALUES
('550e8400-e29b-41d4-a716-446655440001', 'Electronics', 'Electronic devices and gadgets', NOW(), NOW()),
('550e8400-e29b-41d4-a716-446655440002', 'Clothing', 'Fashion and apparel', NOW(), NOW()),
('550e8400-e29b-41d4-a716-446655440003', 'Books', 'Books and educational materials', NOW(), NOW()),
('550e8400-e29b-41d4-a716-446655440004', 'Home & Garden', 'Home improvement and garden supplies', NOW(), NOW()),
('550e8400-e29b-41d4-a716-446655440005', 'Sports', 'Sports and fitness equipment', NOW(), NOW());

-- Now let's add some sample products (using correct column name: stock instead of stock_quantity)
INSERT INTO products (id, name, description, price, stock, category_id, image_url, created_at, updated_at) VALUES
-- Electronics
('550e8400-e29b-41d4-a716-446655441001', 'Smartphone Pro Max', 'Latest smartphone with advanced features and high-quality camera', 89999, 50, '550e8400-e29b-41d4-a716-446655440001', 'https://images.unsplash.com/photo-1511707171634-5f897ff02aa9?w=300&h=300&fit=crop', NOW(), NOW()),
('550e8400-e29b-41d4-a716-446655441002', 'Wireless Headphones', 'Premium noise-cancelling wireless headphones', 19999, 75, '550e8400-e29b-41d4-a716-446655440001', 'https://images.unsplash.com/photo-1505740420928-5e560c06d30e?w=300&h=300&fit=crop', NOW(), NOW()),
('550e8400-e29b-41d4-a716-446655441003', 'Laptop Computer', 'High-performance laptop for work and gaming', 129999, 30, '550e8400-e29b-41d4-a716-446655440001', 'https://images.unsplash.com/photo-1496181133206-80ce9b88a853?w=300&h=300&fit=crop', NOW(), NOW()),
('550e8400-e29b-41d4-a716-446655441004', 'Smart Watch', 'Fitness tracking smartwatch with GPS', 29999, 100, '550e8400-e29b-41d4-a716-446655440001', 'https://images.unsplash.com/photo-1523275335684-37898b6baf30?w=300&h=300&fit=crop', NOW(), NOW()),

-- Clothing
('550e8400-e29b-41d4-a716-446655441005', 'Designer T-Shirt', 'Premium cotton t-shirt with modern design', 2999, 200, '550e8400-e29b-41d4-a716-446655440002', 'https://images.unsplash.com/photo-1521572163474-6864f9cf17ab?w=300&h=300&fit=crop', NOW(), NOW()),
('550e8400-e29b-41d4-a716-446655441006', 'Denim Jeans', 'Classic blue denim jeans for everyday wear', 4999, 150, '550e8400-e29b-41d4-a716-446655440002', 'https://images.unsplash.com/photo-1542272604-787c3835535d?w=300&h=300&fit=crop', NOW(), NOW()),
('550e8400-e29b-41d4-a716-446655441007', 'Winter Jacket', 'Warm and stylish winter jacket', 8999, 60, '550e8400-e29b-41d4-a716-446655440002', 'https://images.unsplash.com/photo-1551028719-00167b16eac5?w=300&h=300&fit=crop', NOW(), NOW()),

-- Books
('550e8400-e29b-41d4-a716-446655441008', 'Programming Guide', 'Complete guide to modern programming languages', 3999, 80, '550e8400-e29b-41d4-a716-446655440003', 'https://images.unsplash.com/photo-1532012197267-da84d127e765?w=300&h=300&fit=crop', NOW(), NOW()),
('550e8400-e29b-41d4-a716-446655441009', 'Cooking Masterclass', 'Professional cooking techniques and recipes', 2499, 120, '550e8400-e29b-41d4-a716-446655440003', 'https://images.unsplash.com/photo-1481627834876-b7833e8f5570?w=300&h=300&fit=crop', NOW(), NOW()),

-- Home & Garden
('550e8400-e29b-41d4-a716-446655441010', 'Coffee Maker', 'Premium automatic coffee maker', 15999, 40, '550e8400-e29b-41d4-a716-446655440004', 'https://images.unsplash.com/photo-1559056199-641a0ac8b55e?w=300&h=300&fit=crop', NOW(), NOW()),
('550e8400-e29b-41d4-a716-446655441011', 'Garden Tools Set', 'Complete set of essential garden tools', 7999, 25, '550e8400-e29b-41d4-a716-446655440004', 'https://images.unsplash.com/photo-1416879595882-3373a0480b5b?w=300&h=300&fit=crop', NOW(), NOW()),

-- Sports
('550e8400-e29b-41d4-a716-446655441012', 'Yoga Mat', 'Premium non-slip yoga mat for all exercises', 3499, 90, '550e8400-e29b-41d4-a716-446655440005', 'https://images.unsplash.com/photo-1571019613454-1cb2f99b2d8b?w=300&h=300&fit=crop', NOW(), NOW()),
('550e8400-e29b-41d4-a716-446655441013', 'Basketball', 'Official size basketball for indoor/outdoor play', 2999, 70, '550e8400-e29b-41d4-a716-446655440005', 'https://images.unsplash.com/photo-1546519638-68e109498ffc?w=300&h=300&fit=crop', NOW(), NOW()),
('550e8400-e29b-41d4-a716-446655441014', 'Running Shoes', 'Lightweight running shoes with excellent cushioning', 12999, 85, '550e8400-e29b-41d4-a716-446655440005', 'https://images.unsplash.com/photo-1542291026-7eec264c27ff?w=300&h=300&fit=crop', NOW(), NOW());

-- Create an admin user for testing (using correct column name: password instead of password_hash)
INSERT INTO users (id, name, email, password, role, created_at, updated_at) VALUES
('550e8400-e29b-41d4-a716-446655440100', 'Admin User', 'admin@shopmart.com', '$2b$12$LQv3c1yqBWVHxkd0LHAkCOYz6TtxMQJqhN8/LewdBPj8xBr4VqMSa', 'admin', NOW(), NOW()),
('550e8400-e29b-41d4-a716-446655440101', 'Test Customer', 'customer@shopmart.com', '$2b$12$LQv3c1yqBWVHxkd0LHAkCOYz6TtxMQJqhN8/LewdBPj8xBr4VqMSa', 'customer', NOW(), NOW());

-- Note: The password for both users is "password123" (hashed with bcrypt)
