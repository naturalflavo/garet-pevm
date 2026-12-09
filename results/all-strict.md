## Dataset

- input: data/25936074.jsonl, data/26370474.jsonl, data/26534874.jsonl, data/26588874.jsonl
- evaluated blocks: 1199 (1 mainnet block(s) merged into each), 302904 txs
- mean gas per evaluated block: 30.4M; heaviest tx is on average 14.6% of its block
- gas estimate error, Σ|estimate − gasUsed| / Σ gasUsed: gasLimit 155.2%, balance diff 11.3%, GARET prediction 29.5%, BAL write count (rescaled) 47.1%
- txs whose (callee, selector) had history: 79.9%
- conflict model: strict account reads
- txs depending on an earlier tx: 42.5%; largest conflict component: 40.4% of block gas; heaviest dependency chain: 26.1% of block gas

### Setting V: validator with a block access list (no conflicts) — 4 cores

| scheduler | speedup | core util | makespan / bound | p95 / bound | plan µs/block |
|---|---:|---:|---:|---:|---:|
| sequential | 1.00x | 25% | 3.859 | 4.000 | 0.0 |
| round-robin by tx count (static) | 2.75x | 69% | 1.404 | 1.839 | 0.0 |
| queue, block order — OLS (Reth, Geth, Besu) | 3.40x | 85% | 1.135 | 1.448 | 0.0 |
| queue, gasLimit desc after a lead (Nethermind) | 3.84x | 96% | 1.004 | 1.016 | 2.3 |
| queue, gasLimit > 4M first (Besu PR #11916) | 3.71x | 93% | 1.041 | 1.232 | 1.1 |
| queue, gasLimit desc (Ethrex) | 3.85x | 96% | 1.001 | 1.003 | 2.3 |
| queue, BAL write count desc | 3.60x | 90% | 1.073 | 1.325 | 1.2 |
| queue, balance-diff gas desc | 3.85x | 96% | 1.001 | 1.004 | 2.1 |
| queue, GARET prediction desc | 3.84x | 96% | 1.005 | 1.004 | 2.0 |
| queue, oracle gasUsed desc | 3.85x | 96% | 1.001 | 1.003 | 1.7 |
| queue, hedged: gasLimit / GARET / balance-diff interleaved | 3.85x | 96% | 1.001 | 1.003 | 5.8 |
| static bins by gasLimit | 2.95x | 74% | 1.310 | 1.682 | 4.2 |
| static bins by GARET prediction (Algorithm 1) | 3.33x | 83% | 1.157 | 1.465 | 3.7 |
| static bins by balance-diff gas | 3.58x | 90% | 1.077 | 1.331 | 3.8 |
| static bins by oracle gasUsed | 3.85x | 96% | 1.001 | 1.003 | 3.4 |
| *lower bound* | 3.86x | | 1.000 | | |

### Setting B: no access list (conflicts serialize) — 4 cores

| scheduler | speedup | core util | makespan / bound | p95 / bound | cross-core dep txs | dep-wait | plan µs/block |
|---|---:|---:|---:|---:|---:|---:|---:|
| sequential | 1.00x | 25% | 3.238 | 4.000 | 0.0% | 0.0% | 0.0 |
| round-robin by tx count | 1.72x | 43% | 1.883 | 2.531 | 39.4% | 52.6% | 102.0 |
| components, balanced by tx count | 1.97x | 49% | 1.645 | 2.440 | 0.0% | 0.0% | 106.5 |
| components, balanced by gasLimit | 2.17x | 54% | 1.489 | 2.357 | 0.0% | 0.0% | 107.4 |
| components, GARET prediction (Algorithm 1) | 2.28x | 57% | 1.417 | 2.350 | 0.0% | 0.0% | 107.2 |
| components, oracle gasUsed | 2.34x | 58% | 1.385 | 2.350 | 0.0% | 0.0% | 107.1 |
| GARET + capacity split (prediction) | 2.33x | 58% | 1.390 | 2.027 | 4.6% | 20.7% | 111.7 |
| GARET + capacity split (oracle gasUsed) | 2.42x | 61% | 1.337 | 1.958 | 4.8% | 20.8% | 111.0 |
| dynamic DAG, lowest index first | 2.84x | 71% | 1.140 | 1.461 | 0.0% | 0.0% | 102.0 |
| dynamic DAG, longest gasLimit path first | 3.23x | 81% | 1.002 | 1.006 | 0.0% | 0.0% | 102.9 |
| dynamic DAG, longest GARET-predicted path first | 3.22x | 81% | 1.004 | 1.009 | 0.0% | 0.0% | 102.5 |
| dynamic DAG, longest oracle path first | 3.23x | 81% | 1.001 | 1.005 | 0.0% | 0.0% | 102.4 |
| *lower bound* | 3.24x | | 1.000 | | |

### Setting V: validator with a block access list (no conflicts) — 8 cores

| scheduler | speedup | core util | makespan / bound | p95 / bound | plan µs/block |
|---|---:|---:|---:|---:|---:|
| sequential | 1.00x | 12% | 5.706 | 8.000 | 0.0 |
| round-robin by tx count (static) | 3.92x | 49% | 1.455 | 2.027 | 0.0 |
| queue, block order — OLS (Reth, Geth, Besu) | 4.78x | 60% | 1.195 | 1.606 | 0.0 |
| queue, gasLimit desc after a lead (Nethermind) | 5.64x | 71% | 1.012 | 1.051 | 2.2 |
| queue, gasLimit > 4M first (Besu PR #11916) | 5.31x | 66% | 1.075 | 1.532 | 1.1 |
| queue, gasLimit desc (Ethrex) | 5.70x | 71% | 1.001 | 1.006 | 1.4 |
| queue, BAL write count desc | 5.23x | 65% | 1.090 | 1.470 | 0.9 |
| queue, balance-diff gas desc | 5.70x | 71% | 1.002 | 1.007 | 1.2 |
| queue, GARET prediction desc | 5.66x | 71% | 1.009 | 1.033 | 1.2 |
| queue, oracle gasUsed desc | 5.70x | 71% | 1.001 | 1.006 | 1.3 |
| queue, hedged: gasLimit / GARET / balance-diff interleaved | 5.70x | 71% | 1.001 | 1.006 | 4.5 |
| static bins by gasLimit | 4.54x | 57% | 1.257 | 1.854 | 4.4 |
| static bins by GARET prediction (Algorithm 1) | 4.94x | 62% | 1.155 | 1.621 | 4.0 |
| static bins by balance-diff gas | 5.49x | 69% | 1.040 | 1.206 | 4.0 |
| static bins by oracle gasUsed | 5.70x | 71% | 1.001 | 1.006 | 3.9 |
| *lower bound* | 5.71x | | 1.000 | | |

### Setting B: no access list (conflicts serialize) — 8 cores

| scheduler | speedup | core util | makespan / bound | p95 / bound | cross-core dep txs | dep-wait | plan µs/block |
|---|---:|---:|---:|---:|---:|---:|---:|
| sequential | 1.00x | 12% | 3.607 | 8.000 | 0.0% | 0.0% | 0.0 |
| round-robin by tx count | 2.15x | 27% | 1.679 | 2.764 | 41.3% | 61.4% | 102.0 |
| components, balanced by tx count | 2.27x | 28% | 1.592 | 2.877 | 0.0% | 0.0% | 107.0 |
| components, balanced by gasLimit | 2.36x | 29% | 1.529 | 2.847 | 0.0% | 0.0% | 107.7 |
| components, GARET prediction (Algorithm 1) | 2.37x | 30% | 1.525 | 2.847 | 0.0% | 0.0% | 107.4 |
| components, oracle gasUsed | 2.37x | 30% | 1.522 | 2.847 | 0.0% | 0.0% | 107.3 |
| GARET + capacity split (prediction) | 2.83x | 35% | 1.273 | 1.948 | 6.3% | 25.7% | 111.3 |
| GARET + capacity split (oracle gasUsed) | 2.91x | 36% | 1.237 | 1.842 | 6.4% | 25.9% | 111.0 |
| dynamic DAG, lowest index first | 3.35x | 42% | 1.077 | 1.384 | 0.0% | 0.0% | 102.0 |
| dynamic DAG, longest gasLimit path first | 3.61x | 45% | 1.000 | 1.004 | 0.0% | 0.0% | 102.4 |
| dynamic DAG, longest GARET-predicted path first | 3.60x | 45% | 1.002 | 1.005 | 0.0% | 0.0% | 102.4 |
| dynamic DAG, longest oracle path first | 3.61x | 45% | 1.000 | 1.003 | 0.0% | 0.0% | 102.4 |
| *lower bound* | 3.61x | | 1.000 | | |

### Setting V: validator with a block access list (no conflicts) — 16 cores

| scheduler | speedup | core util | makespan / bound | p95 / bound | plan µs/block |
|---|---:|---:|---:|---:|---:|
| sequential | 1.00x | 6% | 6.476 | 16.000 | 0.0 |
| round-robin by tx count (static) | 4.92x | 31% | 1.315 | 2.088 | 0.0 |
| queue, block order — OLS (Reth, Geth, Besu) | 5.72x | 36% | 1.131 | 1.573 | 0.0 |
| queue, gasLimit desc after a lead (Nethermind) | 6.38x | 40% | 1.015 | 1.079 | 2.0 |
| queue, gasLimit > 4M first (Besu PR #11916) | 6.11x | 38% | 1.060 | 1.546 | 1.0 |
| queue, gasLimit desc (Ethrex) | 6.47x | 40% | 1.000 | 1.008 | 1.4 |
| queue, BAL write count desc | 6.15x | 38% | 1.053 | 1.461 | 0.8 |
| queue, balance-diff gas desc | 6.47x | 40% | 1.001 | 1.008 | 1.2 |
| queue, GARET prediction desc | 6.44x | 40% | 1.006 | 1.051 | 1.2 |
| queue, oracle gasUsed desc | 6.47x | 40% | 1.000 | 1.008 | 1.3 |
| queue, hedged: gasLimit / GARET / balance-diff interleaved | 6.47x | 40% | 1.000 | 1.007 | 4.3 |
| static bins by gasLimit | 6.00x | 37% | 1.080 | 1.717 | 4.9 |
| static bins by GARET prediction (Algorithm 1) | 6.03x | 38% | 1.075 | 1.621 | 4.3 |
| static bins by balance-diff gas | 6.42x | 40% | 1.009 | 1.125 | 4.3 |
| static bins by oracle gasUsed | 6.47x | 40% | 1.000 | 1.008 | 4.3 |
| *lower bound* | 6.48x | | 1.000 | | |

### Setting B: no access list (conflicts serialize) — 16 cores

| scheduler | speedup | core util | makespan / bound | p95 / bound | cross-core dep txs | dep-wait | plan µs/block |
|---|---:|---:|---:|---:|---:|---:|---:|
| sequential | 1.00x | 6% | 3.625 | 8.955 | 0.0% | 0.0% | 0.0 |
| round-robin by tx count | 2.57x | 16% | 1.409 | 2.346 | 42.0% | 58.9% | 102.0 |
| components, balanced by tx count | 2.34x | 15% | 1.551 | 2.898 | 0.0% | 0.0% | 107.4 |
| components, balanced by gasLimit | 2.37x | 15% | 1.529 | 2.898 | 0.0% | 0.0% | 108.3 |
| components, GARET prediction (Algorithm 1) | 2.37x | 15% | 1.529 | 2.898 | 0.0% | 0.0% | 108.0 |
| components, oracle gasUsed | 2.37x | 15% | 1.528 | 2.898 | 0.0% | 0.0% | 107.9 |
| GARET + capacity split (prediction) | 3.19x | 20% | 1.137 | 1.575 | 7.3% | 21.9% | 111.9 |
| GARET + capacity split (oracle gasUsed) | 3.25x | 20% | 1.116 | 1.472 | 7.3% | 21.8% | 111.7 |
| dynamic DAG, lowest index first | 3.53x | 22% | 1.027 | 1.171 | 0.0% | 0.0% | 102.0 |
| dynamic DAG, longest gasLimit path first | 3.62x | 23% | 1.000 | 1.000 | 0.0% | 0.0% | 102.4 |
| dynamic DAG, longest GARET-predicted path first | 3.62x | 23% | 1.000 | 1.000 | 0.0% | 0.0% | 102.4 |
| dynamic DAG, longest oracle path first | 3.62x | 23% | 1.000 | 1.000 | 0.0% | 0.0% | 102.4 |
| *lower bound* | 3.62x | | 1.000 | | |
