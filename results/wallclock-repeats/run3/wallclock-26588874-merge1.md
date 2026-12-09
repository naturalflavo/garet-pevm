## Wall-clock check (revm, in memory, 12 threads available)

- input: data/exec-26588874.jsonl; evaluated blocks: 300 (1 mainnet block(s) merged into each), 69213 txs; contract code shared between txs, as revm and clients cache it
- re-execution matches the receipt: gas used 99.99% of txs, success flag 100.00%
- one thread, each tx alone (median of 5): 2429 Mgas/s; whole block in order: 2314 Mgas/s
- gas as a time proxy, Σ|time − gas·T/G| / T per block: 58.4%
- small txs (gasUsed ≤ 60000): 4% of the single-tx time; whole blocks on one thread take 1.19× (small) and 1.05× (rest) their single-tx time
- slower than their gas says (callee:selector, Σ excess share of block time, ns/gas vs window):
  - `0x0000000071727De22E5E9d8BAf0edAc6f37da032:765e827f`: 4.12 blocks' worth, 1.7× the average ns/gas
  - `0xE37A2663Cc9c119BA41572C40fAb0bbb23a5402f:5de4c42e`: 3.40 blocks' worth, 10.0× the average ns/gas
  - `0x66a9893cC07D91D95644AEDD05D03f95e1dBA8Af:3593564c`: 2.97 blocks' worth, 1.3× the average ns/gas
  - `0x169332Ae7D143E4B5c6baEdb2FEF77BFBdDB4011:8cae1374`: 2.66 blocks' worth, 1.2× the average ns/gas
  - `0x3B4D794a66304F130a4Db8F2551B0070dfCf5ca7:23ff50e1`: 2.45 blocks' worth, 13.1× the average ns/gas

### 2 threads

Lower bound from the measured single-tx times: 1.96x over one thread. M = (T − A) / (T − L) per block, averaged: T one thread, A this run, L the longest tx alone. Exec time: time spent executing txs, summed over threads, over their single-tx time. Idle: share of thread time not executing a tx (queue, barrier, and the uneven finish).

| order | Mgas/s | speedup vs 1 thread | vs block order | M | exec time: small txs | exec time: rest | idle | model on measured times: makespan/bound | model on gas: makespan/bound |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| block order — OLS (Reth, Geth, Besu) | 4260 | 1.84x | +0.0% | 0.576 | 1.36× | 1.08× | 4.2% | 1.037 | 1.019 |
| shuffled (control: block order without its locality) | 4223 | 1.82x | -0.9% | 0.569 | 1.34× | 1.08× | 5.2% | 1.046 | 1.025 |
| gasLimit > 4M first (Besu PR #11916) | 4344 | 1.88x | +2.0% | 0.589 | 1.33× | 1.08× | 2.7% | 1.020 | 1.009 |
| gasLimit desc (Ethrex, Nethermind) | 4343 | 1.88x | +1.9% | 0.592 | 1.64× | 1.08× | 1.3% | 1.001 | 1.000 |
| gasLimit desc, same contract kept apart | 4338 | 1.87x | +1.8% | 0.591 | 1.65× | 1.08× | 1.3% | 1.001 | 1.000 |
| balance-diff desc | 4337 | 1.87x | +1.8% | 0.591 | 1.62× | 1.08× | 1.3% | 1.001 | 1.000 |
| GARET prediction desc | 4340 | 1.88x | +1.9% | 0.591 | 1.60× | 1.08× | 1.5% | 1.003 | 1.001 |
| oracle gasUsed desc | 4339 | 1.87x | +1.9% | 0.591 | 1.63× | 1.08× | 1.2% | 1.001 | 1.000 |
| oracle measured time desc | 4320 | 1.87x | +1.4% | 0.587 | 1.74× | 1.08× | 1.2% | 1.000 | 1.000 |

### 4 threads

Lower bound from the measured single-tx times: 3.42x over one thread. M = (T − A) / (T − L) per block, averaged: T one thread, A this run, L the longest tx alone. Exec time: time spent executing txs, summed over threads, over their single-tx time. Idle: share of thread time not executing a tx (queue, barrier, and the uneven finish).

| order | Mgas/s | speedup vs 1 thread | vs block order | M | exec time: small txs | exec time: rest | idle | model on measured times: makespan/bound | model on gas: makespan/bound |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| block order — OLS (Reth, Geth, Besu) | 6742 | 2.91x | +0.0% | 0.823 | 1.71× | 1.13× | 19.6% | 1.131 | 1.107 |
| shuffled (control: block order without its locality) | 6580 | 2.84x | -2.4% | 0.815 | 1.55× | 1.13× | 22.5% | 1.159 | 1.129 |
| gasLimit > 4M first (Besu PR #11916) | 7103 | 3.07x | +5.4% | 0.847 | 1.61× | 1.13× | 15.9% | 1.079 | 1.043 |
| gasLimit desc (Ethrex, Nethermind) | 7253 | 3.13x | +7.6% | 0.859 | 2.20× | 1.13× | 12.0% | 1.026 | 1.001 |
| gasLimit desc, same contract kept apart | 7279 | 3.15x | +8.0% | 0.860 | 2.14× | 1.13× | 12.5% | 1.025 | 1.002 |
| balance-diff desc | 7285 | 3.15x | +8.1% | 0.860 | 2.27× | 1.13× | 11.9% | 1.019 | 1.001 |
| GARET prediction desc | 7271 | 3.14x | +7.8% | 0.859 | 2.22× | 1.13× | 12.1% | 1.026 | 1.010 |
| oracle gasUsed desc | 7289 | 3.15x | +8.1% | 0.861 | 2.28× | 1.13× | 11.5% | 1.016 | 1.001 |
| oracle measured time desc | 7195 | 3.11x | +6.7% | 0.853 | 2.42× | 1.14× | 11.7% | 1.000 | 1.015 |

### 6 threads

Lower bound from the measured single-tx times: 4.15x over one thread. M = (T − A) / (T − L) per block, averaged: T one thread, A this run, L the longest tx alone. Exec time: time spent executing txs, summed over threads, over their single-tx time. Idle: share of thread time not executing a tx (queue, barrier, and the uneven finish).

| order | Mgas/s | speedup vs 1 thread | vs block order | M | exec time: small txs | exec time: rest | idle | model on measured times: makespan/bound | model on gas: makespan/bound |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| block order — OLS (Reth, Geth, Besu) | 8040 | 3.47x | +0.0% | 0.891 | 2.03× | 1.16× | 34.1% | 1.184 | 1.171 |
| shuffled (control: block order without its locality) | 7845 | 3.39x | -2.4% | 0.885 | 1.75× | 1.15× | 36.9% | 1.209 | 1.203 |
| gasLimit > 4M first (Besu PR #11916) | 8550 | 3.69x | +6.3% | 0.913 | 1.89× | 1.16× | 30.2% | 1.120 | 1.074 |
| gasLimit desc (Ethrex, Nethermind) | 8834 | 3.82x | +9.9% | 0.927 | 2.70× | 1.16× | 25.6% | 1.045 | 1.002 |
| gasLimit desc, same contract kept apart | 8828 | 3.81x | +9.8% | 0.928 | 2.59× | 1.16× | 26.2% | 1.047 | 1.007 |
| balance-diff desc | 8898 | 3.84x | +10.7% | 0.930 | 2.78× | 1.16× | 25.0% | 1.039 | 1.003 |
| GARET prediction desc | 8836 | 3.82x | +9.9% | 0.926 | 2.71× | 1.16× | 25.6% | 1.049 | 1.017 |
| oracle gasUsed desc | 8910 | 3.85x | +10.8% | 0.929 | 2.81× | 1.16× | 24.6% | 1.034 | 1.002 |
| oracle measured time desc | 8954 | 3.87x | +11.4% | 0.931 | 2.98× | 1.17× | 23.5% | 1.001 | 1.027 |

### 8 threads

Lower bound from the measured single-tx times: 4.44x over one thread. M = (T − A) / (T − L) per block, averaged: T one thread, A this run, L the longest tx alone. Exec time: time spent executing txs, summed over threads, over their single-tx time. Idle: share of thread time not executing a tx (queue, barrier, and the uneven finish).

| order | Mgas/s | speedup vs 1 thread | vs block order | M | exec time: small txs | exec time: rest | idle | model on measured times: makespan/bound | model on gas: makespan/bound |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| block order — OLS (Reth, Geth, Besu) | 8287 | 3.58x | +0.0% | 0.903 | 2.70× | 1.30× | 42.2% | 1.188 | 1.198 |
| shuffled (control: block order without its locality) | 8225 | 3.55x | -0.7% | 0.902 | 2.31× | 1.28× | 43.9% | 1.207 | 1.222 |
| gasLimit > 4M first (Besu PR #11916) | 8840 | 3.82x | +6.7% | 0.924 | 2.52× | 1.30× | 38.6% | 1.130 | 1.094 |
| gasLimit desc (Ethrex, Nethermind) | 9099 | 3.93x | +9.8% | 0.937 | 3.67× | 1.32× | 33.7% | 1.047 | 1.002 |
| gasLimit desc, same contract kept apart | 9087 | 3.93x | +9.7% | 0.938 | 3.44× | 1.31× | 34.4% | 1.052 | 1.012 |
| balance-diff desc | 9159 | 3.96x | +10.5% | 0.939 | 3.86× | 1.33× | 32.5% | 1.041 | 1.002 |
| GARET prediction desc | 9016 | 3.90x | +8.8% | 0.934 | 3.65× | 1.32× | 34.2% | 1.052 | 1.016 |
| oracle gasUsed desc | 9238 | 3.99x | +11.5% | 0.941 | 3.91× | 1.32× | 31.9% | 1.036 | 1.002 |
| oracle measured time desc | 9305 | 4.02x | +12.3% | 0.944 | 4.29× | 1.33× | 30.5% | 1.000 | 1.026 |

### 12 threads

Lower bound from the measured single-tx times: 4.59x over one thread. M = (T − A) / (T − L) per block, averaged: T one thread, A this run, L the longest tx alone. Exec time: time spent executing txs, summed over threads, over their single-tx time. Idle: share of thread time not executing a tx (queue, barrier, and the uneven finish).

| order | Mgas/s | speedup vs 1 thread | vs block order | M | exec time: small txs | exec time: rest | idle | model on measured times: makespan/bound | model on gas: makespan/bound |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| block order — OLS (Reth, Geth, Besu) | 8697 | 3.76x | +0.0% | 0.919 | 3.74× | 1.47× | 53.4% | 1.149 | 1.201 |
| shuffled (control: block order without its locality) | 8587 | 3.71x | -1.3% | 0.916 | 3.22× | 1.45× | 55.0% | 1.164 | 1.216 |
| gasLimit > 4M first (Besu PR #11916) | 9098 | 3.93x | +4.6% | 0.933 | 3.57× | 1.48× | 51.0% | 1.106 | 1.120 |
| gasLimit desc (Ethrex, Nethermind) | 9307 | 4.02x | +7.0% | 0.946 | 4.92× | 1.53× | 46.7% | 1.036 | 1.002 |
| gasLimit desc, same contract kept apart | 9192 | 3.97x | +5.7% | 0.942 | 4.52× | 1.52× | 48.0% | 1.040 | 1.015 |
| balance-diff desc | 9367 | 4.05x | +7.7% | 0.946 | 5.18× | 1.53× | 45.8% | 1.031 | 1.003 |
| GARET prediction desc | 9264 | 4.00x | +6.5% | 0.943 | 4.89× | 1.53× | 47.0% | 1.041 | 1.015 |
| oracle gasUsed desc | 9553 | 4.13x | +9.8% | 0.950 | 5.21× | 1.53× | 44.9% | 1.028 | 1.002 |
| oracle measured time desc | 9640 | 4.17x | +10.8% | 0.955 | 5.70× | 1.54× | 43.2% | 1.000 | 1.031 |
