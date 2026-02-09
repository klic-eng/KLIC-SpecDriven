#!/bin/bash
# QMD Docker Build Script with Korean Support

set -e

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
PROJECT_ROOT="$(cd "$SCRIPT_DIR/../.." && pwd)"

echo "=========================================="
echo "QMD Docker Build with Korean Support"
echo "=========================================="
echo "Project Root: $PROJECT_ROOT"
echo ""

# Check if Docker is installed
if ! command -v docker &> /dev/null; then
    echo "Error: Docker is not installed"
    exit 1
fi

# Check if Docker Compose is installed
if ! command -v docker-compose &> /dev/null && ! docker compose version &> /dev/null; then
    echo "Error: Docker Compose is not installed"
    exit 1
fi

# Determine which docker compose command to use
if docker compose version &> /dev/null; then
    DOCKER_COMPOSE="docker compose"
else
    DOCKER_COMPOSE="docker-compose"
fi

cd "$SCRIPT_DIR"

# Create .env if not exists
if [ ! -f .env ]; then
    echo "Creating .env from .env.example..."
    cp .env.example .env
    echo "Please edit .env if needed"
fi

# Parse command line arguments
COMMAND=${1:-"build"}

case $COMMAND in
    build)
        echo "Building QMD Docker image..."
        $DOCKER_COMPOSE build --no-cache qmd
        echo "Build complete!"
        ;;
    up)
        echo "Starting QMD services..."
        $DOCKER_COMPOSE up -d
        echo ""
        echo "Services started:"
        echo "  - QMD: http://localhost:3719"
        echo "  - Elasticsearch: http://localhost:9200"
        echo ""
        echo "Check logs: $DOCKER_COMPOSE logs -f"
        ;;
    down)
        echo "Stopping QMD services..."
        $DOCKER_COMPOSE down
        echo "Services stopped"
        ;;
    restart)
        echo "Restarting QMD services..."
        $DOCKER_COMPOSE restart
        ;;
    logs)
        SERVICE=${2:-"qmd"}
        echo "Showing logs for $SERVICE..."
        $DOCKER_COMPOSE logs -f "$SERVICE"
        ;;
    status)
        echo "Service status:"
        $DOCKER_COMPOSE ps
        ;;
    clean)
        echo "Cleaning up containers and volumes..."
        read -p "This will delete all data. Continue? [y/N] " -n 1 -r
        echo
        if [[ $REPLY =~ ^[Yy]$ ]]; then
            $DOCKER_COMPOSE down -v
            echo "Cleanup complete"
        else
            echo "Aborted"
        fi
        ;;
    ui)
        echo "Starting services with Kibana UI..."
        $DOCKER_COMPOSE --profile ui up -d
        echo ""
        echo "Services started:"
        echo "  - QMD: http://localhost:3719"
        echo "  - Elasticsearch: http://localhost:9200"
        echo "  - Kibana: http://localhost:5601"
        ;;
    test)
        echo "Testing QMD service..."
        sleep 3
        echo "Health check:"
        curl -s http://localhost:3719/health || echo "QMD not responding"
        echo ""
        echo "Elasticsearch:"
        curl -s http://localhost:9200/_cluster/health || echo "ES not responding"
        ;;
    *)
        echo "Usage: $0 {build|up|down|restart|logs|status|clean|ui|test}"
        echo ""
        echo "Commands:"
        echo "  build    - Build QMD Docker image"
        echo "  up       - Start all services"
        echo "  down     - Stop all services"
        echo "  restart  - Restart services"
        echo "  logs     - Show logs (service name optional)"
        echo "  status   - Show service status"
        echo "  clean    - Remove containers and volumes"
        echo "  ui       - Start with Kibana UI"
        echo "  test     - Test service health"
        exit 1
        ;;
esac
