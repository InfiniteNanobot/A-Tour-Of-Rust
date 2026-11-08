#!/usr/bin/env bash
set -euo pipefail

chapter_dir="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
build_dir="$(mktemp -d)"
trap 'rm -rf "$build_dir"' EXIT
source="$chapter_dir/raw_identifiers.rs"

for edition in 2018 2021 2024; do
    rustc --edition="$edition" "$source" -o "$build_dir/raw_identifiers_$edition"
    "$build_dir/raw_identifiers_$edition" >/dev/null

done

rustc --edition=2021 --test "$source" -o "$build_dir/raw_identifiers_tests"
"$build_dir/raw_identifiers_tests"
