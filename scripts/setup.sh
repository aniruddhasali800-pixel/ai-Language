#!/usr/bin/env sh
set -eu

KIT_ROOT="$(cd "$(dirname "$0")/.." && pwd)"
COMPILER_DIR="$KIT_ROOT/compiler"

echo "Checking prerequisites (Rust stable and Node.js LTS)..."
for tool in rustc cargo node npm; do
  if ! command -v "$tool" >/dev/null 2>&1; then
    echo "Missing required tool: $tool" >&2
    echo "Install Rust stable from https://rustup.rs/ and Node.js LTS from https://nodejs.org/" >&2
    exit 1
  fi
  printf "  %s: %s\n" "$tool" "$("$tool" --version)"
done

cd "$COMPILER_DIR"
cargo test
cargo build --release

echo ""
echo "Sali Rust compiler built successfully."
echo "Next steps:"
echo "  node sali/bin/sali.js check examples/hello.si"
echo "  node sali/bin/sali.js check examples/pages/Home.one"
echo "  node sali/bin/sali.js build path/to/your-page.si --out ./out"
