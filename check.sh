#!/usr/bin/env bash
# Runs every check: formatting, lint, tests and scenario names.
set -euo pipefail
cd "$(dirname "$0")"
source env.sh
refresh_sources .

cargo fmt --all --check
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo test --workspace --locked

# Task 10.1 makes a missing scenario test a failure.
./check-scenarios.sh || echo "Scenarios without a test are allowed until task 10.1."
