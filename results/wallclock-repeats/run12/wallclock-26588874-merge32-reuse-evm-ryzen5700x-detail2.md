## Wall-clock check (revm, in memory, 8 threads available)

- input: data/exec-26588874.jsonl; evaluated blocks: 9 (32 mainnet block(s) merged into each), 66329 txs; contract code shared between txs, as revm and clients cache it
- EVM: one per thread, reused for every tx (--reuse-evm)
- txs claimed from the shared counter: 1 at a time
- thread QoS: unchanged
- re-execution matches the receipt: gas used 99.99% of txs, success flag 100.00%
- one thread, each tx alone (median of 5): 1713 Mgas/s; whole block in order: 1624 Mgas/s
- gas as a time proxy, Σ|time − gas·T/G| / T per block: 58.5%
- small txs (gasUsed ≤ 60000): 3% of the single-tx time; whole blocks on one thread take 1.37× (small) and 1.05× (rest) their single-tx time
- slower than their gas says (callee:selector, Σ excess share of block time, ns/gas vs window):
  - `0x169332Ae7D143E4B5c6baEdb2FEF77BFBdDB4011:8cae1374`: 0.16 blocks' worth, 1.5× the average ns/gas
  - `0xE37A2663Cc9c119BA41572C40fAb0bbb23a5402f:5de4c42e`: 0.15 blocks' worth, 9.4× the average ns/gas
  - `0xBa08ef4193a12BE61A768fd96e625b541702828F:656a7675`: 0.15 blocks' worth, 11.1× the average ns/gas
  - `0x0000000071727De22E5E9d8BAf0edAc6f37da032:765e827f`: 0.11 blocks' worth, 1.7× the average ns/gas
  - `0x0dE8bf93dA2f7eecb3d9169422413A9bef4ef628:c2580804`: 0.11 blocks' worth, 1.2× the average ns/gas
- first execution of each tx vs the median of the next 5 (cold vs warm caches): small 1.37×, rest 1.50×

### 4 threads

Lower bound from the measured single-tx times: 4.00x over one thread. M = (T − A) / (T − L) per block, averaged: T one thread, A this run, L the longest tx alone. Exec time: time spent executing txs, summed over threads, over their single-tx time. Idle: share of thread time not executing a tx (queue, barrier, and the uneven finish).

| order | Mgas/s | speedup vs 1 thread | vs block order | M | exec time: small txs | exec time: rest | idle | model on measured times: makespan/bound | model on gas: makespan/bound |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| block order — OLS (Reth, Geth, Besu) | 6146 | 3.79x | +0.0% | 0.757 | 1.46× | 1.10× | 0.3% | 1.008 | 1.004 |
| shuffled (control: block order without its locality) | 5892 | 3.63x | -4.1% | 0.745 | 1.63× | 1.11× | 3.4% | 1.039 | 1.005 |
| gasLimit > 4M first (Besu PR #11916) | 6128 | 3.77x | -0.3% | 0.757 | 1.49× | 1.11× | 0.0% | 1.007 | 1.001 |
| gasLimit desc (Ethrex, Nethermind) | 6197 | 3.82x | +0.8% | 0.760 | 1.46× | 1.10× | -0.1% | 1.000 | 1.000 |
| gasLimit desc, same contract kept apart | 6212 | 3.83x | +1.1% | 0.760 | 1.44× | 1.10× | -0.6% | 1.000 | 1.000 |
| gasLimit desc, heavy and light alternated | 6229 | 3.84x | +1.3% | 0.761 | 1.52× | 1.10× | -0.9% | 1.000 | 1.000 |
| balance-diff desc | 6199 | 3.82x | +0.9% | 0.759 | 1.41× | 1.09× | 0.1% | 1.000 | 1.000 |
| GARET prediction desc | 6182 | 3.81x | +0.6% | 0.759 | 1.44× | 1.10× | -0.2% | 1.000 | 1.000 |
| oracle gasUsed desc | 6213 | 3.83x | +1.1% | 0.760 | 1.40× | 1.09× | 0.1% | 1.000 | 1.000 |
| oracle measured time desc | 6222 | 3.83x | +1.2% | 0.761 | 1.39× | 1.10× | -0.3% | 1.000 | 1.000 |

### 6 threads

Lower bound from the measured single-tx times: 6.00x over one thread. M = (T − A) / (T − L) per block, averaged: T one thread, A this run, L the longest tx alone. Exec time: time spent executing txs, summed over threads, over their single-tx time. Idle: share of thread time not executing a tx (queue, barrier, and the uneven finish).

| order | Mgas/s | speedup vs 1 thread | vs block order | M | exec time: small txs | exec time: rest | idle | model on measured times: makespan/bound | model on gas: makespan/bound |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| block order — OLS (Reth, Geth, Besu) | 8544 | 5.26x | +0.0% | 0.833 | 1.56× | 1.17× | 2.1% | 1.027 | 1.009 |
| shuffled (control: block order without its locality) | 8214 | 5.06x | -3.9% | 0.826 | 1.72× | 1.17× | 5.3% | 1.076 | 1.013 |
| gasLimit > 4M first (Besu PR #11916) | 8590 | 5.29x | +0.5% | 0.835 | 1.60× | 1.17× | 1.5% | 1.018 | 1.003 |
| gasLimit desc (Ethrex, Nethermind) | 8633 | 5.32x | +1.0% | 0.836 | 1.57× | 1.18× | -0.3% | 1.000 | 1.000 |
| gasLimit desc, same contract kept apart | 8659 | 5.33x | +1.4% | 0.836 | 1.61× | 1.18× | -0.2% | 1.000 | 1.000 |
| gasLimit desc, heavy and light alternated | 8695 | 5.36x | +1.8% | 0.837 | 1.59× | 1.17× | -0.4% | 1.000 | 1.000 |
| balance-diff desc | 8675 | 5.34x | +1.5% | 0.836 | 1.53× | 1.17× | 0.3% | 1.000 | 1.000 |
| GARET prediction desc | 8653 | 5.33x | +1.3% | 0.836 | 1.56× | 1.18× | 0.1% | 1.000 | 1.000 |
| oracle gasUsed desc | 8708 | 5.36x | +1.9% | 0.837 | 1.53× | 1.17× | -0.0% | 1.000 | 1.000 |
| oracle measured time desc | 8739 | 5.38x | +2.3% | 0.838 | 1.55× | 1.17× | -0.2% | 1.000 | 1.000 |

### 8 threads

Lower bound from the measured single-tx times: 8.00x over one thread. M = (T − A) / (T − L) per block, averaged: T one thread, A this run, L the longest tx alone. Exec time: time spent executing txs, summed over threads, over their single-tx time. Idle: share of thread time not executing a tx (queue, barrier, and the uneven finish).

| order | Mgas/s | speedup vs 1 thread | vs block order | M | exec time: small txs | exec time: rest | idle | model on measured times: makespan/bound | model on gas: makespan/bound |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| block order — OLS (Reth, Geth, Besu) | 9893 | 6.09x | +0.0% | 0.860 | 1.79× | 1.33× | 3.2% | 1.053 | 1.019 |
| shuffled (control: block order without its locality) | 9345 | 5.76x | -5.5% | 0.850 | 1.98× | 1.33× | 7.9% | 1.119 | 1.024 |
| gasLimit > 4M first (Besu PR #11916) | 10002 | 6.16x | +1.1% | 0.862 | 1.82× | 1.32× | 2.3% | 1.030 | 1.006 |
| gasLimit desc (Ethrex, Nethermind) | 10291 | 6.34x | +4.0% | 0.867 | 1.83× | 1.33× | -0.8% | 1.000 | 1.000 |
| gasLimit desc, same contract kept apart | 10217 | 6.29x | +3.3% | 0.866 | 1.83× | 1.33× | -0.0% | 1.000 | 1.000 |
| gasLimit desc, heavy and light alternated | 10282 | 6.33x | +3.9% | 0.867 | 1.83× | 1.32× | -0.2% | 1.000 | 1.000 |
| balance-diff desc | 10257 | 6.32x | +3.7% | 0.866 | 1.78× | 1.33× | -0.3% | 1.000 | 1.000 |
| GARET prediction desc | 10216 | 6.29x | +3.3% | 0.866 | 1.78× | 1.32× | 0.2% | 1.002 | 1.000 |
| oracle gasUsed desc | 10258 | 6.32x | +3.7% | 0.866 | 1.76× | 1.33× | -0.2% | 1.000 | 1.000 |
| oracle measured time desc | 10281 | 6.33x | +3.9% | 0.867 | 1.78× | 1.33× | -0.7% | 1.000 | 1.000 |

## Small-tx slowdown in detail (--detail; block order vs gasLimit desc)

Slowdown: Σ time a small tx took in the run over Σ its single-tx time.

### 4 threads

- per thread, slowest last (mean over 45 runs): block order 1.40 1.46 1.52 1.83; gasLimit desc 1.33 1.41 1.56 1.92

| small txs in flight | block order | gasLimit desc | share of desc small-tx time |
|---:|---:|---:|---:|
| 1 | 1.52× | 1.53× | 12% |
| 2 | 1.52× | 1.49× | 13% |
| 3 | 1.51× | 1.55× | 19% |
| 4 | 1.42× | 1.49× | 56% |

| start, tenth of the run | block order | gasLimit desc | share of desc small-tx time |
|---:|---:|---:|---:|
| 1 | 1.45× | 1.29× | 0% |
| 2 | 1.53× | 1.24× | 0% |
| 3 | 1.54× | 1.39× | 0% |
| 4 | 1.52× | 1.94× | 0% |
| 5 | 1.57× | 1.29× | 1% |
| 6 | 1.52× | 1.43× | 3% |
| 7 | 1.50× | 1.42× | 1% |
| 8 | 1.51× | 1.53× | 1% |
| 9 | 1.54× | 1.60× | 6% |
| 10 | 1.54× | 1.51× | 90% |

### 6 threads

- per thread, slowest last (mean over 45 runs): block order 1.44 1.50 1.55 1.61 1.73 2.18; gasLimit desc 1.37 1.41 1.49 1.65 1.85 2.24

| small txs in flight | block order | gasLimit desc | share of desc small-tx time |
|---:|---:|---:|---:|
| 1 | 1.64× | 1.59× | 9% |
| 2 | 1.60× | 1.55× | 7% |
| 3 | 1.61× | 1.54× | 9% |
| 4 | 1.61× | 1.60× | 12% |
| 5 | 1.48× | 1.70× | 18% |
| 6 | 1.46× | 1.59× | 46% |

| start, tenth of the run | block order | gasLimit desc | share of desc small-tx time |
|---:|---:|---:|---:|
| 1 | 1.53× | 1.42× | 0% |
| 2 | 1.59× | 1.25× | 0% |
| 3 | 1.62× | 1.48× | 0% |
| 4 | 1.63× | 2.13× | 0% |
| 5 | 1.66× | 1.28× | 0% |
| 6 | 1.65× | 1.45× | 2% |
| 7 | 1.62× | 1.54× | 1% |
| 8 | 1.66× | 1.58× | 1% |
| 9 | 1.68× | 1.66× | 5% |
| 10 | 1.67× | 1.61× | 90% |

### 8 threads

- per thread, slowest last (mean over 45 runs): block order 1.54 1.61 1.68 1.75 1.83 1.90 2.08 2.67; gasLimit desc 1.45 1.51 1.59 1.73 1.90 2.05 2.21 2.60

| small txs in flight | block order | gasLimit desc | share of desc small-tx time |
|---:|---:|---:|---:|
| 1 | 1.84× | 1.76× | 7% |
| 2 | 1.81× | 1.70× | 6% |
| 3 | 1.79× | 1.69× | 6% |
| 4 | 1.74× | 1.70× | 6% |
| 5 | 1.80× | 1.73× | 7% |
| 6 | 2.05× | 1.80× | 11% |
| 7 | 1.92× | 1.91× | 19% |
| 8 | – | 1.82× | 37% |

| start, tenth of the run | block order | gasLimit desc | share of desc small-tx time |
|---:|---:|---:|---:|
| 1 | 1.66× | 1.40× | 0% |
| 2 | 1.78× | 1.41× | 0% |
| 3 | 1.81× | 1.87× | 0% |
| 4 | 1.91× | 1.54× | 0% |
| 5 | 1.93× | 1.50× | 0% |
| 6 | 1.82× | 1.69× | 3% |
| 7 | 1.81× | 1.70× | 1% |
| 8 | 1.89× | 1.90× | 1% |
| 9 | 1.83× | 1.84× | 6% |
| 10 | 1.86× | 1.81× | 89% |

