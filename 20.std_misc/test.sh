#!/usr/bin/env bash
set -euo pipefail

chapter_dir="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
build_dir="$(mktemp -d)"
trap 'rm -rf "$build_dir"' EXIT

for source in "$chapter_dir"/*.rs; do
    name="$(basename "$source" .rs)"
    rustc --edition=2021 "$source" -o "$build_dir/$name"
    "$build_dir/$name" >/dev/null

    rustc --edition=2021 --test "$source" -o "$build_dir/${name}_tests"
    "$build_dir/${name}_tests"
done
