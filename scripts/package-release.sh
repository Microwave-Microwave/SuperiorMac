#!/usr/bin/env bash
set -euo pipefail

ROOT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
APP_BUNDLE="${ROOT_DIR}/target/release/bundle/macos/SuperiorMac.app"
OUT_DIR="${ROOT_DIR}/dist-release"
ARCH="$(uname -m)"
ASSET_NAME="SuperiorMac-macos-${ARCH}.zip"

if [ ! -d "${APP_BUNDLE}" ]; then
  echo "Error: ${APP_BUNDLE} not found. Run 'cd apps/desktop && npx tauri build --bundles app' first." >&2
  exit 1
fi

rm -rf "${OUT_DIR}"
mkdir -p "${OUT_DIR}"

# Use Apple's ditto so macOS bundle metadata, symlinks & permissions stay intact
/usr/bin/ditto -c -k --sequesterRsrc --keepParent "${APP_BUNDLE}" "${OUT_DIR}/${ASSET_NAME}"

(
  cd "${OUT_DIR}"
  /usr/bin/shasum -a 256 "${ASSET_NAME}" > SHA256SUMS.txt
)

echo "Packaged release artifacts in ${OUT_DIR}:"
ls -lh "${OUT_DIR}"
cat "${OUT_DIR}/SHA256SUMS.txt"
