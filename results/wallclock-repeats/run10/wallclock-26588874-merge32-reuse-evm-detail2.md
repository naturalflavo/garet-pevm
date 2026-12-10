## Wall-clock check (revm, in memory, 12 threads available)

- input: data/exec-26588874.jsonl; evaluated blocks: 9 (32 mainnet block(s) merged into each), 66329 txs; contract code shared between txs, as revm and clients cache it
- EVM: one per thread, reused for every tx (--reuse-evm)
- txs claimed from the shared counter: 1 at a time
- re-execution matches the receipt: gas used 99.99% of txs, success flag 100.00%
- one thread, each tx alone (median of 5): 2519 Mgas/s; whole block in order: 2319 Mgas/s
- gas as a time proxy, Σ|time − gas·T/G| / T per block: 59.9%
- small txs (gasUsed ≤ 60000): 3% of the single-tx time; whole blocks on one thread take 1.30× (small) and 1.09× (rest) their single-tx time
- slower than their gas says (callee:selector, Σ excess share of block time, ns/gas vs window):
  - `0xE37A2663Cc9c119BA41572C40fAb0bbb23a5402f:5de4c42e`: 0.16 blocks' worth, 10.2× the average ns/gas
  - `0xBa08ef4193a12BE61A768fd96e625b541702828F:656a7675`: 0.16 blocks' worth, 12.2× the average ns/gas
  - `0x0000000071727De22E5E9d8BAf0edAc6f37da032:765e827f`: 0.12 blocks' worth, 1.7× the average ns/gas
  - `0x169332Ae7D143E4B5c6baEdb2FEF77BFBdDB4011:8cae1374`: 0.11 blocks' worth, 1.3× the average ns/gas
  - `0x3B4D794a66304F130a4Db8F2551B0070dfCf5ca7:23ff50e1`: 0.08 blocks' worth, 13.5× the average ns/gas
- first execution of each tx vs the median of the next 5 (cold vs warm caches): small 1.37×, rest 1.59×

### 4 threads

Lower bound from the measured single-tx times: 4.00x over one thread. M = (T − A) / (T − L) per block, averaged: T one thread, A this run, L the longest tx alone. Exec time: time spent executing txs, summed over threads, over their single-tx time. Idle: share of thread time not executing a tx (queue, barrier, and the uneven finish).

| order | Mgas/s | speedup vs 1 thread | vs block order | M | exec time: small txs | exec time: rest | idle | model on measured times: makespan/bound | model on gas: makespan/bound |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| block order — OLS (Reth, Geth, Besu) | 8748 | 3.77x | +0.0% | 0.756 | 1.42× | 1.14× | 0.4% | 1.007 | 1.004 |
| shuffled (control: block order without its locality) | 8428 | 3.63x | -3.7% | 0.746 | 1.64× | 1.14× | 3.1% | 1.041 | 1.005 |
| gasLimit > 4M first (Besu PR #11916) | 8755 | 3.77x | +0.1% | 0.756 | 1.43× | 1.14× | 0.3% | 1.008 | 1.001 |
| gasLimit desc (Ethrex, Nethermind) | 8778 | 3.78x | +0.3% | 0.757 | 1.59× | 1.14× | -0.2% | 1.000 | 1.000 |
| gasLimit desc, same contract kept apart | 8757 | 3.78x | +0.1% | 0.756 | 1.59× | 1.14× | -0.1% | 1.000 | 1.000 |
| gasLimit desc, heavy and light alternated | 8781 | 3.79x | +0.4% | 0.757 | 1.53× | 1.14× | -0.4% | 1.000 | 1.000 |
| balance-diff desc | 8754 | 3.77x | +0.1% | 0.756 | 1.58× | 1.14× | -0.4% | 1.000 | 1.000 |
| GARET prediction desc | 8758 | 3.78x | +0.1% | 0.756 | 1.58× | 1.14× | -0.3% | 1.000 | 1.000 |
| oracle gasUsed desc | 8753 | 3.77x | +0.1% | 0.756 | 1.59× | 1.15× | -0.6% | 1.000 | 1.000 |
| oracle measured time desc | 8754 | 3.77x | +0.1% | 0.756 | 1.58× | 1.14× | -0.4% | 1.000 | 1.000 |

### 5 threads

Lower bound from the measured single-tx times: 5.00x over one thread. M = (T − A) / (T − L) per block, averaged: T one thread, A this run, L the longest tx alone. Exec time: time spent executing txs, summed over threads, over their single-tx time. Idle: share of thread time not executing a tx (queue, barrier, and the uneven finish).

| order | Mgas/s | speedup vs 1 thread | vs block order | M | exec time: small txs | exec time: rest | idle | model on measured times: makespan/bound | model on gas: makespan/bound |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| block order — OLS (Reth, Geth, Besu) | 10783 | 4.65x | +0.0% | 0.807 | 1.45× | 1.15× | 0.4% | 1.014 | 1.006 |
| shuffled (control: block order without its locality) | 10318 | 4.45x | -4.3% | 0.797 | 1.66× | 1.16× | 3.4% | 1.058 | 1.008 |
| gasLimit > 4M first (Besu PR #11916) | 10784 | 4.65x | +0.0% | 0.807 | 1.47× | 1.16× | 0.2% | 1.014 | 1.002 |
| gasLimit desc (Ethrex, Nethermind) | 10837 | 4.67x | +0.5% | 0.808 | 1.70× | 1.15× | -0.4% | 1.000 | 1.000 |
| gasLimit desc, same contract kept apart | 10829 | 4.67x | +0.4% | 0.808 | 1.71× | 1.15× | -0.2% | 1.000 | 1.000 |
| gasLimit desc, heavy and light alternated | 10898 | 4.70x | +1.1% | 0.810 | 1.51× | 1.15× | -0.4% | 1.000 | 1.000 |
| balance-diff desc | 10816 | 4.66x | +0.3% | 0.808 | 1.71× | 1.16× | -0.9% | 1.000 | 1.000 |
| GARET prediction desc | 10798 | 4.66x | +0.1% | 0.808 | 1.70× | 1.16× | -0.5% | 1.000 | 1.000 |
| oracle gasUsed desc | 10809 | 4.66x | +0.2% | 0.808 | 1.71× | 1.16× | -1.2% | 1.000 | 1.000 |
| oracle measured time desc | 10835 | 4.67x | +0.5% | 0.808 | 1.71× | 1.15× | -0.4% | 1.000 | 1.000 |

### 6 threads

Lower bound from the measured single-tx times: 6.00x over one thread. M = (T − A) / (T − L) per block, averaged: T one thread, A this run, L the longest tx alone. Exec time: time spent executing txs, summed over threads, over their single-tx time. Idle: share of thread time not executing a tx (queue, barrier, and the uneven finish).

| order | Mgas/s | speedup vs 1 thread | vs block order | M | exec time: small txs | exec time: rest | idle | model on measured times: makespan/bound | model on gas: makespan/bound |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| block order — OLS (Reth, Geth, Besu) | 12780 | 5.51x | +0.0% | 0.842 | 1.47× | 1.16× | 1.6% | 1.026 | 1.009 |
| shuffled (control: block order without its locality) | 12171 | 5.25x | -4.8% | 0.833 | 1.64× | 1.16× | 5.8% | 1.077 | 1.013 |
| gasLimit > 4M first (Besu PR #11916) | 12791 | 5.51x | +0.1% | 0.842 | 1.51× | 1.17× | -0.1% | 1.020 | 1.003 |
| gasLimit desc (Ethrex, Nethermind) | 12870 | 5.55x | +0.7% | 0.843 | 1.85× | 1.17× | -1.3% | 1.000 | 1.000 |
| gasLimit desc, same contract kept apart | 12873 | 5.55x | +0.7% | 0.843 | 1.87× | 1.16× | -0.6% | 1.000 | 1.000 |
| gasLimit desc, heavy and light alternated | 12966 | 5.59x | +1.5% | 0.845 | 1.56× | 1.16× | -0.8% | 1.000 | 1.000 |
| balance-diff desc | 12855 | 5.54x | +0.6% | 0.843 | 1.87× | 1.17× | -1.0% | 1.000 | 1.000 |
| GARET prediction desc | 12837 | 5.53x | +0.4% | 0.843 | 1.85× | 1.17× | -0.9% | 1.000 | 1.000 |
| oracle gasUsed desc | 12817 | 5.53x | +0.3% | 0.842 | 1.90× | 1.18× | -1.6% | 1.000 | 1.000 |
| oracle measured time desc | 12900 | 5.56x | +0.9% | 0.844 | 1.86× | 1.16× | -0.6% | 1.000 | 1.000 |

### 7 threads

Lower bound from the measured single-tx times: 7.00x over one thread. M = (T − A) / (T − L) per block, averaged: T one thread, A this run, L the longest tx alone. Exec time: time spent executing txs, summed over threads, over their single-tx time. Idle: share of thread time not executing a tx (queue, barrier, and the uneven finish).

| order | Mgas/s | speedup vs 1 thread | vs block order | M | exec time: small txs | exec time: rest | idle | model on measured times: makespan/bound | model on gas: makespan/bound |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| block order — OLS (Reth, Geth, Besu) | 13553 | 5.84x | +0.0% | 0.852 | 1.62× | 1.26× | 2.6% | 1.039 | 1.014 |
| shuffled (control: block order without its locality) | 12939 | 5.58x | -4.5% | 0.844 | 1.79× | 1.25× | 7.1% | 1.099 | 1.018 |
| gasLimit > 4M first (Besu PR #11916) | 13644 | 5.88x | +0.7% | 0.854 | 1.65× | 1.27× | 0.8% | 1.026 | 1.004 |
| gasLimit desc (Ethrex, Nethermind) | 13646 | 5.88x | +0.7% | 0.854 | 2.45× | 1.29× | -2.1% | 1.000 | 1.000 |
| gasLimit desc, same contract kept apart | 13738 | 5.92x | +1.4% | 0.855 | 2.45× | 1.27× | -1.3% | 1.000 | 1.000 |
| gasLimit desc, heavy and light alternated | 13926 | 6.00x | +2.8% | 0.857 | 1.72× | 1.27× | -1.6% | 1.000 | 1.000 |
| balance-diff desc | 13637 | 5.88x | +0.6% | 0.854 | 2.54× | 1.28× | -1.5% | 1.000 | 1.000 |
| GARET prediction desc | 13631 | 5.88x | +0.6% | 0.854 | 2.44× | 1.29× | -2.5% | 1.001 | 1.000 |
| oracle gasUsed desc | 13598 | 5.86x | +0.3% | 0.853 | 2.59× | 1.30× | -3.3% | 1.000 | 1.000 |
| oracle measured time desc | 13585 | 5.86x | +0.2% | 0.853 | 2.54× | 1.29× | -1.8% | 1.000 | 1.000 |

### 8 threads

Lower bound from the measured single-tx times: 8.00x over one thread. M = (T − A) / (T − L) per block, averaged: T one thread, A this run, L the longest tx alone. Exec time: time spent executing txs, summed over threads, over their single-tx time. Idle: share of thread time not executing a tx (queue, barrier, and the uneven finish).

| order | Mgas/s | speedup vs 1 thread | vs block order | M | exec time: small txs | exec time: rest | idle | model on measured times: makespan/bound | model on gas: makespan/bound |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| block order — OLS (Reth, Geth, Besu) | 14366 | 6.19x | +0.0% | 0.862 | 1.75× | 1.37× | 1.9% | 1.052 | 1.019 |
| shuffled (control: block order without its locality) | 13661 | 5.89x | -4.9% | 0.854 | 1.98× | 1.37× | 6.1% | 1.121 | 1.024 |
| gasLimit > 4M first (Besu PR #11916) | 14595 | 6.29x | +1.6% | 0.865 | 1.78× | 1.35× | 1.6% | 1.033 | 1.006 |
| gasLimit desc (Ethrex, Nethermind) | 14547 | 6.27x | +1.3% | 0.865 | 2.91× | 1.36× | -1.6% | 1.000 | 1.000 |
| gasLimit desc, same contract kept apart | 14519 | 6.26x | +1.1% | 0.864 | 2.85× | 1.36× | -1.0% | 1.000 | 1.000 |
| gasLimit desc, heavy and light alternated | 14830 | 6.39x | +3.2% | 0.868 | 1.87× | 1.36× | -1.1% | 1.000 | 1.000 |
| balance-diff desc | 14427 | 6.22x | +0.4% | 0.863 | 3.02× | 1.36× | -1.0% | 1.000 | 1.000 |
| GARET prediction desc | 14474 | 6.24x | +0.7% | 0.864 | 2.86× | 1.36× | -0.5% | 1.003 | 1.000 |
| oracle gasUsed desc | 14430 | 6.22x | +0.4% | 0.863 | 3.01× | 1.36× | -0.7% | 1.000 | 1.000 |
| oracle measured time desc | 14362 | 6.19x | -0.0% | 0.862 | 2.97× | 1.37× | -0.7% | 1.000 | 1.000 |

## Small-tx slowdown in detail (--detail; block order vs gasLimit desc)

Slowdown: Σ time a small tx took in the run over Σ its single-tx time.

### 4 threads

- per thread, slowest last (mean over 45 runs): block order 1.42 1.44 1.47 1.58; gasLimit desc 1.60 1.63 1.65 1.68

| small txs in flight | block order | gasLimit desc | share of desc small-tx time |
|---:|---:|---:|---:|
| 1 | 1.44× | 1.57× | 11% |
| 2 | 1.60× | 1.51× | 12% |
| 3 | 1.54× | 1.55× | 14% |
| 4 | 1.52× | 1.70× | 64% |

| start, tenth of the run | block order | gasLimit desc | share of desc small-tx time |
|---:|---:|---:|---:|
| 1 | 1.44× | 1.41× | 0% |
| 2 | 1.45× | 1.29× | 0% |
| 3 | 1.47× | 1.50× | 0% |
| 4 | 1.46× | 1.89× | 0% |
| 5 | 1.45× | 1.27× | 1% |
| 6 | 1.45× | 1.39× | 2% |
| 7 | 1.46× | 1.51× | 1% |
| 8 | 1.68× | 1.68× | 1% |
| 9 | 1.45× | 1.58× | 5% |
| 10 | 1.45× | 1.65× | 91% |

### 5 threads

- per thread, slowest last (mean over 45 runs): block order 1.44 1.46 1.49 1.51 1.59; gasLimit desc 1.70 1.72 1.74 1.76 1.80

| small txs in flight | block order | gasLimit desc | share of desc small-tx time |
|---:|---:|---:|---:|
| 1 | 1.48× | 1.59× | 8% |
| 2 | 1.51× | 1.51× | 8% |
| 3 | 1.53× | 1.49× | 10% |
| 4 | 1.67× | 1.60× | 13% |
| 5 | 1.71× | 1.88× | 61% |

| start, tenth of the run | block order | gasLimit desc | share of desc small-tx time |
|---:|---:|---:|---:|
| 1 | 1.51× | 1.40× | 0% |
| 2 | 1.46× | 1.35× | 0% |
| 3 | 1.48× | 1.52× | 0% |
| 4 | 1.48× | 1.82× | 0% |
| 5 | 1.47× | 1.23× | 1% |
| 6 | 1.57× | 1.42× | 2% |
| 7 | 1.54× | 1.61× | 0% |
| 8 | 1.48× | 1.65× | 1% |
| 9 | 1.47× | 1.60× | 5% |
| 10 | 1.47× | 1.76× | 91% |

### 6 threads

- per thread, slowest last (mean over 45 runs): block order 1.47 1.50 1.52 1.55 1.58 1.69; gasLimit desc 1.82 1.85 1.87 1.90 1.93 2.01

| small txs in flight | block order | gasLimit desc | share of desc small-tx time |
|---:|---:|---:|---:|
| 1 | 1.52× | 1.61× | 7% |
| 2 | 1.55× | 1.53× | 6% |
| 3 | 1.59× | 1.54× | 7% |
| 4 | 1.73× | 1.53× | 9% |
| 5 | 1.50× | 1.68× | 11% |
| 6 | 2.35× | 2.14× | 61% |

| start, tenth of the run | block order | gasLimit desc | share of desc small-tx time |
|---:|---:|---:|---:|
| 1 | 1.59× | 1.61× | 0% |
| 2 | 1.52× | 1.33× | 0% |
| 3 | 1.55× | 1.52× | 0% |
| 4 | 1.59× | 1.91× | 0% |
| 5 | 1.51× | 1.29× | 1% |
| 6 | 1.53× | 1.42× | 2% |
| 7 | 1.56× | 1.64× | 0% |
| 8 | 1.53× | 1.68× | 0% |
| 9 | 1.50× | 1.67× | 6% |
| 10 | 1.52× | 1.92× | 90% |

### 7 threads

- per thread, slowest last (mean over 45 runs): block order 1.51 1.55 1.58 1.63 1.69 1.75 2.01; gasLimit desc 2.20 2.26 2.30 2.33 2.38 2.49 3.75

| small txs in flight | block order | gasLimit desc | share of desc small-tx time |
|---:|---:|---:|---:|
| 1 | 1.63× | 1.70× | 5% |
| 2 | 1.66× | 1.64× | 4% |
| 3 | 1.71× | 1.62× | 5% |
| 4 | 1.89× | 1.68× | 5% |
| 5 | 1.93× | 1.67× | 7% |
| 6 | 2.07× | 2.15× | 11% |
| 7 | 3.68× | 3.12× | 62% |

| start, tenth of the run | block order | gasLimit desc | share of desc small-tx time |
|---:|---:|---:|---:|
| 1 | 1.73× | 1.44× | 0% |
| 2 | 1.64× | 1.37× | 0% |
| 3 | 1.63× | 1.53× | 0% |
| 4 | 1.71× | 1.49× | 0% |
| 5 | 1.66× | 1.43× | 1% |
| 6 | 1.66× | 1.50× | 1% |
| 7 | 1.65× | 1.81× | 0% |
| 8 | 1.66× | 1.86× | 0% |
| 9 | 1.60× | 1.76× | 7% |
| 10 | 1.63× | 2.56× | 90% |

### 8 threads

- per thread, slowest last (mean over 45 runs): block order 1.55 1.61 1.65 1.70 1.77 1.85 1.98 2.36; gasLimit desc 2.49 2.55 2.59 2.65 2.72 2.95 3.93 4.47

| small txs in flight | block order | gasLimit desc | share of desc small-tx time |
|---:|---:|---:|---:|
| 1 | 1.75× | 1.81× | 5% |
| 2 | 1.76× | 1.78× | 3% |
| 3 | 1.85× | 1.78× | 4% |
| 4 | 1.92× | 1.74× | 4% |
| 5 | 2.03× | 1.79× | 5% |
| 6 | 2.13× | 1.90× | 6% |
| 7 | 2.89× | 2.72× | 11% |
| 8 | 1.87× | 3.92× | 62% |

| start, tenth of the run | block order | gasLimit desc | share of desc small-tx time |
|---:|---:|---:|---:|
| 1 | 1.76× | 1.85× | 0% |
| 2 | 1.74× | 1.52× | 0% |
| 3 | 1.73× | 1.60× | 0% |
| 4 | 1.75× | 1.53× | 0% |
| 5 | 1.77× | 1.43× | 1% |
| 6 | 1.74× | 1.60× | 1% |
| 7 | 1.80× | 1.81× | 0% |
| 8 | 1.78× | 2.14× | 0% |
| 9 | 1.94× | 1.91× | 7% |
| 10 | 1.78× | 3.07× | 90% |

