#!/usr/bin/env bash
# Prints the path of the hook's built command, copied to dist/<name>.wasm,
# after checking that the tag (the first argument, such as hook-v0.1.0)
# matches the version in hook/Cargo.toml. The hook's name is its package
# name, which its manifest also takes. Run it after the wasm32-wasip1
# release build of hook/.
set -euo pipefail

cd "$(dirname "${BASH_SOURCE[0]}")/.."
tag="${1:?usage: release-hook.sh <tag>}"

field() { sed -n "s/^$1 *= *\"\\([^\"]*\\)\".*/\\1/p" hook/Cargo.toml | head -n1; }
name="$(field name)"
version="$(field version)"
if [ "$tag" != "hook-v$version" ]; then
  echo "tag $tag does not match hook/Cargo.toml version $version: tag hook-v$version" >&2
  exit 1
fi

built="${CARGO_TARGET_DIR:-hook/target}/wasm32-wasip1/release/$name.wasm"
mkdir -p dist
cp "$built" "dist/$name.wasm"
echo "dist/$name.wasm"
