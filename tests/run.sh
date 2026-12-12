#!/usr/bin/env bash
# Runs the pgTAP, isolation and Rust fixture tests on each PostgreSQL major given (17 and 18 by default).
set -euo pipefail
shopt -s nullglob
root=$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")/.." && pwd)
if (($# == 0)); then
  set -- 17 18
fi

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

for major in "$@"; do
  image="asset-procedure-schema-test:$major"
  docker build -q --build-arg "PG_MAJOR=$major" -t "$image" "$root/tests" > /dev/null
  container=$(docker run -d --tmpfs /var/lib/postgresql -e POSTGRES_HOST_AUTH_METHOD=trust \
    -p 127.0.0.1::5432 -v "$root:/schema:ro" "$image")

  ready=
  for _ in $(seq 60); do
    if in_container pg_isready -q -h 127.0.0.1; then
      ready=1
      break
    fi
    sleep 1
  done
  if [[ -z $ready ]]; then
    echo "PostgreSQL $major did not start within 60 seconds" >&2
    docker logs "$container" >&2
    exit 1
  fi

  psql -d postgres -f /schema/connetto-schema/cluster/roles.sql -f /schema/connetto-schema/layers/connetto/roles.sql \
    -f /schema/cluster/roles.sql
  psql -d postgres -c 'CREATE DATABASE schema_template'
  psql -d schema_template -c 'CREATE SCHEMA test_tools' -c 'GRANT USAGE ON SCHEMA test_tools TO PUBLIC' \
    -c 'CREATE EXTENSION pgtap SCHEMA test_tools' -c 'CREATE EXTENSION plpgsql_check SCHEMA test_tools'
  for slice in "${slices[@]}"; do
    psql -d schema_template -f "/schema/${slice#"$root"/}"
  done
  echo "PostgreSQL $major applied ${#slices[@]} slices"

  psql -d postgres -c 'CREATE DATABASE schema_tests TEMPLATE schema_template'
  behaviour=()
  for file in "$root"/tests/behaviour/*.sql; do
    behaviour+=("/schema/${file#"$root"/}")
  done
  in_container pg_prove -d schema_tests --failures "${behaviour[@]}"

  specs=()
  for spec in "$root"/tests/isolation/specs/*.spec; do
    name=$(basename "$spec" .spec)
    specs+=("$name")
    psql -d postgres -c "CREATE DATABASE \"$name\" TEMPLATE schema_template"
  done
  isolation="/usr/lib/postgresql/$major/lib/pgxs/src/test/isolation"
  in_container mkdir -p /tmp/isolation
  for name in "${specs[@]}"; do
    status=0
    in_container "$isolation/pg_isolation_regress" --use-existing --dbname="$name" \
      --bindir="/usr/lib/postgresql/$major/bin" --inputdir=/schema/tests/isolation \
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

  cleanup
  container=
  echo "PASS PostgreSQL $major"
done
