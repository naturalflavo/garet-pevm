## Dataset

- input: data/25936074.jsonl, data/26370474.jsonl, data/26534874.jsonl, data/26588874.jsonl
- evaluated blocks: 148 (8 mainnet block(s) merged into each), 298994 txs
- mean gas per evaluated block: 243.3M; heaviest tx is on average 4.1% of its block
- gas estimate error, Σ|estimate − gasUsed| / Σ gasUsed: gasLimit 155.1%, balance diff 11.3%, GARET prediction 30.3%, BAL write count (rescaled) 47.2%
- txs whose (callee, selector) had history: 79.2%
- conflict model: lenient account reads
- txs depending on an earlier tx: 63.3%; largest conflict component: 50.5% of block gas; heaviest dependency chain: 18.9% of block gas

### Setting V: validator with a block access list (no conflicts) — 4 cores

| scheduler | speedup | core util | makespan / bound | p95 / bound | plan µs/block |
|---|---:|---:|---:|---:|---:|
| sequential | 1.00x | 25% | 4.000 | 4.000 | 0.0 |
| round-robin by tx count (static) | 3.43x | 86% | 1.167 | 1.331 | 0.0 |
| queue, block order — OLS (Reth, Geth, Besu) | 3.89x | 97% | 1.027 | 1.098 | 0.0 |
| queue, gasLimit desc after a lead (Nethermind) | 4.00x | 100% | 1.000 | 1.000 | 20.6 |
| queue, gasLimit > 4M first (Besu PR #11916) | 3.98x | 99% | 1.006 | 1.020 | 21.1 |
| queue, gasLimit desc (Ethrex) | 4.00x | 100% | 1.000 | 1.000 | 20.4 |
| queue, BAL write count desc | 3.95x | 99% | 1.013 | 1.057 | 9.3 |
| queue, balance-diff gas desc | 4.00x | 100% | 1.000 | 1.000 | 18.0 |
| queue, GARET prediction desc | 4.00x | 100% | 1.000 | 1.000 | 16.9 |
| queue, oracle gasUsed desc | 4.00x | 100% | 1.000 | 1.000 | 17.3 |
| queue, hedged: gasLimit / GARET / balance-diff interleaved | 4.00x | 100% | 1.000 | 1.000 | 55.4 |
| static bins by gasLimit | 3.55x | 89% | 1.126 | 1.229 | 34.1 |
| static bins by GARET prediction (Algorithm 1) | 3.76x | 94% | 1.065 | 1.140 | 29.7 |
| static bins by balance-diff gas | 3.78x | 94% | 1.059 | 1.138 | 30.9 |
| static bins by oracle gasUsed | 4.00x | 100% | 1.000 | 1.000 | 30.2 |
| *lower bound* | 4.00x | | 1.000 | | |

### Setting B: no access list (conflicts serialize) — 4 cores

| scheduler | speedup | core util | makespan / bound | p95 / bound | cross-core dep txs | dep-wait | plan µs/block |
|---|---:|---:|---:|---:|---:|---:|---:|
| sequential | 1.00x | 25% | 3.920 | 4.000 | 0.0% | 0.0% | 0.0 |
| round-robin by tx count | 1.78x | 44% | 2.206 | 2.523 | 56.5% | 54.8% | 701.8 |
| components, balanced by tx count | 1.95x | 49% | 2.011 | 2.555 | 0.0% | 0.0% | 744.1 |
| components, balanced by gasLimit | 1.98x | 49% | 1.980 | 2.555 | 0.0% | 0.0% | 748.9 |
| components, GARET prediction (Algorithm 1) | 1.98x | 50% | 1.975 | 2.555 | 0.0% | 0.0% | 747.6 |
| components, oracle gasUsed | 1.99x | 50% | 1.974 | 2.555 | 0.0% | 0.0% | 747.5 |
| GARET + capacity split (prediction) | 2.36x | 59% | 1.659 | 2.020 | 8.0% | 33.2% | 783.2 |
| GARET + capacity split (oracle gasUsed) | 2.42x | 61% | 1.618 | 1.982 | 8.0% | 31.8% | 780.1 |
| dynamic DAG, lowest index first | 3.65x | 91% | 1.073 | 1.305 | 0.0% | 0.0% | 701.8 |
| dynamic DAG, longest gasLimit path first | 3.92x | 98% | 1.000 | 1.002 | 0.0% | 0.0% | 712.1 |
| dynamic DAG, longest GARET-predicted path first | 3.92x | 98% | 1.000 | 1.001 | 0.0% | 0.0% | 707.8 |
| dynamic DAG, longest oracle path first | 3.92x | 98% | 1.001 | 1.000 | 0.0% | 0.0% | 706.4 |
| *lower bound* | 3.92x | | 1.000 | | |

### Setting V: validator with a block access list (no conflicts) — 8 cores

| scheduler | speedup | core util | makespan / bound | p95 / bound | plan µs/block |
|---|---:|---:|---:|---:|---:|
| sequential | 1.00x | 12% | 8.000 | 8.000 | 0.0 |
| round-robin by tx count (static) | 5.87x | 73% | 1.364 | 1.664 | 0.0 |
| queue, block order — OLS (Reth, Geth, Besu) | 7.24x | 90% | 1.106 | 1.316 | 0.0 |
| queue, gasLimit desc after a lead (Nethermind) | 8.00x | 100% | 1.000 | 1.000 | 20.2 |
| queue, gasLimit > 4M first (Besu PR #11916) | 7.82x | 98% | 1.023 | 1.060 | 20.7 |
| queue, gasLimit desc (Ethrex) | 8.00x | 100% | 1.000 | 1.000 | 15.2 |
| queue, BAL write count desc | 7.59x | 95% | 1.053 | 1.176 | 8.5 |
| queue, balance-diff gas desc | 8.00x | 100% | 1.000 | 1.000 | 13.4 |
| queue, GARET prediction desc | 8.00x | 100% | 1.001 | 1.000 | 12.7 |
| queue, oracle gasUsed desc | 8.00x | 100% | 1.000 | 1.001 | 14.8 |
| queue, hedged: gasLimit / GARET / balance-diff interleaved | 8.00x | 100% | 1.000 | 1.000 | 47.0 |
| static bins by gasLimit | 6.41x | 80% | 1.248 | 1.434 | 38.7 |
| static bins by GARET prediction (Algorithm 1) | 6.97x | 87% | 1.147 | 1.275 | 34.7 |
| static bins by balance-diff gas | 7.37x | 92% | 1.085 | 1.183 | 35.2 |
| static bins by oracle gasUsed | 8.00x | 100% | 1.000 | 1.001 | 34.9 |
| *lower bound* | 8.00x | | 1.000 | | |

### Setting B: no access list (conflicts serialize) — 8 cores

| scheduler | speedup | core util | makespan / bound | p95 / bound | cross-core dep txs | dep-wait | plan µs/block |
|---|---:|---:|---:|---:|---:|---:|---:|
| sequential | 1.00x | 12% | 5.259 | 7.933 | 0.0% | 0.0% | 0.0 |
| round-robin by tx count | 2.28x | 29% | 2.302 | 3.370 | 60.2% | 69.3% | 701.8 |
| components, balanced by tx count | 1.98x | 25% | 2.653 | 4.088 | 0.0% | 0.0% | 747.6 |
| components, balanced by gasLimit | 1.99x | 25% | 2.649 | 4.088 | 0.0% | 0.0% | 752.6 |
| components, GARET prediction (Algorithm 1) | 1.99x | 25% | 2.649 | 4.088 | 0.0% | 0.0% | 750.3 |
| components, oracle gasUsed | 1.99x | 25% | 2.649 | 4.088 | 0.0% | 0.0% | 750.3 |
| GARET + capacity split (prediction) | 3.02x | 38% | 1.741 | 2.397 | 10.3% | 48.9% | 782.1 |
| GARET + capacity split (oracle gasUsed) | 3.07x | 38% | 1.714 | 2.339 | 10.6% | 48.4% | 780.9 |
| dynamic DAG, lowest index first | 4.94x | 62% | 1.065 | 1.403 | 0.0% | 0.0% | 701.8 |
| dynamic DAG, longest gasLimit path first | 5.25x | 66% | 1.002 | 1.010 | 0.0% | 0.0% | 706.3 |
| dynamic DAG, longest GARET-predicted path first | 5.26x | 66% | 1.001 | 1.002 | 0.0% | 0.0% | 706.1 |
| dynamic DAG, longest oracle path first | 5.26x | 66% | 1.000 | 1.001 | 0.0% | 0.0% | 706.0 |
| *lower bound* | 5.26x | | 1.000 | | |

### Setting V: validator with a block access list (no conflicts) — 16 cores

| scheduler | speedup | core util | makespan / bound | p95 / bound | plan µs/block |
|---|---:|---:|---:|---:|---:|
| sequential | 1.00x | 6% | 15.972 | 16.000 | 0.0 |
| round-robin by tx count (static) | 9.20x | 58% | 1.736 | 2.284 | 0.0 |
| queue, block order — OLS (Reth, Geth, Besu) | 12.16x | 76% | 1.313 | 1.703 | 0.0 |
| queue, gasLimit desc after a lead (Nethermind) | 15.96x | 100% | 1.001 | 1.001 | 19.6 |
| queue, gasLimit > 4M first (Besu PR #11916) | 14.96x | 94% | 1.068 | 1.144 | 20.8 |
| queue, gasLimit desc (Ethrex) | 15.96x | 100% | 1.001 | 1.001 | 14.2 |
| queue, BAL write count desc | 13.59x | 85% | 1.175 | 1.506 | 8.0 |
| queue, balance-diff gas desc | 15.95x | 100% | 1.001 | 1.001 | 12.7 |
| queue, GARET prediction desc | 15.83x | 99% | 1.009 | 1.045 | 12.2 |
| queue, oracle gasUsed desc | 15.96x | 100% | 1.001 | 1.001 | 13.7 |
| queue, hedged: gasLimit / GARET / balance-diff interleaved | 15.96x | 100% | 1.001 | 1.001 | 44.1 |
| static bins by gasLimit | 10.74x | 67% | 1.487 | 1.730 | 39.9 |
| static bins by GARET prediction (Algorithm 1) | 12.35x | 77% | 1.293 | 1.622 | 36.0 |
| static bins by balance-diff gas | 14.39x | 90% | 1.110 | 1.215 | 36.7 |
| static bins by oracle gasUsed | 15.96x | 100% | 1.001 | 1.001 | 36.6 |
| *lower bound* | 15.97x | | 1.000 | | |

### Setting B: no access list (conflicts serialize) — 16 cores

| scheduler | speedup | core util | makespan / bound | p95 / bound | cross-core dep txs | dep-wait | plan µs/block |
|---|---:|---:|---:|---:|---:|---:|---:|
| sequential | 1.00x | 6% | 5.269 | 7.933 | 0.0% | 0.0% | 0.0 |
| round-robin by tx count | 2.85x | 18% | 1.850 | 2.761 | 61.8% | 78.3% | 701.8 |
| components, balanced by tx count | 1.98x | 12% | 2.661 | 4.132 | 0.0% | 0.0% | 751.0 |
| components, balanced by gasLimit | 1.99x | 12% | 2.654 | 4.132 | 0.0% | 0.0% | 756.8 |
| components, GARET prediction (Algorithm 1) | 1.99x | 12% | 2.654 | 4.132 | 0.0% | 0.0% | 754.5 |
| components, oracle gasUsed | 1.99x | 12% | 2.654 | 4.132 | 0.0% | 0.0% | 754.4 |
| GARET + capacity split (prediction) | 3.72x | 23% | 1.415 | 1.931 | 11.6% | 57.8% | 784.9 |
| GARET + capacity split (oracle gasUsed) | 3.65x | 23% | 1.444 | 2.084 | 11.9% | 58.5% | 784.3 |
| dynamic DAG, lowest index first | 5.18x | 32% | 1.018 | 1.104 | 0.0% | 0.0% | 701.8 |
| dynamic DAG, longest gasLimit path first | 5.27x | 33% | 1.000 | 1.002 | 0.0% | 0.0% | 706.0 |
| dynamic DAG, longest GARET-predicted path first | 5.27x | 33% | 1.000 | 1.000 | 0.0% | 0.0% | 706.0 |
| dynamic DAG, longest oracle path first | 5.27x | 33% | 1.000 | 1.000 | 0.0% | 0.0% | 706.0 |
| *lower bound* | 5.27x | | 1.000 | | |
