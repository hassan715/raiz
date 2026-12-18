#!/usr/bin/env bash
# Dev container entrypoint: keeps node_modules (a named volume) in sync with
# package-lock.json, then runs whatever command was given.
set -euo pipefail

cd /app

# Repo is bind-mounted and may be owned by a different UID in some setups.
git config --global --add safe.directory /app 2>/dev/null || true

stamp=node_modules/.package-lock.sha256
want="$(sha256sum package-lock.json | cut -d' ' -f1)"
have="$(cat "$stamp" 2>/dev/null || true)"

if [[ "$want" != "$have" ]]; then
    echo "[raiz] package-lock.json changed – running npm ci ..."
    # --ignore-scripts: skip husky's `prepare`; git hooks belong on the host.
    npm ci --ignore-scripts --no-audit --no-fund
    echo "$want" > "$stamp"
fi

exec "$@"
