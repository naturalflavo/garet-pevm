#!/bin/sh
# Usage: ethrex/run_c.sh <ethrex checkout at 952d319 with garet-order-bench-c.patch applied> <out dir>
# Block order vs gas-limit order vs gas used recovered from the BAL, on normal and gas-limit-inflated
# blocks (GARET_ATTACK=limits), at 4, 8 and 12 rayon threads. Run it on an idle machine.
E=$(cd "$1" && pwd); mkdir -p "$2"; O=$(cd "$2" && pwd); H=$(cd "$(dirname "$0")" && pwd)
python3 "$H/export_mix.py" "$H/../data/26588874.jsonl" "$O/mix.jsonl" > /dev/null
for attack in none limits; do
for spec in "32 0 15" "32 1 15" "8 0 15" "8 1 15" "1 0 31" "1 1 31" "1 2 31"; do
  set -- $spec
  for th in 8 4 12; do
    (cd "$E" && GARET_ATTACK=$attack GARET_MIX="$O/mix.jsonl" GARET_MERGE=$1 GARET_GROUP=$2 GARET_REPS=$3 \
      RAYON_NUM_THREADS=$th cargo test --release -p ethrex-test --test ethrex_tests garet_order_bench -- --ignored --nocapture) \
      > "$O/$attack-m$1-g$2-t$th.txt" 2>&1
  done
done
done
