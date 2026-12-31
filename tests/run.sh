#!/usr/bin/env bash
# Checks that the tests name the rows of tests/rows.tsv, then runs the pgTAP, isolation and Rust fixture tests on the PostgreSQL 18 image of tests/Dockerfile.
set -euo pipefail
shopt -s nullglob
root=$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")/.." && pwd)

bash "$root/tests/rows.sh"

container=
cleanup() {
  if [[ -n $container ]]; then
    docker rm -f "$container" > /dev/null
  fi
}
trap cleanup EXIT
trap 'exit 130' INT
trap 'exit 143' TERM

in_container() {
  timeout 600 docker exec -i -u postgres "$container" "$@"
}
psql() {
  in_container psql -X -v ON_ERROR_STOP=1 -q "$@"
}

mapfile -t slices < <(
  printf '%s\n' "$root"/connetto-schema/sql/*/up.sql "$root"/connetto-schema/layers/connetto/*/up.sql
  find "$root/sql" -name up.sql | LC_ALL=C sort
)

image=$(bash "$root/tests/image.sh")
# Each test file is one transaction. A vacuum during it counts no committed rows, and the planner then joins the run views as if each table held one row.
container=$(docker run -d --tmpfs /var/lib/postgresql -e POSTGRES_HOST_AUTH_METHOD=trust \
  -p 127.0.0.1::5432 -v "$root:/schema:ro" "$image" postgres -c autovacuum=off)

ready=
for _ in $(seq 60); do
  if in_container pg_isready -q -h 127.0.0.1; then
    ready=1
    break
  fi
  sleep 1
done
if [[ -z $ready ]]; then
  echo "PostgreSQL did not start within 60 seconds" >&2
  docker logs "$container" >&2
  exit 1
fi

psql -d postgres -f /schema/connetto-schema/cluster/roles.sql \
  -f /schema/connetto-schema/layers/connetto/roles.sql -f /schema/cluster/roles.sql
psql -d postgres -c 'CREATE DATABASE schema_template'
psql -d schema_template -c 'CREATE SCHEMA test_tools' -c 'GRANT USAGE ON SCHEMA test_tools TO PUBLIC' \
  -c 'CREATE EXTENSION pgtap SCHEMA test_tools' -c 'CREATE EXTENSION plpgsql_check SCHEMA test_tools'
for slice in "${slices[@]}"; do
  psql -d schema_template -f "/schema/${slice#"$root"/}"
done
echo "Applied ${#slices[@]} slices"

psql -d postgres -c 'CREATE DATABASE schema_tests TEMPLATE schema_template'
behaviour=()
for file in "$root"/tests/behaviour/*.sql; do
  behaviour+=("/schema/${file#"$root"/}")
done
in_container pg_prove -d schema_tests --failures "${behaviour[@]}"

psql -d postgres -c 'CREATE DATABASE isolation_template TEMPLATE schema_template'
psql -d isolation_template -f /schema/tests/isolation/tools.sql
specs=()
for spec in "$root"/tests/isolation/specs/*.spec; do
  name=$(basename "$spec" .spec)
  specs+=("$name")
  psql -d postgres -c "CREATE DATABASE \"$name\" TEMPLATE isolation_template"
done
isolation=/usr/lib/postgresql/18/lib/pgxs/src/test/isolation
in_container mkdir -p /tmp/isolation
for name in "${specs[@]}"; do
  status=0
  in_container "$isolation/pg_isolation_regress" --use-existing --dbname="$name" \
    --bindir=/usr/lib/postgresql/18/bin --inputdir=/schema/tests/isolation \
    --outputdir="/tmp/isolation/$name" "$name" || status=$?
  if ((status != 0)); then
    in_container cat "/tmp/isolation/$name/regression.diffs" >&2
    exit "$status"
  fi
done

psql -d postgres -c 'CREATE DATABASE fixtures TEMPLATE schema_template'
port=$(docker port "$container" 5432/tcp | head -n 1)
APS_POSTGRES_URL="postgres://postgres@127.0.0.1:${port##*:}/fixtures" \
  cargo test --manifest-path "$root/Cargo.toml" --release --locked \
  -p aps-test-utils --features postgres --test postgres
echo PASS
