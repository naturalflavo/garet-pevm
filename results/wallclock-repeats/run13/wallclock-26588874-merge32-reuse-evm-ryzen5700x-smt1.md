## Wall-clock check (revm, in memory, 16 threads available)

- input: data/exec-26588874.jsonl; evaluated blocks: 9 (32 mainnet block(s) merged into each), 66329 txs; contract code shared between txs, as revm and clients cache it
- EVM: one per thread, reused for every tx (--reuse-evm)
- txs claimed from the shared counter: 1 at a time
- thread QoS: unchanged
- re-execution matches the receipt: gas used 99.99% of txs, success flag 100.00%
- one thread, each tx alone (median of 5): 1798 Mgas/s; whole block in order: 1711 Mgas/s
- gas as a time proxy, Σ|time − gas·T/G| / T per block: 58.9%
- small txs (gasUsed ≤ 60000): 3% of the single-tx time; whole blocks on one thread take 1.34× (small) and 1.04× (rest) their single-tx time
- slower than their gas says (callee:selector, Σ excess share of block time, ns/gas vs window):
  - `0xBa08ef4193a12BE61A768fd96e625b541702828F:656a7675`: 0.15 blocks' worth, 11.4× the average ns/gas
  - `0xE37A2663Cc9c119BA41572C40fAb0bbb23a5402f:5de4c42e`: 0.15 blocks' worth, 9.5× the average ns/gas
  - `0x169332Ae7D143E4B5c6baEdb2FEF77BFBdDB4011:8cae1374`: 0.15 blocks' worth, 1.4× the average ns/gas
  - `0x0dE8bf93dA2f7eecb3d9169422413A9bef4ef628:c2580804`: 0.12 blocks' worth, 1.2× the average ns/gas
  - `0x0000000071727De22E5E9d8BAf0edAc6f37da032:765e827f`: 0.12 blocks' worth, 1.7× the average ns/gas
- first execution of each tx vs the median of the next 5 (cold vs warm caches): small 1.35×, rest 1.52×

### 8 threads

Lower bound from the measured single-tx times: 8.00x over one thread. M = (T − A) / (T − L) per block, averaged: T one thread, A this run, L the longest tx alone. Exec time: time spent executing txs, summed over threads, over their single-tx time. Idle: share of thread time not executing a tx (queue, barrier, and the uneven finish).

| order | Mgas/s | speedup vs 1 thread | vs block order | M | exec time: small txs | exec time: rest | idle | model on measured times: makespan/bound | model on gas: makespan/bound |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| block order — OLS (Reth, Geth, Besu) | 11110 | 6.49x | +0.0% | 0.871 | 1.64× | 1.23× | 3.7% | 1.056 | 1.019 |
| shuffled (control: block order without its locality) | 10500 | 6.14x | -5.5% | 0.862 | 1.77× | 1.24× | 8.6% | 1.117 | 1.024 |
| gasLimit > 4M first (Besu PR #11916) | 11185 | 6.54x | +0.7% | 0.872 | 1.67× | 1.24× | 2.6% | 1.031 | 1.006 |
| gasLimit desc (Ethrex, Nethermind) | 11445 | 6.69x | +3.0% | 0.876 | 1.68× | 1.24× | 0.2% | 1.000 | 1.000 |
| gasLimit desc, same contract kept apart | 11503 | 6.72x | +3.5% | 0.876 | 1.69× | 1.24× | -0.3% | 1.000 | 1.000 |
| gasLimit desc, heavy and light alternated | 11535 | 6.74x | +3.8% | 0.877 | 1.66× | 1.24× | -0.5% | 1.000 | 1.000 |
| balance-diff desc | 11470 | 6.70x | +3.2% | 0.876 | 1.63× | 1.24× | 0.1% | 1.000 | 1.000 |
| GARET prediction desc | 11473 | 6.71x | +3.3% | 0.876 | 1.64× | 1.24× | 0.1% | 1.001 | 1.000 |
| oracle gasUsed desc | 11535 | 6.74x | +3.8% | 0.877 | 1.63× | 1.23× | 0.1% | 1.000 | 1.000 |
| oracle measured time desc | 11602 | 6.78x | +4.4% | 0.878 | 1.65× | 1.23× | -0.2% | 1.000 | 1.000 |

### 12 threads

Lower bound from the measured single-tx times: 12.00x over one thread. M = (T − A) / (T − L) per block, averaged: T one thread, A this run, L the longest tx alone. Exec time: time spent executing txs, summed over threads, over their single-tx time. Idle: share of thread time not executing a tx (queue, barrier, and the uneven finish).

| order | Mgas/s | speedup vs 1 thread | vs block order | M | exec time: small txs | exec time: rest | idle | model on measured times: makespan/bound | model on gas: makespan/bound |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| block order — OLS (Reth, Geth, Besu) | 13270 | 7.76x | +0.0% | 0.896 | 2.02× | 1.49× | 7.5% | 1.113 | 1.039 |
| shuffled (control: block order without its locality) | 12538 | 7.33x | -5.5% | 0.889 | 2.15× | 1.48× | 12.7% | 1.202 | 1.048 |
| gasLimit > 4M first (Besu PR #11916) | 13790 | 8.06x | +3.9% | 0.901 | 2.04× | 1.49× | 4.0% | 1.058 | 1.012 |
| gasLimit desc (Ethrex, Nethermind) | 14285 | 8.35x | +7.6% | 0.906 | 2.11× | 1.49× | 0.1% | 1.000 | 1.000 |
| gasLimit desc, same contract kept apart | 14253 | 8.33x | +7.4% | 0.906 | 2.13× | 1.49× | 0.0% | 1.000 | 1.000 |
| gasLimit desc, heavy and light alternated | 14271 | 8.34x | +7.5% | 0.906 | 2.00× | 1.49× | 0.3% | 1.000 | 1.000 |
| balance-diff desc | 14284 | 8.35x | +7.6% | 0.906 | 2.09× | 1.49× | -0.0% | 1.000 | 1.000 |
| GARET prediction desc | 14170 | 8.28x | +6.8% | 0.905 | 2.09× | 1.50× | 0.6% | 1.008 | 1.000 |
| oracle gasUsed desc | 14269 | 8.34x | +7.5% | 0.906 | 2.10× | 1.51× | -1.0% | 1.000 | 1.000 |
| oracle measured time desc | 14268 | 8.34x | +7.5% | 0.906 | 2.13× | 1.50× | -0.2% | 1.000 | 1.000 |

### 16 threads

Lower bound from the measured single-tx times: 16.00x over one thread. M = (T − A) / (T − L) per block, averaged: T one thread, A this run, L the longest tx alone. Exec time: time spent executing txs, summed over threads, over their single-tx time. Idle: share of thread time not executing a tx (queue, barrier, and the uneven finish).

| order | Mgas/s | speedup vs 1 thread | vs block order | M | exec time: small txs | exec time: rest | idle | model on measured times: makespan/bound | model on gas: makespan/bound |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| block order — OLS (Reth, Geth, Besu) | 15130 | 8.84x | +0.0% | 0.912 | 2.35× | 1.69× | 10.1% | 1.182 | 1.062 |
| shuffled (control: block order without its locality) | 14274 | 8.34x | -5.7% | 0.906 | 2.44× | 1.68× | 15.3% | 1.285 | 1.073 |
| gasLimit > 4M first (Besu PR #11916) | 15799 | 9.23x | +4.4% | 0.918 | 2.38× | 1.70× | 5.8% | 1.088 | 1.019 |
| gasLimit desc (Ethrex, Nethermind) | 16342 | 9.55x | +8.0% | 0.922 | 2.54× | 1.70× | 1.8% | 1.020 | 1.000 |
| gasLimit desc, same contract kept apart | 16559 | 9.68x | +9.4% | 0.923 | 2.53× | 1.71× | 0.4% | 1.000 | 1.000 |
| gasLimit desc, heavy and light alternated | 16404 | 9.59x | +8.4% | 0.922 | 2.31× | 1.72× | 1.2% | 1.021 | 1.000 |
| balance-diff desc | 16368 | 9.57x | +8.2% | 0.922 | 2.55× | 1.72× | 0.7% | 1.009 | 1.000 |
| GARET prediction desc | 16269 | 9.51x | +7.5% | 0.921 | 2.51× | 1.71× | 1.9% | 1.022 | 1.000 |
| oracle gasUsed desc | 16456 | 9.62x | +8.8% | 0.922 | 2.55× | 1.70× | 1.2% | 1.008 | 1.000 |
| oracle measured time desc | 16507 | 9.65x | +9.1% | 0.923 | 2.55× | 1.71× | 0.3% | 1.000 | 1.000 |

## Small-tx slowdown in detail (--detail; block order vs gasLimit desc)

Slowdown: Σ time a small tx took in the run over Σ its single-tx time.

### 8 threads

- per thread, slowest last (mean over 45 runs): block order 1.50 1.55 1.61 1.65 1.69 1.76 1.82 1.93; gasLimit desc 1.44 1.49 1.55 1.61 1.78 1.85 1.98 2.05

| small txs in flight | block order | gasLimit desc | share of desc small-tx time |
|---:|---:|---:|---:|
| 1 | 1.68× | 1.60× | 7% |
| 2 | 1.66× | 1.60× | 6% |
| 3 | 1.66× | 1.57× | 6% |
| 4 | 1.70× | 1.59× | 6% |
| 5 | 1.72× | 1.62× | 7% |
| 6 | 1.56× | 1.67× | 10% |
| 7 | 1.45× | 1.79× | 18% |
| 8 | – | 1.72× | 40% |

| start, tenth of the run | block order | gasLimit desc | share of desc small-tx time |
|---:|---:|---:|---:|
| 1 | 1.63× | 1.33× | 0% |
| 2 | 1.67× | 1.30× | 0% |
| 3 | 1.66× | 1.36× | 0% |
| 4 | 1.62× | 1.56× | 0% |
| 5 | 1.70× | 1.38× | 0% |
| 6 | 1.67× | 1.47× | 2% |
| 7 | 1.74× | 1.51× | 1% |
| 8 | 1.71× | 1.65× | 1% |
| 9 | 1.70× | 1.69× | 6% |
| 10 | 1.62× | 1.70× | 89% |

### 12 threads

- per thread, slowest last (mean over 45 runs): block order 1.76 1.87 1.93 1.97 2.01 2.05 2.08 2.11 2.13 2.16 2.21 2.26; gasLimit desc 1.73 1.84 2.04 2.10 2.16 2.20 2.22 2.25 2.27 2.30 2.34 2.43

| small txs in flight | block order | gasLimit desc | share of desc small-tx time |
|---:|---:|---:|---:|
| 1 | 2.03× | 1.95× | 6% |
| 2 | 2.02× | 1.89× | 4% |
| 3 | 2.00× | 1.89× | 4% |
| 4 | 2.05× | 1.88× | 4% |
| 5 | 2.00× | 1.90× | 4% |
| 6 | 2.04× | 1.87× | 4% |
| 7 | 2.08× | 1.91× | 4% |
| 8 | 1.99× | 1.96× | 5% |
| 9 | 1.96× | 2.03× | 5% |
| 10 | – | 2.12× | 9% |
| 11 | – | 2.34× | 17% |
| 12 | – | 2.31× | 33% |

| start, tenth of the run | block order | gasLimit desc | share of desc small-tx time |
|---:|---:|---:|---:|
| 1 | 1.96× | 1.78× | 0% |
| 2 | 2.01× | 1.76× | 0% |
| 3 | 2.02× | 1.70× | 0% |
| 4 | 2.02× | 1.53× | 0% |
| 5 | 2.06× | 2.08× | 0% |
| 6 | 2.05× | 1.77× | 2% |
| 7 | 2.05× | 1.92× | 1% |
| 8 | 2.05× | 2.09× | 1% |
| 9 | 2.05× | 2.01× | 7% |
| 10 | 1.99× | 2.15× | 88% |

### 16 threads

- per thread, slowest last (mean over 45 runs): block order 2.10 2.16 2.19 2.21 2.23 2.25 2.27 2.29 2.31 2.33 2.35 2.38 2.43 2.61 2.78 4.25; gasLimit desc 2.23 2.33 2.37 2.40 2.44 2.46 2.47 2.49 2.51 2.53 2.56 2.57 2.64 2.73 2.89 4.63

| small txs in flight | block order | gasLimit desc | share of desc small-tx time |
|---:|---:|---:|---:|
| 1 | 2.39× | 2.27× | 5% |
| 2 | 2.40× | 2.32× | 4% |
| 3 | 2.45× | 2.14× | 3% |
| 4 | 2.36× | 2.12× | 3% |
| 5 | 2.41× | 2.16× | 4% |
| 6 | 2.36× | 2.09× | 3% |
| 7 | 2.39× | 2.21× | 3% |
| 8 | 2.21× | 2.29× | 3% |
| 9 | 2.51× | 2.18× | 3% |
| 10 | 2.09× | 2.39× | 3% |
| 11 | 2.14× | 2.25× | 3% |
| 12 | 2.53× | 2.24× | 4% |
| 13 | 2.31× | 2.45× | 7% |
| 14 | – | 2.66× | 13% |
| 15 | – | 2.73× | 24% |
| 16 | – | 3.17× | 13% |

| start, tenth of the run | block order | gasLimit desc | share of desc small-tx time |
|---:|---:|---:|---:|
| 1 | 2.22× | 1.84× | 0% |
| 2 | 2.35× | 1.95× | 0% |
| 3 | 2.40× | 1.74× | 0% |
| 4 | 2.46× | 1.78× | 0% |
| 5 | 2.34× | 2.08× | 1% |
| 6 | 2.47× | 2.34× | 2% |
| 7 | 2.56× | 2.18× | 1% |
| 8 | 2.35× | 2.37× | 3% |
| 9 | 2.52× | 2.36× | 21% |
| 10 | 2.44× | 2.58× | 72% |

