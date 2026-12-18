## Wall-clock check (revm, in memory, 12 threads available)

- input: data/exec-26588874.jsonl; evaluated blocks: 300 (1 mainnet block(s) merged into each), 69213 txs; contract code shared between txs, as revm and clients cache it
- EVM: built for every tx
- txs claimed from the shared counter: 1 at a time
- thread QoS: unchanged
- re-execution matches the receipt: gas used 99.99% of txs, success flag 100.00%
- one thread, each tx alone (median of 5): 2458 Mgas/s; whole block in order: 2358 Mgas/s
- refunds: 26.9% of txs, Σ refund 6.39% of Σ gas used; EIP-8037 model: 32.1% of txs create state, extra state gas 70.6% of Σ gas used
- gas as a time proxy, Σ|time − gas·T/G| / T per block: 58.4%
- small txs (gasUsed ≤ 60000): 4% of the single-tx time; whole blocks on one thread take 1.16× (small) and 1.04× (rest) their single-tx time
- slower than their gas says (callee:selector, Σ excess share of block time, ns/gas vs window):
  - `0x0000000071727De22E5E9d8BAf0edAc6f37da032:765e827f`: 4.12 blocks' worth, 1.7× the average ns/gas
  - `0xE37A2663Cc9c119BA41572C40fAb0bbb23a5402f:5de4c42e`: 3.44 blocks' worth, 10.3× the average ns/gas
  - `0x66a9893cC07D91D95644AEDD05D03f95e1dBA8Af:3593564c`: 2.97 blocks' worth, 1.3× the average ns/gas
  - `0x169332Ae7D143E4B5c6baEdb2FEF77BFBdDB4011:8cae1374`: 2.55 blocks' worth, 1.2× the average ns/gas
  - `0x3B4D794a66304F130a4Db8F2551B0070dfCf5ca7:23ff50e1`: 2.46 blocks' worth, 13.1× the average ns/gas
- first execution of each tx vs the median of the next 5 (cold vs warm caches): small 1.21×, rest 1.07×

### 4 threads

Lower bound from the measured single-tx times: 3.40x over one thread. M = (T − A) / (T − L) per block, averaged: T one thread, A this run, L the longest tx alone. Exec time: time spent executing txs, summed over threads, over their single-tx time. Idle: share of thread time not executing a tx (queue, barrier, and the uneven finish).

| order | Mgas/s | speedup vs 1 thread | vs block order | M | exec time: small txs | exec time: rest | idle | model on measured times: makespan/bound | model on gas: makespan/bound |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| block order — OLS (Reth, Geth, Besu) | 6838 | 2.90x | +0.0% | 0.825 | 1.67× | 1.12× | 20.3% | 1.130 | 1.107 |
| shuffled (control: block order without its locality) | 6663 | 2.83x | -2.6% | 0.815 | 1.53× | 1.12× | 22.9% | 1.159 | 1.129 |
| gasLimit > 4M first (Besu PR #11916) | 7182 | 3.05x | +5.0% | 0.847 | 1.58× | 1.12× | 16.4% | 1.079 | 1.043 |
| gasLimit desc (Ethrex, Nethermind) | 7337 | 3.11x | +7.3% | 0.859 | 2.15× | 1.13× | 12.6% | 1.026 | 1.001 |
| gasLimit desc, same contract kept apart | 7346 | 3.11x | +7.4% | 0.860 | 2.10× | 1.13× | 12.7% | 1.025 | 1.002 |
| gasLimit desc, heavy and light alternated | 7397 | 3.14x | +8.2% | 0.862 | 1.68× | 1.13× | 13.6% | 1.032 | 1.003 |
| balance-diff desc | 7377 | 3.13x | +7.9% | 0.861 | 2.21× | 1.13× | 11.9% | 1.019 | 1.001 |
| GARET prediction desc | 7353 | 3.12x | +7.5% | 0.859 | 2.17× | 1.13× | 12.4% | 1.026 | 1.010 |
| oracle gasUsed desc (= C, gas used from the BAL) | 7383 | 3.13x | +8.0% | 0.861 | 2.23× | 1.13× | 11.8% | 1.016 | 1.001 |
| oracle measured time desc | 7375 | 3.13x | +7.9% | 0.861 | 2.34× | 1.13× | 11.3% | 1.000 | 1.014 |
| pre-refund gas desc (EIP-7778 block gas) | 7364 | 3.12x | +7.7% | 0.860 | 2.24× | 1.13× | 11.8% | 1.014 | 1.001 |
| gas used with EIP-8037 state gas desc (model) | 7383 | 3.13x | +8.0% | 0.861 | 2.11× | 1.13× | 12.2% | 1.023 | 1.001 |

### 8 threads

Lower bound from the measured single-tx times: 4.41x over one thread. M = (T − A) / (T − L) per block, averaged: T one thread, A this run, L the longest tx alone. Exec time: time spent executing txs, summed over threads, over their single-tx time. Idle: share of thread time not executing a tx (queue, barrier, and the uneven finish).

| order | Mgas/s | speedup vs 1 thread | vs block order | M | exec time: small txs | exec time: rest | idle | model on measured times: makespan/bound | model on gas: makespan/bound |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| block order — OLS (Reth, Geth, Besu) | 8341 | 3.54x | +0.0% | 0.902 | 2.64× | 1.30× | 42.5% | 1.187 | 1.198 |
| shuffled (control: block order without its locality) | 8277 | 3.51x | -0.8% | 0.901 | 2.30× | 1.29× | 44.0% | 1.207 | 1.222 |
| gasLimit > 4M first (Besu PR #11916) | 8934 | 3.79x | +7.1% | 0.926 | 2.48× | 1.30× | 38.5% | 1.129 | 1.094 |
| gasLimit desc (Ethrex, Nethermind) | 9131 | 3.87x | +9.5% | 0.936 | 3.61× | 1.32× | 34.0% | 1.047 | 1.002 |
| gasLimit desc, same contract kept apart | 9116 | 3.87x | +9.3% | 0.937 | 3.38× | 1.32× | 34.6% | 1.051 | 1.012 |
| gasLimit desc, heavy and light alternated | 9181 | 3.89x | +10.1% | 0.937 | 2.51× | 1.32× | 35.9% | 1.052 | 1.004 |
| balance-diff desc | 9222 | 3.91x | +10.6% | 0.939 | 3.77× | 1.33× | 32.6% | 1.042 | 1.002 |
| GARET prediction desc | 9167 | 3.89x | +9.9% | 0.938 | 3.58× | 1.33× | 33.6% | 1.052 | 1.016 |
| oracle gasUsed desc (= C, gas used from the BAL) | 9289 | 3.94x | +11.4% | 0.942 | 3.79× | 1.33× | 32.2% | 1.037 | 1.002 |
| oracle measured time desc | 9393 | 3.98x | +12.6% | 0.945 | 4.16× | 1.34× | 30.5% | 1.000 | 1.026 |
| pre-refund gas desc (EIP-7778 block gas) | 9222 | 3.91x | +10.6% | 0.940 | 3.84× | 1.33× | 32.7% | 1.039 | 1.002 |
| gas used with EIP-8037 state gas desc (model) | 9256 | 3.93x | +11.0% | 0.941 | 3.49× | 1.32× | 33.4% | 1.038 | 1.002 |

### 12 threads

Lower bound from the measured single-tx times: 4.57x over one thread. M = (T − A) / (T − L) per block, averaged: T one thread, A this run, L the longest tx alone. Exec time: time spent executing txs, summed over threads, over their single-tx time. Idle: share of thread time not executing a tx (queue, barrier, and the uneven finish).

| order | Mgas/s | speedup vs 1 thread | vs block order | M | exec time: small txs | exec time: rest | idle | model on measured times: makespan/bound | model on gas: makespan/bound |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| block order — OLS (Reth, Geth, Besu) | 8730 | 3.70x | +0.0% | 0.918 | 3.69× | 1.47× | 53.8% | 1.149 | 1.201 |
| shuffled (control: block order without its locality) | 8695 | 3.69x | -0.4% | 0.917 | 3.19× | 1.45× | 55.1% | 1.165 | 1.216 |
| gasLimit > 4M first (Besu PR #11916) | 9279 | 3.93x | +6.3% | 0.938 | 3.53× | 1.49× | 50.6% | 1.106 | 1.120 |
| gasLimit desc (Ethrex, Nethermind) | 9412 | 3.99x | +7.8% | 0.945 | 4.83× | 1.53× | 46.7% | 1.036 | 1.002 |
| gasLimit desc, same contract kept apart | 9380 | 3.98x | +7.4% | 0.946 | 4.46× | 1.52× | 47.6% | 1.040 | 1.015 |
| gasLimit desc, heavy and light alternated | 9379 | 3.98x | +7.4% | 0.946 | 3.29× | 1.52× | 49.4% | 1.040 | 1.005 |
| balance-diff desc | 9553 | 4.05x | +9.4% | 0.951 | 5.10× | 1.53× | 45.6% | 1.031 | 1.003 |
| GARET prediction desc | 9458 | 4.01x | +8.3% | 0.946 | 4.78× | 1.52× | 46.7% | 1.041 | 1.015 |
| oracle gasUsed desc (= C, gas used from the BAL) | 9621 | 4.08x | +10.2% | 0.953 | 5.14× | 1.53× | 45.2% | 1.028 | 1.002 |
| oracle measured time desc | 9728 | 4.12x | +11.4% | 0.955 | 5.63× | 1.54× | 43.5% | 1.000 | 1.031 |
| pre-refund gas desc (EIP-7778 block gas) | 9498 | 4.03x | +8.8% | 0.949 | 5.17× | 1.53× | 45.7% | 1.029 | 1.002 |
| gas used with EIP-8037 state gas desc (model) | 9495 | 4.03x | +8.8% | 0.950 | 4.68× | 1.53× | 46.5% | 1.029 | 1.002 |
