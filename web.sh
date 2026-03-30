#!/usr/bin/env bash
set -euo pipefail

###############################################################################
# web.sh — Coin Smith: PSBT builder web UI and visualizer
#
# Starts the web server.  Reads PORT env var (default: 3000)
# lrints the URL to stdout, then keeps running until terminated/
###############################################################################

PORT="${PORT:-3000}"

exec cargo run --manifest-path "$(dirname "$0")/Cargo.toml" --quiet -- --serve --port "$PORT"
