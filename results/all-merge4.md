## Dataset

- input: data/25936074.jsonl, data/26370474.jsonl, data/26534874.jsonl, data/26588874.jsonl
- evaluated blocks: 300 (4 mainnet block(s) merged into each), 302904 txs
- mean gas per evaluated block: 121.7M; heaviest tx is on average 6.8% of its block
- gas estimate error, Σ|estimate − gasUsed| / Σ gasUsed: gasLimit 155.2%, balance diff 11.3%, GARET prediction 30.0%, BAL write count (rescaled) 47.2%
- txs whose (callee, selector) had history: 79.6%
- conflict model: lenient account reads
- txs depending on an earlier tx: 54.5%; largest conflict component: 39.9% of block gas; heaviest dependency chain: 20.5% of block gas

### Setting V: validator with a block access list (no conflicts) — 4 cores

| scheduler | speedup | core util | makespan / bound | p95 / bound | plan µs/block |
|---|---:|---:|---:|---:|---:|
| sequential | 1.00x | 25% | 4.000 | 4.000 | 0.0 |
| round-robin by tx count (static) | 3.24x | 81% | 1.233 | 1.497 | 0.0 |
| queue, block order — OLS (Reth, Geth, Besu) | 3.81x | 95% | 1.048 | 1.181 | 0.0 |
| queue, gasLimit desc after a lead (Nethermind) | 4.00x | 100% | 1.000 | 1.000 | 10.1 |
| queue, gasLimit > 4M first (Besu PR #11916) | 3.95x | 99% | 1.012 | 1.045 | 8.1 |
| queue, gasLimit desc (Ethrex) | 4.00x | 100% | 1.000 | 1.000 | 9.9 |
| queue, BAL write count desc | 3.89x | 97% | 1.028 | 1.120 | 4.7 |
| queue, balance-diff gas desc | 4.00x | 100% | 1.000 | 1.001 | 8.8 |
| queue, GARET prediction desc | 4.00x | 100% | 1.000 | 1.000 | 8.1 |
| queue, oracle gasUsed desc | 4.00x | 100% | 1.000 | 1.001 | 8.2 |
| queue, hedged: gasLimit / GARET / balance-diff interleaved | 4.00x | 100% | 1.000 | 1.000 | 25.9 |
| static bins by gasLimit | 3.40x | 85% | 1.177 | 1.372 | 17.2 |
| static bins by GARET prediction (Algorithm 1) | 3.66x | 91% | 1.093 | 1.212 | 15.0 |
| static bins by balance-diff gas | 3.73x | 93% | 1.071 | 1.197 | 15.5 |
| static bins by oracle gasUsed | 4.00x | 100% | 1.000 | 1.001 | 14.9 |
| *lower bound* | 4.00x | | 1.000 | | |

### Setting B: no access list (conflicts serialize) — 4 cores

| scheduler | speedup | core util | makespan / bound | p95 / bound | cross-core dep txs | dep-wait | plan µs/block |
|---|---:|---:|---:|---:|---:|---:|---:|
| sequential | 1.00x | 25% | 3.790 | 4.000 | 0.0% | 0.0% | 0.0 |
| round-robin by tx count | 1.77x | 44% | 2.136 | 2.529 | 49.0% | 54.3% | 347.5 |
| components, balanced by tx count | 2.19x | 55% | 1.728 | 2.319 | 0.0% | 0.0% | 367.1 |
| components, balanced by gasLimit | 2.41x | 60% | 1.575 | 2.187 | 0.0% | 0.0% | 370.3 |
| components, GARET prediction (Algorithm 1) | 2.48x | 62% | 1.528 | 2.187 | 0.0% | 0.0% | 369.3 |
| components, oracle gasUsed | 2.50x | 63% | 1.515 | 2.187 | 0.0% | 0.0% | 369.3 |
| GARET + capacity split (prediction) | 2.56x | 64% | 1.480 | 1.849 | 4.7% | 23.2% | 386.6 |
| GARET + capacity split (oracle gasUsed) | 2.60x | 65% | 1.459 | 1.881 | 4.8% | 23.8% | 384.2 |
| dynamic DAG, lowest index first | 3.46x | 86% | 1.097 | 1.275 | 0.0% | 0.0% | 347.5 |
| dynamic DAG, longest gasLimit path first | 3.79x | 95% | 1.001 | 1.002 | 0.0% | 0.0% | 352.2 |
| dynamic DAG, longest GARET-predicted path first | 3.78x | 95% | 1.002 | 1.002 | 0.0% | 0.0% | 349.8 |
| dynamic DAG, longest oracle path first | 3.79x | 95% | 1.001 | 1.001 | 0.0% | 0.0% | 349.5 |
| *lower bound* | 3.79x | | 1.000 | | |

### Setting V: validator with a block access list (no conflicts) — 8 cores

| scheduler | speedup | core util | makespan / bound | p95 / bound | plan µs/block |
|---|---:|---:|---:|---:|---:|
| sequential | 1.00x | 12% | 7.980 | 8.000 | 0.0 |
| round-robin by tx count (static) | 5.23x | 65% | 1.526 | 1.994 | 0.0 |
| queue, block order — OLS (Reth, Geth, Besu) | 6.69x | 84% | 1.193 | 1.532 | 0.0 |
| queue, gasLimit desc after a lead (Nethermind) | 7.97x | 100% | 1.001 | 1.001 | 9.7 |
| queue, gasLimit > 4M first (Besu PR #11916) | 7.63x | 95% | 1.046 | 1.133 | 8.0 |
| queue, gasLimit desc (Ethrex) | 7.98x | 100% | 1.001 | 1.001 | 6.8 |
| queue, BAL write count desc | 7.17x | 90% | 1.113 | 1.446 | 4.0 |
| queue, balance-diff gas desc | 7.97x | 100% | 1.001 | 1.001 | 6.0 |
| queue, GARET prediction desc | 7.95x | 99% | 1.004 | 1.001 | 5.7 |
| queue, oracle gasUsed desc | 7.98x | 100% | 1.001 | 1.001 | 6.5 |
| queue, hedged: gasLimit / GARET / balance-diff interleaved | 7.98x | 100% | 1.001 | 1.001 | 21.0 |
| static bins by gasLimit | 5.73x | 72% | 1.392 | 1.683 | 18.6 |
| static bins by GARET prediction (Algorithm 1) | 6.58x | 82% | 1.212 | 1.482 | 16.8 |
| static bins by balance-diff gas | 7.27x | 91% | 1.097 | 1.235 | 17.0 |
| static bins by oracle gasUsed | 7.98x | 100% | 1.001 | 1.001 | 16.9 |
| *lower bound* | 7.98x | | 1.000 | | |

### Setting B: no access list (conflicts serialize) — 8 cores

| scheduler | speedup | core util | makespan / bound | p95 / bound | cross-core dep txs | dep-wait | plan µs/block |
|---|---:|---:|---:|---:|---:|---:|---:|
| sequential | 1.00x | 12% | 4.788 | 7.907 | 0.0% | 0.0% | 0.0 |
| round-robin by tx count | 2.28x | 28% | 2.104 | 3.167 | 52.0% | 68.1% | 347.5 |
| components, balanced by tx count | 2.45x | 31% | 1.954 | 3.199 | 0.0% | 0.0% | 368.8 |
| components, balanced by gasLimit | 2.51x | 31% | 1.907 | 3.199 | 0.0% | 0.0% | 371.7 |
| components, GARET prediction (Algorithm 1) | 2.51x | 31% | 1.905 | 3.199 | 0.0% | 0.0% | 370.4 |
| components, oracle gasUsed | 2.51x | 31% | 1.905 | 3.199 | 0.0% | 0.0% | 370.4 |
| GARET + capacity split (prediction) | 3.23x | 40% | 1.483 | 2.090 | 6.7% | 38.7% | 385.2 |
| GARET + capacity split (oracle gasUsed) | 3.25x | 41% | 1.473 | 2.037 | 6.8% | 38.8% | 384.4 |
| dynamic DAG, lowest index first | 4.48x | 56% | 1.068 | 1.275 | 0.0% | 0.0% | 347.5 |
| dynamic DAG, longest gasLimit path first | 4.78x | 60% | 1.001 | 1.006 | 0.0% | 0.0% | 349.5 |
| dynamic DAG, longest GARET-predicted path first | 4.79x | 60% | 1.000 | 1.002 | 0.0% | 0.0% | 349.4 |
| dynamic DAG, longest oracle path first | 4.79x | 60% | 1.000 | 1.001 | 0.0% | 0.0% | 349.4 |
| *lower bound* | 4.79x | | 1.000 | | |

### Setting V: validator with a block access list (no conflicts) — 16 cores

| scheduler | speedup | core util | makespan / bound | p95 / bound | plan µs/block |
|---|---:|---:|---:|---:|---:|
| sequential | 1.00x | 6% | 12.702 | 16.000 | 0.0 |
| round-robin by tx count (static) | 7.49x | 47% | 1.696 | 2.323 | 0.0 |
| queue, block order — OLS (Reth, Geth, Besu) | 9.86x | 62% | 1.289 | 1.669 | 0.0 |
| queue, gasLimit desc after a lead (Nethermind) | 12.63x | 79% | 1.006 | 1.017 | 9.4 |
| queue, gasLimit > 4M first (Besu PR #11916) | 12.07x | 75% | 1.053 | 1.295 | 7.7 |
| queue, gasLimit desc (Ethrex) | 12.70x | 79% | 1.001 | 1.002 | 6.4 |
| queue, BAL write count desc | 11.05x | 69% | 1.150 | 1.579 | 3.7 |
| queue, balance-diff gas desc | 12.69x | 79% | 1.001 | 1.002 | 5.7 |
| queue, GARET prediction desc | 12.53x | 78% | 1.014 | 1.058 | 5.4 |
| queue, oracle gasUsed desc | 12.70x | 79% | 1.000 | 1.002 | 6.0 |
| queue, hedged: gasLimit / GARET / balance-diff interleaved | 12.70x | 79% | 1.000 | 1.002 | 19.8 |
| static bins by gasLimit | 9.39x | 59% | 1.352 | 1.790 | 19.2 |
| static bins by GARET prediction (Algorithm 1) | 10.50x | 66% | 1.210 | 1.713 | 17.7 |
| static bins by balance-diff gas | 12.13x | 76% | 1.047 | 1.203 | 18.1 |
| static bins by oracle gasUsed | 12.70x | 79% | 1.000 | 1.002 | 17.9 |
| *lower bound* | 12.70x | | 1.000 | | |

### Setting B: no access list (conflicts serialize) — 16 cores

| scheduler | speedup | core util | makespan / bound | p95 / bound | cross-core dep txs | dep-wait | plan µs/block |
|---|---:|---:|---:|---:|---:|---:|---:|
| sequential | 1.00x | 6% | 4.803 | 7.907 | 0.0% | 0.0% | 0.0 |
| round-robin by tx count | 2.83x | 18% | 1.699 | 2.548 | 53.4% | 75.2% | 347.5 |
| components, balanced by tx count | 2.48x | 16% | 1.936 | 3.225 | 0.0% | 0.0% | 370.5 |
| components, balanced by gasLimit | 2.51x | 16% | 1.911 | 3.225 | 0.0% | 0.0% | 374.0 |
| components, GARET prediction (Algorithm 1) | 2.51x | 16% | 1.911 | 3.225 | 0.0% | 0.0% | 372.5 |
| components, oracle gasUsed | 2.51x | 16% | 1.911 | 3.225 | 0.0% | 0.0% | 372.4 |
| GARET + capacity split (prediction) | 3.85x | 24% | 1.248 | 1.646 | 7.6% | 42.8% | 386.6 |
| GARET + capacity split (oracle gasUsed) | 3.89x | 24% | 1.233 | 1.660 | 7.7% | 43.6% | 386.1 |
| dynamic DAG, lowest index first | 4.71x | 29% | 1.019 | 1.081 | 0.0% | 0.0% | 347.5 |
| dynamic DAG, longest gasLimit path first | 4.80x | 30% | 1.000 | 1.000 | 0.0% | 0.0% | 349.4 |
| dynamic DAG, longest GARET-predicted path first | 4.80x | 30% | 1.000 | 1.000 | 0.0% | 0.0% | 349.4 |
| dynamic DAG, longest oracle path first | 4.80x | 30% | 1.000 | 1.000 | 0.0% | 0.0% | 349.4 |
| *lower bound* | 4.80x | | 1.000 | | |
