## Wall-clock check (revm, in memory, 12 threads available)

- input: data/exec-26588874.jsonl; evaluated blocks: 300 (1 mainnet block(s) merged into each), 69213 txs; contract code shared between txs, as revm and clients cache it
- EVM: one per thread, reused for every tx (--reuse-evm)
- re-execution matches the receipt: gas used 99.99% of txs, success flag 100.00%
- one thread, each tx alone (median of 5): 2410 Mgas/s; whole block in order: 2267 Mgas/s
- gas as a time proxy, Σ|time − gas·T/G| / T per block: 62.2%
- small txs (gasUsed ≤ 60000): 3% of the single-tx time; whole blocks on one thread take 1.30× (small) and 1.07× (rest) their single-tx time
- slower than their gas says (callee:selector, Σ excess share of block time, ns/gas vs window):
  - `0x0000000071727De22E5E9d8BAf0edAc6f37da032:765e827f`: 4.37 blocks' worth, 1.7× the average ns/gas
  - `0xE37A2663Cc9c119BA41572C40fAb0bbb23a5402f:5de4c42e`: 3.51 blocks' worth, 10.2× the average ns/gas
  - `0x169332Ae7D143E4B5c6baEdb2FEF77BFBdDB4011:8cae1374`: 3.09 blocks' worth, 1.3× the average ns/gas
  - `0x66a9893cC07D91D95644AEDD05D03f95e1dBA8Af:3593564c`: 3.06 blocks' worth, 1.3× the average ns/gas
  - `0x3B4D794a66304F130a4Db8F2551B0070dfCf5ca7:23ff50e1`: 2.51 blocks' worth, 13.8× the average ns/gas

### 4 threads

Lower bound from the measured single-tx times: 3.36x over one thread. M = (T − A) / (T − L) per block, averaged: T one thread, A this run, L the longest tx alone. Exec time: time spent executing txs, summed over threads, over their single-tx time. Idle: share of thread time not executing a tx (queue, barrier, and the uneven finish).

| order | Mgas/s | speedup vs 1 thread | vs block order | M | exec time: small txs | exec time: rest | idle | model on measured times: makespan/bound | model on gas: makespan/bound |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| block order — OLS (Reth, Geth, Besu) | 6629 | 2.92x | +0.0% | 0.834 | 1.46× | 1.16× | 19.9% | 1.134 | 1.107 |
| shuffled (control: block order without its locality) | 6441 | 2.84x | -2.8% | 0.823 | 1.55× | 1.17× | 21.2% | 1.160 | 1.129 |
| gasLimit > 4M first (Besu PR #11916) | 6981 | 3.08x | +5.3% | 0.859 | 1.44× | 1.16× | 15.5% | 1.081 | 1.043 |
| gasLimit desc (Ethrex, Nethermind) | 7223 | 3.19x | +9.0% | 0.875 | 1.56× | 1.16× | 12.6% | 1.033 | 1.001 |
| gasLimit desc, same contract kept apart | 7210 | 3.18x | +8.8% | 0.876 | 1.53× | 1.16× | 12.6% | 1.032 | 1.002 |
| gasLimit desc, heavy and light alternated | 7205 | 3.18x | +8.7% | 0.874 | 1.49× | 1.16× | 12.7% | 1.036 | 1.003 |
| balance-diff desc | 7241 | 3.19x | +9.2% | 0.875 | 1.54× | 1.16× | 12.2% | 1.027 | 1.001 |
| GARET prediction desc | 7200 | 3.18x | +8.6% | 0.873 | 1.53× | 1.16× | 12.4% | 1.034 | 1.010 |
| oracle gasUsed desc | 7257 | 3.20x | +9.5% | 0.876 | 1.55× | 1.17× | 11.1% | 1.024 | 1.001 |
| oracle measured time desc | 7322 | 3.23x | +10.5% | 0.880 | 1.60× | 1.16× | 10.6% | 1.000 | 1.015 |

### 8 threads

Lower bound from the measured single-tx times: 4.29x over one thread. M = (T − A) / (T − L) per block, averaged: T one thread, A this run, L the longest tx alone. Exec time: time spent executing txs, summed over threads, over their single-tx time. Idle: share of thread time not executing a tx (queue, barrier, and the uneven finish).

| order | Mgas/s | speedup vs 1 thread | vs block order | M | exec time: small txs | exec time: rest | idle | model on measured times: makespan/bound | model on gas: makespan/bound |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| block order — OLS (Reth, Geth, Besu) | 8039 | 3.55x | +0.0% | 0.898 | 2.04× | 1.36× | 42.6% | 1.182 | 1.198 |
| shuffled (control: block order without its locality) | 7909 | 3.49x | -1.6% | 0.898 | 2.06× | 1.34× | 44.2% | 1.200 | 1.222 |
| gasLimit > 4M first (Besu PR #11916) | 8468 | 3.74x | +5.3% | 0.920 | 1.98× | 1.36× | 39.3% | 1.127 | 1.094 |
| gasLimit desc (Ethrex, Nethermind) | 8702 | 3.84x | +8.2% | 0.929 | 2.39× | 1.38× | 36.4% | 1.051 | 1.002 |
| gasLimit desc, same contract kept apart | 8627 | 3.81x | +7.3% | 0.926 | 2.02× | 1.37× | 37.8% | 1.056 | 1.012 |
| gasLimit desc, heavy and light alternated | 8689 | 3.83x | +8.1% | 0.937 | 1.88× | 1.39× | 36.8% | 1.054 | 1.004 |
| balance-diff desc | 8723 | 3.85x | +8.5% | 0.928 | 2.41× | 1.38× | 36.2% | 1.046 | 1.002 |
| GARET prediction desc | 8622 | 3.80x | +7.2% | 0.927 | 2.24× | 1.39× | 36.6% | 1.057 | 1.016 |
| oracle gasUsed desc | 8714 | 3.84x | +8.4% | 0.906 | 2.43× | 1.39× | 35.7% | 1.040 | 1.002 |
| oracle measured time desc | 8851 | 3.90x | +10.1% | 0.918 | 2.84× | 1.40× | 33.7% | 1.000 | 1.026 |

### 12 threads

Lower bound from the measured single-tx times: 4.42x over one thread. M = (T − A) / (T − L) per block, averaged: T one thread, A this run, L the longest tx alone. Exec time: time spent executing txs, summed over threads, over their single-tx time. Idle: share of thread time not executing a tx (queue, barrier, and the uneven finish).

| order | Mgas/s | speedup vs 1 thread | vs block order | M | exec time: small txs | exec time: rest | idle | model on measured times: makespan/bound | model on gas: makespan/bound |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| block order — OLS (Reth, Geth, Besu) | 8383 | 3.70x | +0.0% | 0.923 | 2.62× | 1.54× | 54.5% | 1.141 | 1.201 |
| shuffled (control: block order without its locality) | 8237 | 3.63x | -1.7% | 0.915 | 2.58× | 1.54× | 55.3% | 1.155 | 1.216 |
| gasLimit > 4M first (Besu PR #11916) | 8647 | 3.82x | +3.2% | 0.936 | 2.52× | 1.55× | 52.8% | 1.101 | 1.120 |
| gasLimit desc (Ethrex, Nethermind) | 8871 | 3.91x | +5.8% | 0.946 | 3.07× | 1.62× | 49.0% | 1.039 | 1.002 |
| gasLimit desc, same contract kept apart | 8630 | 3.81x | +2.9% | 0.938 | 2.56× | 1.61× | 51.2% | 1.042 | 1.015 |
| gasLimit desc, heavy and light alternated | 8852 | 3.91x | +5.6% | 0.945 | 2.30× | 1.64× | 49.3% | 1.040 | 1.005 |
| balance-diff desc | 8781 | 3.87x | +4.8% | 0.946 | 3.15× | 1.63× | 49.2% | 1.033 | 1.003 |
| GARET prediction desc | 8846 | 3.90x | +5.5% | 0.943 | 2.90× | 1.62× | 49.4% | 1.043 | 1.015 |
| oracle gasUsed desc | 8882 | 3.92x | +6.0% | 0.948 | 3.13× | 1.61× | 49.1% | 1.031 | 1.002 |
| oracle measured time desc | 9039 | 3.99x | +7.8% | 0.951 | 3.65× | 1.61× | 47.7% | 1.000 | 1.031 |
