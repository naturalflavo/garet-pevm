#!/bin/sh
# Run every experiment and write one Markdown file per run to results/.
# Each data/<last block>.jsonl is one window of consecutive blocks; "all" pools every window.
set -e
cd "$(dirname "$0")/.."
cargo build --release -q
mkdir -p results
run() {
    out=results/$1.md
    shift
    ./target/release/garet-pevm "$@" > "$out"
    echo "$out"
}
for f in data/[0-9]*.jsonl; do
    run "window-$(basename "$f" .jsonl)" "$f"
done
all=$(ls data/[0-9]*.jsonl)
run all $all                # mainnet blocks as they are (60M gas limit)
run all-strict $all --strict
run all-merge4 $all --merge 4   # ~120M gas per block
run all-merge8 $all --merge 8   # ~240M gas per block
for a in tail limits history balance all; do
    run "all-adv-$a" $all --adversarial "$a"
    run "all-adv-$a-merge8" $all --adversarial "$a" --merge 8
done

# Wall-clock check on data/exec-<last block>.jsonl from scripts/fetch_exec.py.
# Takes minutes per run; keep the machine otherwise idle.
for f in data/exec-*.jsonl; do
    [ -e "$f" ] || continue
    end=$(basename "$f" .jsonl | sed 's/^exec-//')
    for k in 1 8 32; do
        out=results/wallclock-$end-merge$k.md
        ./target/release/wallclock "$f" "data/$end.jsonl" --merge "$k" > "$out" 2>/dev/null
        echo "$out"
    done
    # Large blocks again with no contract code shared between txs (cause of the sorting loss).
    for k in 8 32; do
        out=results/wallclock-$end-merge$k-private-code.md
        ./target/release/wallclock "$f" "data/$end.jsonl" --merge "$k" --threads 8 --private-code > "$out" 2>/dev/null
        echo "$out"
    done
done
