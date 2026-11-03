#!/usr/bin/env bash
set -euo pipefail

chapter_dir="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
build_dir="$(mktemp -d)"
trap 'rm -rf "$build_dir"' EXIT

# Compile the library crate, then link it into a separate binary crate.
rustc --edition=2015 --crate-type=lib --crate-name=rary \
  "$chapter_dir/rary.rs" --out-dir "$build_dir"
rustc --edition=2015 "$chapter_dir/executable.rs" \
  --extern "rary=$build_dir/library.rlib" -o "$build_dir/executable"

"$build_dir/executable"
