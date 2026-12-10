## Wall-clock check (revm, in memory, 12 threads available)

- input: data/exec-26588874.jsonl; evaluated blocks: 9 (32 mainnet block(s) merged into each), 66329 txs; contract code shared between txs, as revm and clients cache it
- EVM: one per thread, reused for every tx (--reuse-evm)
- txs claimed from the shared counter: 1 at a time
- thread QoS: background (efficiency cores)
- re-execution matches the receipt: gas used 99.99% of txs, success flag 100.00%
- one thread, each tx alone (median of 5): 508 Mgas/s; whole block in order: 469 Mgas/s
- gas as a time proxy, Σ|time − gas·T/G| / T per block: 72.5%
- small txs (gasUsed ≤ 60000): 3% of the single-tx time; whole blocks on one thread take 1.41× (small) and 1.08× (rest) their single-tx time
- slower than their gas says (callee:selector, Σ excess share of block time, ns/gas vs window):
  - `0xBa08ef4193a12BE61A768fd96e625b541702828F:656a7675`: 0.20 blocks' worth, 12.4× the average ns/gas
  - `0x169332Ae7D143E4B5c6baEdb2FEF77BFBdDB4011:8cae1374`: 0.15 blocks' worth, 1.6× the average ns/gas
  - `0xE37A2663Cc9c119BA41572C40fAb0bbb23a5402f:5de4c42e`: 0.14 blocks' worth, 8.8× the average ns/gas
  - `0x0000000071727De22E5E9d8BAf0edAc6f37da032:765e827f`: 0.12 blocks' worth, 1.8× the average ns/gas
  - `0x3B4D794a66304F130a4Db8F2551B0070dfCf5ca7:23ff50e1`: 0.09 blocks' worth, 15.2× the average ns/gas
- first execution of each tx vs the median of the next 5 (cold vs warm caches): small 1.90×, rest 1.83×

### 4 threads

Lower bound from the measured single-tx times: 4.00x over one thread. M = (T − A) / (T − L) per block, averaged: T one thread, A this run, L the longest tx alone. Exec time: time spent executing txs, summed over threads, over their single-tx time. Idle: share of thread time not executing a tx (queue, barrier, and the uneven finish).

| order | Mgas/s | speedup vs 1 thread | vs block order | M | exec time: small txs | exec time: rest | idle | model on measured times: makespan/bound | model on gas: makespan/bound |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| block order — OLS (Reth, Geth, Besu) | 1556 | 3.32x | +0.0% | 0.687 | 1.58× | 1.24× | 4.4% | 1.008 | 1.004 |
| shuffled (control: block order without its locality) | 1651 | 3.52x | +6.1% | 0.708 | 1.66× | 1.21× | 0.2% | 1.053 | 1.005 |
| gasLimit > 4M first (Besu PR #11916) | 1472 | 3.14x | -5.4% | 0.661 | 1.63× | 1.30× | 4.8% | 1.005 | 1.001 |
| gasLimit desc (Ethrex, Nethermind) | 1544 | 3.29x | -0.8% | 0.678 | 1.66× | 1.29× | 1.3% | 1.000 | 1.000 |
| gasLimit desc, same contract kept apart | 1652 | 3.52x | +6.2% | 0.703 | 1.59× | 1.23× | -0.6% | 1.000 | 1.000 |
| gasLimit desc, heavy and light alternated | 1603 | 3.42x | +3.0% | 0.689 | 1.77× | 1.27× | -1.3% | 1.000 | 1.000 |
| balance-diff desc | 1472 | 3.14x | -5.4% | 0.660 | 1.63× | 1.31× | 4.2% | 1.000 | 1.000 |
| GARET prediction desc | 1745 | 3.72x | +12.1% | 0.710 | 1.62× | 1.22× | -5.7% | 1.000 | 1.000 |
| oracle gasUsed desc | 1640 | 3.50x | +5.4% | 0.693 | 1.75× | 1.25× | -2.0% | 1.000 | 1.000 |
| oracle measured time desc | 1639 | 3.50x | +5.3% | 0.697 | 1.71× | 1.26× | -2.7% | 1.000 | 1.000 |

### 5 threads

Lower bound from the measured single-tx times: 5.00x over one thread. M = (T − A) / (T − L) per block, averaged: T one thread, A this run, L the longest tx alone. Exec time: time spent executing txs, summed over threads, over their single-tx time. Idle: share of thread time not executing a tx (queue, barrier, and the uneven finish).

| order | Mgas/s | speedup vs 1 thread | vs block order | M | exec time: small txs | exec time: rest | idle | model on measured times: makespan/bound | model on gas: makespan/bound |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| block order — OLS (Reth, Geth, Besu) | 1648 | 3.52x | +0.0% | 0.701 | 1.85× | 1.49× | 2.3% | 1.025 | 1.006 |
| shuffled (control: block order without its locality) | 1629 | 3.47x | -1.2% | 0.697 | 2.00× | 1.44× | 6.3% | 1.075 | 1.008 |
| gasLimit > 4M first (Besu PR #11916) | 1565 | 3.34x | -5.1% | 0.691 | 1.90× | 1.50× | 6.5% | 1.009 | 1.002 |
| gasLimit desc (Ethrex, Nethermind) | 1706 | 3.64x | +3.5% | 0.716 | 2.10× | 1.48× | -0.6% | 1.000 | 1.000 |
| gasLimit desc, same contract kept apart | 1636 | 3.49x | -0.8% | 0.703 | 2.14× | 1.53× | 0.1% | 1.000 | 1.000 |
| gasLimit desc, heavy and light alternated | 1592 | 3.39x | -3.4% | 0.699 | 2.04× | 1.54× | 2.2% | 1.000 | 1.000 |
| balance-diff desc | 1553 | 3.31x | -5.8% | 0.684 | 1.85× | 1.56× | 4.1% | 1.000 | 1.000 |
| GARET prediction desc | 1591 | 3.39x | -3.5% | 0.691 | 1.84× | 1.52× | 3.9% | 1.001 | 1.000 |
| oracle gasUsed desc | 1794 | 3.83x | +8.8% | 0.744 | 1.84× | 1.42× | -1.1% | 1.000 | 1.000 |
| oracle measured time desc | 1733 | 3.70x | +5.1% | 0.732 | 2.03× | 1.46× | -1.0% | 1.000 | 1.000 |

### 6 threads

Lower bound from the measured single-tx times: 6.00x over one thread. M = (T − A) / (T − L) per block, averaged: T one thread, A this run, L the longest tx alone. Exec time: time spent executing txs, summed over threads, over their single-tx time. Idle: share of thread time not executing a tx (queue, barrier, and the uneven finish).

| order | Mgas/s | speedup vs 1 thread | vs block order | M | exec time: small txs | exec time: rest | idle | model on measured times: makespan/bound | model on gas: makespan/bound |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| block order — OLS (Reth, Geth, Besu) | 1782 | 3.80x | +0.0% | 0.740 | 2.19× | 1.71× | -0.6% | 1.042 | 1.009 |
| shuffled (control: block order without its locality) | 1673 | 3.57x | -6.1% | 0.726 | 2.33× | 1.69× | 6.2% | 1.101 | 1.013 |
| gasLimit > 4M first (Besu PR #11916) | 1825 | 3.89x | +2.4% | 0.755 | 2.07× | 1.66× | -0.3% | 1.013 | 1.003 |
| gasLimit desc (Ethrex, Nethermind) | 1734 | 3.70x | -2.7% | 0.742 | 2.26× | 1.73× | 0.8% | 1.000 | 1.000 |
| gasLimit desc, same contract kept apart | 1705 | 3.64x | -4.3% | 0.734 | 2.32× | 1.72× | 2.8% | 1.000 | 1.000 |
| gasLimit desc, heavy and light alternated | 1838 | 3.92x | +3.1% | 0.749 | 2.16× | 1.65× | -0.2% | 1.000 | 1.000 |
| balance-diff desc | 1888 | 4.03x | +6.0% | 0.764 | 2.00× | 1.68× | -4.7% | 1.000 | 1.000 |
| GARET prediction desc | 1782 | 3.80x | -0.0% | 0.738 | 2.11× | 1.80× | -5.7% | 1.003 | 1.000 |
| oracle gasUsed desc | 1768 | 3.77x | -0.8% | 0.742 | 2.30× | 1.77× | -3.8% | 1.000 | 1.000 |
| oracle measured time desc | 1725 | 3.68x | -3.2% | 0.733 | 2.44× | 1.72× | 1.3% | 1.000 | 1.000 |

## Small-tx slowdown in detail (--detail; block order vs gasLimit desc)

Slowdown: Σ time a small tx took in the run over Σ its single-tx time.

### 4 threads

- per thread, slowest last (mean over 45 runs): block order 1.52 1.68 1.80 2.01; gasLimit desc 1.65 1.75 1.82 1.93

| small txs in flight | block order | gasLimit desc | share of desc small-tx time |
|---:|---:|---:|---:|
| 1 | 1.69× | 1.62× | 11% |
| 2 | 1.68× | 1.71× | 13% |
| 3 | 1.64× | 1.76× | 17% |
| 4 | 2.09× | 1.71× | 59% |

| start, tenth of the run | block order | gasLimit desc | share of desc small-tx time |
|---:|---:|---:|---:|
| 1 | 1.57× | 0.79× | 0% |
| 2 | 1.46× | 1.11× | 0% |
| 3 | 1.61× | 1.52× | 0% |
| 4 | 1.57× | 1.91× | 0% |
| 5 | 1.68× | 1.43× | 1% |
| 6 | 1.72× | 1.59× | 1% |
| 7 | 1.78× | 1.97× | 1% |
| 8 | 1.95× | 1.61× | 1% |
| 9 | 1.79× | 1.76× | 6% |
| 10 | 1.89× | 1.71× | 90% |

### 5 threads

- per thread, slowest last (mean over 45 runs): block order 1.74 1.91 2.03 2.22 2.62; gasLimit desc 2.03 2.14 2.24 2.36 2.56

| small txs in flight | block order | gasLimit desc | share of desc small-tx time |
|---:|---:|---:|---:|
| 1 | 1.98× | 2.16× | 10% |
| 2 | 1.99× | 1.94× | 9% |
| 3 | 1.86× | 1.89× | 11% |
| 4 | 2.47× | 1.84× | 14% |
| 5 | 2.56× | 2.31× | 55% |

| start, tenth of the run | block order | gasLimit desc | share of desc small-tx time |
|---:|---:|---:|---:|
| 1 | 2.02× | 1.08× | 0% |
| 2 | 1.94× | 1.08× | 0% |
| 3 | 1.99× | 0.84× | 0% |
| 4 | 2.10× | 3.11× | 0% |
| 5 | 1.99× | 2.60× | 1% |
| 6 | 2.12× | 2.30× | 2% |
| 7 | 2.02× | 2.02× | 1% |
| 8 | 1.97× | 2.08× | 1% |
| 9 | 1.79× | 2.18× | 6% |
| 10 | 1.90× | 2.12× | 89% |

### 6 threads

- per thread, slowest last (mean over 45 runs): block order 1.78 1.93 2.13 2.27 2.45 2.84; gasLimit desc 1.86 1.99 2.13 2.24 2.43 2.75

| small txs in flight | block order | gasLimit desc | share of desc small-tx time |
|---:|---:|---:|---:|
| 1 | 2.07× | 2.15× | 9% |
| 2 | 2.04× | 2.11× | 8% |
| 3 | 1.95× | 2.07× | 9% |
| 4 | 1.94× | 1.91× | 11% |
| 5 | 3.49× | 2.06× | 15% |
| 6 | 2.81× | 2.13× | 47% |

| start, tenth of the run | block order | gasLimit desc | share of desc small-tx time |
|---:|---:|---:|---:|
| 1 | 1.91× | 1.62× | 0% |
| 2 | 2.00× | 1.26× | 0% |
| 3 | 2.17× | 1.50× | 0% |
| 4 | 2.17× | 4.13× | 1% |
| 5 | 2.00× | 1.60× | 1% |
| 6 | 1.98× | 2.13× | 1% |
| 7 | 2.23× | 2.73× | 1% |
| 8 | 2.24× | 1.97× | 1% |
| 9 | 2.02× | 2.36× | 6% |
| 10 | 1.86× | 2.06× | 89% |

