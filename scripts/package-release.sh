#!/usr/bin/env bash
set -euo pipefail

ROOT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
APP_BUNDLE="${ROOT_DIR}/target/release/bundle/macos/SuperiorMac.app"
OUT_DIR="${ROOT_DIR}/dist-release"
ARCH="$(uname -m)"
ZIP_NAME="SuperiorMac-macos-${ARCH}.zip"
DMG_NAME="SuperiorMac-macos-${ARCH}.dmg"

if [ ! -d "${APP_BUNDLE}" ]; then
  echo "Error: ${APP_BUNDLE} not found. Run 'cd apps/desktop && npx tauri build --bundles app' first." >&2
  exit 1
fi

# Guard: verify the built .app bundle version matches Cargo.toml so stale bundles can NEVER be packaged!
EXPECTED_VER="$(awk -F'"' '/^version = "/ { print $2; exit }' "${ROOT_DIR}/Cargo.toml")"
BUNDLE_VER="$(/usr/libexec/PlistBuddy -c 'Print :CFBundleShortVersionString' "${APP_BUNDLE}/Contents/Info.plist")"
if [ "${BUNDLE_VER}" != "${EXPECTED_VER}" ]; then
  echo "Error: Stale app bundle! Info.plist is v${BUNDLE_VER}, expected v${EXPECTED_VER} from Cargo.toml." >&2
  exit 1
fi

rm -rf "${OUT_DIR}"
mkdir -p "${OUT_DIR}"

# 0a. Bundle pre-compiled native Swift helper (MediaRemote, Vision OCR, NSColorSampler)
#     inside SuperiorMac.app/Contents/MacOS/ so brand-new Macs without Xcode CLT work cleanly.
HELPER_BIN="${ROOT_DIR}/target/release/superiormac-helper"
if [ ! -f "${HELPER_BIN}" ]; then
  echo "Error: ${HELPER_BIN} not found. Build the workspace first." >&2
  exit 1
fi
cp -f "${HELPER_BIN}" "${APP_BUNDLE}/Contents/MacOS/superiormac-helper"
chmod 755 "${APP_BUNDLE}/Contents/MacOS/superiormac-helper"

# 0b. Apply a valid ad-hoc bundle signature (signs both main binary & helper)
/usr/bin/codesign --force --deep --sign - "${APP_BUNDLE}"
/usr/bin/codesign --verify --deep --strict "${APP_BUNDLE}"

# 1. Package .zip for in-app one-click auto-updater (ditto preserves macOS bundle structure)
/usr/bin/ditto -c -k --sequesterRsrc --keepParent "${APP_BUNDLE}" "${OUT_DIR}/${ZIP_NAME}"

# 2. Package drag-to-Applications .dmg installer cleanly via hdiutil (fast & reliable locally + in CI)
STAGE_DMG="$(mktemp -d)"
trap 'rm -rf "${STAGE_DMG}"' EXIT
/usr/bin/ditto "${APP_BUNDLE}" "${STAGE_DMG}/SuperiorMac.app"
ln -s /Applications "${STAGE_DMG}/Applications"
/usr/bin/hdiutil create \
  -volname "SuperiorMac" \
  -srcfolder "${STAGE_DMG}" \
  -ov \
  -format UDZO \
  "${OUT_DIR}/${DMG_NAME}"

(
  cd "${OUT_DIR}"
  /usr/bin/shasum -a 256 "${DMG_NAME}" "${ZIP_NAME}" > SHA256SUMS.txt
)

echo "Packaged release artifacts in ${OUT_DIR}:"
ls -lh "${OUT_DIR}"
cat "${OUT_DIR}/SHA256SUMS.txt"
