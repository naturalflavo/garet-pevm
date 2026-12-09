## Dataset

- input: data/25936074.jsonl, data/26370474.jsonl, data/26534874.jsonl, data/26588874.jsonl
- evaluated blocks: 1199 (1 mainnet block(s) merged into each), 302904 txs
- mean gas per evaluated block: 30.4M; heaviest tx is on average 14.6% of its block
- gas estimate error, Σ|estimate − gasUsed| / Σ gasUsed: gasLimit 155.2%, balance diff 11.3%, GARET prediction 29.5%, BAL write count (rescaled) 47.1%
- txs whose (callee, selector) had history: 79.9%
- conflict model: lenient account reads
- txs depending on an earlier tx: 37.9%; largest conflict component: 32.7% of block gas; heaviest dependency chain: 24.7% of block gas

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
| static bins by balance-diff gas | 3.58x | 90% | 1.077 | 1.331 | 3.7 |
| static bins by oracle gasUsed | 3.85x | 96% | 1.001 | 1.003 | 3.4 |
| *lower bound* | 3.86x | | 1.000 | | |

### Setting B: no access list (conflicts serialize) — 4 cores

| scheduler | speedup | core util | makespan / bound | p95 / bound | cross-core dep txs | dep-wait | plan µs/block |
|---|---:|---:|---:|---:|---:|---:|---:|
| sequential | 1.00x | 25% | 3.308 | 4.000 | 0.0% | 0.0% | 0.0 |
| round-robin by tx count | 1.76x | 44% | 1.880 | 2.506 | 35.4% | 51.3% | 83.9 |
| components, balanced by tx count | 2.15x | 54% | 1.537 | 2.163 | 0.0% | 0.0% | 88.2 |
| components, balanced by gasLimit | 2.47x | 62% | 1.342 | 1.828 | 0.0% | 0.0% | 89.2 |
| components, GARET prediction (Algorithm 1) | 2.66x | 67% | 1.242 | 1.748 | 0.0% | 0.0% | 89.1 |
| components, oracle gasUsed | 2.80x | 70% | 1.183 | 1.747 | 0.0% | 0.0% | 89.0 |
| GARET + capacity split (prediction) | 2.57x | 64% | 1.289 | 1.839 | 1.9% | 14.5% | 93.4 |
| GARET + capacity split (oracle gasUsed) | 2.71x | 68% | 1.222 | 1.776 | 2.0% | 15.2% | 92.5 |
| dynamic DAG, lowest index first | 2.88x | 72% | 1.148 | 1.466 | 0.0% | 0.0% | 83.9 |
| dynamic DAG, longest gasLimit path first | 3.30x | 83% | 1.001 | 1.004 | 0.0% | 0.0% | 84.7 |
| dynamic DAG, longest GARET-predicted path first | 3.29x | 82% | 1.004 | 1.006 | 0.0% | 0.0% | 84.3 |
| dynamic DAG, longest oracle path first | 3.31x | 83% | 1.001 | 1.003 | 0.0% | 0.0% | 84.3 |
| *lower bound* | 3.31x | | 1.000 | | |

### Setting V: validator with a block access list (no conflicts) — 8 cores

| scheduler | speedup | core util | makespan / bound | p95 / bound | plan µs/block |
|---|---:|---:|---:|---:|---:|
| sequential | 1.00x | 12% | 5.706 | 8.000 | 0.0 |
| round-robin by tx count (static) | 3.92x | 49% | 1.455 | 2.027 | 0.0 |
| queue, block order — OLS (Reth, Geth, Besu) | 4.78x | 60% | 1.195 | 1.606 | 0.0 |
| queue, gasLimit desc after a lead (Nethermind) | 5.64x | 71% | 1.012 | 1.051 | 2.1 |
| queue, gasLimit > 4M first (Besu PR #11916) | 5.31x | 66% | 1.075 | 1.532 | 1.1 |
| queue, gasLimit desc (Ethrex) | 5.70x | 71% | 1.001 | 1.006 | 1.4 |
| queue, BAL write count desc | 5.23x | 65% | 1.090 | 1.470 | 0.9 |
| queue, balance-diff gas desc | 5.70x | 71% | 1.002 | 1.007 | 1.2 |
| queue, GARET prediction desc | 5.66x | 71% | 1.009 | 1.033 | 1.2 |
| queue, oracle gasUsed desc | 5.70x | 71% | 1.001 | 1.006 | 1.3 |
| queue, hedged: gasLimit / GARET / balance-diff interleaved | 5.70x | 71% | 1.001 | 1.006 | 4.5 |
| static bins by gasLimit | 4.54x | 57% | 1.257 | 1.854 | 4.3 |
| static bins by GARET prediction (Algorithm 1) | 4.94x | 62% | 1.155 | 1.621 | 4.0 |
| static bins by balance-diff gas | 5.49x | 69% | 1.040 | 1.206 | 3.9 |
| static bins by oracle gasUsed | 5.70x | 71% | 1.001 | 1.006 | 3.9 |
| *lower bound* | 5.71x | | 1.000 | | |

### Setting B: no access list (conflicts serialize) — 8 cores

| scheduler | speedup | core util | makespan / bound | p95 / bound | cross-core dep txs | dep-wait | plan µs/block |
|---|---:|---:|---:|---:|---:|---:|---:|
| sequential | 1.00x | 12% | 3.775 | 8.000 | 0.0% | 0.0% | 0.0 |
| round-robin by tx count | 2.23x | 28% | 1.696 | 2.812 | 36.9% | 59.6% | 83.9 |
| components, balanced by tx count | 2.64x | 33% | 1.429 | 2.271 | 0.0% | 0.0% | 88.7 |
| components, balanced by gasLimit | 2.86x | 36% | 1.321 | 2.132 | 0.0% | 0.0% | 89.5 |
| components, GARET prediction (Algorithm 1) | 2.89x | 36% | 1.307 | 2.132 | 0.0% | 0.0% | 89.2 |
| components, oracle gasUsed | 2.91x | 36% | 1.298 | 2.130 | 0.0% | 0.0% | 89.1 |
| GARET + capacity split (prediction) | 3.13x | 39% | 1.204 | 1.794 | 3.0% | 19.0% | 92.8 |
| GARET + capacity split (oracle gasUsed) | 3.23x | 40% | 1.169 | 1.683 | 3.0% | 19.4% | 92.6 |
| dynamic DAG, lowest index first | 3.46x | 43% | 1.092 | 1.420 | 0.0% | 0.0% | 83.9 |
| dynamic DAG, longest gasLimit path first | 3.77x | 47% | 1.000 | 1.004 | 0.0% | 0.0% | 84.3 |
| dynamic DAG, longest GARET-predicted path first | 3.77x | 47% | 1.002 | 1.007 | 0.0% | 0.0% | 84.3 |
| dynamic DAG, longest oracle path first | 3.77x | 47% | 1.000 | 1.003 | 0.0% | 0.0% | 84.3 |
| *lower bound* | 3.78x | | 1.000 | | |

### Setting V: validator with a block access list (no conflicts) — 16 cores

| scheduler | speedup | core util | makespan / bound | p95 / bound | plan µs/block |
|---|---:|---:|---:|---:|---:|
| sequential | 1.00x | 6% | 6.476 | 16.000 | 0.0 |
| round-robin by tx count (static) | 4.92x | 31% | 1.315 | 2.088 | 0.0 |
| queue, block order — OLS (Reth, Geth, Besu) | 5.72x | 36% | 1.131 | 1.573 | 0.0 |
| queue, gasLimit desc after a lead (Nethermind) | 6.38x | 40% | 1.015 | 1.079 | 2.0 |
| queue, gasLimit > 4M first (Besu PR #11916) | 6.11x | 38% | 1.060 | 1.546 | 1.0 |
| queue, gasLimit desc (Ethrex) | 6.47x | 40% | 1.000 | 1.008 | 1.3 |
| queue, BAL write count desc | 6.15x | 38% | 1.053 | 1.461 | 0.8 |
| queue, balance-diff gas desc | 6.47x | 40% | 1.001 | 1.008 | 1.2 |
| queue, GARET prediction desc | 6.44x | 40% | 1.006 | 1.051 | 1.2 |
| queue, oracle gasUsed desc | 6.47x | 40% | 1.000 | 1.008 | 1.3 |
| queue, hedged: gasLimit / GARET / balance-diff interleaved | 6.47x | 40% | 1.000 | 1.007 | 4.3 |
| static bins by gasLimit | 6.00x | 37% | 1.080 | 1.717 | 4.9 |
| static bins by GARET prediction (Algorithm 1) | 6.03x | 38% | 1.075 | 1.621 | 4.3 |
| static bins by balance-diff gas | 6.42x | 40% | 1.009 | 1.125 | 4.3 |
| static bins by oracle gasUsed | 6.47x | 40% | 1.000 | 1.008 | 4.2 |
| *lower bound* | 6.48x | | 1.000 | | |

### Setting B: no access list (conflicts serialize) — 16 cores

| scheduler | speedup | core util | makespan / bound | p95 / bound | cross-core dep txs | dep-wait | plan µs/block |
|---|---:|---:|---:|---:|---:|---:|---:|
| sequential | 1.00x | 6% | 3.803 | 9.685 | 0.0% | 0.0% | 0.0 |
| round-robin by tx count | 2.68x | 17% | 1.417 | 2.434 | 37.5% | 56.3% | 83.9 |
| components, balanced by tx count | 2.82x | 18% | 1.351 | 2.256 | 0.0% | 0.0% | 89.1 |
| components, balanced by gasLimit | 2.91x | 18% | 1.306 | 2.218 | 0.0% | 0.0% | 90.1 |
| components, GARET prediction (Algorithm 1) | 2.91x | 18% | 1.307 | 2.218 | 0.0% | 0.0% | 89.8 |
| components, oracle gasUsed | 2.91x | 18% | 1.305 | 2.218 | 0.0% | 0.0% | 89.7 |
| GARET + capacity split (prediction) | 3.49x | 22% | 1.089 | 1.443 | 3.6% | 15.3% | 93.3 |
| GARET + capacity split (oracle gasUsed) | 3.55x | 22% | 1.071 | 1.362 | 3.5% | 15.5% | 93.2 |
| dynamic DAG, lowest index first | 3.68x | 23% | 1.034 | 1.203 | 0.0% | 0.0% | 83.9 |
| dynamic DAG, longest gasLimit path first | 3.80x | 24% | 1.000 | 1.000 | 0.0% | 0.0% | 84.3 |
| dynamic DAG, longest GARET-predicted path first | 3.80x | 24% | 1.000 | 1.000 | 0.0% | 0.0% | 84.3 |
| dynamic DAG, longest oracle path first | 3.80x | 24% | 1.000 | 1.000 | 0.0% | 0.0% | 84.3 |
| *lower bound* | 3.80x | | 1.000 | | |
