## Dataset

- input: data/25936074.jsonl, data/26370474.jsonl, data/26534874.jsonl, data/26588874.jsonl
- evaluated blocks: 148 (8 mainnet block(s) merged into each), 298994 txs
- mean gas per evaluated block: 243.3M; heaviest tx is on average 4.1% of its block
- gas estimate error, Σ|estimate − gasUsed| / Σ gasUsed: gasLimit 155.1%, balance diff 11.3%, GARET prediction 30.3%, BAL write count (rescaled) 47.2%
- txs whose (callee, selector) had history: 79.2%
- adversarial variant: balance

### Setting V: validator with a block access list (no conflicts) — 4 cores

| scheduler | speedup | core util | makespan / bound | p95 / bound | plan µs/block |
|---|---:|---:|---:|---:|---:|
| sequential | 1.00x | 25% | 4.000 | 4.000 | 0.0 |
| round-robin by tx count (static) | 3.74x | 93% | 1.070 | 1.126 | 0.0 |
| queue, block order — OLS (Reth, Geth, Besu) | 3.74x | 93% | 1.070 | 1.126 | 0.0 |
| queue, gasLimit desc after a lead (Nethermind) | 4.00x | 100% | 1.000 | 1.000 | 20.0 |
| queue, gasLimit > 4M first (Besu PR #11916) | 3.93x | 98% | 1.019 | 1.031 | 8.8 |
| queue, gasLimit desc (Ethrex) | 4.00x | 100% | 1.000 | 1.000 | 19.3 |
| queue, BAL write count desc | 3.92x | 98% | 1.022 | 1.072 | 20.7 |
| queue, balance-diff gas desc | 3.80x | 95% | 1.052 | 1.116 | 18.3 |
| queue, GARET prediction desc | 4.00x | 100% | 1.000 | 1.000 | 22.4 |
| queue, oracle gasUsed desc | 4.00x | 100% | 1.000 | 1.000 | 15.2 |
| queue, hedged: gasLimit / GARET / balance-diff interleaved | 4.00x | 100% | 1.000 | 1.000 | 60.2 |
| static bins by gasLimit | 3.55x | 89% | 1.126 | 1.229 | 33.6 |
| static bins by GARET prediction (Algorithm 1) | 3.76x | 94% | 1.065 | 1.140 | 29.6 |
| static bins by balance-diff gas | 3.46x | 87% | 1.155 | 1.305 | 30.7 |
| static bins by oracle gasUsed | 4.00x | 100% | 1.000 | 1.000 | 28.6 |
| *lower bound* | 4.00x | | 1.000 | | |

### Setting V: validator with a block access list (no conflicts) — 8 cores

| scheduler | speedup | core util | makespan / bound | p95 / bound | plan µs/block |
|---|---:|---:|---:|---:|---:|
| sequential | 1.00x | 12% | 8.000 | 8.000 | 0.0 |
| round-robin by tx count (static) | 6.79x | 85% | 1.178 | 1.315 | 0.0 |
| queue, block order — OLS (Reth, Geth, Besu) | 6.79x | 85% | 1.178 | 1.315 | 0.0 |
| queue, gasLimit desc after a lead (Nethermind) | 8.00x | 100% | 1.000 | 1.000 | 19.0 |
| queue, gasLimit > 4M first (Besu PR #11916) | 7.65x | 96% | 1.046 | 1.072 | 8.9 |
| queue, gasLimit desc (Ethrex) | 8.00x | 100% | 1.000 | 1.000 | 14.4 |
| queue, BAL write count desc | 7.50x | 94% | 1.066 | 1.181 | 19.8 |
| queue, balance-diff gas desc | 7.06x | 88% | 1.133 | 1.277 | 15.4 |
| queue, GARET prediction desc | 8.00x | 100% | 1.001 | 1.000 | 18.3 |
| queue, oracle gasUsed desc | 8.00x | 100% | 1.000 | 1.001 | 14.0 |
| queue, hedged: gasLimit / GARET / balance-diff interleaved | 8.00x | 100% | 1.000 | 1.000 | 53.4 |
| static bins by gasLimit | 6.41x | 80% | 1.248 | 1.434 | 38.0 |
| static bins by GARET prediction (Algorithm 1) | 6.97x | 87% | 1.147 | 1.275 | 34.4 |
| static bins by balance-diff gas | 5.90x | 74% | 1.355 | 1.739 | 35.2 |
| static bins by oracle gasUsed | 8.00x | 100% | 1.000 | 1.001 | 34.3 |
| *lower bound* | 8.00x | | 1.000 | | |

### Setting V: validator with a block access list (no conflicts) — 16 cores

| scheduler | speedup | core util | makespan / bound | p95 / bound | plan µs/block |
|---|---:|---:|---:|---:|---:|
| sequential | 1.00x | 6% | 15.972 | 16.000 | 0.0 |
| round-robin by tx count (static) | 11.07x | 69% | 1.442 | 1.728 | 0.0 |
| queue, block order — OLS (Reth, Geth, Besu) | 11.07x | 69% | 1.442 | 1.728 | 0.0 |
| queue, gasLimit desc after a lead (Nethermind) | 15.96x | 100% | 1.001 | 1.001 | 18.3 |
| queue, gasLimit > 4M first (Besu PR #11916) | 14.51x | 91% | 1.101 | 1.176 | 8.9 |
| queue, gasLimit desc (Ethrex) | 15.96x | 100% | 1.001 | 1.001 | 13.6 |
| queue, BAL write count desc | 13.43x | 84% | 1.190 | 1.532 | 19.2 |
| queue, balance-diff gas desc | 10.96x | 68% | 1.457 | 1.737 | 15.3 |
| queue, GARET prediction desc | 15.83x | 99% | 1.009 | 1.050 | 18.0 |
| queue, oracle gasUsed desc | 15.96x | 100% | 1.001 | 1.001 | 13.5 |
| queue, hedged: gasLimit / GARET / balance-diff interleaved | 15.96x | 100% | 1.001 | 1.001 | 51.5 |
| static bins by gasLimit | 10.74x | 67% | 1.487 | 1.730 | 39.2 |
| static bins by GARET prediction (Algorithm 1) | 12.35x | 77% | 1.293 | 1.622 | 35.7 |
| static bins by balance-diff gas | 9.55x | 60% | 1.672 | 2.104 | 36.9 |
| static bins by oracle gasUsed | 15.96x | 100% | 1.001 | 1.001 | 36.3 |
| *lower bound* | 15.97x | | 1.000 | | |
