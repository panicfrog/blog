@echo off
echo 启动个人博客系统...

REM 检查Docker是否运行
docker info >nul 2>&1
if errorlevel 1 (
    echo Docker未运行，请先启动Docker
    pause
    exit /b 1
)

REM 启动所有服务
echo 启动Docker容器...
docker-compose up -d

echo 等待服务启动...
timeout /t 10 /nobreak >nul

REM 检查服务状态
echo 检查服务状态...
docker-compose ps

echo.
echo 访问地址：
echo 前端: http://localhost:3000
echo 后端API: http://localhost:8080
echo API文档: http://localhost:8080/health
echo.
echo 使用以下命令查看日志：
echo docker-compose logs -f
echo.
echo 使用以下命令停止服务：
echo docker-compose down
echo.
pause