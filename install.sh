#!/usr/bin/env bash
set -euo pipefail

REPO="Microwave-Microwave/SuperiorMac"
APP_NAME="SuperiorMac.app"
TARGET_APP="/Applications/${APP_NAME}"
BASE_URL="https://github.com/${REPO}/releases/latest/download"

# Optional: uninstall mode
if [ "${1:-}" = "--uninstall" ] || [ "${1:-}" = "--purge" ]; then
  echo "Quitting SuperiorMac..."
  osascript -e 'tell application "SuperiorMac" to quit' >/dev/null 2>&1 || true
  sleep 1
  if [ -d "${TARGET_APP}" ]; then
    if [ -w "/Applications" ] && [ -w "${TARGET_APP}" ]; then
      rm -rf "${TARGET_APP}"
    else
      sudo rm -rf "${TARGET_APP}" </dev/tty
    fi
    echo "Removed ${TARGET_APP}."
  else
    echo "${TARGET_APP} is not installed."
  fi
  if [ "${1:-}" = "--purge" ]; then
    rm -rf \
      "${HOME}/Library/Application Support/superiormac" \
      "${HOME}/Library/Caches/dev.superiormac.desktop" \
      "${HOME}/Library/WebKit/dev.superiormac.desktop"
    echo "Purged SuperiorMac settings and caches."
  fi
  exit 0
fi

if [ "$(uname -s)" != "Darwin" ]; then
  echo "Error: SuperiorMac is only supported on macOS." >&2
  exit 1
fi

ARCH="$(uname -m)"
if [ "${ARCH}" != "arm64" ]; then
  echo "Error: Prebuilt releases currently target Apple Silicon (arm64); detected '${ARCH}'." >&2
  exit 1
fi

ZIP_NAME="SuperiorMac-macos-${ARCH}.zip"
TMP_DIR="$(mktemp -d)"
trap 'rm -rf "${TMP_DIR}"' EXIT

echo "Downloading SuperiorMac (latest)..."
/usr/bin/curl -fL# -o "${TMP_DIR}/${ZIP_NAME}" "${BASE_URL}/${ZIP_NAME}"
/usr/bin/curl -fsSL -o "${TMP_DIR}/SHA256SUMS.txt" "${BASE_URL}/SHA256SUMS.txt"

echo "Verifying SHA-256 checksum..."
EXPECTED="$(awk -v f="${ZIP_NAME}" '$2 == f || $2 == "*" f { print tolower($1); exit }' "${TMP_DIR}/SHA256SUMS.txt")"
if [ -z "${EXPECTED}" ]; then
  echo "Error: Could not find ${ZIP_NAME} in SHA256SUMS.txt." >&2
  exit 1
fi
ACTUAL="$(/usr/bin/shasum -a 256 "${TMP_DIR}/${ZIP_NAME}" | awk '{ print tolower($1) }')"
if [ "${ACTUAL}" != "${EXPECTED}" ]; then
  echo "Error: SHA-256 mismatch! Expected ${EXPECTED}, got ${ACTUAL}." >&2
  exit 1
fi

echo "Extracting ${APP_NAME}..."
/usr/bin/ditto -x -k "${TMP_DIR}/${ZIP_NAME}" "${TMP_DIR}/extracted"
NEW_APP="${TMP_DIR}/extracted/${APP_NAME}"
if [ ! -d "${NEW_APP}" ]; then
  echo "Error: ${APP_NAME} not found inside archive." >&2
  exit 1
fi

# Quit existing instance cleanly if running
if pgrep -f "${TARGET_APP}/Contents/MacOS/superiormac-desktop" >/dev/null 2>&1; then
  echo "Closing running SuperiorMac..."
  osascript -e 'tell application "SuperiorMac" to quit' >/dev/null 2>&1 || true
  for _ in 1 2 3 4 5 6 7 8 9 10; do
    pgrep -f "${TARGET_APP}/Contents/MacOS/superiormac-desktop" >/dev/null 2>&1 || break
    sleep 0.25
  done
fi

echo "Installing to ${TARGET_APP}..."
if [ -w "/Applications" ] && { [ ! -e "${TARGET_APP}" ] || [ -w "${TARGET_APP}" ]; }; then
  rm -rf "${TARGET_APP}"
  /usr/bin/ditto "${NEW_APP}" "${TARGET_APP}"
else
  sudo rm -rf "${TARGET_APP}" </dev/tty
  sudo /usr/bin/ditto "${NEW_APP}" "${TARGET_APP}" </dev/tty
fi

/usr/bin/xattr -dr com.apple.quarantine "${TARGET_APP}" >/dev/null 2>&1 || true

echo "Launching SuperiorMac..."
/usr/bin/open -a "${TARGET_APP}"
echo "Done! SuperiorMac is installed in ${TARGET_APP}."
