# garet-pevm

A trace-driven simulator that asks one question on real mainnet blocks:

> Does gas-aware placement in the style of **GARET** (predict load from past gas, then
> place the heaviest item on the least loaded bin) reduce the makespan of executing a
> block's transactions on N cores?

GARET is a 2020 sharding paper ([DOI 10.1007/s10586-020-03087-1](https://doi.org/10.1007/s10586-020-03087-1));
here shards become CPU cores and account groups become transactions (or groups of
conflicting transactions). Background, sources and prior work: [docs/research.md](docs/research.md) (Korean).

## Quick start

```bash
# 1. Collect blocks (free public RPC, no API key, no archive node of your own).
#    300 warm-up blocks for the gas predictor + 300 traced blocks; ~30 min, ~40 MB on disk.
python3 scripts/fetch_blocks.py --history 300 --traced 300 --out data/blocks.jsonl
#    More windows: add --end <block> and write each to its own data/<block>.jsonl.

# 2. Simulate.
cargo run --release -- data/*.jsonl    # several files = several windows, pooled

# 3. Self-checks.
cargo test

# All experiments at once, one Markdown file per run under results/.
scripts/run_all.sh
```

Options:

| flag | meaning |
|---|---|
| `--cores 4,8,16` | core counts to simulate |
| `--merge K` | merge K consecutive blocks into one "mega block" (higher gas limits) |
| `--strict` | conservative conflict model (see below) |
| `--adversarial tail\|limits\|history\|balance\|all` | setting V only, a block built to hurt the scheduler. Every variant puts the heaviest txs last in the block. `limits`: every tx also declares the gas cap ([EIP-7825](https://eips.ethereum.org/EIPS/eip-7825)). `history`: the 8 heaviest txs look cheap to the predictor. `balance`: the 8 heaviest txs hide their fee from the balance diff. `all`: the three together |

Output is Markdown on stdout.

## What is simulated

**Time model.** Executing a transaction occupies one core for `gasUsed` time units.
Makespan is the time the last core finishes. Scheduling itself is free in the model;
its real cost is measured separately (`plan µs/block`).

**Setting V — validator with a block access list ([EIP-7928](https://eips.ethereum.org/EIPS/eip-7928)).**
The access list carries every transaction's post-values, so transactions are independent
and the problem is plain `P||Cmax`. Lower bound: `max(total gas / N, heaviest tx)`.

| row | what it models |
|---|---|
| sequential | baseline |
| round-robin by tx count (static) | tx *i* → core *i mod N* |
| queue, block order — OLS | shared queue in block order: Reth, Geth, Besu today |
| queue, gasLimit desc after a lead | Nethermind: first `max(8, 2N)` txs in block order, rest by gas limit |
| queue, gasLimit desc | Ethrex |
| queue, gasLimit > 4M first | open [Besu PR #11916](https://github.com/besu-eth/besu/pull/11916): txs declaring more than 4M gas go to the front, block order otherwise |
| queue, BAL write count desc | weight = number of state keys the tx wrote (visible in the access list) |
| queue, balance-diff gas desc | gas used backed out of the sender's balance change (visible in the access list) |
| queue, GARET prediction desc | weight = GARET eq. (6)–(7) over the last 5 calls of the same (callee, selector) |
| queue, hedged | take the next tx alternately from the gasLimit, GARET and balance-diff orders, so no single misleading weight can bury a heavy tx |
| queue, oracle gasUsed desc | weight = true gas used (not knowable in advance) |
| static bins by … | GARET Algorithm 1 taken literally: fix a core per tx up front from the weights |

**Setting B — no access list (block builder, pre-Amsterdam blocks).** A transaction waits
for the earlier transactions whose writes it reads. Lower bound:
`max(total gas / N, heaviest dependency chain)`.

| row | what it models |
|---|---|
| round-robin by tx count | static plan, waits on cross-core dependencies |
| components, balanced by … | connected components of the conflict graph placed whole (no cross-core dependency), balanced by tx count / gas limit / GARET prediction / oracle |
| GARET + capacity split | components that fit under `total / N` are placed whole; a larger one is split, each tx next to its dependencies while that core has room |
| dynamic DAG, … first | ideal dynamic engine that knows the dependencies; a free core takes the ready tx with the lowest index, or the one heading the longest remaining dependency chain measured in gas limit / GARET prediction / true gas |

Columns: `speedup` = sequential / makespan (summed over blocks); `core util` = speedup / N;
`makespan / bound` and its per-block 95th percentile; `cross-core dep txs` = share of txs
with a dependency on another core (the analogue of cross-shard transactions);
`dep-wait` = share of core time spent idle waiting for another core.

## Data

`scripts/fetch_blocks.py` calls, per traced block: `eth_getBlockByNumber`,
`eth_getBlockReceipts`, and `debug_traceBlockByNumber` twice with `prestateTracer`
(`diffMode: false` → everything touched, `diffMode: true` → everything changed), both
with `disableCode: true`. Of 16 keyless public mainnet endpoints tried on 2026-12-09
only `https://eth.drpc.org` served these traces; it also serves blocks a year old.

State keys are hashed to 52 bits. Per tx the dataset keeps: gas limit, gas used,
predictor key, read keys, write keys and the balance-diff gas estimate.

**Conflict model.** Keys are storage slots plus, per account, balance / nonce / code.
A tx depends on the latest earlier tx that wrote a key it reads or writes.
The fee recipient's balance is ignored (every tx pays it). The tracer does not say which
account *field* was read, so:

- *lenient* (default): a touched account counts as a code read; only the sender's balance and nonce are read;
- `--strict`: every touched account's balance and nonce count as read (over-approximates).

Code writes are inferred (new contract, or any nonce bump inside an EIP-7702 tx) because
traces are fetched without code.

## Limits of "gas ≈ time"

The simulator measures makespan in gas, so it cannot see any of the following.
In wall-clock time its ranking held on mainnet-sized blocks but not on merged 240M–1G gas blocks,
and its percentages were off in both directions (see the wall-clock check below and
[docs/results.md](docs/results.md) §3). In those large blocks a fully sorted queue runs thousands of
small txs together at its end, where each takes about twice as long, and block order has almost no
idle time left to win back. Alternating heavy and light txs avoided this in our runs. Part of the
slowdown is building a new EVM for every tx: reusing one EVM per thread shrank it and removed the
loss (one run), but sorted small txs were still about 1.7× slower than in block order.

- Gas is a price, not a duration. Measured cost per gas differs by an order of magnitude
  across opcodes and precompiles ([EIP-7904](https://eips.ethereum.org/EIPS/eip-7904),
  [Broken Metre](https://arxiv.org/abs/1909.07220)), and by up to 7× across clients for the
  same cold-state test ([gas-lighting-tracker #80](https://github.com/ethpandaops/gas-lighting-tracker/issues/80)).
- Gas also pays for things that take no execution time on a core: calldata, state growth, the 21,000 base.
- State access is I/O. With an access list it can be prefetched in parallel, without one
  it stalls a core for a time unrelated to its gas.
- Heavy precompiles dominate the real critical path in the one published wall-clock
  experiment ([ethresear.ch](https://ethresear.ch/t/achieving-10gigagas-s-evm-execution-with-bal-and-parallel-execution/23632)).
- No memory bandwidth, cache or queue contention between cores; no cost for merging results in block order.
- Setting B assumes read/write sets are known before execution. A real engine has to
  guess them (speculation, pre-execution) and pay for wrong guesses.

## Wall-clock check

`src/bin/wallclock.rs` re-executes the same transactions with [revm](https://github.com/bluealloy/revm)
in memory and times the orders above for real.

```bash
# Each tx's full pre-state, contract code included (what a validator holding the access list
# sees). Same free endpoint; ~1 h and ~280 MB for 300 blocks. Writes data/code.jsonl too.
python3 scripts/fetch_exec.py --start 26588575 --end 26588874 --out data/exec-26588874.jsonl
cargo run --release --bin wallclock -- data/exec-26588874.jsonl data/26588874.jsonl [--merge 8] [--private-code] [--reuse-evm] [--batch 8] [--detail] [--qos background]
```

Each tx runs on its own pre-state, so order cannot change results; the run checks gas used
and the success flag against the receipts. Threads take txs from one shared atomic counter
in the given order; the median of 5 runs per block is reported, orders interleaved.
Each run also sums the time threads spend inside txs, split into small txs (gas used ≤ 60k)
and the rest, so a slowdown can be told apart from idle cores. `--private-code` gives every
tx its own copy of contract code instead of revm's shared `Arc`. `--reuse-evm` builds one EVM
per thread and only swaps in each tx's pre-state, block and tx, instead of building one per tx.
`--batch K` makes a thread claim K txs at a time, to see whether the shared counter is contended.
`--detail` traces every small tx (thread, start, duration, how many small txs ran at once) and
compares each tx's first run with the warm median. `--qos background` (macOS) runs all threads at
background QoS, which keeps them on the efficiency cores, so every thread runs on one core type.
Not measured: state I/O, signature recovery, merging results, building the access list.
revm 43 needs Rust 1.91 (pinned in `rust-toolchain.toml`).
`results/wallclock-repeats/` keeps earlier repeats of the same measurement (older runs lack
the newer orders and columns); `run7` also holds the `--reuse-evm` files; `run8` the allocator and `--batch` checks; `run9` system allocator vs mimalloc
(`cargo run --release --features mimalloc --bin wallclock ...`); `run10` `--detail` at 4–8 threads;
`run11` the same on efficiency cores only (`--qos background`, 4–6 threads); `run12` the same on a
Ryzen 7 5700X (8 cores of one type, WSL2, one logical CPU per core via `taskset`); `run13` the same
Ryzen unpinned at 8, 12 and 16 threads, i.e. with SMT siblings.

## License

MIT, see [LICENSE](LICENSE).
