#!/usr/bin/env bash
# Pre-commit checks for 7-Minute Workout. Run from the repo root. Mirrors CI.
set -u
failed=0
echo "==> cargo test --workspace";  cargo test --workspace --quiet || failed=1
echo "==> cargo fmt --check";       cargo fmt --package workout-core --package workout-web --package workout-native -- --check || failed=1
echo "==> cargo clippy";            cargo clippy --workspace --all-targets -- -D warnings || failed=1
echo "==> cargo clippy (wasm32)";   cargo clippy -p workout-web --target wasm32-unknown-unknown -- -D warnings || failed=1
if [ "$failed" -ne 0 ]; then echo "PRE-COMMIT CHECKS FAILED"; exit 1; fi
echo "All pre-commit checks passed"
