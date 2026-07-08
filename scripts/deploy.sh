#!/bin/bash
set -e
echo "Building SolarisFlow contract..."
cargo build --target wasm32-unknown-unknown --release --package solarisflow

echo "Deploying contract to Stellar network $NETWORK..."
stellar contract deploy \
  --wasm target/wasm32-unknown-unknown/release/solarisflow.wasm \
  --source-account $SOURCE_ACCOUNT \
  --network $NETWORK
