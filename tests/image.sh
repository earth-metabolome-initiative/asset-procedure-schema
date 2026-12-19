#!/usr/bin/env bash
# Builds the test image unless an image of the current tests/Dockerfile exists, and prints its tag.
set -euo pipefail
tests=$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")" && pwd)
digest=$(sha256sum "$tests/Dockerfile")
image="asset-procedure-schema-test:${digest:0:16}"
if ! docker image inspect "$image" > /dev/null 2>&1; then
  docker build --progress=plain -t "$image" "$tests" >&2
fi
echo "$image"
