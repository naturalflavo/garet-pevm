## Wall-clock check (revm, in memory, 8 threads available)

- input: data/exec-26588874.jsonl; evaluated blocks: 9 (32 mainnet block(s) merged into each), 66329 txs; contract code shared between txs, as revm and clients cache it
- EVM: one per thread, reused for every tx (--reuse-evm)
- txs claimed from the shared counter: 1 at a time
- thread QoS: unchanged
- re-execution matches the receipt: gas used 99.99% of txs, success flag 100.00%
- one thread, each tx alone (median of 5): 1756 Mgas/s; whole block in order: 1633 Mgas/s
- gas as a time proxy, Σ|time − gas·T/G| / T per block: 58.5%
- small txs (gasUsed ≤ 60000): 3% of the single-tx time; whole blocks on one thread take 1.40× (small) and 1.07× (rest) their single-tx time
- slower than their gas says (callee:selector, Σ excess share of block time, ns/gas vs window):
  - `0xE37A2663Cc9c119BA41572C40fAb0bbb23a5402f:5de4c42e`: 0.15 blocks' worth, 9.6× the average ns/gas
  - `0xBa08ef4193a12BE61A768fd96e625b541702828F:656a7675`: 0.15 blocks' worth, 11.2× the average ns/gas
  - `0x169332Ae7D143E4B5c6baEdb2FEF77BFBdDB4011:8cae1374`: 0.14 blocks' worth, 1.4× the average ns/gas
  - `0x0dE8bf93dA2f7eecb3d9169422413A9bef4ef628:c2580804`: 0.12 blocks' worth, 1.2× the average ns/gas
  - `0x0000000071727De22E5E9d8BAf0edAc6f37da032:765e827f`: 0.11 blocks' worth, 1.7× the average ns/gas
- first execution of each tx vs the median of the next 5 (cold vs warm caches): small 1.39×, rest 1.52×

### 4 threads

Lower bound from the measured single-tx times: 4.00x over one thread. M = (T − A) / (T − L) per block, averaged: T one thread, A this run, L the longest tx alone. Exec time: time spent executing txs, summed over threads, over their single-tx time. Idle: share of thread time not executing a tx (queue, barrier, and the uneven finish).

| order | Mgas/s | speedup vs 1 thread | vs block order | M | exec time: small txs | exec time: rest | idle | model on measured times: makespan/bound | model on gas: makespan/bound |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| block order — OLS (Reth, Geth, Besu) | 6085 | 3.73x | +0.0% | 0.753 | 1.50× | 1.14× | 0.7% | 1.009 | 1.004 |
| shuffled (control: block order without its locality) | 5985 | 3.67x | -1.6% | 0.748 | 1.64× | 1.12× | 3.1% | 1.038 | 1.005 |
| gasLimit > 4M first (Besu PR #11916) | 6148 | 3.77x | +1.0% | 0.755 | 1.51× | 1.12× | 0.6% | 1.007 | 1.001 |
| gasLimit desc (Ethrex, Nethermind) | 6132 | 3.76x | +0.8% | 0.755 | 1.50× | 1.13× | 0.1% | 1.000 | 1.000 |
| gasLimit desc, same contract kept apart | 6146 | 3.76x | +1.0% | 0.755 | 1.52× | 1.13× | -0.1% | 1.000 | 1.000 |
| gasLimit desc, heavy and light alternated | 6126 | 3.75x | +0.7% | 0.754 | 1.58× | 1.14× | -0.2% | 1.000 | 1.000 |
| balance-diff desc | 6140 | 3.76x | +0.9% | 0.755 | 1.45× | 1.14× | -0.3% | 1.000 | 1.000 |
| GARET prediction desc | 6190 | 3.79x | +1.7% | 0.757 | 1.45× | 1.13× | -0.5% | 1.000 | 1.000 |
| oracle gasUsed desc | 6088 | 3.73x | +0.0% | 0.753 | 1.44× | 1.14× | 0.7% | 1.000 | 1.000 |
| oracle measured time desc | 6130 | 3.75x | +0.7% | 0.755 | 1.48× | 1.13× | 0.3% | 1.000 | 1.000 |

### 6 threads

Lower bound from the measured single-tx times: 6.00x over one thread. M = (T − A) / (T − L) per block, averaged: T one thread, A this run, L the longest tx alone. Exec time: time spent executing txs, summed over threads, over their single-tx time. Idle: share of thread time not executing a tx (queue, barrier, and the uneven finish).

| order | Mgas/s | speedup vs 1 thread | vs block order | M | exec time: small txs | exec time: rest | idle | model on measured times: makespan/bound | model on gas: makespan/bound |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| block order — OLS (Reth, Geth, Besu) | 8407 | 5.15x | +0.0% | 0.829 | 1.63× | 1.22× | 2.0% | 1.027 | 1.009 |
| shuffled (control: block order without its locality) | 8073 | 4.94x | -4.0% | 0.820 | 1.79× | 1.21× | 5.8% | 1.075 | 1.013 |
| gasLimit > 4M first (Besu PR #11916) | 8521 | 5.22x | +1.4% | 0.832 | 1.65× | 1.21× | 1.2% | 1.019 | 1.003 |
| gasLimit desc (Ethrex, Nethermind) | 8582 | 5.26x | +2.1% | 0.833 | 1.65× | 1.22× | -0.3% | 1.000 | 1.000 |
| gasLimit desc, same contract kept apart | 8642 | 5.29x | +2.8% | 0.834 | 1.64× | 1.21× | -0.4% | 1.000 | 1.000 |
| gasLimit desc, heavy and light alternated | 8531 | 5.23x | +1.5% | 0.832 | 1.66× | 1.22× | 0.3% | 1.000 | 1.000 |
| balance-diff desc | 8648 | 5.30x | +2.9% | 0.834 | 1.59× | 1.21× | -0.3% | 1.000 | 1.000 |
| GARET prediction desc | 8736 | 5.35x | +3.9% | 0.836 | 1.59× | 1.20× | -0.5% | 1.000 | 1.000 |
| oracle gasUsed desc | 8675 | 5.31x | +3.2% | 0.835 | 1.57× | 1.21× | -0.5% | 1.000 | 1.000 |
| oracle measured time desc | 8561 | 5.24x | +1.8% | 0.833 | 1.62× | 1.22× | 0.0% | 1.000 | 1.000 |

### 8 threads

Lower bound from the measured single-tx times: 8.00x over one thread. M = (T − A) / (T − L) per block, averaged: T one thread, A this run, L the longest tx alone. Exec time: time spent executing txs, summed over threads, over their single-tx time. Idle: share of thread time not executing a tx (queue, barrier, and the uneven finish).

| order | Mgas/s | speedup vs 1 thread | vs block order | M | exec time: small txs | exec time: rest | idle | model on measured times: makespan/bound | model on gas: makespan/bound |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| block order — OLS (Reth, Geth, Besu) | 9764 | 5.98x | +0.0% | 0.856 | 1.88× | 1.38× | 3.4% | 1.054 | 1.019 |
| shuffled (control: block order without its locality) | 9228 | 5.65x | -5.5% | 0.846 | 2.04× | 1.38× | 8.2% | 1.117 | 1.024 |
| gasLimit > 4M first (Besu PR #11916) | 9936 | 6.09x | +1.8% | 0.859 | 1.88× | 1.37× | 1.9% | 1.032 | 1.006 |
| gasLimit desc (Ethrex, Nethermind) | 10162 | 6.22x | +4.1% | 0.863 | 1.88× | 1.37× | -0.1% | 1.000 | 1.000 |
| gasLimit desc, same contract kept apart | 10149 | 6.22x | +3.9% | 0.863 | 1.89× | 1.37× | -0.0% | 1.000 | 1.000 |
| gasLimit desc, heavy and light alternated | 10163 | 6.23x | +4.1% | 0.863 | 1.90× | 1.37× | -0.3% | 1.000 | 1.000 |
| balance-diff desc | 10233 | 6.27x | +4.8% | 0.864 | 1.82× | 1.37× | -0.5% | 1.000 | 1.000 |
| GARET prediction desc | 10156 | 6.22x | +4.0% | 0.863 | 1.84× | 1.37× | -0.1% | 1.001 | 1.000 |
| oracle gasUsed desc | 10197 | 6.25x | +4.4% | 0.864 | 1.84× | 1.37× | -0.2% | 1.000 | 1.000 |
| oracle measured time desc | 10190 | 6.24x | +4.4% | 0.864 | 1.86× | 1.38× | -0.8% | 1.000 | 1.000 |

## Small-tx slowdown in detail (--detail; block order vs gasLimit desc)

Slowdown: Σ time a small tx took in the run over Σ its single-tx time.

### 4 threads

- per thread, slowest last (mean over 45 runs): block order 1.42 1.50 1.59 1.86; gasLimit desc 1.38 1.43 1.59 1.93

| small txs in flight | block order | gasLimit desc | share of desc small-tx time |
|---:|---:|---:|---:|
| 1 | 1.57× | 1.54× | 12% |
| 2 | 1.56× | 1.52× | 13% |
| 3 | 1.54× | 1.59× | 20% |
| 4 | 1.40× | 1.53× | 55% |

| start, tenth of the run | block order | gasLimit desc | share of desc small-tx time |
|---:|---:|---:|---:|
| 1 | 1.49× | 1.36× | 0% |
| 2 | 1.58× | 1.26× | 0% |
| 3 | 1.58× | 1.59× | 0% |
| 4 | 1.57× | 1.85× | 0% |
| 5 | 1.56× | 1.27× | 1% |
| 6 | 1.58× | 1.36× | 2% |
| 7 | 1.59× | 1.49× | 1% |
| 8 | 1.60× | 1.64× | 1% |
| 9 | 1.58× | 1.62× | 6% |
| 10 | 1.53× | 1.54× | 90% |

### 6 threads

- per thread, slowest last (mean over 45 runs): block order 1.47 1.53 1.60 1.67 1.78 2.21; gasLimit desc 1.41 1.46 1.54 1.68 1.89 2.28

| small txs in flight | block order | gasLimit desc | share of desc small-tx time |
|---:|---:|---:|---:|
| 1 | 1.67× | 1.66× | 9% |
| 2 | 1.66× | 1.59× | 7% |
| 3 | 1.67× | 1.56× | 9% |
| 4 | 1.67× | 1.63× | 12% |
| 5 | 1.56× | 1.75× | 18% |
| 6 | 1.52× | 1.64× | 45% |

| start, tenth of the run | block order | gasLimit desc | share of desc small-tx time |
|---:|---:|---:|---:|
| 1 | 1.57× | 1.56× | 0% |
| 2 | 1.67× | 1.31× | 0% |
| 3 | 1.68× | 1.58× | 0% |
| 4 | 1.65× | 2.06× | 0% |
| 5 | 1.68× | 1.42× | 1% |
| 6 | 1.66× | 1.48× | 2% |
| 7 | 1.69× | 1.62× | 1% |
| 8 | 1.69× | 1.76× | 1% |
| 9 | 1.72× | 1.70× | 6% |
| 10 | 1.72× | 1.65× | 90% |

### 8 threads

- per thread, slowest last (mean over 45 runs): block order 1.55 1.64 1.71 1.79 1.86 1.95 2.09 2.70; gasLimit desc 1.49 1.56 1.63 1.81 1.96 2.09 2.22 2.68

| small txs in flight | block order | gasLimit desc | share of desc small-tx time |
|---:|---:|---:|---:|
| 1 | 1.86× | 1.79× | 7% |
| 2 | 1.84× | 1.75× | 6% |
| 3 | 1.87× | 1.72× | 6% |
| 4 | 1.81× | 1.77× | 6% |
| 5 | 1.72× | 1.82× | 8% |
| 6 | 1.67× | 1.90× | 11% |
| 7 | 1.52× | 1.96× | 18% |
| 8 | – | 1.86× | 38% |

| start, tenth of the run | block order | gasLimit desc | share of desc small-tx time |
|---:|---:|---:|---:|
| 1 | 1.76× | 1.40× | 0% |
| 2 | 1.81× | 1.60× | 0% |
| 3 | 1.84× | 1.68× | 0% |
| 4 | 1.89× | 1.62× | 0% |
| 5 | 1.87× | 1.55× | 0% |
| 6 | 1.85× | 1.59× | 2% |
| 7 | 1.87× | 1.73× | 1% |
| 8 | 1.89× | 1.86× | 1% |
| 9 | 1.89× | 1.86× | 6% |
| 10 | 1.90× | 1.86× | 90% |

