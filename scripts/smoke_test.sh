#!/bin/bash
set -e
echo "Starting SolarisFlow Smoke Test..."

# Quick invoke contract version
stellar contract invoke \
  --id $CONTRACT_ID \
  --source-account $ADMIN_KEY \
  --network $NETWORK \
  -- get_contract_version

echo "✅ Smoke test passed."
