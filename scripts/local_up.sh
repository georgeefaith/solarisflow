#!/bin/bash
set -e
echo "Starting local Stellar node container..."
docker compose up -d

echo "✅ Stellar local node is running with Soroban RPC at http://localhost:8000/soroban/rpc"
