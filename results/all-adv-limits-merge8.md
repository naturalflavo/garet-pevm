## Dataset

- input: data/25936074.jsonl, data/26370474.jsonl, data/26534874.jsonl, data/26588874.jsonl
- evaluated blocks: 148 (8 mainnet block(s) merged into each), 298994 txs
- mean gas per evaluated block: 243.3M; heaviest tx is on average 4.1% of its block
- gas estimate error, Σ|estimate − gasUsed| / Σ gasUsed: gasLimit 155.1%, balance diff 11.3%, GARET prediction 30.3%, BAL write count (rescaled) 47.2%
- txs whose (callee, selector) had history: 79.2%
- adversarial variant: limits

### Setting V: validator with a block access list (no conflicts) — 4 cores

| scheduler | speedup | core util | makespan / bound | p95 / bound | plan µs/block |
|---|---:|---:|---:|---:|---:|
| sequential | 1.00x | 25% | 4.000 | 4.000 | 0.0 |
| round-robin by tx count (static) | 3.74x | 93% | 1.070 | 1.126 | 0.0 |
| queue, block order — OLS (Reth, Geth, Besu) | 3.74x | 93% | 1.070 | 1.126 | 0.0 |
| queue, gasLimit desc after a lead (Nethermind) | 3.74x | 93% | 1.070 | 1.126 | 1.4 |
| queue, gasLimit > 4M first (Besu PR #11916) | 3.74x | 93% | 1.070 | 1.126 | 1.4 |
| queue, gasLimit desc (Ethrex) | 3.74x | 93% | 1.070 | 1.126 | 1.4 |
| queue, BAL write count desc | 3.92x | 98% | 1.022 | 1.072 | 20.9 |
| queue, balance-diff gas desc | 4.00x | 100% | 1.000 | 1.000 | 17.5 |
| queue, GARET prediction desc | 4.00x | 100% | 1.000 | 1.000 | 22.6 |
| queue, oracle gasUsed desc | 4.00x | 100% | 1.000 | 1.000 | 15.1 |
| queue, hedged: gasLimit / GARET / balance-diff interleaved | 4.00x | 100% | 1.000 | 1.000 | 41.3 |
| static bins by gasLimit | 3.43x | 86% | 1.167 | 1.331 | 12.7 |
| static bins by GARET prediction (Algorithm 1) | 3.62x | 91% | 1.105 | 1.224 | 26.3 |
| static bins by balance-diff gas | 3.78x | 94% | 1.059 | 1.138 | 30.3 |
| static bins by oracle gasUsed | 4.00x | 100% | 1.000 | 1.000 | 27.7 |
| *lower bound* | 4.00x | | 1.000 | | |

### Setting V: validator with a block access list (no conflicts) — 8 cores

| scheduler | speedup | core util | makespan / bound | p95 / bound | plan µs/block |
|---|---:|---:|---:|---:|---:|
| sequential | 1.00x | 12% | 8.000 | 8.000 | 0.0 |
| round-robin by tx count (static) | 6.79x | 85% | 1.178 | 1.315 | 0.0 |
| queue, block order — OLS (Reth, Geth, Besu) | 6.79x | 85% | 1.178 | 1.315 | 0.0 |
| queue, gasLimit desc after a lead (Nethermind) | 6.79x | 85% | 1.178 | 1.315 | 1.3 |
| queue, gasLimit > 4M first (Besu PR #11916) | 6.79x | 85% | 1.178 | 1.315 | 1.3 |
| queue, gasLimit desc (Ethrex) | 6.79x | 85% | 1.178 | 1.315 | 1.3 |
| queue, BAL write count desc | 7.50x | 94% | 1.066 | 1.181 | 19.5 |
| queue, balance-diff gas desc | 8.00x | 100% | 1.000 | 1.001 | 14.2 |
| queue, GARET prediction desc | 7.99x | 100% | 1.002 | 1.001 | 19.0 |
| queue, oracle gasUsed desc | 8.00x | 100% | 1.000 | 1.001 | 13.7 |
| queue, hedged: gasLimit / GARET / balance-diff interleaved | 7.99x | 100% | 1.001 | 1.001 | 38.6 |
| static bins by gasLimit | 5.87x | 73% | 1.364 | 1.664 | 19.4 |
| static bins by GARET prediction (Algorithm 1) | 6.28x | 78% | 1.275 | 1.502 | 31.2 |
| static bins by balance-diff gas | 7.37x | 92% | 1.085 | 1.183 | 34.2 |
| static bins by oracle gasUsed | 8.00x | 100% | 1.000 | 1.001 | 33.4 |
| *lower bound* | 8.00x | | 1.000 | | |

### Setting V: validator with a block access list (no conflicts) — 16 cores

| scheduler | speedup | core util | makespan / bound | p95 / bound | plan µs/block |
|---|---:|---:|---:|---:|---:|
| sequential | 1.00x | 6% | 15.972 | 16.000 | 0.0 |
| round-robin by tx count (static) | 11.07x | 69% | 1.442 | 1.728 | 0.0 |
| queue, block order — OLS (Reth, Geth, Besu) | 11.07x | 69% | 1.442 | 1.728 | 0.0 |
| queue, gasLimit desc after a lead (Nethermind) | 11.07x | 69% | 1.442 | 1.728 | 1.3 |
| queue, gasLimit > 4M first (Besu PR #11916) | 11.07x | 69% | 1.442 | 1.728 | 1.3 |
| queue, gasLimit desc (Ethrex) | 11.07x | 69% | 1.442 | 1.728 | 1.3 |
| queue, BAL write count desc | 13.43x | 84% | 1.190 | 1.532 | 19.0 |
| queue, balance-diff gas desc | 15.95x | 100% | 1.001 | 1.001 | 14.3 |
| queue, GARET prediction desc | 15.75x | 98% | 1.014 | 1.118 | 18.8 |
| queue, oracle gasUsed desc | 15.96x | 100% | 1.001 | 1.001 | 13.4 |
| queue, hedged: gasLimit / GARET / balance-diff interleaved | 15.95x | 100% | 1.001 | 1.002 | 38.0 |
| static bins by gasLimit | 9.20x | 58% | 1.736 | 2.284 | 20.5 |
| static bins by GARET prediction (Algorithm 1) | 9.74x | 61% | 1.639 | 2.002 | 32.7 |
| static bins by balance-diff gas | 14.39x | 90% | 1.110 | 1.215 | 35.9 |
| static bins by oracle gasUsed | 15.96x | 100% | 1.001 | 1.001 | 35.7 |
| *lower bound* | 15.97x | | 1.000 | | |
