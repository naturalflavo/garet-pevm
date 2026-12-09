## Wall-clock check (revm, in memory, 12 threads available)

- input: data/exec-26588874.jsonl; evaluated blocks: 37 (8 mainnet block(s) merged into each), 68328 txs; contract code shared between txs, as revm and clients cache it
- re-execution matches the receipt: gas used 99.99% of txs, success flag 100.00%
- one thread, each tx alone (median of 5): 2428 Mgas/s; whole block in order: 2259 Mgas/s
- gas as a time proxy, Σ|time − gas·T/G| / T per block: 57.9%
- small txs (gasUsed ≤ 60000): 4% of the single-tx time; whole blocks on one thread take 1.23× (small) and 1.07× (rest) their single-tx time
- slower than their gas says (callee:selector, Σ excess share of block time, ns/gas vs window):
  - `0xBa08ef4193a12BE61A768fd96e625b541702828F:656a7675`: 0.74 blocks' worth, 12.3× the average ns/gas
  - `0xE37A2663Cc9c119BA41572C40fAb0bbb23a5402f:5de4c42e`: 0.54 blocks' worth, 10.0× the average ns/gas
  - `0x0000000071727De22E5E9d8BAf0edAc6f37da032:765e827f`: 0.47 blocks' worth, 1.7× the average ns/gas
  - `0x169332Ae7D143E4B5c6baEdb2FEF77BFBdDB4011:8cae1374`: 0.39 blocks' worth, 1.2× the average ns/gas
  - `0x3B4D794a66304F130a4Db8F2551B0070dfCf5ca7:23ff50e1`: 0.35 blocks' worth, 13.1× the average ns/gas

### 2 threads

Lower bound from the measured single-tx times: 2.00x over one thread. M = (T − A) / (T − L) per block, averaged: T one thread, A this run, L the longest tx alone. Exec time: time spent executing txs, summed over threads, over their single-tx time. Idle: share of thread time not executing a tx (queue, barrier, and the uneven finish).

| order | Mgas/s | speedup vs 1 thread | vs block order | M | exec time: small txs | exec time: rest | idle | model on measured times: makespan/bound | model on gas: makespan/bound |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| block order — OLS (Reth, Geth, Besu) | 4391 | 1.94x | +0.0% | 0.518 | 1.31× | 1.10× | -0.5% | 1.004 | 1.002 |
| shuffled (control: block order without its locality) | 4358 | 1.93x | -0.8% | 0.514 | 1.39× | 1.10× | -0.0% | 1.008 | 1.004 |
| gasLimit > 4M first (Besu PR #11916) | 4402 | 1.95x | +0.2% | 0.519 | 1.33× | 1.10× | -0.4% | 1.002 | 1.000 |
| gasLimit desc (Ethrex, Nethermind) | 4360 | 1.93x | -0.7% | 0.514 | 1.54× | 1.10× | -0.4% | 1.000 | 1.000 |
| gasLimit desc, same contract kept apart | 4363 | 1.93x | -0.7% | 0.514 | 1.52× | 1.10× | -0.4% | 1.000 | 1.000 |
| gasLimit desc, heavy and light alternated | 4378 | 1.94x | -0.3% | 0.516 | 1.40× | 1.10× | -0.3% | 1.000 | 1.000 |
| balance-diff desc | 4354 | 1.93x | -0.9% | 0.513 | 1.53× | 1.10× | -0.2% | 1.000 | 1.000 |
| GARET prediction desc | 4365 | 1.93x | -0.6% | 0.514 | 1.52× | 1.10× | -0.3% | 1.000 | 1.000 |
| oracle gasUsed desc | 4351 | 1.93x | -0.9% | 0.513 | 1.54× | 1.10× | -0.3% | 1.000 | 1.000 |
| oracle measured time desc | 4343 | 1.92x | -1.1% | 0.512 | 1.55× | 1.10× | -0.3% | 1.000 | 1.000 |

### 4 threads

Lower bound from the measured single-tx times: 3.94x over one thread. M = (T − A) / (T − L) per block, averaged: T one thread, A this run, L the longest tx alone. Exec time: time spent executing txs, summed over threads, over their single-tx time. Idle: share of thread time not executing a tx (queue, barrier, and the uneven finish).

| order | Mgas/s | speedup vs 1 thread | vs block order | M | exec time: small txs | exec time: rest | idle | model on measured times: makespan/bound | model on gas: makespan/bound |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| block order — OLS (Reth, Geth, Besu) | 8262 | 3.66x | +0.0% | 0.776 | 1.45× | 1.13× | 2.4% | 1.024 | 1.019 |
| shuffled (control: block order without its locality) | 8036 | 3.56x | -2.7% | 0.768 | 1.47× | 1.13× | 5.3% | 1.053 | 1.023 |
| gasLimit > 4M first (Besu PR #11916) | 8318 | 3.68x | +0.7% | 0.778 | 1.49× | 1.13× | 1.7% | 1.012 | 1.004 |
| gasLimit desc (Ethrex, Nethermind) | 8266 | 3.66x | +0.1% | 0.775 | 1.88× | 1.14× | 0.6% | 1.000 | 1.000 |
| gasLimit desc, same contract kept apart | 8278 | 3.66x | +0.2% | 0.776 | 1.85× | 1.14× | 0.4% | 1.000 | 1.000 |
| gasLimit desc, heavy and light alternated | 8359 | 3.70x | +1.2% | 0.779 | 1.57× | 1.14× | 0.6% | 1.000 | 1.000 |
| balance-diff desc | 8270 | 3.66x | +0.1% | 0.776 | 1.91× | 1.14× | 0.5% | 1.000 | 1.000 |
| GARET prediction desc | 8272 | 3.66x | +0.1% | 0.776 | 1.87× | 1.14× | 0.1% | 1.002 | 1.000 |
| oracle gasUsed desc | 8247 | 3.65x | -0.2% | 0.775 | 1.93× | 1.14× | 0.3% | 1.000 | 1.000 |
| oracle measured time desc | 8240 | 3.65x | -0.3% | 0.775 | 1.93× | 1.14× | 0.3% | 1.000 | 1.000 |

### 6 threads

Lower bound from the measured single-tx times: 5.70x over one thread. M = (T − A) / (T − L) per block, averaged: T one thread, A this run, L the longest tx alone. Exec time: time spent executing txs, summed over threads, over their single-tx time. Idle: share of thread time not executing a tx (queue, barrier, and the uneven finish).

| order | Mgas/s | speedup vs 1 thread | vs block order | M | exec time: small txs | exec time: rest | idle | model on measured times: makespan/bound | model on gas: makespan/bound |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| block order — OLS (Reth, Geth, Besu) | 11409 | 5.05x | +0.0% | 0.857 | 1.58× | 1.16× | 7.5% | 1.065 | 1.043 |
| shuffled (control: block order without its locality) | 10895 | 4.82x | -4.5% | 0.848 | 1.55× | 1.16× | 11.9% | 1.116 | 1.055 |
| gasLimit > 4M first (Besu PR #11916) | 11639 | 5.15x | +2.0% | 0.861 | 1.61× | 1.17× | 5.1% | 1.031 | 1.011 |
| gasLimit desc (Ethrex, Nethermind) | 11673 | 5.17x | +2.3% | 0.861 | 2.28× | 1.18× | 1.9% | 1.002 | 1.000 |
| gasLimit desc, same contract kept apart | 11734 | 5.19x | +2.9% | 0.863 | 2.20× | 1.17× | 2.3% | 1.002 | 1.000 |
| gasLimit desc, heavy and light alternated | 11880 | 5.26x | +4.1% | 0.865 | 1.72× | 1.17× | 2.9% | 1.003 | 1.001 |
| balance-diff desc | 11660 | 5.16x | +2.2% | 0.861 | 2.26× | 1.17× | 2.6% | 1.000 | 1.000 |
| GARET prediction desc | 11630 | 5.15x | +1.9% | 0.861 | 2.28× | 1.18× | 1.8% | 1.004 | 1.000 |
| oracle gasUsed desc | 11644 | 5.16x | +2.1% | 0.861 | 2.27× | 1.17× | 2.6% | 1.000 | 1.000 |
| oracle measured time desc | 11670 | 5.17x | +2.3% | 0.861 | 2.29× | 1.17× | 2.6% | 1.000 | 1.000 |

### 8 threads

Lower bound from the measured single-tx times: 7.22x over one thread. M = (T − A) / (T − L) per block, averaged: T one thread, A this run, L the longest tx alone. Exec time: time spent executing txs, summed over threads, over their single-tx time. Idle: share of thread time not executing a tx (queue, barrier, and the uneven finish).

| order | Mgas/s | speedup vs 1 thread | vs block order | M | exec time: small txs | exec time: rest | idle | model on measured times: makespan/bound | model on gas: makespan/bound |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| block order — OLS (Reth, Geth, Besu) | 12478 | 5.52x | +0.0% | 0.875 | 2.01× | 1.33× | 12.8% | 1.104 | 1.076 |
| shuffled (control: block order without its locality) | 11988 | 5.31x | -3.9% | 0.868 | 1.93× | 1.32× | 17.1% | 1.172 | 1.096 |
| gasLimit > 4M first (Besu PR #11916) | 12908 | 5.71x | +3.4% | 0.882 | 2.05× | 1.34× | 9.0% | 1.046 | 1.019 |
| gasLimit desc (Ethrex, Nethermind) | 12593 | 5.58x | +0.9% | 0.877 | 3.66× | 1.35× | 6.3% | 1.001 | 1.000 |
| gasLimit desc, same contract kept apart | 12707 | 5.63x | +1.8% | 0.879 | 3.63× | 1.34× | 6.3% | 1.000 | 1.000 |
| gasLimit desc, heavy and light alternated | 13038 | 5.77x | +4.5% | 0.884 | 2.32× | 1.34× | 7.1% | 1.003 | 1.001 |
| balance-diff desc | 12541 | 5.55x | +0.5% | 0.876 | 3.83× | 1.34× | 6.8% | 1.000 | 1.000 |
| GARET prediction desc | 12557 | 5.56x | +0.6% | 0.877 | 3.68× | 1.34× | 6.9% | 1.006 | 1.001 |
| oracle gasUsed desc | 12697 | 5.62x | +1.8% | 0.878 | 3.87× | 1.34× | 5.3% | 1.000 | 1.000 |
| oracle measured time desc | 12593 | 5.58x | +0.9% | 0.877 | 3.98× | 1.35× | 5.4% | 1.000 | 1.000 |

### 12 threads

Lower bound from the measured single-tx times: 9.69x over one thread. M = (T − A) / (T − L) per block, averaged: T one thread, A this run, L the longest tx alone. Exec time: time spent executing txs, summed over threads, over their single-tx time. Idle: share of thread time not executing a tx (queue, barrier, and the uneven finish).

| order | Mgas/s | speedup vs 1 thread | vs block order | M | exec time: small txs | exec time: rest | idle | model on measured times: makespan/bound | model on gas: makespan/bound |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| block order — OLS (Reth, Geth, Besu) | 14145 | 6.26x | +0.0% | 0.899 | 2.78× | 1.59× | 20.2% | 1.172 | 1.153 |
| shuffled (control: block order without its locality) | 13584 | 6.01x | -4.0% | 0.893 | 2.57× | 1.57× | 24.6% | 1.273 | 1.187 |
| gasLimit > 4M first (Besu PR #11916) | 14858 | 6.58x | +5.0% | 0.907 | 2.74× | 1.61× | 15.4% | 1.098 | 1.038 |
| gasLimit desc (Ethrex, Nethermind) | 14440 | 6.39x | +2.1% | 0.902 | 5.80× | 1.63× | 10.5% | 1.008 | 1.000 |
| gasLimit desc, same contract kept apart | 14505 | 6.42x | +2.5% | 0.903 | 5.83× | 1.62× | 10.4% | 1.005 | 1.000 |
| gasLimit desc, heavy and light alternated | 15090 | 6.68x | +6.7% | 0.909 | 3.36× | 1.64× | 11.5% | 1.013 | 1.001 |
| balance-diff desc | 14330 | 6.34x | +1.3% | 0.901 | 6.14× | 1.64× | 10.1% | 1.000 | 1.001 |
| GARET prediction desc | 14349 | 6.35x | +1.4% | 0.901 | 5.89× | 1.63× | 10.7% | 1.015 | 1.012 |
| oracle gasUsed desc | 14356 | 6.36x | +1.5% | 0.901 | 6.21× | 1.64× | 9.7% | 1.000 | 1.001 |
| oracle measured time desc | 14297 | 6.33x | +1.1% | 0.900 | 6.45× | 1.64× | 9.7% | 1.000 | 1.002 |
