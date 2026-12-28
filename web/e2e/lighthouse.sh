#!/bin/sh
# Measures pages of the development website (port 8000, or LIGHTHOUSE_SITE) with Lighthouse, in the browser of the tests.
# The host has no Chrome and its missing system libraries need root; this image has both.
set -e
CHROME_PATH=$(ls -d /ms-playwright/chromium-*/chrome-linux*/chrome | head -1)
export CHROME_PATH
out=/app/web/storage/lighthouse
mkdir -p "$out"
for path in "${@:-/about}"; do
    name=$(echo "$path" | sed 's#^/##; s#[^A-Za-z0-9._-]#_#g')
    npx --yes lighthouse@13.9.1 "${LIGHTHOUSE_SITE:-http://localhost:8000}$path" --quiet \
        --chrome-flags="--headless=new --no-sandbox" \
        --only-categories=performance,seo,accessibility,best-practices \
        --output=json --output=html --output-path="$out/$name"
    node -e '
        const report = require(process.argv[1]);
        const scores = Object.entries(report.categories).map(([name, c]) => name + " " + Math.round(c.score * 100));
        const audit = (id) => report.audits[id].displayValue;
        console.log(process.argv[2] + ": " + scores.join(", "));
        console.log("  LCP " + audit("largest-contentful-paint") + ", CLS " + audit("cumulative-layout-shift") + ", TBT " + audit("total-blocking-time"));
    ' "$out/$name.report.json" "$path"
done
