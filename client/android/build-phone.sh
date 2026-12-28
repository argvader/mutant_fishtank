#!/usr/bin/env bash
# Builds a release app for the phone and prints where it is. Options go to Cargo.
set -euo pipefail
cd "$(dirname "$0")"
source ../../env.sh
refresh_sources ../..

cargo ndk -t arm64-v8a -P 31 -o app/src/main/jniLibs build --release --locked -p client --lib "$@"
# Build output stays on the Linux drive, like Cargo's.
./gradlew --quiet --project-cache-dir "$CARGO_TARGET_DIR/gradle" assembleRelease
echo "$PWD/app/build/outputs/apk/release/app-release.apk"
