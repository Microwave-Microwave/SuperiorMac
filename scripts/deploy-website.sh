#!/usr/bin/env bash
set -euo pipefail

# Syncs static website/ files to the configured static web root (never touches other hosted services).
ROOT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
HOST="${DEPLOY_HOST:?Set DEPLOY_HOST (e.g. DEPLOY_HOST=my-server ./scripts/deploy-website.sh)}"
REMOTE_DIR="${DEPLOY_REMOTE_DIR:-/srv/superiormac}"

echo "Syncing ${ROOT_DIR}/website/ -> ${HOST}:${REMOTE_DIR}/"
rsync -avz --delete \
  --chmod=Du=rwx,Dg=rx,Do=rx,Fu=rw,Fg=r,Fo=r \
  "${ROOT_DIR}/website/" \
  "${HOST}:${REMOTE_DIR}/"

echo "Verifying https://superiormac.app/ ..."
curl -fsSI --max-time 10 "https://superiormac.app/" | head -n 6
echo "Done."
