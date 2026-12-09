# Dispatch order in ethrex's BAL parallel executor

ethrex (`952d319`, main on 2026-12-09) sorts a block's transactions by gas limit, highest first,
and runs them with `tx_order.into_par_iter().map_init(..)` in `execute_block_parallel`
(`crates/vm/backends/levm/mod.rs`). This folder times that step on synthetic Amsterdam blocks
with the mainnet gas mix, for four start orders and three ways of handing transactions to threads.

- Start orders (`GARET_ORDER`): `block` (no sort), `desc` (gas limit descending, as main),
  `4m` (gas limit above 4M first, then block order), `alt` (descending list taken alternately
  from the front and the back).
- Claim modes (`GARET_CLAIM`): `rayon` (the indexed rayon iterator, as main), `max1` (the same
  with `.with_max_len(1)`), `cursor` (one job per rayon thread, each claiming the next index of
  the order from one shared atomic counter).

## Blocks

`export_mix.py` takes (gas limit, gas used) of every transaction in mainnet blocks
26,588,575-26,588,874 (`../data/26588874.jsonl`). The test in `garet-order-bench.patch` builds one
Amsterdam block from it in memory, on top of `fixtures/genesis/l1-bal-content.json`, with one
transaction per mainnet transaction: same gas limit, and burning that transaction's gas used.
Up to 30k gas used is a plain transfer; the rest call a contract that writes one existing slot and
loops until the gas left reaches a calldata word. Each transaction has its own sender and slot,
so the block has no conflicts and only the dispatch matters. Recipient and slots exist in genesis,
so no transaction pays Amsterdam state-creation gas. Sizes: 1 mainnet block (~30M gas),
8 merged (~240M), 32 merged (~1G).

Each variant imports the block with `add_block_pipeline_bal` into a fresh store, interleaved with
the others, and records the time of the dispatch call (`map_init(..).collect()` or its
replacement). Every import checks the state root against the built block.

## Run

```sh
git -C <ethrex> checkout 952d319a63f9b84308c71c9991335fee3c84fd8a
git -C <ethrex> apply <this folder>/garet-order-bench.patch
ethrex/run.sh <ethrex> <out dir>      # idle machine; about 15 min after the build
python3 -I ethrex/stats.py <out dir>                          # main against the cursor
python3 -I ethrex/stats.py <out dir> desc/cursor 4m/cursor    # any two order/claim variants
```

## Results

Apple M3 Pro (6 performance + 6 efficiency cores), macOS 27, nightly-2026-11-30, `--release`.
`results/run1` and `run2` are earlier, shorter runs (medians only); `results/run3` has raw
samples. Run 3, Mgas/s of the dispatch step (median), main against the cursor with the same
descending order:

| blocks merged | group | threads | reps | block order, rayon | main: desc, rayon | PR: desc, cursor | PR vs main | CV main | CV PR | p (Mann-Whitney) |
|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| 32 | 0 | 4 | 15 | 22991 | 15383 | 22546 | +46.6% | 2.3% | 3.5% | 3.4e-06 |
| 32 | 0 | 8 | 15 | 34136 | 19386 | 35329 | +82.2% | 5.0% | 6.4% | 3.4e-06 |
| 32 | 0 | 12 | 15 | 38663 | 18862 | 37382 | +98.2% | 9.8% | 5.0% | 3.4e-06 |
| 32 | 1 | 4 | 15 | 22084 | 20271 | 21286 | +5.0% | 2.0% | 3.1% | 4.2e-04 |
| 32 | 1 | 8 | 15 | 33664 | 24741 | 32349 | +30.8% | 14.6% | 10.5% | 5.7e-05 |
| 32 | 1 | 12 | 15 | 37193 | 25075 | 34348 | +37.0% | 8.1% | 8.6% | 5.1e-06 |
| 8 | 0 | 4 | 15 | 22443 | 17072 | 24145 | +41.4% | 4.7% | 10.0% | 5.1e-06 |
| 8 | 0 | 8 | 15 | 34186 | 32052 | 36334 | +13.4% | 11.2% | 7.1% | 3.1e-04 |
| 8 | 0 | 12 | 15 | 36528 | 28349 | 40312 | +42.2% | 13.2% | 17.8% | 4.8e-05 |
| 8 | 1 | 4 | 15 | 22301 | 15543 | 23757 | +52.8% | 3.5% | 3.9% | 3.4e-06 |
| 8 | 1 | 8 | 15 | 33105 | 21901 | 34324 | +56.7% | 8.7% | 7.3% | 3.4e-06 |
| 8 | 1 | 12 | 15 | 34747 | 20020 | 36672 | +83.2% | 16.9% | 7.0% | 3.4e-06 |
| 1 | 0 | 4 | 31 | 17521 | 16873 | 22928 | +35.9% | 15.0% | 16.2% | 5.1e-09 |
| 1 | 0 | 8 | 31 | 20946 | 22997 | 27235 | +18.4% | 21.5% | 19.8% | 8.1e-06 |
| 1 | 0 | 12 | 31 | 23824 | 18966 | 29640 | +56.3% | 19.0% | 22.6% | 2.0e-04 |
| 1 | 1 | 4 | 31 | 15980 | 20100 | 22967 | +14.3% | 12.7% | 14.7% | 5.8e-06 |
| 1 | 1 | 8 | 31 | 19276 | 25094 | 27467 | +9.5% | 20.7% | 19.9% | 4.5e-03 |
| 1 | 1 | 12 | 31 | 18967 | 24254 | 19514 | -19.5% | 21.0% | 22.1% | 2.5e-01 |
| 1 | 2 | 4 | 31 | 20460 | 14488 | 24796 | +71.1% | 9.2% | 9.6% | 1.4e-11 |
| 1 | 2 | 8 | 31 | 24973 | 24910 | 31445 | +26.2% | 15.3% | 22.6% | 6.0e-03 |
| 1 | 2 | 12 | 31 | 23640 | 22663 | 27658 | +22.0% | 19.0% | 20.2% | 3.1e-04 |

- On 240M-1G blocks main is 6-51% slower than not sorting; the cursor with the same order is
  between -8% and +10% of not sorting.
- `.with_max_len(1)` also removed most of the slowdown in run 2 (no statistics).
- With the cursor, `4m` was faster than `desc` in 4 of the 6 ~1G cases (+3.6% to +12.6%, p < 0.05)
  and did not differ in the other 17; `alt` was faster in 2 ~1G cases and did not differ in 19.
  Against `block/cursor`, `4m` was faster or no different in all 21 cases, `desc` slower in 2 ~1G cases.
- Single mainnet-sized blocks take 1-3 ms per step and are noisy (CV 9-23%).

Limits: one machine; synthetic execution (a GAS loop, not real contract code, and no state reads
beyond one slot per transaction); no conflicts, so nothing is re-executed.
