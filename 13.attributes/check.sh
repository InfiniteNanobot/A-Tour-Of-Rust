#!/usr/bin/env bash
set -euo pipefail

chapter_dir="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
build_dir="$(mktemp -d)"
trap 'rm -rf "$build_dir"' EXIT

rustc --edition=2021 "$chapter_dir/dead_code.rs" -o "$build_dir/dead_code"
"$build_dir/dead_code"

# The crate-level attributes select a library named libattribute_demo.rlib.
rustc --edition=2021 "$chapter_dir/crate_attributes.rs" --out-dir "$build_dir"

rustc --edition=2021 "$chapter_dir/cfg.rs" -o "$build_dir/cfg"
"$build_dir/cfg"

# Compile and run the custom conditional both with and without the flag.
rustc --edition=2021 "$chapter_dir/custom_cfg.rs" -o "$build_dir/custom_cfg_off"
"$build_dir/custom_cfg_off"
rustc --edition=2021 --cfg some_condition "$chapter_dir/custom_cfg.rs" \
  -o "$build_dir/custom_cfg_on"
"$build_dir/custom_cfg_on"
