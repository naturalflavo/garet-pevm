## Wall-clock check (revm, in memory, 12 threads available)

- input: data/exec-26588874.jsonl; evaluated blocks: 300 (1 mainnet block(s) merged into each), 69213 txs; contract code shared between txs, as revm and clients cache it
- re-execution matches the receipt: gas used 99.99% of txs, success flag 100.00%
- one thread, each tx alone (median of 5): 2414 Mgas/s; whole block in order: 2307 Mgas/s
- gas as a time proxy, Σ|time − gas·T/G| / T per block: 58.3%
- small txs (gasUsed ≤ 60000): 4% of the single-tx time; whole blocks on one thread take 1.17× (small) and 1.04× (rest) their single-tx time
- slower than their gas says (callee:selector, Σ excess share of block time, ns/gas vs window):
  - `0x0000000071727De22E5E9d8BAf0edAc6f37da032:765e827f`: 4.11 blocks' worth, 1.7× the average ns/gas
  - `0xE37A2663Cc9c119BA41572C40fAb0bbb23a5402f:5de4c42e`: 3.38 blocks' worth, 9.9× the average ns/gas
  - `0x169332Ae7D143E4B5c6baEdb2FEF77BFBdDB4011:8cae1374`: 3.02 blocks' worth, 1.3× the average ns/gas
  - `0x66a9893cC07D91D95644AEDD05D03f95e1dBA8Af:3593564c`: 2.91 blocks' worth, 1.3× the average ns/gas
  - `0x3B4D794a66304F130a4Db8F2551B0070dfCf5ca7:23ff50e1`: 2.44 blocks' worth, 13.2× the average ns/gas

### 2 threads

Lower bound from the measured single-tx times: 1.96x over one thread. M = (T − A) / (T − L) per block, averaged: T one thread, A this run, L the longest tx alone. Exec time: time spent executing txs, summed over threads, over their single-tx time. Idle: share of thread time not executing a tx (queue, barrier, and the uneven finish).

| order | Mgas/s | speedup vs 1 thread | vs block order | M | exec time: small txs | exec time: rest | idle | model on measured times: makespan/bound | model on gas: makespan/bound |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| block order — OLS (Reth, Geth, Besu) | 4262 | 1.85x | +0.0% | 0.581 | 1.32× | 1.07× | 4.3% | 1.037 | 1.019 |
| shuffled (control: block order without its locality) | 4218 | 1.83x | -1.0% | 0.574 | 1.31× | 1.07× | 5.4% | 1.047 | 1.025 |
| gasLimit > 4M first (Besu PR #11916) | 4345 | 1.88x | +1.9% | 0.595 | 1.29× | 1.07× | 2.9% | 1.020 | 1.009 |
| gasLimit desc (Ethrex, Nethermind) | 4361 | 1.89x | +2.3% | 0.600 | 1.53× | 1.07× | 1.4% | 1.001 | 1.000 |
| gasLimit desc, same contract kept apart | 4359 | 1.89x | +2.3% | 0.600 | 1.53× | 1.07× | 1.5% | 1.001 | 1.000 |
| gasLimit desc, heavy and light alternated | 4390 | 1.90x | +3.0% | 0.605 | 1.35× | 1.07× | 1.5% | 1.003 | 1.001 |
| balance-diff desc | 4361 | 1.89x | +2.3% | 0.600 | 1.51× | 1.07× | 1.5% | 1.001 | 1.000 |
| GARET prediction desc | 4360 | 1.89x | +2.3% | 0.599 | 1.50× | 1.07× | 1.7% | 1.003 | 1.001 |
| oracle gasUsed desc | 4359 | 1.89x | +2.3% | 0.600 | 1.52× | 1.07× | 1.6% | 1.001 | 1.000 |
| oracle measured time desc | 4341 | 1.88x | +1.9% | 0.596 | 1.61× | 1.07× | 1.4% | 1.000 | 1.000 |

### 4 threads

Lower bound from the measured single-tx times: 3.41x over one thread. M = (T − A) / (T − L) per block, averaged: T one thread, A this run, L the longest tx alone. Exec time: time spent executing txs, summed over threads, over their single-tx time. Idle: share of thread time not executing a tx (queue, barrier, and the uneven finish).

| order | Mgas/s | speedup vs 1 thread | vs block order | M | exec time: small txs | exec time: rest | idle | model on measured times: makespan/bound | model on gas: makespan/bound |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| block order — OLS (Reth, Geth, Besu) | 6781 | 2.94x | +0.0% | 0.831 | 1.59× | 1.11× | 20.6% | 1.130 | 1.107 |
| shuffled (control: block order without its locality) | 6599 | 2.86x | -2.7% | 0.821 | 1.49× | 1.11× | 23.3% | 1.158 | 1.129 |
| gasLimit > 4M first (Besu PR #11916) | 7142 | 3.10x | +5.3% | 0.854 | 1.52× | 1.11× | 16.9% | 1.079 | 1.043 |
| gasLimit desc (Ethrex, Nethermind) | 7312 | 3.17x | +7.8% | 0.866 | 1.97× | 1.11× | 13.1% | 1.025 | 1.001 |
| gasLimit desc, same contract kept apart | 7320 | 3.17x | +7.9% | 0.867 | 1.92× | 1.11× | 13.1% | 1.025 | 1.002 |
| gasLimit desc, heavy and light alternated | 7359 | 3.19x | +8.5% | 0.869 | 1.63× | 1.11× | 13.5% | 1.031 | 1.003 |
| balance-diff desc | 7356 | 3.19x | +8.5% | 0.869 | 2.01× | 1.11× | 12.5% | 1.018 | 1.001 |
| GARET prediction desc | 7337 | 3.18x | +8.2% | 0.867 | 1.98× | 1.11× | 12.9% | 1.026 | 1.010 |
| oracle gasUsed desc | 7368 | 3.19x | +8.7% | 0.869 | 2.03× | 1.11× | 12.3% | 1.016 | 1.001 |
| oracle measured time desc | 7368 | 3.19x | +8.7% | 0.869 | 2.13× | 1.12× | 11.5% | 1.000 | 1.014 |

### 6 threads

Lower bound from the measured single-tx times: 4.13x over one thread. M = (T − A) / (T − L) per block, averaged: T one thread, A this run, L the longest tx alone. Exec time: time spent executing txs, summed over threads, over their single-tx time. Idle: share of thread time not executing a tx (queue, barrier, and the uneven finish).

| order | Mgas/s | speedup vs 1 thread | vs block order | M | exec time: small txs | exec time: rest | idle | model on measured times: makespan/bound | model on gas: makespan/bound |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| block order — OLS (Reth, Geth, Besu) | 8030 | 3.48x | +0.0% | 0.896 | 1.84× | 1.14× | 35.3% | 1.183 | 1.171 |
| shuffled (control: block order without its locality) | 7836 | 3.40x | -2.4% | 0.890 | 1.65× | 1.13× | 37.4% | 1.207 | 1.203 |
| gasLimit > 4M first (Besu PR #11916) | 8565 | 3.71x | +6.7% | 0.919 | 1.75× | 1.14× | 30.9% | 1.119 | 1.074 |
| gasLimit desc (Ethrex, Nethermind) | 8866 | 3.84x | +10.4% | 0.934 | 2.36× | 1.14× | 26.8% | 1.045 | 1.002 |
| gasLimit desc, same contract kept apart | 8851 | 3.84x | +10.2% | 0.934 | 2.25× | 1.14× | 27.3% | 1.046 | 1.007 |
| gasLimit desc, heavy and light alternated | 8899 | 3.86x | +10.8% | 0.935 | 1.83× | 1.14× | 28.0% | 1.051 | 1.004 |
| balance-diff desc | 8919 | 3.87x | +11.1% | 0.936 | 2.41× | 1.15× | 26.2% | 1.039 | 1.003 |
| GARET prediction desc | 8874 | 3.85x | +10.5% | 0.934 | 2.36× | 1.15× | 26.5% | 1.048 | 1.017 |
| oracle gasUsed desc | 8939 | 3.87x | +11.3% | 0.936 | 2.43× | 1.15× | 26.0% | 1.033 | 1.002 |
| oracle measured time desc | 8999 | 3.90x | +12.1% | 0.939 | 2.58× | 1.15× | 24.9% | 1.001 | 1.027 |

### 8 threads

Lower bound from the measured single-tx times: 4.41x over one thread. M = (T − A) / (T − L) per block, averaged: T one thread, A this run, L the longest tx alone. Exec time: time spent executing txs, summed over threads, over their single-tx time. Idle: share of thread time not executing a tx (queue, barrier, and the uneven finish).

| order | Mgas/s | speedup vs 1 thread | vs block order | M | exec time: small txs | exec time: rest | idle | model on measured times: makespan/bound | model on gas: makespan/bound |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| block order — OLS (Reth, Geth, Besu) | 8259 | 3.58x | +0.0% | 0.907 | 2.50× | 1.28× | 43.2% | 1.187 | 1.198 |
| shuffled (control: block order without its locality) | 8162 | 3.54x | -1.2% | 0.904 | 2.20× | 1.26× | 45.0% | 1.205 | 1.222 |
| gasLimit > 4M first (Besu PR #11916) | 8869 | 3.84x | +7.4% | 0.930 | 2.38× | 1.28× | 39.0% | 1.129 | 1.094 |
| gasLimit desc (Ethrex, Nethermind) | 9090 | 3.94x | +10.1% | 0.942 | 3.37× | 1.30× | 34.8% | 1.046 | 1.002 |
| gasLimit desc, same contract kept apart | 9045 | 3.92x | +9.5% | 0.941 | 3.15× | 1.29× | 35.7% | 1.051 | 1.012 |
| gasLimit desc, heavy and light alternated | 9133 | 3.96x | +10.6% | 0.943 | 2.40× | 1.30× | 36.4% | 1.051 | 1.004 |
| balance-diff desc | 9170 | 3.98x | +11.0% | 0.944 | 3.55× | 1.31× | 33.4% | 1.041 | 1.002 |
| GARET prediction desc | 9115 | 3.95x | +10.4% | 0.942 | 3.35× | 1.30× | 34.6% | 1.052 | 1.016 |
| oracle gasUsed desc | 9221 | 4.00x | +11.6% | 0.946 | 3.57× | 1.30× | 33.4% | 1.036 | 1.002 |
| oracle measured time desc | 9333 | 4.05x | +13.0% | 0.950 | 3.98× | 1.30× | 31.5% | 1.000 | 1.025 |

### 12 threads

Lower bound from the measured single-tx times: 4.56x over one thread. M = (T − A) / (T − L) per block, averaged: T one thread, A this run, L the longest tx alone. Exec time: time spent executing txs, summed over threads, over their single-tx time. Idle: share of thread time not executing a tx (queue, barrier, and the uneven finish).

| order | Mgas/s | speedup vs 1 thread | vs block order | M | exec time: small txs | exec time: rest | idle | model on measured times: makespan/bound | model on gas: makespan/bound |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| block order — OLS (Reth, Geth, Besu) | 8672 | 3.76x | +0.0% | 0.923 | 3.52× | 1.44× | 54.4% | 1.148 | 1.201 |
| shuffled (control: block order without its locality) | 8561 | 3.71x | -1.3% | 0.920 | 3.04× | 1.42× | 55.9% | 1.163 | 1.216 |
| gasLimit > 4M first (Besu PR #11916) | 9213 | 3.99x | +6.2% | 0.942 | 3.36× | 1.45× | 51.2% | 1.106 | 1.120 |
| gasLimit desc (Ethrex, Nethermind) | 9313 | 4.04x | +7.4% | 0.949 | 4.68× | 1.49× | 47.6% | 1.036 | 1.002 |
| gasLimit desc, same contract kept apart | 9333 | 4.05x | +7.6% | 0.951 | 4.31× | 1.49× | 48.2% | 1.040 | 1.015 |
| gasLimit desc, heavy and light alternated | 9353 | 4.05x | +7.9% | 0.950 | 3.15× | 1.49× | 49.7% | 1.039 | 1.005 |
| balance-diff desc | 9386 | 4.07x | +8.2% | 0.952 | 4.97× | 1.50× | 46.7% | 1.031 | 1.003 |
| GARET prediction desc | 9314 | 4.04x | +7.4% | 0.948 | 4.66× | 1.50× | 47.6% | 1.040 | 1.015 |
| oracle gasUsed desc | 9456 | 4.10x | +9.0% | 0.953 | 5.00× | 1.50× | 46.3% | 1.028 | 1.002 |
| oracle measured time desc | 9650 | 4.18x | +11.3% | 0.959 | 5.52× | 1.51× | 44.1% | 1.000 | 1.030 |
