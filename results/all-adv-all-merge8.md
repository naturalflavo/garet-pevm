## Dataset

- input: data/25936074.jsonl, data/26370474.jsonl, data/26534874.jsonl, data/26588874.jsonl
- evaluated blocks: 148 (8 mainnet block(s) merged into each), 298994 txs
- mean gas per evaluated block: 243.3M; heaviest tx is on average 4.1% of its block
- gas estimate error, Σ|estimate − gasUsed| / Σ gasUsed: gasLimit 155.1%, balance diff 11.3%, GARET prediction 30.3%, BAL write count (rescaled) 47.2%
- txs whose (callee, selector) had history: 79.2%
- adversarial variant: all

### Setting V: validator with a block access list (no conflicts) — 4 cores

| scheduler | speedup | core util | makespan / bound | p95 / bound | plan µs/block |
|---|---:|---:|---:|---:|---:|
| sequential | 1.00x | 25% | 4.000 | 4.000 | 0.0 |
| round-robin by tx count (static) | 3.74x | 93% | 1.070 | 1.126 | 0.0 |
| queue, block order — OLS (Reth, Geth, Besu) | 3.74x | 93% | 1.070 | 1.126 | 0.0 |
| queue, gasLimit desc after a lead (Nethermind) | 3.74x | 93% | 1.070 | 1.126 | 1.4 |
| queue, gasLimit > 4M first (Besu PR #11916) | 3.74x | 93% | 1.070 | 1.126 | 1.6 |
| queue, gasLimit desc (Ethrex) | 3.74x | 93% | 1.070 | 1.126 | 1.4 |
| queue, BAL write count desc | 3.92x | 98% | 1.022 | 1.072 | 21.3 |
| queue, balance-diff gas desc | 3.80x | 95% | 1.052 | 1.116 | 17.7 |
| queue, GARET prediction desc | 3.80x | 95% | 1.052 | 1.116 | 22.8 |
| queue, oracle gasUsed desc | 4.00x | 100% | 1.000 | 1.000 | 14.6 |
| queue, hedged: gasLimit / GARET / balance-diff interleaved | 3.80x | 95% | 1.052 | 1.116 | 41.8 |
| static bins by gasLimit | 3.43x | 86% | 1.167 | 1.331 | 12.9 |
| static bins by GARET prediction (Algorithm 1) | 3.45x | 86% | 1.160 | 1.376 | 26.6 |
| static bins by balance-diff gas | 3.46x | 87% | 1.155 | 1.305 | 30.9 |
| static bins by oracle gasUsed | 4.00x | 100% | 1.000 | 1.000 | 28.4 |
| *lower bound* | 4.00x | | 1.000 | | |

### Setting V: validator with a block access list (no conflicts) — 8 cores

| scheduler | speedup | core util | makespan / bound | p95 / bound | plan µs/block |
|---|---:|---:|---:|---:|---:|
| sequential | 1.00x | 12% | 8.000 | 8.000 | 0.0 |
| round-robin by tx count (static) | 6.79x | 85% | 1.178 | 1.315 | 0.0 |
| queue, block order — OLS (Reth, Geth, Besu) | 6.79x | 85% | 1.178 | 1.315 | 0.0 |
| queue, gasLimit desc after a lead (Nethermind) | 6.79x | 85% | 1.178 | 1.315 | 1.4 |
| queue, gasLimit > 4M first (Besu PR #11916) | 6.79x | 85% | 1.178 | 1.315 | 1.5 |
| queue, gasLimit desc (Ethrex) | 6.79x | 85% | 1.178 | 1.315 | 1.4 |
| queue, BAL write count desc | 7.50x | 94% | 1.066 | 1.181 | 19.5 |
| queue, balance-diff gas desc | 7.06x | 88% | 1.133 | 1.277 | 14.6 |
| queue, GARET prediction desc | 7.06x | 88% | 1.133 | 1.277 | 18.9 |
| queue, oracle gasUsed desc | 8.00x | 100% | 1.000 | 1.001 | 13.1 |
| queue, hedged: gasLimit / GARET / balance-diff interleaved | 7.06x | 88% | 1.134 | 1.278 | 39.1 |
| static bins by gasLimit | 5.87x | 73% | 1.364 | 1.664 | 19.7 |
| static bins by GARET prediction (Algorithm 1) | 5.94x | 74% | 1.346 | 1.638 | 31.4 |
| static bins by balance-diff gas | 5.90x | 74% | 1.355 | 1.739 | 34.7 |
| static bins by oracle gasUsed | 8.00x | 100% | 1.000 | 1.001 | 34.2 |
| *lower bound* | 8.00x | | 1.000 | | |

### Setting V: validator with a block access list (no conflicts) — 16 cores

| scheduler | speedup | core util | makespan / bound | p95 / bound | plan µs/block |
|---|---:|---:|---:|---:|---:|
| sequential | 1.00x | 6% | 15.972 | 16.000 | 0.0 |
| round-robin by tx count (static) | 11.07x | 69% | 1.442 | 1.728 | 0.0 |
| queue, block order — OLS (Reth, Geth, Besu) | 11.07x | 69% | 1.442 | 1.728 | 0.0 |
| queue, gasLimit desc after a lead (Nethermind) | 11.07x | 69% | 1.442 | 1.728 | 1.4 |
| queue, gasLimit > 4M first (Besu PR #11916) | 11.07x | 69% | 1.442 | 1.728 | 1.4 |
| queue, gasLimit desc (Ethrex) | 11.07x | 69% | 1.442 | 1.728 | 1.4 |
| queue, BAL write count desc | 13.43x | 84% | 1.190 | 1.532 | 18.9 |
| queue, balance-diff gas desc | 10.96x | 68% | 1.457 | 1.737 | 14.4 |
| queue, GARET prediction desc | 10.96x | 68% | 1.457 | 1.736 | 18.5 |
| queue, oracle gasUsed desc | 15.96x | 100% | 1.001 | 1.001 | 12.8 |
| queue, hedged: gasLimit / GARET / balance-diff interleaved | 10.96x | 68% | 1.457 | 1.736 | 38.4 |
| static bins by gasLimit | 9.20x | 58% | 1.736 | 2.284 | 21.0 |
| static bins by GARET prediction (Algorithm 1) | 9.34x | 58% | 1.710 | 2.181 | 33.0 |
| static bins by balance-diff gas | 9.55x | 60% | 1.672 | 2.104 | 36.6 |
| static bins by oracle gasUsed | 15.96x | 100% | 1.001 | 1.001 | 36.3 |
| *lower bound* | 15.97x | | 1.000 | | |
