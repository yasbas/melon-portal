#!/usr/bin/env bash
# Runs the portal image with a 1 GB memory limit and 1 CPU, sets up the demo data, and measures
# startup time, memory and the speed of the license check endpoint. Prints a Markdown table.
#
# usage: scripts/docker-measure.sh IMAGE sqlite
#        scripts/docker-measure.sh IMAGE postgres POSTGRES_URL   (Postgres reachable from the container)
#
# Extra `docker run` options (like --network host) can be passed in DOCKER_RUN_ARGS.
set -euo pipefail

image=$1
db=$2
postgres_url=${3:-}
name=melon-measure-$db
base=http://localhost:8000
work=$(mktemp -d)

now() { perl -MTime::HiRes=time -e 'printf "%.3f\n", time'; }
mem_mib() {
    docker stats --no-stream --format '{{.MemUsage}}' "$name" | awk '{print $1}' |
        awk '/GiB/ {sub("GiB",""); printf "%.1f\n", $1*1024; next} /MiB/ {sub("MiB",""); printf "%.1f\n", $1; next} /KiB/ {sub("KiB",""); printf "%.1f\n", $1/1024}'
}

case "$db" in
    sqlite) database_url="sqlite://storage/app/database.sqlite?mode=rwc" ;;
    postgres) database_url=$postgres_url ;;
    *) echo "unknown database $db" >&2; exit 2 ;;
esac

docker rm -f "$name" > /dev/null 2>&1 || true
app_key=$(docker run --rm "$image" /app/melon-portal key:generate --show | tail -1)

started=$(now)
# shellcheck disable=SC2086
docker run -d --name "$name" --memory=1g --cpus=1 ${DOCKER_RUN_ARGS:--p 8000:8000} \
    -e APP_KEY="$app_key" -e APP_URL="$base" \
    -e DB_CONNECTION="$db" -e DATABASE_URL="$database_url" \
    -e CACHE_STORE=memory -e LICENSE_API_RATE_LIMIT=100000000 \
    "$image" > /dev/null

until curl -sf -o /dev/null "$base/up"; do
    if [ "$(echo "$(now) - $started > 60" | bc)" = 1 ]; then
        docker logs "$name"
        echo "the app didn't answer /up within 60 seconds" >&2
        exit 1
    fi
    sleep 0.05
done
startup=$(printf "%.2f" "$(echo "$(now) - $started" | bc)")

docker exec "$name" /app/melon-portal migrate --force > /dev/null 2>&1
docker exec -e APP_ENV=local "$name" /app/melon-portal db:seed --force > /dev/null 2>&1

case "$db" in
    sqlite)
        docker cp "$name:/app/storage/app/database.sqlite" "$work/db.sqlite"
        key=$(sqlite3 "$work/db.sqlite" "select key from licenses where expires_at is null order by id limit 1")
        ;;
    postgres)
        key=$(psql "$postgres_url" -tAc "select key from licenses where expires_at is null order by id limit 1")
        ;;
esac

body="{\"license_key\":\"$key\",\"product_slug\":\"demo-plugin\",\"site_url\":\"example.com\"}"
echo "$body" > "$work/check.json"
curl -sf -o /dev/null -X POST "$base/api/v1/licenses/activate" -H 'Content-Type: application/json' -H 'Accept: application/json' -d "$body"

sleep 3
idle=$(mem_mib)

# Peak memory while the load runs...
(peak=0; while [ ! -f "$work/stop" ]; do m=$(mem_mib || echo 0); peak=$(echo "if ($m > $peak) $m else $peak" | bc); echo "$peak" > "$work/peak"; done) &
sampler=$!

ab -q -n 500 -c 10 -p "$work/check.json" -T application/json -H 'Accept: application/json' "$base/api/v1/licenses/check" > /dev/null 2>&1

rows=""
for c in 1 10 50; do
    n=10000
    [ "$c" = 1 ] && n=5000
    out=$(ab -n "$n" -c "$c" -e "$work/pct.csv" -p "$work/check.json" -T application/json -H 'Accept: application/json' \
        "$base/api/v1/licenses/check" 2>&1)
    rps=$(echo "$out" | awk '/Requests per second/ {print $4}')
    failed=$(echo "$out" | awk '/Failed requests/ {print $3}')
    non2xx=$(echo "$out" | awk '/Non-2xx responses/ {print $3}')
    pct() { awk -F, -v p="$1" '$1==p {printf "%.2f", $2}' "$work/pct.csv"; }
    rows="$rows| $c | $n | $rps | $(pct 50) | $(pct 95) | $(pct 99) | $(pct 100) | ${failed:-0} | ${non2xx:-0} |\n"
done

touch "$work/stop"
wait "$sampler" 2> /dev/null || true
peak=$(cat "$work/peak")
after=$(mem_mib)
oom=$(docker inspect --format '{{.State.OOMKilled}}' "$name")
running=$(docker inspect --format '{{.State.Running}}' "$name")
size=$(docker image inspect --format '{{.Size}}' "$image" | awk '{printf "%.0f", $1/1000000}')
arch=$(docker image inspect --format '{{.Os}}/{{.Architecture}}' "$image")

{
    echo "### $db ($arch, --memory=1g --cpus=1)"
    echo
    echo "| What | Value |"
    echo "| --- | --- |"
    echo "| Image size | ${size} MB |"
    echo "| Start to first 200 on /up | ${startup} s |"
    echo "| Memory idle (after setup) | ${idle} MiB |"
    echo "| Memory peak under load (sampled) | ${peak} MiB |"
    echo "| Memory after load | ${after} MiB |"
    echo "| OOM killed / still running | $oom / $running |"
    echo
    echo "POST /api/v1/licenses/check, \`ab\` on the same machine, 500 warm-up requests:"
    echo
    echo "| Concurrency | Requests | Req/s | p50 ms | p95 ms | p99 ms | max ms | Failed | Non-2xx |"
    echo "| --- | --- | --- | --- | --- | --- | --- | --- | --- |"
    printf "%b" "$rows"
    echo
} | tee -a "${GITHUB_STEP_SUMMARY:-/dev/null}"

docker rm -f "$name" > /dev/null
rm -rf "$work"
