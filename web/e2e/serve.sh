#!/bin/sh
# Starts the website for the browser tests at port 8001, with made-up months in a database of its own.
set -e
# The server of an earlier run is known by its port, so the one for development is never stopped. Before the exports
# below, which would make this script look the same.
for server in $(grep -lsz '^SERVER_PORT=8001$' /proc/[0-9]*/environ | cut -d/ -f3); do
    kill -9 "$server"
    # Its port is free only when it has ended.
    while kill -0 "$server" 2>/dev/null; do sleep 0.1; done
done
export APP_BASE_PATH="$PWD"
export DATABASE_URL=postgres://wikirecap:wikirecap@database/wikirecap_browser SERVER_PORT=8001 APP_URL=http://localhost:8001
files=/tmp/wikirecap-browser
cargo build --quiet --locked
app="$CARGO_TARGET_DIR/debug/wikirecap-web"
# From nothing, as in CI: a month that is no longer made up must not stay.
rm -rf "$files"
node e2e/fixtures.ts "$files"
"$app" migrate:fresh --quiet
for month in "$files"/*.json; do "$app" month:import "$month" --publish --quiet; done
for month in "$files"/extracts/*/; do "$app" views:import "$month" --quiet; done
setsid "$app" serve >"$files/server.log" 2>&1 &
for _ in $(seq 50); do
    curl -sf -o /dev/null http://localhost:8001/en/2026-11 && exit 0
    sleep 0.2
done
tail -20 "$files/server.log" >&2
exit 1
