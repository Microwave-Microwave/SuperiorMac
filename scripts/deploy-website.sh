#!/usr/bin/env bash
set -euo pipefail

# Syncs static website/ files to the configured static web root (never touches other hosted services).
ROOT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
HOST="${DEPLOY_HOST:?Set DEPLOY_HOST (e.g. DEPLOY_HOST=hetzner1 ./scripts/deploy-website.sh)}"
REMOTE_DIR="${DEPLOY_REMOTE_DIR:-/srv/superiormac}"
MIN_CERT_DAYS="${MIN_CERT_DAYS:-14}"

echo "Syncing ${ROOT_DIR}/website/ -> ${HOST}:${REMOTE_DIR}/"
rsync -avz --delete-after \
  --chmod=Du=rwx,Dg=rx,Do=rx,Fu=rw,Fg=r,Fo=r \
  "${ROOT_DIR}/website/" \
  "${HOST}:${REMOTE_DIR}/"

check_tls_cert() {
  local host="$1"
  local min_secs=$((MIN_CERT_DAYS * 86400))
  local cert
  cert="$(openssl s_client -servername "$host" -connect "${host}:443" </dev/null 2>/dev/null \
    | openssl x509 2>/dev/null || true)"
  if [ -z "$cert" ]; then
    echo "ERROR: TLS handshake failed for https://${host}/ (no valid certificate presented)" >&2
    exit 1
  fi
  if ! printf '%s\n' "$cert" | openssl x509 -noout -checkend "$min_secs" >/dev/null 2>&1; then
    echo "ERROR: TLS certificate for ${host} expires within ${MIN_CERT_DAYS} days" >&2
    printf '%s\n' "$cert" | openssl x509 -noout -subject -issuer -dates >&2
    exit 1
  fi
  printf '%s\n' "$cert" | openssl x509 -noout -subject -issuer -enddate
}

echo "Verifying TLS + HTTPS for https://superiormac.app/ ..."
check_tls_cert "superiormac.app"
body="$(curl -fsS --max-time 15 "https://superiormac.app/")"
if ! printf '%s' "$body" | grep -q '<title>SuperiorMac'; then
  echo "ERROR: https://superiormac.app/ did not return expected SuperiorMac HTML" >&2
  exit 1
fi
curl -fsSI --max-time 10 "https://superiormac.app/" | head -n 6

echo "Verifying TLS + redirect for https://www.superiormac.app/ ..."
check_tls_cert "www.superiormac.app"
www_headers="$(curl -fsSI --max-time 10 "https://www.superiormac.app/")"
if ! printf '%s' "$www_headers" | grep -qiE '^location:\s*https://superiormac\.app/'; then
  echo "ERROR: https://www.superiormac.app/ did not redirect to https://superiormac.app/" >&2
  printf '%s\n' "$www_headers" >&2
  exit 1
fi

echo "Verifying HTTP -> HTTPS redirect for http://superiormac.app/ ..."
http_headers="$(curl -fsSI --max-time 10 "http://superiormac.app/")"
if ! printf '%s' "$http_headers" | grep -qiE '^location:\s*https://superiormac\.app/'; then
  echo "ERROR: http://superiormac.app/ did not redirect to https://superiormac.app/" >&2
  printf '%s\n' "$http_headers" >&2
  exit 1
fi

echo "Done — TLS, redirects, and content verified."
