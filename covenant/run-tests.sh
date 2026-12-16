#!/usr/bin/env bash
# Runs the escrow tests on the real Kaspa script engine, inside a pinned SilverScript checkout.
# Needs git and Rust (cargo) 1.94 or newer. SILVERSCRIPT=/path/to/checkout reuses an existing one.
set -euo pipefail
ROOT="$(cd "$(dirname "$0")" && pwd)"
REV=7eb04634bfbae5350c1808efc7e34c4efa7f93af
S="${SILVERSCRIPT:-$ROOT/.deps/silverscript}"
if [ ! -d "$S/.git" ]; then git clone -q https://github.com/kaspanet/silverscript "$S"; fi
git -C "$S" fetch -q origin && git -C "$S" -c advice.detachedHead=false checkout -q "$REV"
D="$S/silverscript-lang/tests"
cp "$ROOT/contracts/job_escrow.sil" "$D/examples/kasgrid_job_escrow.sil"
cp "$ROOT/tests/job_escrow_tests.rs" "$D/kasgrid_job_escrow_tests.rs"
cd "$S"
cargo test -q -p silverscript-lang --test kasgrid_job_escrow_tests "$@"
