#!/usr/bin/env bash
set -euo pipefail

chapter_dir="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
build_dir="$(mktemp -d)"
trap 'rm -rf "$build_dir"' EXIT

cargo test --manifest-path "$chapter_dir/Cargo.toml" --target-dir "$build_dir/target"
cargo doc --manifest-path "$chapter_dir/Cargo.toml" --no-deps --target-dir "$build_dir/target"
