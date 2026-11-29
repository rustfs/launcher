#!/usr/bin/env bash
# Locate the rustfs / rustfs.exe executable inside an extracted release archive,
# including archives that nest files under a subdirectory (matching rustfs_update.rs).
# Usage: find-extracted-rustfs.sh <extracted-dir>

set -euo pipefail

find_extracted_rustfs() {
  local dir="$1"
  if [[ ! -d "$dir" ]]; then
    return 1
  fi
  local found
  found="$(
    find "$dir" -type f \( -iname 'rustfs' -o -iname 'rustfs.exe' \) | LC_ALL=C sort | head -n 1
  )"
  if [[ -z "$found" ]]; then
    return 1
  fi
  printf '%s\n' "$found"
}

if [[ "${1:-}" == "--self-test" ]]; then
  tmp="$(mktemp -d)"
  trap 'rm -rf "$tmp"' EXIT

  mkdir -p "$tmp/flat"
  printf 'bin' > "$tmp/flat/rustfs"
  test "$(find_extracted_rustfs "$tmp/flat")" = "$tmp/flat/rustfs"

  mkdir -p "$tmp/nested/payload/bin"
  printf 'mz' > "$tmp/nested/payload/bin/rustfs.exe"
  test "$(find_extracted_rustfs "$tmp/nested")" = "$tmp/nested/payload/bin/rustfs.exe"

  mkdir -p "$tmp/empty"
  printf 'docs' > "$tmp/empty/README.md"
  if find_extracted_rustfs "$tmp/empty" >/dev/null 2>&1; then
    echo "expected archive without rustfs binary to fail" >&2
    exit 1
  fi

  echo "find-extracted-rustfs self-test passed"
  exit 0
fi

find_extracted_rustfs "${1:?extracted directory}"
