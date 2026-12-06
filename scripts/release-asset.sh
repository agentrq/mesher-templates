#!/usr/bin/env bash
# Prints the path of the root connector's built component, copied to
# dist/<manifest name>.wasm (the name the catalog looks for), after checking
# that the tag (the first argument, such as my-connector-v0.1.0) is
# <name>-v<version> of manifest.json. Run it after the wasm32-wasip2 release
# build.
set -euo pipefail

cd "$(dirname "${BASH_SOURCE[0]}")/.."
tag="${1:?usage: release-asset.sh <tag>}"

field() { sed -n "s/^  \"$1\": *\"\\([^\"]*\\)\".*/\\1/p" manifest.json | head -n1; }
name="$(field name)"
version="$(field version)"
if [ "$tag" != "$name-v$version" ]; then
  echo "tag $tag does not match manifest.json: tag $name-v$version" >&2
  exit 1
fi

crate="$(sed -n 's/^name *= *"\([^"]*\)".*/\1/p' Cargo.toml | head -n1)"
built="${CARGO_TARGET_DIR:-target}/wasm32-wasip2/release/${crate//-/_}.wasm"
mkdir -p dist
cp "$built" "dist/$name.wasm"
echo "dist/$name.wasm"
