#!/bin/sh
# Usage: ethrex/run.sh <ethrex checkout at 952d319 with garet-order-bench.patch applied> <out dir>
# Times every start order x claim mode on synthetic BAL blocks with the mainnet gas mix of
# blocks 26,588,575-26,588,874 at 4, 8 and 12 rayon threads. Run it on an idle machine.
E=$(cd "$1" && pwd); mkdir -p "$2"; O=$(cd "$2" && pwd); H=$(cd "$(dirname "$0")" && pwd)
python3 "$H/export_mix.py" "$H/../data/26588874.jsonl" "$O/mix.jsonl" > /dev/null
for spec in "32 0 15" "32 1 15" "8 0 15" "8 1 15" "1 0 31" "1 1 31" "1 2 31"; do
  set -- $spec
  for th in 8 4 12; do
    (cd "$E" && GARET_MIX="$O/mix.jsonl" GARET_MERGE=$1 GARET_GROUP=$2 GARET_REPS=$3 RAYON_NUM_THREADS=$th \
      cargo test --release -p ethrex-test --test ethrex_tests garet_order_bench -- --ignored --nocapture) \
      > "$O/m$1-g$2-t$th.txt" 2>&1
  done
done
