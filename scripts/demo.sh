#!/usr/bin/env bash
set -euo pipefail

if [ -n "${WAKELINE_DB:-}" ]; then
  cargo run --release --package wakeline-cli --bin wakeline -- --db "$WAKELINE_DB" demo load
  cargo run --release --package wakeline-cli --bin wakeline -- --db "$WAKELINE_DB" search "severity:high OR severity:critical" --limit 20
else
  cargo run --release --package wakeline-cli --bin wakeline -- demo load
  cargo run --release --package wakeline-cli --bin wakeline -- search "severity:high OR severity:critical" --limit 20
fi
