## Wall-clock check (revm, in memory, 12 threads available)

- input: data/exec-26588874.jsonl; evaluated blocks: 300 (1 mainnet block(s) merged into each), 69213 txs; contract code shared between txs, as revm and clients cache it
- EVM: built for every tx
- re-execution matches the receipt: gas used 99.99% of txs, success flag 100.00%
- one thread, each tx alone (median of 5): 2400 Mgas/s; whole block in order: 2267 Mgas/s
- gas as a time proxy, Σ|time − gas·T/G| / T per block: 58.1%
- small txs (gasUsed ≤ 60000): 4% of the single-tx time; whole blocks on one thread take 1.20× (small) and 1.06× (rest) their single-tx time
- slower than their gas says (callee:selector, Σ excess share of block time, ns/gas vs window):
  - `0x0000000071727De22E5E9d8BAf0edAc6f37da032:765e827f`: 4.03 blocks' worth, 1.7× the average ns/gas
  - `0xE37A2663Cc9c119BA41572C40fAb0bbb23a5402f:5de4c42e`: 3.40 blocks' worth, 10.0× the average ns/gas
  - `0x66a9893cC07D91D95644AEDD05D03f95e1dBA8Af:3593564c`: 2.90 blocks' worth, 1.3× the average ns/gas
  - `0x169332Ae7D143E4B5c6baEdb2FEF77BFBdDB4011:8cae1374`: 2.82 blocks' worth, 1.2× the average ns/gas
  - `0x3B4D794a66304F130a4Db8F2551B0070dfCf5ca7:23ff50e1`: 2.43 blocks' worth, 13.1× the average ns/gas

### 4 threads

Lower bound from the measured single-tx times: 3.41x over one thread. M = (T − A) / (T − L) per block, averaged: T one thread, A this run, L the longest tx alone. Exec time: time spent executing txs, summed over threads, over their single-tx time. Idle: share of thread time not executing a tx (queue, barrier, and the uneven finish).

| order | Mgas/s | speedup vs 1 thread | vs block order | M | exec time: small txs | exec time: rest | idle | model on measured times: makespan/bound | model on gas: makespan/bound |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| block order — OLS (Reth, Geth, Besu) | 6685 | 2.95x | +0.0% | 0.828 | 1.68× | 1.13× | 20.0% | 1.131 | 1.107 |
| shuffled (control: block order without its locality) | 6518 | 2.87x | -2.5% | 0.820 | 1.54× | 1.12× | 22.7% | 1.160 | 1.129 |
| gasLimit > 4M first (Besu PR #11916) | 7039 | 3.10x | +5.3% | 0.851 | 1.60× | 1.12× | 16.2% | 1.079 | 1.043 |
| gasLimit desc (Ethrex, Nethermind) | 7189 | 3.17x | +7.5% | 0.863 | 2.16× | 1.13× | 12.4% | 1.025 | 1.001 |
| gasLimit desc, same contract kept apart | 7203 | 3.18x | +7.7% | 0.864 | 2.11× | 1.12× | 12.6% | 1.025 | 1.002 |
| gasLimit desc, heavy and light alternated | 7255 | 3.20x | +8.5% | 0.867 | 1.69× | 1.13× | 13.1% | 1.031 | 1.003 |
| balance-diff desc | 7229 | 3.19x | +8.1% | 0.865 | 2.22× | 1.13× | 11.7% | 1.019 | 1.001 |
| GARET prediction desc | 7211 | 3.18x | +7.9% | 0.864 | 2.17× | 1.12× | 12.2% | 1.025 | 1.010 |
| oracle gasUsed desc | 7237 | 3.19x | +8.2% | 0.866 | 2.24× | 1.12× | 11.7% | 1.016 | 1.001 |
| oracle measured time desc | 7230 | 3.19x | +8.2% | 0.865 | 2.35× | 1.13× | 11.2% | 1.000 | 1.014 |

### 8 threads

Lower bound from the measured single-tx times: 4.43x over one thread. M = (T − A) / (T − L) per block, averaged: T one thread, A this run, L the longest tx alone. Exec time: time spent executing txs, summed over threads, over their single-tx time. Idle: share of thread time not executing a tx (queue, barrier, and the uneven finish).

| order | Mgas/s | speedup vs 1 thread | vs block order | M | exec time: small txs | exec time: rest | idle | model on measured times: makespan/bound | model on gas: makespan/bound |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| block order — OLS (Reth, Geth, Besu) | 8125 | 3.58x | +0.0% | 0.903 | 2.64× | 1.30× | 42.6% | 1.187 | 1.198 |
| shuffled (control: block order without its locality) | 8079 | 3.56x | -0.6% | 0.903 | 2.33× | 1.29× | 43.7% | 1.206 | 1.222 |
| gasLimit > 4M first (Besu PR #11916) | 8687 | 3.83x | +6.9% | 0.925 | 2.52× | 1.31× | 38.3% | 1.129 | 1.094 |
| gasLimit desc (Ethrex, Nethermind) | 8909 | 3.93x | +9.7% | 0.937 | 3.55× | 1.33× | 33.8% | 1.046 | 1.002 |
| gasLimit desc, same contract kept apart | 8893 | 3.92x | +9.5% | 0.938 | 3.33× | 1.33× | 34.4% | 1.051 | 1.012 |
| gasLimit desc, heavy and light alternated | 8953 | 3.95x | +10.2% | 0.939 | 2.53× | 1.33× | 35.8% | 1.051 | 1.004 |
| balance-diff desc | 8991 | 3.97x | +10.7% | 0.941 | 3.69× | 1.34× | 32.7% | 1.040 | 1.002 |
| GARET prediction desc | 8916 | 3.93x | +9.7% | 0.937 | 3.54× | 1.33× | 33.8% | 1.052 | 1.016 |
| oracle gasUsed desc | 9040 | 3.99x | +11.3% | 0.942 | 3.73× | 1.33× | 32.3% | 1.036 | 1.002 |
| oracle measured time desc | 9172 | 4.05x | +12.9% | 0.945 | 4.10× | 1.34× | 30.4% | 1.000 | 1.026 |

### 12 threads

Lower bound from the measured single-tx times: 4.57x over one thread. M = (T − A) / (T − L) per block, averaged: T one thread, A this run, L the longest tx alone. Exec time: time spent executing txs, summed over threads, over their single-tx time. Idle: share of thread time not executing a tx (queue, barrier, and the uneven finish).

| order | Mgas/s | speedup vs 1 thread | vs block order | M | exec time: small txs | exec time: rest | idle | model on measured times: makespan/bound | model on gas: makespan/bound |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| block order — OLS (Reth, Geth, Besu) | 8529 | 3.76x | +0.0% | 0.920 | 3.67× | 1.47× | 53.7% | 1.148 | 1.201 |
| shuffled (control: block order without its locality) | 8477 | 3.74x | -0.6% | 0.919 | 3.23× | 1.46× | 54.9% | 1.164 | 1.216 |
| gasLimit > 4M first (Besu PR #11916) | 8910 | 3.93x | +4.5% | 0.934 | 3.49× | 1.49× | 51.3% | 1.105 | 1.120 |
| gasLimit desc (Ethrex, Nethermind) | 9131 | 4.03x | +7.0% | 0.945 | 4.56× | 1.54× | 47.1% | 1.036 | 1.002 |
| gasLimit desc, same contract kept apart | 9084 | 4.01x | +6.5% | 0.944 | 4.24× | 1.53× | 48.2% | 1.039 | 1.015 |
| gasLimit desc, heavy and light alternated | 9153 | 4.04x | +7.3% | 0.946 | 3.27× | 1.52× | 49.3% | 1.039 | 1.005 |
| balance-diff desc | 9257 | 4.08x | +8.5% | 0.950 | 4.84× | 1.54× | 45.9% | 1.031 | 1.003 |
| GARET prediction desc | 9207 | 4.06x | +7.9% | 0.947 | 4.55× | 1.54× | 46.7% | 1.041 | 1.015 |
| oracle gasUsed desc | 9231 | 4.07x | +8.2% | 0.948 | 4.86× | 1.54× | 46.1% | 1.028 | 1.002 |
| oracle measured time desc | 9438 | 4.16x | +10.7% | 0.957 | 5.27× | 1.55× | 44.0% | 1.000 | 1.031 |
