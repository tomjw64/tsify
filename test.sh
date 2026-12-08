#!/bin/bash

set -ex

cargo test --all
cargo test --all -F js
cargo test -p tsify -p tsify-macros -F json-compatible
wasm-pack test --node
wasm-pack test --node -F js
wasm-pack test --node -F json-compatible

# Test the end-to-end tests
./tests-e2e/build_all.sh
./tests-e2e/reference_output/compare_output.sh