## Wall-clock check (revm, in memory, 12 threads available)

- input: data/exec-26588874.jsonl; evaluated blocks: 9 (32 mainnet block(s) merged into each), 66329 txs; contract code shared between txs, as revm and clients cache it
- EVM: one per thread, reused for every tx (--reuse-evm)
- txs claimed from the shared counter: 1 at a time
- re-execution matches the receipt: gas used 99.99% of txs, success flag 100.00%
- one thread, each tx alone (median of 5): 2541 Mgas/s; whole block in order: 2322 Mgas/s
- gas as a time proxy, Σ|time − gas·T/G| / T per block: 60.0%
- small txs (gasUsed ≤ 60000): 3% of the single-tx time; whole blocks on one thread take 1.30× (small) and 1.09× (rest) their single-tx time
- slower than their gas says (callee:selector, Σ excess share of block time, ns/gas vs window):
  - `0xBa08ef4193a12BE61A768fd96e625b541702828F:656a7675`: 0.16 blocks' worth, 12.3× the average ns/gas
  - `0xE37A2663Cc9c119BA41572C40fAb0bbb23a5402f:5de4c42e`: 0.16 blocks' worth, 10.2× the average ns/gas
  - `0x0000000071727De22E5E9d8BAf0edAc6f37da032:765e827f`: 0.12 blocks' worth, 1.7× the average ns/gas
  - `0x169332Ae7D143E4B5c6baEdb2FEF77BFBdDB4011:8cae1374`: 0.11 blocks' worth, 1.3× the average ns/gas
  - `0x3B4D794a66304F130a4Db8F2551B0070dfCf5ca7:23ff50e1`: 0.08 blocks' worth, 13.6× the average ns/gas
- first execution of each tx vs the median of the next 5 (cold vs warm caches): small 1.40×, rest 1.61×

### 4 threads

Lower bound from the measured single-tx times: 4.00x over one thread. M = (T − A) / (T − L) per block, averaged: T one thread, A this run, L the longest tx alone. Exec time: time spent executing txs, summed over threads, over their single-tx time. Idle: share of thread time not executing a tx (queue, barrier, and the uneven finish).

| order | Mgas/s | speedup vs 1 thread | vs block order | M | exec time: small txs | exec time: rest | idle | model on measured times: makespan/bound | model on gas: makespan/bound |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| block order — OLS (Reth, Geth, Besu) | 8683 | 3.74x | +0.0% | 0.754 | 1.44× | 1.16× | 0.2% | 1.008 | 1.004 |
| shuffled (control: block order without its locality) | 8272 | 3.56x | -4.7% | 0.740 | 1.69× | 1.19× | 2.0% | 1.041 | 1.005 |
| gasLimit > 4M first (Besu PR #11916) | 8705 | 3.75x | +0.3% | 0.754 | 1.47× | 1.16× | -0.4% | 1.008 | 1.001 |
| gasLimit desc (Ethrex, Nethermind) | 8675 | 3.74x | -0.1% | 0.753 | 1.64× | 1.17× | -1.0% | 1.000 | 1.000 |
| gasLimit desc, same contract kept apart | 8649 | 3.72x | -0.4% | 0.752 | 1.63× | 1.18× | -1.1% | 1.000 | 1.000 |
| gasLimit desc, heavy and light alternated | 8707 | 3.75x | +0.3% | 0.754 | 1.52× | 1.16× | -0.4% | 1.000 | 1.000 |
| balance-diff desc | 8682 | 3.74x | -0.0% | 0.754 | 1.62× | 1.17× | -1.1% | 1.000 | 1.000 |
| GARET prediction desc | 8698 | 3.75x | +0.2% | 0.754 | 1.61× | 1.17× | -1.2% | 1.000 | 1.000 |
| oracle gasUsed desc | 8715 | 3.75x | +0.4% | 0.755 | 1.62× | 1.16× | -0.8% | 1.000 | 1.000 |
| oracle measured time desc | 8705 | 3.75x | +0.3% | 0.754 | 1.60× | 1.17× | -1.0% | 1.000 | 1.000 |

### 5 threads

Lower bound from the measured single-tx times: 5.00x over one thread. M = (T − A) / (T − L) per block, averaged: T one thread, A this run, L the longest tx alone. Exec time: time spent executing txs, summed over threads, over their single-tx time. Idle: share of thread time not executing a tx (queue, barrier, and the uneven finish).

| order | Mgas/s | speedup vs 1 thread | vs block order | M | exec time: small txs | exec time: rest | idle | model on measured times: makespan/bound | model on gas: makespan/bound |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| block order — OLS (Reth, Geth, Besu) | 10756 | 4.63x | +0.0% | 0.807 | 1.47× | 1.17× | 0.3% | 1.015 | 1.006 |
| shuffled (control: block order without its locality) | 10291 | 4.43x | -4.3% | 0.797 | 1.65× | 1.17× | 4.5% | 1.058 | 1.008 |
| gasLimit > 4M first (Besu PR #11916) | 10752 | 4.63x | -0.0% | 0.806 | 1.49× | 1.17× | 0.1% | 1.014 | 1.002 |
| gasLimit desc (Ethrex, Nethermind) | 10726 | 4.62x | -0.3% | 0.806 | 1.74× | 1.18× | -1.2% | 1.000 | 1.000 |
| gasLimit desc, same contract kept apart | 10713 | 4.61x | -0.4% | 0.806 | 1.78× | 1.19× | -1.7% | 1.000 | 1.000 |
| gasLimit desc, heavy and light alternated | 10753 | 4.63x | -0.0% | 0.806 | 1.55× | 1.18× | -1.2% | 1.000 | 1.000 |
| balance-diff desc | 10618 | 4.57x | -1.3% | 0.803 | 1.76× | 1.19× | -0.9% | 1.000 | 1.000 |
| GARET prediction desc | 10656 | 4.59x | -0.9% | 0.804 | 1.76× | 1.20× | -1.9% | 1.000 | 1.000 |
| oracle gasUsed desc | 10714 | 4.61x | -0.4% | 0.806 | 1.77× | 1.18× | -1.3% | 1.000 | 1.000 |
| oracle measured time desc | 10773 | 4.64x | +0.2% | 0.807 | 1.76× | 1.18× | -1.4% | 1.000 | 1.000 |

### 6 threads

Lower bound from the measured single-tx times: 6.00x over one thread. M = (T − A) / (T − L) per block, averaged: T one thread, A this run, L the longest tx alone. Exec time: time spent executing txs, summed over threads, over their single-tx time. Idle: share of thread time not executing a tx (queue, barrier, and the uneven finish).

| order | Mgas/s | speedup vs 1 thread | vs block order | M | exec time: small txs | exec time: rest | idle | model on measured times: makespan/bound | model on gas: makespan/bound |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| block order — OLS (Reth, Geth, Besu) | 12568 | 5.41x | +0.0% | 0.838 | 1.51× | 1.19× | 1.3% | 1.027 | 1.009 |
| shuffled (control: block order without its locality) | 11976 | 5.16x | -4.7% | 0.829 | 1.70× | 1.19× | 5.4% | 1.078 | 1.013 |
| gasLimit > 4M first (Besu PR #11916) | 12562 | 5.41x | -0.0% | 0.838 | 1.51× | 1.19× | 1.6% | 1.020 | 1.003 |
| gasLimit desc (Ethrex, Nethermind) | 12824 | 5.52x | +2.0% | 0.842 | 1.90× | 1.18× | -0.9% | 1.000 | 1.000 |
| gasLimit desc, same contract kept apart | 12748 | 5.49x | +1.4% | 0.841 | 1.89× | 1.18× | -0.5% | 1.000 | 1.000 |
| gasLimit desc, heavy and light alternated | 12896 | 5.55x | +2.6% | 0.843 | 1.57× | 1.18× | -1.0% | 1.000 | 1.000 |
| balance-diff desc | 12839 | 5.53x | +2.2% | 0.843 | 1.90× | 1.18× | -1.0% | 1.000 | 1.000 |
| GARET prediction desc | 12815 | 5.52x | +2.0% | 0.842 | 1.89× | 1.18× | -1.0% | 1.000 | 1.000 |
| oracle gasUsed desc | 12623 | 5.44x | +0.4% | 0.839 | 2.03× | 1.19× | -0.5% | 1.000 | 1.000 |
| oracle measured time desc | 12729 | 5.48x | +1.3% | 0.841 | 1.93× | 1.20× | -1.6% | 1.000 | 1.000 |

### 7 threads

Lower bound from the measured single-tx times: 7.00x over one thread. M = (T − A) / (T − L) per block, averaged: T one thread, A this run, L the longest tx alone. Exec time: time spent executing txs, summed over threads, over their single-tx time. Idle: share of thread time not executing a tx (queue, barrier, and the uneven finish).

| order | Mgas/s | speedup vs 1 thread | vs block order | M | exec time: small txs | exec time: rest | idle | model on measured times: makespan/bound | model on gas: makespan/bound |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| block order — OLS (Reth, Geth, Besu) | 13434 | 5.78x | +0.0% | 0.851 | 1.66× | 1.30× | 1.4% | 1.040 | 1.014 |
| shuffled (control: block order without its locality) | 12849 | 5.53x | -4.4% | 0.843 | 1.82× | 1.28× | 6.6% | 1.099 | 1.018 |
| gasLimit > 4M first (Besu PR #11916) | 13637 | 5.87x | +1.5% | 0.853 | 1.67× | 1.29× | 0.3% | 1.027 | 1.004 |
| gasLimit desc (Ethrex, Nethermind) | 13514 | 5.82x | +0.6% | 0.852 | 2.47× | 1.30× | -1.2% | 1.000 | 1.000 |
| gasLimit desc, same contract kept apart | 13566 | 5.84x | +1.0% | 0.853 | 2.48× | 1.30× | -1.5% | 1.000 | 1.000 |
| gasLimit desc, heavy and light alternated | 13474 | 5.80x | +0.3% | 0.851 | 1.82× | 1.31× | -0.4% | 1.000 | 1.000 |
| balance-diff desc | 13502 | 5.81x | +0.5% | 0.852 | 2.54× | 1.33× | -3.9% | 1.000 | 1.000 |
| GARET prediction desc | 13566 | 5.84x | +1.0% | 0.853 | 2.47× | 1.31× | -2.2% | 1.001 | 1.000 |
| oracle gasUsed desc | 13574 | 5.84x | +1.0% | 0.853 | 2.54× | 1.30× | -2.0% | 1.000 | 1.000 |
| oracle measured time desc | 13599 | 5.86x | +1.2% | 0.853 | 2.57× | 1.30× | -1.9% | 1.000 | 1.000 |

### 8 threads

Lower bound from the measured single-tx times: 8.00x over one thread. M = (T − A) / (T − L) per block, averaged: T one thread, A this run, L the longest tx alone. Exec time: time spent executing txs, summed over threads, over their single-tx time. Idle: share of thread time not executing a tx (queue, barrier, and the uneven finish).

| order | Mgas/s | speedup vs 1 thread | vs block order | M | exec time: small txs | exec time: rest | idle | model on measured times: makespan/bound | model on gas: makespan/bound |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| block order — OLS (Reth, Geth, Besu) | 14243 | 6.13x | +0.0% | 0.861 | 1.85× | 1.44× | -1.7% | 1.053 | 1.019 |
| shuffled (control: block order without its locality) | 13470 | 5.80x | -5.4% | 0.851 | 2.01× | 1.41× | 5.5% | 1.121 | 1.024 |
| gasLimit > 4M first (Besu PR #11916) | 14440 | 6.22x | +1.4% | 0.863 | 1.82× | 1.41× | -1.0% | 1.033 | 1.006 |
| gasLimit desc (Ethrex, Nethermind) | 14355 | 6.18x | +0.8% | 0.862 | 3.01× | 1.41× | -2.8% | 1.000 | 1.000 |
| gasLimit desc, same contract kept apart | 14400 | 6.20x | +1.1% | 0.863 | 2.90× | 1.39× | -1.7% | 1.000 | 1.000 |
| gasLimit desc, heavy and light alternated | 14686 | 6.32x | +3.1% | 0.866 | 1.91× | 1.38× | -1.0% | 1.000 | 1.000 |
| balance-diff desc | 14331 | 6.17x | +0.6% | 0.862 | 3.06× | 1.38× | -0.7% | 1.000 | 1.000 |
| GARET prediction desc | 14405 | 6.20x | +1.1% | 0.863 | 2.99× | 1.39× | -1.9% | 1.003 | 1.000 |
| oracle gasUsed desc | 13988 | 6.02x | -1.8% | 0.858 | 3.15× | 1.45× | -3.0% | 1.000 | 1.000 |
| oracle measured time desc | 14309 | 6.16x | +0.5% | 0.862 | 3.09× | 1.41× | -2.9% | 1.000 | 1.000 |

## Small-tx slowdown in detail (--detail; block order vs gasLimit desc)

Slowdown: Σ time a small tx took in the run over Σ its single-tx time.

### 4 threads

- per thread, slowest last (mean over 45 runs): block order 1.42 1.44 1.46 1.48; gasLimit desc 1.59 1.61 1.62 1.64

| small txs in flight | block order | gasLimit desc | share of desc small-tx time |
|---:|---:|---:|---:|
| 1 | 1.43× | 1.55× | 11% |
| 2 | 1.47× | 1.46× | 11% |
| 3 | 1.54× | 1.52× | 14% |
| 4 | 1.55× | 1.68× | 64% |

| start, tenth of the run | block order | gasLimit desc | share of desc small-tx time |
|---:|---:|---:|---:|
| 1 | 1.43× | 1.46× | 0% |
| 2 | 1.43× | 1.38× | 0% |
| 3 | 1.46× | 1.54× | 0% |
| 4 | 1.45× | 1.94× | 0% |
| 5 | 1.45× | 1.28× | 1% |
| 6 | 1.45× | 1.38× | 2% |
| 7 | 1.46× | 1.59× | 0% |
| 8 | 1.42× | 1.63× | 1% |
| 9 | 1.45× | 1.56× | 5% |
| 10 | 1.45× | 1.63× | 91% |

### 5 threads

- per thread, slowest last (mean over 45 runs): block order 1.45 1.48 1.50 1.52 1.54; gasLimit desc 1.71 1.73 1.75 1.76 1.80

| small txs in flight | block order | gasLimit desc | share of desc small-tx time |
|---:|---:|---:|---:|
| 1 | 1.48× | 1.61× | 8% |
| 2 | 1.50× | 1.53× | 8% |
| 3 | 1.56× | 1.50× | 10% |
| 4 | 1.66× | 1.59× | 12% |
| 5 | 1.79× | 1.88× | 61% |

| start, tenth of the run | block order | gasLimit desc | share of desc small-tx time |
|---:|---:|---:|---:|
| 1 | 1.48× | 1.42× | 0% |
| 2 | 1.48× | 1.35× | 0% |
| 3 | 1.48× | 1.60× | 0% |
| 4 | 1.50× | 1.90× | 0% |
| 5 | 1.49× | 1.29× | 1% |
| 6 | 1.51× | 1.43× | 2% |
| 7 | 1.52× | 1.69× | 1% |
| 8 | 1.50× | 1.68× | 1% |
| 9 | 1.48× | 1.59× | 5% |
| 10 | 1.49× | 1.77× | 91% |

### 6 threads

- per thread, slowest last (mean over 45 runs): block order 1.47 1.50 1.51 1.53 1.55 1.60; gasLimit desc 1.83 1.86 1.88 1.90 1.92 1.99

| small txs in flight | block order | gasLimit desc | share of desc small-tx time |
|---:|---:|---:|---:|
| 1 | 1.49× | 1.60× | 7% |
| 2 | 1.52× | 1.54× | 6% |
| 3 | 1.60× | 1.56× | 7% |
| 4 | 1.68× | 1.52× | 9% |
| 5 | 1.71× | 1.68× | 11% |
| 6 | 2.40× | 2.15× | 61% |

| start, tenth of the run | block order | gasLimit desc | share of desc small-tx time |
|---:|---:|---:|---:|
| 1 | 1.51× | 1.46× | 0% |
| 2 | 1.49× | 1.41× | 0% |
| 3 | 1.52× | 1.52× | 0% |
| 4 | 1.53× | 2.05× | 0% |
| 5 | 1.53× | 1.34× | 1% |
| 6 | 1.51× | 1.41× | 2% |
| 7 | 1.53× | 1.64× | 0% |
| 8 | 1.53× | 1.68× | 0% |
| 9 | 1.50× | 1.63× | 6% |
| 10 | 1.55× | 1.93× | 90% |

### 7 threads

- per thread, slowest last (mean over 45 runs): block order 1.52 1.56 1.60 1.64 1.70 1.75 1.88; gasLimit desc 2.25 2.31 2.34 2.39 2.43 2.64 3.69

| small txs in flight | block order | gasLimit desc | share of desc small-tx time |
|---:|---:|---:|---:|
| 1 | 1.61× | 1.74× | 5% |
| 2 | 1.67× | 1.67× | 4% |
| 3 | 1.72× | 1.66× | 5% |
| 4 | 1.90× | 1.69× | 5% |
| 5 | 1.96× | 1.73× | 7% |
| 6 | 2.51× | 2.16× | 11% |
| 7 | 2.49× | 3.20× | 63% |

| start, tenth of the run | block order | gasLimit desc | share of desc small-tx time |
|---:|---:|---:|---:|
| 1 | 1.64× | 1.46× | 0% |
| 2 | 1.63× | 1.55× | 0% |
| 3 | 1.62× | 1.62× | 0% |
| 4 | 1.67× | 1.57× | 0% |
| 5 | 1.67× | 1.44× | 1% |
| 6 | 1.65× | 1.51× | 1% |
| 7 | 1.68× | 1.75× | 0% |
| 8 | 1.68× | 2.02× | 0% |
| 9 | 1.64× | 1.79× | 7% |
| 10 | 1.66× | 2.62× | 90% |

### 8 threads

- per thread, slowest last (mean over 45 runs): block order 1.55 1.63 1.67 1.72 1.77 1.84 1.93 2.15; gasLimit desc 2.51 2.59 2.64 2.69 2.76 2.95 3.95 4.60

| small txs in flight | block order | gasLimit desc | share of desc small-tx time |
|---:|---:|---:|---:|
| 1 | 1.73× | 1.82× | 5% |
| 2 | 1.75× | 1.80× | 4% |
| 3 | 1.84× | 1.75× | 4% |
| 4 | 2.04× | 1.77× | 4% |
| 5 | 2.31× | 1.85× | 4% |
| 6 | 2.24× | 1.91× | 6% |
| 7 | 1.89× | 2.57× | 10% |
| 8 | – | 4.00× | 64% |

| start, tenth of the run | block order | gasLimit desc | share of desc small-tx time |
|---:|---:|---:|---:|
| 1 | 1.75× | 1.86× | 0% |
| 2 | 1.72× | 1.49× | 0% |
| 3 | 1.72× | 1.85× | 0% |
| 4 | 1.80× | 1.39× | 0% |
| 5 | 1.83× | 1.53× | 0% |
| 6 | 1.75× | 1.67× | 1% |
| 7 | 1.74× | 1.79× | 0% |
| 8 | 1.81× | 2.18× | 0% |
| 9 | 1.75× | 1.90× | 7% |
| 10 | 1.79× | 3.12× | 90% |

