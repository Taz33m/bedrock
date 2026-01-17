#!/bin/bash

# Bedrock Platform Startup Script
# Starts both the Python API server and UI static file server

set -e

echo "Starting Bedrock Platform..."

# Set default values
BEDROCK_HOST=${BEDROCK_HOST:-"0.0.0.0"}
BEDROCK_PORT=${BEDROCK_PORT:-8000}
UI_PORT=${UI_PORT:-5173}

# Create data directory
mkdir -p /app/data

# Start Python API server in background
echo "Starting Python API server on $BEDROCK_HOST:$BEDROCK_PORT..."
cd /app/python
python -m uvicorn bedrock.api:app \
    --host $BEDROCK_HOST \
    --port $BEDROCK_PORT \
    --reload \
    --app-dir /app/python/src &

API_PID=$!

# Wait for API server to start
sleep 2

# Start UI static file server
echo "Starting UI server on $BEDROCK_HOST:$UI_PORT..."
cd /app/ui/dist
python -m http.server $UI_PORT &

UI_PID=$!

# Function to cleanup on exit
cleanup() {
    echo "Shutting down..."
    kill $API_PID 2>/dev/null || true
    kill $UI_PID 2>/dev/null || true
    exit 0
}

# Set trap for cleanup
trap cleanup SIGINT SIGTERM

echo "Bedrock Platform is running!"
echo "API Server: http://$BEDROCK_HOST:$BEDROCK_PORT"
echo "UI: http://$BEDROCK_HOST:$UI_PORT"
echo "Press Ctrl+C to stop"

# Wait for processes
wait
