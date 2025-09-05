#!/bin/bash

echo "启动个人博客系统..."

# 检查Docker是否运行
if ! docker info > /dev/null 2>&1; then
    echo "Docker未运行，请先启动Docker"
    exit 1
fi

# 启动所有服务
echo "启动Docker容器..."
docker-compose up -d

echo "等待服务启动..."
sleep 10

# 检查服务状态
echo "检查服务状态..."
docker-compose ps

echo ""
echo "访问地址："
echo "前端: http://localhost:3000"
echo "后端API: http://localhost:8080"
echo "API文档: http://localhost:8080/health"
echo ""
echo "使用以下命令查看日志："
echo "docker-compose logs -f"
echo ""
echo "使用以下命令停止服务："
echo "docker-compose down"