## Dataset

- input: data/25936074.jsonl, data/26370474.jsonl, data/26534874.jsonl, data/26588874.jsonl
- evaluated blocks: 1199 (1 mainnet block(s) merged into each), 302904 txs
- mean gas per evaluated block: 30.4M; heaviest tx is on average 14.6% of its block
- gas estimate error, Σ|estimate − gasUsed| / Σ gasUsed: gasLimit 155.2%, balance diff 11.3%, GARET prediction 29.5%, BAL write count (rescaled) 47.1%
- txs whose (callee, selector) had history: 79.9%
- adversarial variant: all

### Setting V: validator with a block access list (no conflicts) — 4 cores

| scheduler | speedup | core util | makespan / bound | p95 / bound | plan µs/block |
|---|---:|---:|---:|---:|---:|
| sequential | 1.00x | 25% | 3.859 | 4.000 | 0.0 |
| round-robin by tx count (static) | 3.00x | 75% | 1.287 | 1.606 | 0.0 |
| queue, block order — OLS (Reth, Geth, Besu) | 3.00x | 75% | 1.287 | 1.606 | 0.0 |
| queue, gasLimit desc after a lead (Nethermind) | 3.00x | 75% | 1.287 | 1.606 | 0.2 |
| queue, gasLimit > 4M first (Besu PR #11916) | 3.00x | 75% | 1.287 | 1.606 | 0.2 |
| queue, gasLimit desc (Ethrex) | 3.00x | 75% | 1.287 | 1.606 | 0.2 |
| queue, BAL write count desc | 3.57x | 89% | 1.082 | 1.338 | 1.4 |
| queue, balance-diff gas desc | 3.06x | 76% | 1.262 | 1.579 | 2.1 |
| queue, GARET prediction desc | 3.06x | 76% | 1.262 | 1.579 | 1.6 |
| queue, oracle gasUsed desc | 3.85x | 96% | 1.001 | 1.003 | 1.8 |
| queue, hedged: gasLimit / GARET / balance-diff interleaved | 3.05x | 76% | 1.263 | 1.581 | 3.8 |
| static bins by gasLimit | 2.75x | 69% | 1.404 | 1.839 | 1.7 |
| static bins by GARET prediction (Algorithm 1) | 2.51x | 63% | 1.535 | 2.289 | 3.3 |
| static bins by balance-diff gas | 2.75x | 69% | 1.405 | 1.858 | 3.6 |
| static bins by oracle gasUsed | 3.85x | 96% | 1.001 | 1.003 | 3.1 |
| *lower bound* | 3.86x | | 1.000 | | |

### Setting V: validator with a block access list (no conflicts) — 8 cores

| scheduler | speedup | core util | makespan / bound | p95 / bound | plan µs/block |
|---|---:|---:|---:|---:|---:|
| sequential | 1.00x | 12% | 5.706 | 8.000 | 0.0 |
| round-robin by tx count (static) | 4.30x | 54% | 1.328 | 1.674 | 0.0 |
| queue, block order — OLS (Reth, Geth, Besu) | 4.30x | 54% | 1.328 | 1.674 | 0.0 |
| queue, gasLimit desc after a lead (Nethermind) | 4.30x | 54% | 1.328 | 1.674 | 0.2 |
| queue, gasLimit > 4M first (Besu PR #11916) | 4.30x | 54% | 1.328 | 1.674 | 0.2 |
| queue, gasLimit desc (Ethrex) | 4.30x | 54% | 1.328 | 1.674 | 0.2 |
| queue, BAL write count desc | 5.20x | 65% | 1.097 | 1.489 | 1.0 |
| queue, balance-diff gas desc | 4.44x | 56% | 1.284 | 1.609 | 1.6 |
| queue, GARET prediction desc | 4.44x | 56% | 1.284 | 1.609 | 1.1 |
| queue, oracle gasUsed desc | 5.70x | 71% | 1.001 | 1.006 | 1.5 |
| queue, hedged: gasLimit / GARET / balance-diff interleaved | 4.44x | 55% | 1.286 | 1.612 | 3.3 |
| static bins by gasLimit | 3.92x | 49% | 1.455 | 2.027 | 2.5 |
| static bins by GARET prediction (Algorithm 1) | 3.23x | 40% | 1.767 | 3.380 | 3.7 |
| static bins by balance-diff gas | 3.94x | 49% | 1.448 | 2.057 | 3.9 |
| static bins by oracle gasUsed | 5.70x | 71% | 1.001 | 1.006 | 3.9 |
| *lower bound* | 5.71x | | 1.000 | | |

### Setting V: validator with a block access list (no conflicts) — 16 cores

| scheduler | speedup | core util | makespan / bound | p95 / bound | plan µs/block |
|---|---:|---:|---:|---:|---:|
| sequential | 1.00x | 6% | 6.476 | 16.000 | 0.0 |
| round-robin by tx count (static) | 5.36x | 33% | 1.209 | 1.657 | 0.0 |
| queue, block order — OLS (Reth, Geth, Besu) | 5.36x | 33% | 1.209 | 1.657 | 0.0 |
| queue, gasLimit desc after a lead (Nethermind) | 5.36x | 33% | 1.209 | 1.657 | 0.2 |
| queue, gasLimit > 4M first (Besu PR #11916) | 5.36x | 33% | 1.209 | 1.657 | 0.2 |
| queue, gasLimit desc (Ethrex) | 5.36x | 33% | 1.209 | 1.657 | 0.2 |
| queue, BAL write count desc | 6.13x | 38% | 1.056 | 1.493 | 1.0 |
| queue, balance-diff gas desc | 5.32x | 33% | 1.217 | 1.679 | 1.6 |
| queue, GARET prediction desc | 5.32x | 33% | 1.217 | 1.678 | 1.0 |
| queue, oracle gasUsed desc | 6.47x | 40% | 1.000 | 1.008 | 1.5 |
| queue, hedged: gasLimit / GARET / balance-diff interleaved | 5.32x | 33% | 1.217 | 1.679 | 3.2 |
| static bins by gasLimit | 4.92x | 31% | 1.315 | 2.088 | 2.7 |
| static bins by GARET prediction (Algorithm 1) | 3.90x | 24% | 1.662 | 4.186 | 4.2 |
| static bins by balance-diff gas | 4.98x | 31% | 1.301 | 2.074 | 4.1 |
| static bins by oracle gasUsed | 6.47x | 40% | 1.000 | 1.008 | 4.2 |
| *lower bound* | 6.48x | | 1.000 | | |
