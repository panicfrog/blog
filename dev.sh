#!/bin/bash

echo "启动开发环境..."

# 启动数据库
echo "启动数据库..."
docker-compose up -d postgres

echo "等待数据库启动..."
sleep 5

# 在后台启动后端
echo "启动后端API..."
cd backend
cargo run &
BACKEND_PID=$!
cd ..

# 等待后端启动
echo "等待后端启动..."
sleep 10

# 启动前端
echo "启动前端..."
cd frontend
npm run dev &
FRONTEND_PID=$!
cd ..

echo ""
echo "开发环境已启动"
echo "前端: http://localhost:5173"
echo "后端API: http://localhost:8080"
echo ""
echo "按 Ctrl+C 停止所有服务"

# 等待用户中断
trap 'echo "停止服务..."; kill $BACKEND_PID $FRONTEND_PID; docker-compose down; exit' INT
wait