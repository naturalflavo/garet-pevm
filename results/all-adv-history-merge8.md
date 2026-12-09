## Dataset

- input: data/25936074.jsonl, data/26370474.jsonl, data/26534874.jsonl, data/26588874.jsonl
- evaluated blocks: 148 (8 mainnet block(s) merged into each), 298994 txs
- mean gas per evaluated block: 243.3M; heaviest tx is on average 4.1% of its block
- gas estimate error, Σ|estimate − gasUsed| / Σ gasUsed: gasLimit 155.1%, balance diff 11.3%, GARET prediction 30.3%, BAL write count (rescaled) 47.2%
- txs whose (callee, selector) had history: 79.2%
- adversarial variant: history

### Setting V: validator with a block access list (no conflicts) — 4 cores

| scheduler | speedup | core util | makespan / bound | p95 / bound | plan µs/block |
|---|---:|---:|---:|---:|---:|
| sequential | 1.00x | 25% | 4.000 | 4.000 | 0.0 |
| round-robin by tx count (static) | 3.74x | 93% | 1.070 | 1.126 | 0.0 |
| queue, block order — OLS (Reth, Geth, Besu) | 3.74x | 93% | 1.070 | 1.126 | 0.0 |
| queue, gasLimit desc after a lead (Nethermind) | 4.00x | 100% | 1.000 | 1.000 | 20.9 |
| queue, gasLimit > 4M first (Besu PR #11916) | 3.93x | 98% | 1.019 | 1.031 | 10.2 |
| queue, gasLimit desc (Ethrex) | 4.00x | 100% | 1.000 | 1.000 | 20.1 |
| queue, BAL write count desc | 3.92x | 98% | 1.022 | 1.072 | 21.3 |
| queue, balance-diff gas desc | 4.00x | 100% | 1.000 | 1.000 | 17.1 |
| queue, GARET prediction desc | 3.89x | 97% | 1.028 | 1.090 | 22.8 |
| queue, oracle gasUsed desc | 4.00x | 100% | 1.000 | 1.000 | 14.6 |
| queue, hedged: gasLimit / GARET / balance-diff interleaved | 4.00x | 100% | 1.000 | 1.000 | 60.3 |
| static bins by gasLimit | 3.55x | 89% | 1.126 | 1.229 | 35.0 |
| static bins by GARET prediction (Algorithm 1) | 3.46x | 86% | 1.157 | 1.324 | 30.6 |
| static bins by balance-diff gas | 3.78x | 94% | 1.059 | 1.138 | 31.5 |
| static bins by oracle gasUsed | 4.00x | 100% | 1.000 | 1.000 | 29.4 |
| *lower bound* | 4.00x | | 1.000 | | |

### Setting V: validator with a block access list (no conflicts) — 8 cores

| scheduler | speedup | core util | makespan / bound | p95 / bound | plan µs/block |
|---|---:|---:|---:|---:|---:|
| sequential | 1.00x | 12% | 8.000 | 8.000 | 0.0 |
| round-robin by tx count (static) | 6.79x | 85% | 1.178 | 1.315 | 0.0 |
| queue, block order — OLS (Reth, Geth, Besu) | 6.79x | 85% | 1.178 | 1.315 | 0.0 |
| queue, gasLimit desc after a lead (Nethermind) | 8.00x | 100% | 1.000 | 1.000 | 19.2 |
| queue, gasLimit > 4M first (Besu PR #11916) | 7.65x | 96% | 1.046 | 1.072 | 9.8 |
| queue, gasLimit desc (Ethrex) | 8.00x | 100% | 1.000 | 1.000 | 14.3 |
| queue, BAL write count desc | 7.50x | 94% | 1.066 | 1.181 | 19.5 |
| queue, balance-diff gas desc | 8.00x | 100% | 1.000 | 1.001 | 14.0 |
| queue, GARET prediction desc | 7.23x | 90% | 1.107 | 1.250 | 18.1 |
| queue, oracle gasUsed desc | 8.00x | 100% | 1.000 | 1.001 | 13.2 |
| queue, hedged: gasLimit / GARET / balance-diff interleaved | 8.00x | 100% | 1.000 | 1.000 | 52.1 |
| static bins by gasLimit | 6.41x | 80% | 1.248 | 1.434 | 37.8 |
| static bins by GARET prediction (Algorithm 1) | 5.97x | 75% | 1.341 | 1.663 | 34.3 |
| static bins by balance-diff gas | 7.37x | 92% | 1.085 | 1.183 | 34.9 |
| static bins by oracle gasUsed | 8.00x | 100% | 1.000 | 1.001 | 34.3 |
| *lower bound* | 8.00x | | 1.000 | | |

### Setting V: validator with a block access list (no conflicts) — 16 cores

| scheduler | speedup | core util | makespan / bound | p95 / bound | plan µs/block |
|---|---:|---:|---:|---:|---:|
| sequential | 1.00x | 6% | 15.972 | 16.000 | 0.0 |
| round-robin by tx count (static) | 11.07x | 69% | 1.442 | 1.728 | 0.0 |
| queue, block order — OLS (Reth, Geth, Besu) | 11.07x | 69% | 1.442 | 1.728 | 0.0 |
| queue, gasLimit desc after a lead (Nethermind) | 15.96x | 100% | 1.001 | 1.001 | 18.3 |
| queue, gasLimit > 4M first (Besu PR #11916) | 14.51x | 91% | 1.101 | 1.176 | 9.2 |
| queue, gasLimit desc (Ethrex) | 15.96x | 100% | 1.001 | 1.001 | 13.6 |
| queue, BAL write count desc | 13.43x | 84% | 1.190 | 1.532 | 19.0 |
| queue, balance-diff gas desc | 15.95x | 100% | 1.001 | 1.001 | 13.4 |
| queue, GARET prediction desc | 11.18x | 70% | 1.429 | 1.709 | 17.7 |
| queue, oracle gasUsed desc | 15.96x | 100% | 1.001 | 1.001 | 12.8 |
| queue, hedged: gasLimit / GARET / balance-diff interleaved | 15.96x | 100% | 1.001 | 1.001 | 49.9 |
| static bins by gasLimit | 10.74x | 67% | 1.487 | 1.730 | 39.1 |
| static bins by GARET prediction (Algorithm 1) | 9.39x | 59% | 1.702 | 2.344 | 35.6 |
| static bins by balance-diff gas | 14.39x | 90% | 1.110 | 1.215 | 36.3 |
| static bins by oracle gasUsed | 15.96x | 100% | 1.001 | 1.001 | 36.0 |
| *lower bound* | 15.97x | | 1.000 | | |
