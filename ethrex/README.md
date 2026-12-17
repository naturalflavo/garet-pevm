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

### Ryzen 7 5700X (run 4)

AMD Ryzen 7 5700X (8 cores of one type, 16 hardware threads), WSL2 Ubuntu 24.04, same commit, patch
and blocks. 4 and 8 threads pinned to one logical CPU per core with `taskset`, 16 threads unpinned
(SMT siblings included). `results/run4-ryzen`, main against the cursor:

| blocks merged | group | threads | reps | block order, rayon | main: desc, rayon | PR: desc, cursor | PR vs main | p (Mann-Whitney) |
|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| 32 | 0 | 4 | 15 | 15625 | 11440 | 16202 | +41.6% | 3.4e-06 |
| 32 | 0 | 8 | 15 | 25065 | 13890 | 22820 | +64.3% | 3.4e-06 |
| 32 | 0 | 16 | 15 | 30815 | 15966 | 30986 | +94.1% | 3.4e-06 |
| 32 | 1 | 4 | 15 | 15304 | 13306 | 15249 | +14.6% | 6.8e-05 |
| 32 | 1 | 8 | 15 | 23318 | 17870 | 21922 | +22.7% | 5.7e-05 |
| 32 | 1 | 16 | 15 | 30447 | 29342 | 30876 | +5.2% | 1.5e-01 |
| 8 | 0 | 4 | 15 | 14820 | 12317 | 16138 | +31.0% | 3.4e-06 |
| 8 | 0 | 8 | 15 | 24537 | 22467 | 23720 | +5.6% | 5.1e-02 |
| 8 | 0 | 16 | 15 | 26144 | 20027 | 30383 | +51.7% | 5.7e-05 |
| 8 | 1 | 4 | 15 | 14845 | 12001 | 15840 | +32.0% | 3.4e-06 |
| 8 | 1 | 8 | 15 | 21509 | 15220 | 25174 | +65.4% | 3.4e-06 |
| 8 | 1 | 16 | 15 | 25841 | 26810 | 28124 | +4.9% | 6.8e-02 |
| 1 | 0 | 4 | 31 | 13679 | 12310 | 15917 | +29.3% | 5.1e-08 |
| 1 | 0 | 8 | 31 | 14711 | 14599 | 19517 | +33.7% | 1.5e-04 |
| 1 | 0 | 16 | 31 | 11260 | 13249 | 15330 | +15.7% | 3.4e-06 |
| 1 | 1 | 4 | 31 | 11415 | 14197 | 15798 | +11.3% | 3.4e-02 |
| 1 | 1 | 8 | 31 | 12236 | 16901 | 16421 | -2.8% | 8.5e-01 |
| 1 | 1 | 16 | 31 | 10672 | 12964 | 14594 | +12.6% | 5.8e-07 |
| 1 | 2 | 4 | 31 | 13920 | 10223 | 15302 | +49.7% | 3.4e-10 |
| 1 | 2 | 8 | 31 | 15436 | 15265 | 20522 | +34.4% | 2.8e-04 |
| 1 | 2 | 16 | 31 | 13854 | 14899 | 17100 | +14.8% | 1.1e-04 |

- The cursor was faster than main in 17 of 21 cases (p < 0.05); the other 4 did not differ.
- Start order with the cursor on ~1G blocks: at 8 pinned threads the full descending sort was
  slower than block order (−8.0%, p = 0.03, and −6.1%, p = 0.03) and `4m` faster than `desc`
  (+9.8%, p = 0.01, and +6.1%, p = 0.14); at 4 and 16 threads none of these differed. So here,
  unlike the revm harness on the same machine, the full sort's loss at 8 threads remains with one
  kind of core. Why the two disagree is not known.

Limits: two machines; synthetic execution (a GAS loop, not real contract code, and no state reads
beyond one slot per transaction); no conflicts, so nothing is re-executed.

## Gas used from the BAL (run 5)

`garet-order-bench-c.patch` (same commit) adds a third start order, `used`: gas used descending,
where each transaction's gas used comes from the BAL alone. ETH is conserved inside a transaction,
so what all accounts lose net at index i is what was burned: gas_used × base fee (the bench block
has no blob transactions). Pre-balances come from the previous BAL change or the parent state.
`GARET_ATTACK=limits` moves the heaviest transaction to the end of the block and sets every gas
limit to 2^24, so sorting by gas limit gives block order. Ties keep block order in both sorts.

```sh
git -C <ethrex> checkout 952d319a63f9b84308c71c9991335fee3c84fd8a
git -C <ethrex> apply <this folder>/garet-order-bench-c.patch
ethrex/run_c.sh <ethrex> <out dir>    # idle machine; about 7 min after the build
```

Apple M3 Pro, `results/c-m3pro` (full table with every variant in `summary.md`):

- The estimate matched the receipts on every transaction of all 42 blocks.
- Normal blocks, with the cursor: `used` and `desc` within ±3.7% in 18 of 21 cases (p ≥ 0.02).
  The other 3 (single blocks, 8 and 12 threads) had `used` 16-22% slower, p = 0.02-0.7, CV 15-30%.
- Inflated gas limits, with the cursor: `desc` falls to block order. `used` is +24% to +60% on
  single blocks (p ≤ 5e-4; +5% and +10% in two of the 12-thread cases), +3% to +10% on 240M
  blocks, and −0.1% to −5% on 1G blocks, where start order matters little with the cursor.
- The estimate runs before the dispatch step and is not in these numbers: 12-30 µs on single
  blocks at 8 and 12 threads (1-2% of the step), 90-400 µs on single blocks at 4 threads (cause
  not known), 3.7-4.3 ms on 1G blocks (about 16%).
- With the rayon iterator instead of the cursor, `used` was 5-42% slower than `desc` in 20 of 21
  normal cases and up to 64% slower under the attack.
