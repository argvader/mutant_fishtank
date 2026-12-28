# Paths for the build tools. Use it with: source env.sh
export PATH="$HOME/.cargo/bin:$PATH"
export ANDROID_SDK_ROOT="${ANDROID_SDK_ROOT:-$HOME/Android/Sdk}"
export ANDROID_HOME="$ANDROID_SDK_ROOT"
export ANDROID_NDK_ROOT="${ANDROID_NDK_ROOT:-$ANDROID_SDK_ROOT/ndk/29.0.14206865}"
export PATH="$ANDROID_SDK_ROOT/platform-tools:$PATH"
# Build output stays on the Linux drive. A Windows drive is slow from WSL.
export CARGO_TARGET_DIR="${CARGO_TARGET_DIR:-$HOME/.cache/mutant_fishtank/target}"

# Makes Cargo compile this project's own code again. On a Windows drive, files get times that are
# seconds behind WSL's clock, so Cargo can miss an edit and test old code.
refresh_sources() {
  find "$1/rules" "$1/client/src" "$1/tests" -name '*.rs' -exec touch -d "@$(date +%s)" {} +
}
