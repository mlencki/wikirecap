#!/usr/bin/env bash
# Starts the stack of the server (compose.prod.yml) with an image of the site and an empty database of its own,
# and asks the site for a few addresses. Usage: docker/try-site.sh <image>. Everything it starts is removed at the end.
set -euo pipefail
image=$1

# What the trial needs beside the file of the server. The database has the same version as in compose.yml.
additions=$(mktemp)
cat > "$additions" <<'YAML'
services:
  database:
    image: postgres:18.6-alpine
    environment:
      POSTGRES_USER: wikirecap
      POSTGRES_PASSWORD: wikirecap
    healthcheck:
      # Over TCP: while it sets itself up, the database answers on its socket only, and the site could not reach it.
      test: pg_isready -q -h 127.0.0.1 -U wikirecap
      interval: 2s
      retries: 30
    mem_limit: 512m
    memswap_limit: 512m
  site:
    pull_policy: never
    ports: ["127.0.0.1::8000"]
    depends_on:
      database:
        condition: service_healthy
  watcher:
    pull_policy: never
    # It asks nobody, whatever it does, and its first end counts.
    network_mode: none
    restart: "no"
YAML

server="$(dirname "$0")/../compose.prod.yml"
compose=(docker compose --project-name "wikirecap-try-$$" --file "$server" --file "$additions")
stack() { "${compose[@]}" "$@"; }
stop() {
  # --volumes: the database image makes a volume without a name, which would stay behind.
  stack down --volumes --remove-orphans --timeout 5 > /dev/null 2>&1 || true
  rm -f "$additions"
}
trap stop EXIT

# No setting of the computer that this runs on may reach the stack, so every name that the file reads is unset first.
for name in $(sed -n 's/.*${\([A-Z_]*\).*/\1/p' "$server"); do unset "$name"; done
export COMPOSE_DISABLE_ENV_FILE=1 COMPOSE_PROGRESS=quiet
export SITE_IMAGE="$image" APP_URL=http://localhost DATABASE_URL=postgres://wikirecap:wikirecap@database/wikirecap
APP_KEY=$(docker run --rm --network none --memory 256m --memory-swap 256m "$image" wikirecap-web key:generate --show)
export APP_KEY

# Waits for the health check of compose.prod.yml, as the watcher does on the server.
if ! stack up --detach --wait --wait-timeout 120 site; then
  echo "FAIL the site did not become healthy within two minutes"
  stack ps --all
  stack logs --tail 30
  exit 1
fi
echo "ok   the health check of compose.prod.yml"
address="http://$(stack port site 8000)"

failed=0
# The site answers only to the name in APP_URL.
ask() { curl -s --max-time 10 -H 'Host: localhost' "$@"; }
expect() { # status, path
  got=$(ask -o /dev/null -w '%{http_code}' "$address$2" || true)
  if [ "$got" = "$1" ]; then echo "ok   $2 $got"; else echo "FAIL $2 $got, expected $1"; failed=1; fi
}
expect 200 /up
expect 200 /robots.txt
expect 200 /about
expect 200 /favicon.ico
about=$(ask "$address/about" || true)
if grep -q '<title[^>]*>[^<]*WikiRecap</title>' <<< "$about"; then
  echo "ok   the title of a page ends with the name of the site"
else
  echo "FAIL the title of a page does not end with the name of the site"; failed=1
fi
# Without a published month there is nothing to show.
expect 404 /en/2026-11
asset=$(stack exec -T site sh -c 'ls public/build/assets | head -1')
expect 200 "/build/assets/$asset"

# The watcher for new months is the same image. Without its settings it must fail, not idle.
# It ends at once; one that still runs after a minute idles, and is stopped with status 124.
# Under `timeout` it would stop if it read from the terminal, so it gets no input.
status=0
said=$(timeout 60 "${compose[@]}" run --rm -T watcher 2>&1 < /dev/null) || status=$?
if [ "$status" = 1 ] && [[ "$said" == *"WATCH_GITHUB_TOKEN and WATCH_REPOSITORY"* ]]; then
  echo "ok   months:watch refuses to start without its settings"
else
  echo "FAIL months:watch ended with $status: $said"
  failed=1
fi

if [ "$failed" = 1 ]; then stack logs --tail 30 site; fi
echo "memory of the site: $(docker stats --no-stream --format '{{.MemUsage}}' "$(stack ps --quiet site)")"
exit "$failed"
