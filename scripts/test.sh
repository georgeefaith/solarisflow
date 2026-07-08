#!/bin/bash
set -e
echo "Running SolarisFlow Lint and Test Pipeline..."

# Check cargo test
cargo test --manifest-path contracts/solarisflow/Cargo.toml

# Check cli build
cargo build --manifest-path cli/solarisflow-cli/Cargo.toml

echo "✅ All linting and test passes succeeded!"
