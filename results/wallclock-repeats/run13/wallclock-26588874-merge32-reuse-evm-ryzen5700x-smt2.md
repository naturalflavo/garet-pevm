## Wall-clock check (revm, in memory, 16 threads available)

- input: data/exec-26588874.jsonl; evaluated blocks: 9 (32 mainnet block(s) merged into each), 66329 txs; contract code shared between txs, as revm and clients cache it
- EVM: one per thread, reused for every tx (--reuse-evm)
- txs claimed from the shared counter: 1 at a time
- thread QoS: unchanged
- re-execution matches the receipt: gas used 99.99% of txs, success flag 100.00%
- one thread, each tx alone (median of 5): 1822 Mgas/s; whole block in order: 1715 Mgas/s
- gas as a time proxy, Σ|time − gas·T/G| / T per block: 58.8%
- small txs (gasUsed ≤ 60000): 3% of the single-tx time; whole blocks on one thread take 1.36× (small) and 1.06× (rest) their single-tx time
- slower than their gas says (callee:selector, Σ excess share of block time, ns/gas vs window):
  - `0x169332Ae7D143E4B5c6baEdb2FEF77BFBdDB4011:8cae1374`: 0.16 blocks' worth, 1.5× the average ns/gas
  - `0xE37A2663Cc9c119BA41572C40fAb0bbb23a5402f:5de4c42e`: 0.15 blocks' worth, 9.6× the average ns/gas
  - `0xBa08ef4193a12BE61A768fd96e625b541702828F:656a7675`: 0.15 blocks' worth, 11.4× the average ns/gas
  - `0x0dE8bf93dA2f7eecb3d9169422413A9bef4ef628:c2580804`: 0.12 blocks' worth, 1.2× the average ns/gas
  - `0x0000000071727De22E5E9d8BAf0edAc6f37da032:765e827f`: 0.11 blocks' worth, 1.7× the average ns/gas
- first execution of each tx vs the median of the next 5 (cold vs warm caches): small 1.35×, rest 1.52×

### 8 threads

Lower bound from the measured single-tx times: 8.00x over one thread. M = (T − A) / (T − L) per block, averaged: T one thread, A this run, L the longest tx alone. Exec time: time spent executing txs, summed over threads, over their single-tx time. Idle: share of thread time not executing a tx (queue, barrier, and the uneven finish).

| order | Mgas/s | speedup vs 1 thread | vs block order | M | exec time: small txs | exec time: rest | idle | model on measured times: makespan/bound | model on gas: makespan/bound |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| block order — OLS (Reth, Geth, Besu) | 11217 | 6.54x | +0.0% | 0.871 | 1.63× | 1.23× | 4.2% | 1.055 | 1.019 |
| shuffled (control: block order without its locality) | 10690 | 6.23x | -4.7% | 0.864 | 1.75× | 1.23× | 8.6% | 1.116 | 1.024 |
| gasLimit > 4M first (Besu PR #11916) | 11356 | 6.62x | +1.2% | 0.873 | 1.66× | 1.24× | 2.6% | 1.032 | 1.006 |
| gasLimit desc (Ethrex, Nethermind) | 11636 | 6.78x | +3.7% | 0.877 | 1.68× | 1.24× | -0.2% | 1.000 | 1.000 |
| gasLimit desc, same contract kept apart | 11697 | 6.82x | +4.3% | 0.878 | 1.69× | 1.24× | -0.2% | 1.000 | 1.000 |
| gasLimit desc, heavy and light alternated | 11696 | 6.82x | +4.3% | 0.878 | 1.66× | 1.24× | -0.4% | 1.000 | 1.000 |
| balance-diff desc | 11686 | 6.81x | +4.2% | 0.878 | 1.64× | 1.24× | -0.3% | 1.000 | 1.000 |
| GARET prediction desc | 11608 | 6.77x | +3.5% | 0.877 | 1.68× | 1.25× | -0.3% | 1.001 | 1.000 |
| oracle gasUsed desc | 11659 | 6.80x | +3.9% | 0.878 | 1.65× | 1.24× | 0.0% | 1.000 | 1.000 |
| oracle measured time desc | 11662 | 6.80x | +4.0% | 0.878 | 1.70× | 1.23× | 0.2% | 1.000 | 1.000 |

### 12 threads

Lower bound from the measured single-tx times: 12.00x over one thread. M = (T − A) / (T − L) per block, averaged: T one thread, A this run, L the longest tx alone. Exec time: time spent executing txs, summed over threads, over their single-tx time. Idle: share of thread time not executing a tx (queue, barrier, and the uneven finish).

| order | Mgas/s | speedup vs 1 thread | vs block order | M | exec time: small txs | exec time: rest | idle | model on measured times: makespan/bound | model on gas: makespan/bound |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| block order — OLS (Reth, Geth, Besu) | 13549 | 7.90x | +0.0% | 0.898 | 2.02× | 1.49× | 6.8% | 1.112 | 1.039 |
| shuffled (control: block order without its locality) | 12800 | 7.46x | -5.5% | 0.891 | 2.14× | 1.48× | 12.0% | 1.201 | 1.048 |
| gasLimit > 4M first (Besu PR #11916) | 14062 | 8.20x | +3.8% | 0.903 | 2.03× | 1.48× | 3.6% | 1.059 | 1.012 |
| gasLimit desc (Ethrex, Nethermind) | 14584 | 8.50x | +7.6% | 0.908 | 2.13× | 1.49× | -0.5% | 1.000 | 1.000 |
| gasLimit desc, same contract kept apart | 14531 | 8.47x | +7.2% | 0.907 | 2.14× | 1.49× | -0.6% | 1.000 | 1.000 |
| gasLimit desc, heavy and light alternated | 14579 | 8.50x | +7.6% | 0.908 | 2.00× | 1.49× | -0.4% | 1.000 | 1.000 |
| balance-diff desc | 14395 | 8.39x | +6.2% | 0.906 | 2.11× | 1.50× | 0.2% | 1.000 | 1.000 |
| GARET prediction desc | 14381 | 8.38x | +6.1% | 0.906 | 2.11× | 1.50× | 0.2% | 1.008 | 1.000 |
| oracle gasUsed desc | 14454 | 8.43x | +6.7% | 0.907 | 2.10× | 1.49× | 0.0% | 1.000 | 1.000 |
| oracle measured time desc | 14431 | 8.41x | +6.5% | 0.907 | 2.12× | 1.50× | 0.0% | 1.000 | 1.000 |

### 16 threads

Lower bound from the measured single-tx times: 16.00x over one thread. M = (T − A) / (T − L) per block, averaged: T one thread, A this run, L the longest tx alone. Exec time: time spent executing txs, summed over threads, over their single-tx time. Idle: share of thread time not executing a tx (queue, barrier, and the uneven finish).

| order | Mgas/s | speedup vs 1 thread | vs block order | M | exec time: small txs | exec time: rest | idle | model on measured times: makespan/bound | model on gas: makespan/bound |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| block order — OLS (Reth, Geth, Besu) | 15398 | 8.98x | +0.0% | 0.914 | 2.30× | 1.69× | 9.7% | 1.181 | 1.062 |
| shuffled (control: block order without its locality) | 14535 | 8.47x | -5.6% | 0.907 | 2.44× | 1.68× | 14.9% | 1.284 | 1.073 |
| gasLimit > 4M first (Besu PR #11916) | 16138 | 9.41x | +4.8% | 0.920 | 2.34× | 1.69× | 5.4% | 1.089 | 1.019 |
| gasLimit desc (Ethrex, Nethermind) | 16701 | 9.74x | +8.5% | 0.923 | 2.56× | 1.69× | 1.5% | 1.019 | 1.000 |
| gasLimit desc, same contract kept apart | 16637 | 9.70x | +8.0% | 0.923 | 2.55× | 1.72× | 0.4% | 1.000 | 1.000 |
| gasLimit desc, heavy and light alternated | 16594 | 9.67x | +7.8% | 0.923 | 2.31× | 1.70× | 2.0% | 1.020 | 1.000 |
| balance-diff desc | 16633 | 9.70x | +8.0% | 0.923 | 2.52× | 1.71× | 1.2% | 1.009 | 1.000 |
| GARET prediction desc | 16825 | 9.81x | +9.3% | 0.924 | 2.52× | 1.70× | 0.5% | 1.021 | 1.000 |
| oracle gasUsed desc | 16628 | 9.69x | +8.0% | 0.923 | 2.55× | 1.71× | 1.2% | 1.008 | 1.000 |
| oracle measured time desc | 16715 | 9.74x | +8.6% | 0.923 | 2.57× | 1.71× | 0.4% | 1.000 | 1.000 |

## Small-tx slowdown in detail (--detail; block order vs gasLimit desc)

Slowdown: Σ time a small tx took in the run over Σ its single-tx time.

### 8 threads

- per thread, slowest last (mean over 45 runs): block order 1.47 1.52 1.57 1.61 1.66 1.72 1.80 1.88; gasLimit desc 1.42 1.46 1.52 1.55 1.78 1.85 1.97 2.04

| small txs in flight | block order | gasLimit desc | share of desc small-tx time |
|---:|---:|---:|---:|
| 1 | 1.65× | 1.61× | 7% |
| 2 | 1.63× | 1.56× | 6% |
| 3 | 1.62× | 1.55× | 6% |
| 4 | 1.63× | 1.56× | 6% |
| 5 | 1.64× | 1.59× | 7% |
| 6 | 1.57× | 1.65× | 10% |
| 7 | 1.33× | 1.77× | 17% |
| 8 | – | 1.68× | 40% |

| start, tenth of the run | block order | gasLimit desc | share of desc small-tx time |
|---:|---:|---:|---:|
| 1 | 1.58× | 1.31× | 0% |
| 2 | 1.65× | 1.37× | 0% |
| 3 | 1.62× | 1.60× | 0% |
| 4 | 1.65× | 1.46× | 0% |
| 5 | 1.63× | 1.39× | 0% |
| 6 | 1.64× | 1.54× | 3% |
| 7 | 1.68× | 1.53× | 1% |
| 8 | 1.64× | 1.61× | 1% |
| 9 | 1.64× | 1.63× | 6% |
| 10 | 1.65× | 1.67× | 89% |

### 12 threads

- per thread, slowest last (mean over 45 runs): block order 1.76 1.86 1.92 1.96 1.99 2.02 2.06 2.09 2.12 2.15 2.18 2.25; gasLimit desc 1.68 1.78 2.04 2.10 2.17 2.21 2.23 2.25 2.27 2.29 2.32 2.43

| small txs in flight | block order | gasLimit desc | share of desc small-tx time |
|---:|---:|---:|---:|
| 1 | 2.01× | 1.94× | 6% |
| 2 | 2.02× | 1.85× | 4% |
| 3 | 1.99× | 1.91× | 4% |
| 4 | 2.01× | 1.89× | 4% |
| 5 | 1.99× | 1.90× | 4% |
| 6 | 2.05× | 1.93× | 4% |
| 7 | 2.03× | 1.93× | 5% |
| 8 | 1.82× | 1.93× | 5% |
| 9 | 1.54× | 2.07× | 5% |
| 10 | 1.58× | 2.15× | 9% |
| 11 | – | 2.31× | 17% |
| 12 | – | 2.26× | 32% |

| start, tenth of the run | block order | gasLimit desc | share of desc small-tx time |
|---:|---:|---:|---:|
| 1 | 1.97× | 1.73× | 0% |
| 2 | 2.00× | 1.78× | 0% |
| 3 | 1.98× | 1.80× | 0% |
| 4 | 2.04× | 1.55× | 0% |
| 5 | 2.01× | 1.89× | 0% |
| 6 | 2.03× | 1.78× | 2% |
| 7 | 2.03× | 1.96× | 1% |
| 8 | 2.00× | 2.02× | 1% |
| 9 | 2.02× | 1.97× | 8% |
| 10 | 2.05× | 2.14× | 88% |

### 16 threads

- per thread, slowest last (mean over 45 runs): block order 2.09 2.15 2.18 2.20 2.22 2.24 2.26 2.27 2.28 2.30 2.31 2.33 2.36 2.41 2.50 3.09; gasLimit desc 2.19 2.35 2.41 2.44 2.46 2.48 2.49 2.51 2.53 2.55 2.56 2.58 2.61 2.76 3.15 4.27

| small txs in flight | block order | gasLimit desc | share of desc small-tx time |
|---:|---:|---:|---:|
| 1 | 2.31× | 2.53× | 6% |
| 2 | 2.32× | 2.32× | 4% |
| 3 | 2.28× | 2.20× | 3% |
| 4 | 2.28× | 2.27× | 3% |
| 5 | 2.33× | 2.16× | 4% |
| 6 | 2.19× | 2.14× | 3% |
| 7 | 2.22× | 2.19× | 3% |
| 8 | 2.07× | 2.21× | 3% |
| 9 | 2.02× | 2.24× | 3% |
| 10 | 1.74× | 2.22× | 3% |
| 11 | 1.94× | 2.18× | 3% |
| 12 | 1.55× | 2.32× | 4% |
| 13 | 1.98× | 2.52× | 6% |
| 14 | – | 2.68× | 13% |
| 15 | – | 2.79× | 21% |
| 16 | – | 2.97× | 17% |

| start, tenth of the run | block order | gasLimit desc | share of desc small-tx time |
|---:|---:|---:|---:|
| 1 | 2.17× | 1.92× | 0% |
| 2 | 2.28× | 1.96× | 0% |
| 3 | 2.26× | 3.42× | 0% |
| 4 | 2.37× | 1.84× | 0% |
| 5 | 2.32× | 2.18× | 1% |
| 6 | 2.43× | 2.61× | 2% |
| 7 | 2.29× | 2.14× | 1% |
| 8 | 2.32× | 2.38× | 3% |
| 9 | 2.32× | 2.47× | 20% |
| 10 | 2.43× | 2.57× | 73% |

