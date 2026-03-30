#!/usr/bin/env bash
set -euo pipefail

###############################################################################
# cli.sh — Coin Smith: PSBT transaction builder CLI
#
# Usage:
#   ./cli.sh <fixture.json>
#
# Workflow:
#   1. Read the fixture JSON (UTXOs, payments, change template, fee rate)
#   2. Select coins (inputs) to fund the payments
#   3. Compute fee, change, and construct outputs
#   4. Build an unsigned PSBT (BIP-174)
#   5. Write JSON report to out/<fixture_name>.json
#   6. Exit 0 on success, 1 on error
###############################################################################

if [[ $# -lt 1 ]]; then
  echo '{"ok":false,"error":{"code":"INVALID_ARGS","message":"Usage: cli.sh <fixture.json>"}}' >&2
  exit 1
fi

FIXTURE="$1"

if [[ ! -f "$FIXTURE" ]]; then
  echo "{\"ok\":false,\"error\":{\"code\":\"FILE_NOT_FOUND\",\"message\":\"Fixture file not found: $FIXTURE\"}}" >&2
  exit 1
fi

mkdir -p out

FIXTURE_NAME="$(basename "$FIXTURE")"
OUTPUT_FILE="out/${FIXTURE_NAME%.json}.json"

exec cargo run --manifest-path "$(dirname "$0")/Cargo.toml" --quiet -- "$FIXTURE" "$OUTPUT_FILE"
