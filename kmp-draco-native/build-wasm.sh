#!/usr/bin/env bash
# Build kmp_draco_native.js + _bg.wasm via wasm-bindgen into dist/wasm
# Requires: rustup target wasm32-unknown-unknown, wasm-bindgen-cli matching Cargo.lock
set -euo pipefail

ROOT="$(cd "$(dirname "$0")" && pwd)"
DIST="$ROOT/dist/wasm"
TARGET="wasm32-unknown-unknown"
OUT_NAME="kmp_draco_native"

export PATH="${HOME}/.cargo/bin:${PATH}"
# shellcheck disable=SC1090
[ -f "${HOME}/.cargo/env" ] && source "${HOME}/.cargo/env"

if ! command -v cargo >/dev/null 2>&1; then
  echo "cargo not found; install rustup first" >&2
  exit 1
fi
if ! command -v wasm-bindgen >/dev/null 2>&1; then
  echo "wasm-bindgen not found; cargo install wasm-bindgen-cli --version 0.2.100" >&2
  echo "(pin to Cargo.lock wasm-bindgen version)" >&2
  exit 1
fi

rustup target add "$TARGET" >/dev/null

cd "$ROOT"
echo "==> cargo build --release ($TARGET)"
cargo build --release --target "$TARGET"

WASM="$ROOT/target/$TARGET/release/${OUT_NAME}.wasm"
# cdylib may be named with underscores
if [ ! -f "$WASM" ]; then
  WASM="$ROOT/target/$TARGET/release/kmp_draco_native.wasm"
fi
if [ ! -f "$WASM" ]; then
  echo "missing wasm artifact under target/$TARGET/release/" >&2
  ls -la "$ROOT/target/$TARGET/release/" | head -40 >&2
  exit 1
fi

rm -rf "$DIST"
mkdir -p "$DIST"
echo "==> wasm-bindgen"
wasm-bindgen "$WASM" \
  --target no-modules \
  --no-typescript \
  --out-dir "$DIST" \
  --out-name "$OUT_NAME"

# Host glue stub: window.__kmpDraco.decodeMesh / encode* (ABI 3)
# no-modules: exports live on wasm_bindgen after init (not a separate kmp_draco_native global).
cat > "$DIST/kmp_draco_glue.js" <<'EOF'
/* Host: load kmp_draco_native.js then this file; await wasm_bindgen(bytes|url) before use. */
(function (global) {
  function api() {
    return global.wasm_bindgen;
  }
  function ready() {
    var w = api();
    return !!w && typeof w.kmpDracoDecodeMesh === "function";
  }
  function decodeMesh(u8, skipAttrMask) {
    if (!ready()) throw new Error("kmp-draco wasm not loaded");
    if (skipAttrMask == null || skipAttrMask === 0) {
      return api().kmpDracoDecodeMesh(u8);
    }
    return api().kmpDracoDecodeMeshWithOptions(u8, skipAttrMask >>> 0);
  }
  global.__kmpDraco = {
    abiVersion: function () {
      if (!ready()) throw new Error("kmp-draco wasm not loaded");
      return api().kmpDracoAbiVersion();
    },
    decodeMesh: decodeMesh,
    /** @deprecated use decodeMesh */
    decode: decodeMesh,
    decodePointCloud: function (u8, skipAttrMask) {
      if (!ready()) throw new Error("kmp-draco wasm not loaded");
      if (skipAttrMask == null || skipAttrMask === 0) {
        return api().kmpDracoDecodePointCloud(u8);
      }
      return api().kmpDracoDecodePointCloudWithOptions(u8, skipAttrMask >>> 0);
    },
    decodeAnimation: function (u8) {
      if (!ready()) throw new Error("kmp-draco wasm not loaded");
      return api().kmpDracoDecodeAnimation(u8);
    },
    encodeMesh: function (mesh, opts) {
      if (!ready()) throw new Error("kmp-draco wasm not loaded");
      return api().kmpDracoEncodeMesh(mesh, opts || new Int32Array(0));
    },
    encodePointCloud: function (cloud, opts) {
      if (!ready()) throw new Error("kmp-draco wasm not loaded");
      return api().kmpDracoEncodePointCloud(cloud, opts || new Int32Array(0));
    },
    encodeAnimation: function (anim, opts) {
      if (!ready()) throw new Error("kmp-draco wasm not loaded");
      return api().kmpDracoEncodeAnimation(anim, opts || new Int32Array(0));
    },
  };
})(typeof self !== "undefined" ? self : this);
EOF

# Sync npm package payload
NPM_DIR="$ROOT/npm"
mkdir -p "$NPM_DIR"
cp "$DIST/kmp_draco_native.js" "$DIST/kmp_draco_native_bg.wasm" "$DIST/kmp_draco_glue.js" "$NPM_DIR/"

echo "OK → $DIST (+ npm/)"
ls -la "$DIST"
du -sh "$DIST"/*
