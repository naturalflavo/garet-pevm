## Wall-clock check (revm, in memory, 12 threads available)

- input: data/exec-26588874.jsonl; evaluated blocks: 300 (1 mainnet block(s) merged into each), 69213 txs; contract code shared between txs, as revm and clients cache it
- re-execution matches the receipt: gas used 99.99% of txs, success flag 100.00%
- one thread, each tx alone (median of 5): 2435 Mgas/s; whole block in order: 2317 Mgas/s
- gas as a time proxy, Σ|time − gas·T/G| / T per block: 58.3%
- small txs (gasUsed ≤ 60000): 4% of the single-tx time; whole blocks on one thread take 1.18× (small) and 1.05× (rest) their single-tx time
- slower than their gas says (callee:selector, Σ excess share of block time, ns/gas vs window):
  - `0x0000000071727De22E5E9d8BAf0edAc6f37da032:765e827f`: 4.08 blocks' worth, 1.7× the average ns/gas
  - `0xE37A2663Cc9c119BA41572C40fAb0bbb23a5402f:5de4c42e`: 3.40 blocks' worth, 9.9× the average ns/gas
  - `0x169332Ae7D143E4B5c6baEdb2FEF77BFBdDB4011:8cae1374`: 3.00 blocks' worth, 1.3× the average ns/gas
  - `0x66a9893cC07D91D95644AEDD05D03f95e1dBA8Af:3593564c`: 2.95 blocks' worth, 1.3× the average ns/gas
  - `0x3B4D794a66304F130a4Db8F2551B0070dfCf5ca7:23ff50e1`: 2.43 blocks' worth, 13.1× the average ns/gas

### 4 threads

Lower bound from the measured single-tx times: 3.40x over one thread. M = (T − A) / (T − L) per block, averaged: T one thread, A this run, L the longest tx alone. Exec time: time spent executing txs, summed over threads, over their single-tx time. Idle: share of thread time not executing a tx (queue, barrier, and the uneven finish).

| order | Mgas/s | speedup vs 1 thread | vs block order | M | exec time: small txs | exec time: rest | idle | model on measured times: makespan/bound | model on gas: makespan/bound |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| block order — OLS (Reth, Geth, Besu) | 6756 | 2.92x | +0.0% | 0.826 | 1.69× | 1.12× | 20.5% | 1.131 | 1.107 |
| shuffled (control: block order without its locality) | 6585 | 2.84x | -2.5% | 0.816 | 1.54× | 1.12× | 23.2% | 1.158 | 1.129 |
| gasLimit > 4M first (Besu PR #11916) | 7110 | 3.07x | +5.2% | 0.848 | 1.60× | 1.12× | 16.6% | 1.080 | 1.043 |
| gasLimit desc (Ethrex, Nethermind) | 7263 | 3.13x | +7.5% | 0.861 | 2.18× | 1.13× | 12.8% | 1.026 | 1.001 |
| gasLimit desc, same contract kept apart | 7276 | 3.14x | +7.7% | 0.861 | 2.12× | 1.12× | 12.9% | 1.025 | 1.002 |
| gasLimit desc, heavy and light alternated | 7328 | 3.16x | +8.5% | 0.865 | 1.70× | 1.12× | 13.6% | 1.032 | 1.003 |
| balance-diff desc | 7295 | 3.15x | +8.0% | 0.862 | 2.24× | 1.13× | 12.0% | 1.019 | 1.001 |
| GARET prediction desc | 7280 | 3.14x | +7.8% | 0.861 | 2.20× | 1.13× | 12.4% | 1.025 | 1.010 |
| oracle gasUsed desc | 7305 | 3.15x | +8.1% | 0.863 | 2.26× | 1.13× | 12.0% | 1.016 | 1.001 |
| oracle measured time desc | 7297 | 3.15x | +8.0% | 0.862 | 2.37× | 1.13× | 11.4% | 1.000 | 1.014 |

### 8 threads

Lower bound from the measured single-tx times: 4.40x over one thread. M = (T − A) / (T − L) per block, averaged: T one thread, A this run, L the longest tx alone. Exec time: time spent executing txs, summed over threads, over their single-tx time. Idle: share of thread time not executing a tx (queue, barrier, and the uneven finish).

| order | Mgas/s | speedup vs 1 thread | vs block order | M | exec time: small txs | exec time: rest | idle | model on measured times: makespan/bound | model on gas: makespan/bound |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| block order — OLS (Reth, Geth, Besu) | 8242 | 3.56x | +0.0% | 0.903 | 2.67× | 1.30× | 42.7% | 1.189 | 1.198 |
| shuffled (control: block order without its locality) | 8134 | 3.51x | -1.3% | 0.900 | 2.33× | 1.28× | 44.6% | 1.206 | 1.222 |
| gasLimit > 4M first (Besu PR #11916) | 8839 | 3.82x | +7.2% | 0.926 | 2.52× | 1.30× | 38.5% | 1.131 | 1.094 |
| gasLimit desc (Ethrex, Nethermind) | 9082 | 3.92x | +10.2% | 0.938 | 3.64× | 1.33× | 33.6% | 1.046 | 1.002 |
| gasLimit desc, same contract kept apart | 9056 | 3.91x | +9.9% | 0.939 | 3.42× | 1.32× | 34.5% | 1.051 | 1.012 |
| gasLimit desc, heavy and light alternated | 9080 | 3.92x | +10.2% | 0.938 | 2.54× | 1.32× | 36.1% | 1.052 | 1.004 |
| balance-diff desc | 9111 | 3.93x | +10.5% | 0.940 | 3.80× | 1.32× | 33.4% | 1.041 | 1.002 |
| GARET prediction desc | 9035 | 3.90x | +9.6% | 0.937 | 3.62× | 1.32× | 34.2% | 1.051 | 1.016 |
| oracle gasUsed desc | 9185 | 3.96x | +11.4% | 0.942 | 3.83× | 1.32× | 32.8% | 1.036 | 1.002 |
| oracle measured time desc | 9247 | 3.99x | +12.2% | 0.945 | 4.20× | 1.33× | 31.1% | 1.000 | 1.026 |

### 12 threads

Lower bound from the measured single-tx times: 4.55x over one thread. M = (T − A) / (T − L) per block, averaged: T one thread, A this run, L the longest tx alone. Exec time: time spent executing txs, summed over threads, over their single-tx time. Idle: share of thread time not executing a tx (queue, barrier, and the uneven finish).

| order | Mgas/s | speedup vs 1 thread | vs block order | M | exec time: small txs | exec time: rest | idle | model on measured times: makespan/bound | model on gas: makespan/bound |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| block order — OLS (Reth, Geth, Besu) | 8583 | 3.70x | +0.0% | 0.916 | 3.75× | 1.46× | 54.2% | 1.148 | 1.201 |
| shuffled (control: block order without its locality) | 8532 | 3.68x | -0.6% | 0.916 | 3.25× | 1.46× | 55.3% | 1.163 | 1.216 |
| gasLimit > 4M first (Besu PR #11916) | 9125 | 3.94x | +6.3% | 0.937 | 3.54× | 1.47× | 51.2% | 1.105 | 1.120 |
| gasLimit desc (Ethrex, Nethermind) | 9306 | 4.02x | +8.4% | 0.947 | 4.85× | 1.52× | 47.0% | 1.036 | 1.002 |
| gasLimit desc, same contract kept apart | 9267 | 4.00x | +8.0% | 0.947 | 4.51× | 1.51× | 48.0% | 1.040 | 1.015 |
| gasLimit desc, heavy and light alternated | 9362 | 4.04x | +9.1% | 0.949 | 3.33× | 1.51× | 49.1% | 1.039 | 1.005 |
| balance-diff desc | 9444 | 4.08x | +10.0% | 0.950 | 5.15× | 1.52× | 45.8% | 1.031 | 1.003 |
| GARET prediction desc | 9245 | 3.99x | +7.7% | 0.944 | 4.82× | 1.52× | 47.4% | 1.041 | 1.015 |
| oracle gasUsed desc | 9452 | 4.08x | +10.1% | 0.952 | 5.16× | 1.53× | 45.6% | 1.028 | 1.002 |
| oracle measured time desc | 9589 | 4.14x | +11.7% | 0.957 | 5.69× | 1.54× | 43.7% | 1.000 | 1.031 |
