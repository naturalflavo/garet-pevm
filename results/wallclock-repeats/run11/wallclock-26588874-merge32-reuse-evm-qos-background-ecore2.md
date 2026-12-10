## Wall-clock check (revm, in memory, 12 threads available)

- input: data/exec-26588874.jsonl; evaluated blocks: 9 (32 mainnet block(s) merged into each), 66329 txs; contract code shared between txs, as revm and clients cache it
- EVM: one per thread, reused for every tx (--reuse-evm)
- txs claimed from the shared counter: 1 at a time
- thread QoS: background (efficiency cores)
- re-execution matches the receipt: gas used 99.99% of txs, success flag 100.00%
- one thread, each tx alone (median of 5): 543 Mgas/s; whole block in order: 499 Mgas/s
- gas as a time proxy, Σ|time − gas·T/G| / T per block: 73.8%
- small txs (gasUsed ≤ 60000): 3% of the single-tx time; whole blocks on one thread take 1.45× (small) and 1.09× (rest) their single-tx time
- slower than their gas says (callee:selector, Σ excess share of block time, ns/gas vs window):
  - `0xBa08ef4193a12BE61A768fd96e625b541702828F:656a7675`: 0.19 blocks' worth, 16.8× the average ns/gas
  - `0xE37A2663Cc9c119BA41572C40fAb0bbb23a5402f:5de4c42e`: 0.18 blocks' worth, 12.3× the average ns/gas
  - `0x0000000071727De22E5E9d8BAf0edAc6f37da032:765e827f`: 0.12 blocks' worth, 1.8× the average ns/gas
  - `0x169332Ae7D143E4B5c6baEdb2FEF77BFBdDB4011:8cae1374`: 0.11 blocks' worth, 1.5× the average ns/gas
  - `0x7529ABff0F8665A4E7FcD532d0f528090435D10E:765e827f`: 0.10 blocks' worth, 2.5× the average ns/gas
- first execution of each tx vs the median of the next 5 (cold vs warm caches): small 1.67×, rest 1.88×

### 4 threads

Lower bound from the measured single-tx times: 4.00x over one thread. M = (T − A) / (T − L) per block, averaged: T one thread, A this run, L the longest tx alone. Exec time: time spent executing txs, summed over threads, over their single-tx time. Idle: share of thread time not executing a tx (queue, barrier, and the uneven finish).

| order | Mgas/s | speedup vs 1 thread | vs block order | M | exec time: small txs | exec time: rest | idle | model on measured times: makespan/bound | model on gas: makespan/bound |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| block order — OLS (Reth, Geth, Besu) | 1653 | 3.31x | +0.0% | 0.720 | 1.53× | 1.24× | 5.0% | 1.017 | 1.004 |
| shuffled (control: block order without its locality) | 1563 | 3.13x | -5.4% | 0.699 | 1.73× | 1.30× | 5.6% | 1.048 | 1.005 |
| gasLimit > 4M first (Besu PR #11916) | 1609 | 3.22x | -2.6% | 0.713 | 1.60× | 1.29× | 3.9% | 1.010 | 1.001 |
| gasLimit desc (Ethrex, Nethermind) | 1634 | 3.27x | -1.1% | 0.717 | 1.70× | 1.28× | 2.3% | 1.000 | 1.000 |
| gasLimit desc, same contract kept apart | 1563 | 3.13x | -5.4% | 0.698 | 1.70× | 1.34× | 2.8% | 1.000 | 1.000 |
| gasLimit desc, heavy and light alternated | 1671 | 3.35x | +1.1% | 0.713 | 1.64× | 1.27× | 1.0% | 1.000 | 1.000 |
| balance-diff desc | 1721 | 3.45x | +4.1% | 0.725 | 1.54× | 1.23× | 1.7% | 1.000 | 1.000 |
| GARET prediction desc | 1624 | 3.25x | -1.7% | 0.709 | 1.80× | 1.30× | 1.6% | 1.000 | 1.000 |
| oracle gasUsed desc | 1624 | 3.25x | -1.7% | 0.706 | 1.64× | 1.33× | -0.5% | 1.000 | 1.000 |
| oracle measured time desc | 1715 | 3.43x | +3.8% | 0.732 | 1.57× | 1.24× | 1.6% | 1.000 | 1.000 |

### 5 threads

Lower bound from the measured single-tx times: 5.00x over one thread. M = (T − A) / (T − L) per block, averaged: T one thread, A this run, L the longest tx alone. Exec time: time spent executing txs, summed over threads, over their single-tx time. Idle: share of thread time not executing a tx (queue, barrier, and the uneven finish).

| order | Mgas/s | speedup vs 1 thread | vs block order | M | exec time: small txs | exec time: rest | idle | model on measured times: makespan/bound | model on gas: makespan/bound |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| block order — OLS (Reth, Geth, Besu) | 1901 | 3.81x | +0.0% | 0.745 | 1.82× | 1.46× | -3.2% | 1.032 | 1.006 |
| shuffled (control: block order without its locality) | 1726 | 3.46x | -9.2% | 0.716 | 1.91× | 1.46× | 6.3% | 1.072 | 1.008 |
| gasLimit > 4M first (Besu PR #11916) | 1758 | 3.52x | -7.5% | 0.719 | 1.83× | 1.50× | 2.4% | 1.016 | 1.002 |
| gasLimit desc (Ethrex, Nethermind) | 1917 | 3.84x | +0.9% | 0.749 | 1.95× | 1.47× | -5.2% | 1.000 | 1.000 |
| gasLimit desc, same contract kept apart | 1834 | 3.67x | -3.5% | 0.731 | 1.96× | 1.56× | -6.0% | 1.000 | 1.000 |
| gasLimit desc, heavy and light alternated | 1818 | 3.64x | -4.4% | 0.732 | 1.91× | 1.49× | -0.9% | 1.000 | 1.000 |
| balance-diff desc | 1744 | 3.49x | -8.3% | 0.720 | 1.89× | 1.54× | 0.3% | 1.000 | 1.000 |
| GARET prediction desc | 1721 | 3.45x | -9.5% | 0.712 | 2.06× | 1.57× | -0.2% | 1.000 | 1.000 |
| oracle gasUsed desc | 1791 | 3.59x | -5.8% | 0.729 | 1.86× | 1.48× | 1.8% | 1.000 | 1.000 |
| oracle measured time desc | 1647 | 3.30x | -13.3% | 0.701 | 1.97× | 1.53× | 6.2% | 1.000 | 1.000 |

### 6 threads

Lower bound from the measured single-tx times: 6.00x over one thread. M = (T − A) / (T − L) per block, averaged: T one thread, A this run, L the longest tx alone. Exec time: time spent executing txs, summed over threads, over their single-tx time. Idle: share of thread time not executing a tx (queue, barrier, and the uneven finish).

| order | Mgas/s | speedup vs 1 thread | vs block order | M | exec time: small txs | exec time: rest | idle | model on measured times: makespan/bound | model on gas: makespan/bound |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| block order — OLS (Reth, Geth, Besu) | 1705 | 3.41x | +0.0% | 0.698 | 2.11× | 1.73× | 8.8% | 1.049 | 1.009 |
| shuffled (control: block order without its locality) | 1803 | 3.61x | +5.8% | 0.723 | 2.29× | 1.74× | 3.0% | 1.097 | 1.013 |
| gasLimit > 4M first (Besu PR #11916) | 1898 | 3.80x | +11.4% | 0.747 | 1.98× | 1.63× | 4.3% | 1.022 | 1.003 |
| gasLimit desc (Ethrex, Nethermind) | 1910 | 3.83x | +12.1% | 0.742 | 2.28× | 1.75× | -3.6% | 1.000 | 1.000 |
| gasLimit desc, same contract kept apart | 1775 | 3.56x | +4.2% | 0.712 | 2.05× | 1.78× | 2.7% | 1.000 | 1.000 |
| gasLimit desc, heavy and light alternated | 1770 | 3.54x | +3.8% | 0.717 | 2.21× | 1.74× | 4.9% | 1.000 | 1.000 |
| balance-diff desc | 1834 | 3.67x | +7.6% | 0.718 | 2.21× | 1.68× | 4.5% | 1.000 | 1.000 |
| GARET prediction desc | 1795 | 3.59x | +5.3% | 0.733 | 2.20× | 1.72× | 4.5% | 1.001 | 1.000 |
| oracle gasUsed desc | 1873 | 3.75x | +9.8% | 0.727 | 2.09× | 1.65× | 4.6% | 1.000 | 1.000 |
| oracle measured time desc | 1806 | 3.62x | +5.9% | 0.722 | 2.14× | 1.67× | 6.6% | 1.000 | 1.000 |

## Small-tx slowdown in detail (--detail; block order vs gasLimit desc)

Slowdown: Σ time a small tx took in the run over Σ its single-tx time.

### 4 threads

- per thread, slowest last (mean over 45 runs): block order 1.37 1.54 1.68 2.06; gasLimit desc 1.55 1.63 1.73 1.88

| small txs in flight | block order | gasLimit desc | share of desc small-tx time |
|---:|---:|---:|---:|
| 1 | 1.55× | 1.52× | 11% |
| 2 | 1.60× | 1.42× | 12% |
| 3 | 1.58× | 1.50× | 16% |
| 4 | 1.04× | 1.70× | 61% |

| start, tenth of the run | block order | gasLimit desc | share of desc small-tx time |
|---:|---:|---:|---:|
| 1 | 1.52× | 0.79× | 0% |
| 2 | 1.60× | 1.30× | 0% |
| 3 | 1.59× | 1.54× | 0% |
| 4 | 1.44× | 1.33× | 0% |
| 5 | 1.48× | 1.20× | 1% |
| 6 | 1.32× | 1.41× | 2% |
| 7 | 1.51× | 1.35× | 1% |
| 8 | 1.59× | 1.00× | 1% |
| 9 | 1.95× | 1.56× | 5% |
| 10 | 1.62× | 1.63× | 90% |

### 5 threads

- per thread, slowest last (mean over 45 runs): block order 1.64 1.80 1.97 2.15 2.42; gasLimit desc 1.80 1.92 2.01 2.12 2.30

| small txs in flight | block order | gasLimit desc | share of desc small-tx time |
|---:|---:|---:|---:|
| 1 | 1.79× | 1.94× | 11% |
| 2 | 1.81× | 1.68× | 9% |
| 3 | 1.94× | 1.64× | 11% |
| 4 | 1.71× | 1.72× | 15% |
| 5 | 1.59× | 1.96× | 55% |

| start, tenth of the run | block order | gasLimit desc | share of desc small-tx time |
|---:|---:|---:|---:|
| 1 | 1.74× | 0.81× | 0% |
| 2 | 1.66× | 1.60× | 0% |
| 3 | 1.81× | 1.81× | 0% |
| 4 | 1.66× | 1.61× | 0% |
| 5 | 1.84× | 1.23× | 1% |
| 6 | 1.66× | 1.52× | 2% |
| 7 | 1.85× | 1.43× | 1% |
| 8 | 1.78× | 1.96× | 1% |
| 9 | 2.06× | 1.91× | 5% |
| 10 | 2.11× | 1.87× | 90% |

### 6 threads

- per thread, slowest last (mean over 45 runs): block order 1.95 2.14 2.30 2.52 2.76 3.44; gasLimit desc 2.17 2.32 2.44 2.58 2.73 3.28

| small txs in flight | block order | gasLimit desc | share of desc small-tx time |
|---:|---:|---:|---:|
| 1 | 2.29× | 2.72× | 10% |
| 2 | 2.16× | 2.12× | 7% |
| 3 | 2.30× | 2.17× | 9% |
| 4 | 1.43× | 2.28× | 12% |
| 5 | 1.50× | 2.12× | 15% |
| 6 | 4.73× | 2.41× | 46% |

| start, tenth of the run | block order | gasLimit desc | share of desc small-tx time |
|---:|---:|---:|---:|
| 1 | 2.45× | 0.80× | 0% |
| 2 | 2.11× | 1.83× | 0% |
| 3 | 2.00× | 2.24× | 0% |
| 4 | 2.05× | 1.30× | 0% |
| 5 | 1.90× | 2.12× | 1% |
| 6 | 2.06× | 4.63× | 4% |
| 7 | 2.33× | 1.72× | 1% |
| 8 | 2.28× | 2.13× | 1% |
| 9 | 2.93× | 2.73× | 6% |
| 10 | 2.34× | 2.27× | 87% |

