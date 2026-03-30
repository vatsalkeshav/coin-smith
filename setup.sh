#!/usr/bin/env bash
set -euo pipefail

###############################################################################
# setup.sh — Build the Coin Smith binary
###############################################################################

cargo build --manifest-path "$(dirname "$0")/Cargo.toml" --release

echo "Setup complete"
