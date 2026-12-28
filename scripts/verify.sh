#!/usr/bin/env bash
# The exchange proofs: every example's PCF read and solved by Datum Pipe's own engine, and every
# example's glTF checked by the Khronos validator. Run from the repository root.
set -euo pipefail
out=$(mktemp -d)
cargo run -q -p datum-core --example export -- "$out" >/dev/null
# (0.4.12) Datum Pipe is pinned, so this proof changes only when we move the pin (after checking
# the new version passes). PIPE_REF=latest tries Datum Pipe's newest version instead.
PIPE_PIN=9af9a6e4ecb49018be3ca754061521b22c3bbe00
pipe=$(mktemp -d)/datum-pipe
if [ "${PIPE_REF:-}" = "latest" ]; then
  git clone -q --depth 1 https://github.com/Edgar-Mendonca/Datum-Pipe "$pipe"
else
  git init -q "$pipe"
  git -C "$pipe" fetch -q --depth 1 https://github.com/Edgar-Mendonca/Datum-Pipe "${PIPE_REF:-$PIPE_PIN}"
  git -C "$pipe" checkout -q FETCH_HEAD
fi
cp scripts/pipe-read.rs "$pipe/crates/core/examples/layout_read.rs"
echo "Datum Pipe $(git -C "$pipe" rev-parse --short HEAD) reads Datum Layout's files:"
(cd "$pipe" && cargo run -q --release -p datum-core --example layout_read -- "$out") | tee "$out/pipe.txt"
! grep -q "^FAIL" "$out/pipe.txt"
v=$(mktemp -d); (cd "$v" && npm i -q --no-save gltf-validator@2.0.0-dev.3.10 >/dev/null 2>&1)
echo "glTF:"
NODE_PATH="$v/node_modules" node scripts/gltf-validate.cjs "$out"/*.glb | tee "$out/gltf.txt"
! grep -q "^FAIL" "$out/gltf.txt"
