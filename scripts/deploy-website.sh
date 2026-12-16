#!/usr/bin/env bash
set -euo pipefail

# Decoupled deploy for superiormac.app on hetzner1.
# Only syncs static files to /srv/superiormac; never touches /opt/yt2vid or host TLS/other sites.
ROOT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
HOST="${DEPLOY_HOST:-hetzner1}"
REMOTE_DIR="/srv/superiormac"

echo "Syncing ${ROOT_DIR}/website/ -> ${HOST}:${REMOTE_DIR}/"
rsync -avz --delete \
  --chmod=Du=rwx,Dg=rx,Do=rx,Fu=rw,Fg=r,Fo=r \
  "${ROOT_DIR}/website/" \
  "${HOST}:${REMOTE_DIR}/"

echo "Verifying https://superiormac.app/ ..."
curl -fsSI --max-time 10 "https://superiormac.app/" | head -n 6
echo "Done."
