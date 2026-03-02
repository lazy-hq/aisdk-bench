#!/bin/bash

# Array of features to test
features=(
    "aisdk-qa"
    "aisdk-qa-streaming"
    "aisdk-embedding"
    "aisdk-embedding-full"
    "rig-qa"
    "rig-qa-streaming"
    "rig-embedding"
    "rig-embedding-full"
)

# Clear previous results
rm -f benchmark_results.json

echo "Running benchmarks with individual features..."
echo ""

for feature in "${features[@]}"; do
    echo "Building and running: $feature"
    cargo clean
    cargo build --release --features "$feature"
    ./target/release/bench
    echo "---"
done

echo "All benchmarks completed!"
