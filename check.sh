#!/usr/bin/env bash
# Runs every check: formatting, lint, tests and scenario names.
set -euo pipefail
cd "$(dirname "$0")"
source env.sh
refresh_sources .

cargo fmt --all --check
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo test --workspace --locked

./check-scenarios.sh
