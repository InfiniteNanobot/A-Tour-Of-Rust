#!/usr/bin/env bash
set -euo pipefail

chapter_dir="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
build_dir="$(mktemp -d)"
trap 'rm -rf "$build_dir"' EXIT

cargo test --manifest-path "$chapter_dir/Cargo.toml" --target-dir "$build_dir/cargo-target"
rustc --edition=2021 --test "$chapter_dir/unit_testing.rs" -o "$build_dir/unit_testing"
"$build_dir/unit_testing"
