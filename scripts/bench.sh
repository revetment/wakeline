#!/usr/bin/env bash
set -euo pipefail

cargo bench --package wakeline-cli --bench pipeline_bench
