#!/usr/bin/env bash
# Fires PARALLEL simultaneous activations (each for a different site) at a license with a site limit of 1,
# ROUNDS times, through the real HTTP API. Each request gets its own connection to the app and so its own
# database connection. Exits 1 unless every round lets exactly one activation through.
#
# usage: scripts/site-limit-race.sh BASE_URL LICENSE_KEY PRODUCT_SLUG [ROUNDS] [PARALLEL]
set -euo pipefail

base_url=$1
license_key=$2
product_slug=$3
rounds=${4:-10}
parallel=${5:-30}
results=$(mktemp)
bad_rounds=0

request() {
    local endpoint=$1 site=$2
    curl -s -o /dev/null -w '%{http_code}\n' -X POST "$base_url/api/v1/licenses/$endpoint" \
        -H 'Content-Type: application/json' -H 'Accept: application/json' \
        -d "{\"license_key\":\"$license_key\",\"product_slug\":\"$product_slug\",\"site_url\":\"site$site.example.com\"}"
}
export -f request
export base_url license_key product_slug

for round in $(seq 1 "$rounds"); do
    # Free the slot from the previous round...
    seq 1 "$parallel" | xargs -P "$parallel" -I{} bash -c 'request deactivate {}' > /dev/null

    seq 1 "$parallel" | xargs -P "$parallel" -I{} bash -c 'request activate {}' > "$results"

    successes=$(grep -c '^200$' "$results" || true)
    refused=$(grep -c '^409$' "$results" || true)
    other=$(grep -vcE '^(200|409)$' "$results" || true)

    echo "round $round: 200=$successes 409=$refused other=$other"

    if [ "$successes" -ne 1 ]; then
        bad_rounds=$((bad_rounds + 1))
    fi
done

rm -f "$results"

if [ "$bad_rounds" -gt 0 ]; then
    echo "FAIL: $bad_rounds of $rounds rounds did not allow exactly one activation"
    exit 1
fi

echo "OK: every round allowed exactly one activation"
