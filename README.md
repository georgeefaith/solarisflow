# SolarisFlow

![SolarisFlow Banner](docs/images/solarisflow_banner.jpg)

**Scalable, secure, and decentralized payment processing smart contracts for Soroban on Stellar.**

SolarisFlow is a production-grade payment processing smart contract for the Stellar Soroban network.

---

## Overview

SolarisFlow provides:
- **Merchant Management** — profile registration, verification, deactivation, and analytics.
- **Payment Processing** — Ed25519 signature-verified token transfers with platform fee deductions.
- **Refund Lifecycle** — complete workflow: `initiate` → `approve`/`reject` → `execute`.
- **Multi-Signature Payments** — configurable signature thresholds for joint accounts.
- **Payment History Queries** — cursor-based paginated, filtered, and sorted history lookups.
- **Admin Controls** — pause/unpause gates, allowed token gating, global stats, archiving, and cleanups.

---

## Project Structure

```
solarisflow/
├── .github/
│   └── workflows/
│       ├── ci.yml            # CI build and test workflow
│       └── release.yml       # Release tags compiler
│
├── contracts/
│   └── solarisflow/
│       ├── Cargo.toml        # Smart contract manifest
│       └── src/
│           ├── lib.rs        # Contract entrypoints
│           ├── types.rs      # Struct and enum schemas
│           ├── storage.rs    # Persistent storage operations
│           ├── error.rs      # Typed error codes
│           ├── helper.rs     # Signature and XDR serialization
│           └── test.rs       # Complete unit tests
│
├── cli/
│   └── solarisflow-cli/      # Rust CLI tool
│       ├── Cargo.toml
│       └── src/
│           └── main.rs       # CLI subcommands parsing
│
├── frontend/                 # Interactive HTML dashboards
│   ├── history.html          # Paginated history dashboard
│   ├── receipt.html          # Order receipt viewer
│   ├── multisig.html         # Multisig signer panel
│   └── package.json          # Dev server runner configuration
│
├── scripts/                  # Shell runner utilities
│   ├── deploy.sh             # Build and deploy target
│   ├── test.sh               # Local test suite trigger
│   ├── local_up.sh           # Starts local network
│   ├── smoke_test.sh         # Smoke test on-chain invoke
│   └── dev.sh                # Launches local web server
│
├── Cargo.toml                # Root workspace manifest
├── rust-toolchain.toml       # Toolchain locking config
├── CHANGELOG.md              # Project history logs
├── CONTRIBUTING.md           # Developer guidelines
├── LICENSE                   # MIT License
└── SECURITY.md               # Incident disclosures policy
```

---

## Quick Start

### Prerequisites
- **Rust (stable)**: [Install Rust](https://rustup.rs)
- **Stellar CLI**: [Install Stellar CLI](https://developers.stellar.org/docs/tools/stellar-cli)
- **Docker Desktop**: [Docker Desktop](https://www.docker.com/products/docker-desktop)

Verify prerequisites:
```bash
rustc --version
cargo --version
stellar --version
docker --version
```

Make sure the WASM compile target is installed:
```bash
rustup target add wasm32-unknown-unknown
```

### 1. Run Tests
Run the test pipeline locally:
```bash
./scripts/test.sh
```

### 2. Build the Contract WASM
```bash
cargo build --target wasm32-unknown-unknown --release --package solarisflow
```
The optimized WASM artifact will compile to:
`target/wasm32-unknown-unknown/release/solarisflow.wasm`

### 3. Start Local Node & Deploy
Start a local Stellar network using the compose container:
```bash
docker compose up -d
```

Deploy the contract:
```bash
NETWORK=local SOURCE_ACCOUNT=<secret-key> ./scripts/deploy.sh
```

---

## CLI Usage

SolarisFlow CLI provides quick access to core payment operations:

```bash
# Build the CLI
cargo build --manifest-path cli/solarisflow-cli/Cargo.toml

# Pay an order
./target/debug/solarisflow-cli pay --merchant G... --amount 1000 --order_id ORDER_001

# Initiate a refund
./target/debug/solarisflow-cli refund --order_id ORDER_001 --amount 500

# Query statistics
./target/debug/solarisflow-cli stats
```

---

## Frontend Preview Quickstart

Serve the frontend pages locally on `http://localhost:3000` with live reload:
```bash
./scripts/dev.sh
```

---

## Smart Contract Events

| Event name | Trigger |
| :--- | :--- |
| `solarisflow/admin_set` | Admin initialized |
| `solarisflow/merchant_registered` | New merchant registered |
| `solarisflow/merchant_updated` | Profile updated |
| `solarisflow/merchant_deactivated` | Merchant deactivated |
| `solarisflow/payment_processed` | Payment completed |
| `solarisflow/payment_archived` | Payment record removed |
| `solarisflow/refund_initiated` | Refund request opened |
| `solarisflow/refund_approved` | Refund approved |
| `solarisflow/refund_rejected` | Refund rejected |
| `solarisflow/refund_executed` | Refund transfer completed |
| `solarisflow/multisig_initiated` | Multisig payment created |
| `solarisflow/multisig_executed` | Multisig payment executed |
| `solarisflow/payment_request_paid` | Payment request completed |
| `solarisflow/suspicious_activity` | Safety threshold exceeded |

---

## License

MIT © 2026 SolarisFlow Contributors
