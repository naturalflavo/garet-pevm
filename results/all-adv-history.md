## Dataset

- input: data/25936074.jsonl, data/26370474.jsonl, data/26534874.jsonl, data/26588874.jsonl
- evaluated blocks: 1199 (1 mainnet block(s) merged into each), 302904 txs
- mean gas per evaluated block: 30.4M; heaviest tx is on average 14.6% of its block
- gas estimate error, Σ|estimate − gasUsed| / Σ gasUsed: gasLimit 155.2%, balance diff 11.3%, GARET prediction 29.5%, BAL write count (rescaled) 47.1%
- txs whose (callee, selector) had history: 79.9%
- adversarial variant: history

### Setting V: validator with a block access list (no conflicts) — 4 cores

| scheduler | speedup | core util | makespan / bound | p95 / bound | plan µs/block |
|---|---:|---:|---:|---:|---:|
| sequential | 1.00x | 25% | 3.859 | 4.000 | 0.0 |
| round-robin by tx count (static) | 3.00x | 75% | 1.287 | 1.606 | 0.0 |
| queue, block order — OLS (Reth, Geth, Besu) | 3.00x | 75% | 1.287 | 1.606 | 0.0 |
| queue, gasLimit desc after a lead (Nethermind) | 3.85x | 96% | 1.002 | 1.006 | 2.3 |
| queue, gasLimit > 4M first (Besu PR #11916) | 3.51x | 88% | 1.100 | 1.332 | 1.0 |
| queue, gasLimit desc (Ethrex) | 3.85x | 96% | 1.001 | 1.003 | 2.2 |
| queue, BAL write count desc | 3.57x | 89% | 1.082 | 1.338 | 1.4 |
| queue, balance-diff gas desc | 3.85x | 96% | 1.001 | 1.004 | 2.0 |
| queue, GARET prediction desc | 3.12x | 78% | 1.237 | 1.548 | 1.9 |
| queue, oracle gasUsed desc | 3.85x | 96% | 1.001 | 1.003 | 1.7 |
| queue, hedged: gasLimit / GARET / balance-diff interleaved | 3.85x | 96% | 1.001 | 1.003 | 5.8 |
| static bins by gasLimit | 2.95x | 74% | 1.310 | 1.682 | 4.1 |
| static bins by GARET prediction (Algorithm 1) | 2.81x | 70% | 1.375 | 1.768 | 3.6 |
| static bins by balance-diff gas | 3.58x | 90% | 1.077 | 1.331 | 3.5 |
| static bins by oracle gasUsed | 3.85x | 96% | 1.001 | 1.003 | 3.0 |
| *lower bound* | 3.86x | | 1.000 | | |

### Setting V: validator with a block access list (no conflicts) — 8 cores

| scheduler | speedup | core util | makespan / bound | p95 / bound | plan µs/block |
|---|---:|---:|---:|---:|---:|
| sequential | 1.00x | 12% | 5.706 | 8.000 | 0.0 |
| round-robin by tx count (static) | 4.30x | 54% | 1.328 | 1.674 | 0.0 |
| queue, block order — OLS (Reth, Geth, Besu) | 4.30x | 54% | 1.328 | 1.674 | 0.0 |
| queue, gasLimit desc after a lead (Nethermind) | 5.68x | 71% | 1.005 | 1.016 | 2.1 |
| queue, gasLimit > 4M first (Besu PR #11916) | 5.06x | 63% | 1.128 | 1.629 | 0.9 |
| queue, gasLimit desc (Ethrex) | 5.70x | 71% | 1.001 | 1.005 | 1.4 |
| queue, BAL write count desc | 5.20x | 65% | 1.097 | 1.489 | 1.0 |
| queue, balance-diff gas desc | 5.70x | 71% | 1.002 | 1.007 | 1.5 |
| queue, GARET prediction desc | 4.51x | 56% | 1.264 | 1.580 | 1.2 |
| queue, oracle gasUsed desc | 5.70x | 71% | 1.001 | 1.006 | 1.5 |
| queue, hedged: gasLimit / GARET / balance-diff interleaved | 5.70x | 71% | 1.001 | 1.006 | 4.6 |
| static bins by gasLimit | 4.54x | 57% | 1.257 | 1.854 | 4.2 |
| static bins by GARET prediction (Algorithm 1) | 3.99x | 50% | 1.432 | 1.947 | 3.8 |
| static bins by balance-diff gas | 5.49x | 69% | 1.040 | 1.206 | 3.9 |
| static bins by oracle gasUsed | 5.70x | 71% | 1.001 | 1.006 | 3.8 |
| *lower bound* | 5.71x | | 1.000 | | |

### Setting V: validator with a block access list (no conflicts) — 16 cores

| scheduler | speedup | core util | makespan / bound | p95 / bound | plan µs/block |
|---|---:|---:|---:|---:|---:|
| sequential | 1.00x | 6% | 6.476 | 16.000 | 0.0 |
| round-robin by tx count (static) | 5.36x | 33% | 1.209 | 1.657 | 0.0 |
| queue, block order — OLS (Reth, Geth, Besu) | 5.36x | 33% | 1.209 | 1.657 | 0.0 |
| queue, gasLimit desc after a lead (Nethermind) | 6.43x | 40% | 1.008 | 1.039 | 2.0 |
| queue, gasLimit > 4M first (Besu PR #11916) | 5.94x | 37% | 1.090 | 1.653 | 0.9 |
| queue, gasLimit desc (Ethrex) | 6.47x | 40% | 1.000 | 1.007 | 1.3 |
| queue, BAL write count desc | 6.13x | 38% | 1.056 | 1.493 | 1.0 |
| queue, balance-diff gas desc | 6.47x | 40% | 1.001 | 1.008 | 1.5 |
| queue, GARET prediction desc | 5.37x | 34% | 1.206 | 1.635 | 1.2 |
| queue, oracle gasUsed desc | 6.47x | 40% | 1.000 | 1.008 | 1.5 |
| queue, hedged: gasLimit / GARET / balance-diff interleaved | 6.47x | 40% | 1.000 | 1.007 | 4.5 |
| static bins by gasLimit | 6.00x | 37% | 1.080 | 1.717 | 4.8 |
| static bins by GARET prediction (Algorithm 1) | 5.04x | 32% | 1.284 | 1.970 | 4.1 |
| static bins by balance-diff gas | 6.42x | 40% | 1.009 | 1.125 | 4.3 |
| static bins by oracle gasUsed | 6.47x | 40% | 1.000 | 1.008 | 4.2 |
| *lower bound* | 6.48x | | 1.000 | | |
