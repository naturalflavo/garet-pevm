## Wall-clock check (revm, in memory, 12 threads available)

- input: data/exec-26588874.jsonl; evaluated blocks: 37 (8 mainnet block(s) merged into each), 68328 txs; contract code shared between txs, as revm and clients cache it
- EVM: built for every tx
- re-execution matches the receipt: gas used 99.99% of txs, success flag 100.00%
- one thread, each tx alone (median of 5): 2410 Mgas/s; whole block in order: 2259 Mgas/s
- gas as a time proxy, Σ|time − gas·T/G| / T per block: 58.1%
- small txs (gasUsed ≤ 60000): 4% of the single-tx time; whole blocks on one thread take 1.22× (small) and 1.07× (rest) their single-tx time
- slower than their gas says (callee:selector, Σ excess share of block time, ns/gas vs window):
  - `0xBa08ef4193a12BE61A768fd96e625b541702828F:656a7675`: 0.75 blocks' worth, 12.4× the average ns/gas
  - `0xE37A2663Cc9c119BA41572C40fAb0bbb23a5402f:5de4c42e`: 0.54 blocks' worth, 9.9× the average ns/gas
  - `0x0000000071727De22E5E9d8BAf0edAc6f37da032:765e827f`: 0.47 blocks' worth, 1.7× the average ns/gas
  - `0x169332Ae7D143E4B5c6baEdb2FEF77BFBdDB4011:8cae1374`: 0.41 blocks' worth, 1.3× the average ns/gas
  - `0x3B4D794a66304F130a4Db8F2551B0070dfCf5ca7:23ff50e1`: 0.35 blocks' worth, 12.9× the average ns/gas

### 4 threads

Lower bound from the measured single-tx times: 3.94x over one thread. M = (T − A) / (T − L) per block, averaged: T one thread, A this run, L the longest tx alone. Exec time: time spent executing txs, summed over threads, over their single-tx time. Idle: share of thread time not executing a tx (queue, barrier, and the uneven finish).

| order | Mgas/s | speedup vs 1 thread | vs block order | M | exec time: small txs | exec time: rest | idle | model on measured times: makespan/bound | model on gas: makespan/bound |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| block order — OLS (Reth, Geth, Besu) | 8174 | 3.62x | +0.0% | 0.773 | 1.59× | 1.14× | 2.1% | 1.023 | 1.019 |
| shuffled (control: block order without its locality) | 7975 | 3.53x | -2.4% | 0.766 | 1.60× | 1.15× | 3.6% | 1.053 | 1.023 |
| gasLimit > 4M first (Besu PR #11916) | 8238 | 3.65x | +0.8% | 0.775 | 1.66× | 1.14× | 0.5% | 1.012 | 1.004 |
| gasLimit desc (Ethrex, Nethermind) | 8100 | 3.59x | -0.9% | 0.769 | 2.33× | 1.14× | 0.3% | 1.000 | 1.000 |
| gasLimit desc, same contract kept apart | 8102 | 3.59x | -0.9% | 0.769 | 2.28× | 1.13× | 0.7% | 1.000 | 1.000 |
| gasLimit desc, heavy and light alternated | 8245 | 3.65x | +0.9% | 0.775 | 1.79× | 1.13× | 0.7% | 1.000 | 1.000 |
| balance-diff desc | 8071 | 3.57x | -1.3% | 0.768 | 2.38× | 1.14× | 0.4% | 1.000 | 1.000 |
| GARET prediction desc | 8079 | 3.58x | -1.2% | 0.769 | 2.33× | 1.15× | -0.8% | 1.002 | 1.000 |
| oracle gasUsed desc | 8059 | 3.57x | -1.4% | 0.768 | 2.41× | 1.15× | -0.7% | 1.000 | 1.000 |
| oracle measured time desc | 8059 | 3.57x | -1.4% | 0.768 | 2.41× | 1.15× | -0.6% | 1.000 | 1.000 |

### 8 threads

Lower bound from the measured single-tx times: 7.21x over one thread. M = (T − A) / (T − L) per block, averaged: T one thread, A this run, L the longest tx alone. Exec time: time spent executing txs, summed over threads, over their single-tx time. Idle: share of thread time not executing a tx (queue, barrier, and the uneven finish).

| order | Mgas/s | speedup vs 1 thread | vs block order | M | exec time: small txs | exec time: rest | idle | model on measured times: makespan/bound | model on gas: makespan/bound |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| block order — OLS (Reth, Geth, Besu) | 12176 | 5.39x | +0.0% | 0.871 | 2.24× | 1.35× | 12.6% | 1.103 | 1.076 |
| shuffled (control: block order without its locality) | 11691 | 5.18x | -4.0% | 0.864 | 2.06× | 1.33× | 17.3% | 1.170 | 1.096 |
| gasLimit > 4M first (Besu PR #11916) | 12579 | 5.57x | +3.3% | 0.877 | 2.30× | 1.36× | 8.8% | 1.046 | 1.019 |
| gasLimit desc (Ethrex, Nethermind) | 12375 | 5.48x | +1.6% | 0.874 | 4.02× | 1.36× | 5.6% | 1.001 | 1.000 |
| gasLimit desc, same contract kept apart | 12448 | 5.51x | +2.2% | 0.875 | 3.96× | 1.35× | 5.9% | 1.001 | 1.000 |
| gasLimit desc, heavy and light alternated | 12780 | 5.66x | +5.0% | 0.880 | 2.65× | 1.36× | 6.3% | 1.003 | 1.001 |
| balance-diff desc | 12267 | 5.43x | +0.7% | 0.872 | 4.19× | 1.36× | 5.7% | 1.000 | 1.000 |
| GARET prediction desc | 12343 | 5.47x | +1.4% | 0.873 | 4.07× | 1.36× | 5.8% | 1.006 | 1.001 |
| oracle gasUsed desc | 12316 | 5.45x | +1.1% | 0.873 | 4.21× | 1.36× | 5.7% | 1.000 | 1.000 |
| oracle measured time desc | 12194 | 5.40x | +0.1% | 0.871 | 4.28× | 1.36× | 6.2% | 1.000 | 1.000 |

### 12 threads

Lower bound from the measured single-tx times: 9.70x over one thread. M = (T − A) / (T − L) per block, averaged: T one thread, A this run, L the longest tx alone. Exec time: time spent executing txs, summed over threads, over their single-tx time. Idle: share of thread time not executing a tx (queue, barrier, and the uneven finish).

| order | Mgas/s | speedup vs 1 thread | vs block order | M | exec time: small txs | exec time: rest | idle | model on measured times: makespan/bound | model on gas: makespan/bound |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| block order — OLS (Reth, Geth, Besu) | 13945 | 6.17x | +0.0% | 0.897 | 2.94× | 1.61× | 19.8% | 1.175 | 1.153 |
| shuffled (control: block order without its locality) | 13367 | 5.92x | -4.1% | 0.890 | 2.72× | 1.59× | 24.4% | 1.274 | 1.187 |
| gasLimit > 4M first (Besu PR #11916) | 14378 | 6.37x | +3.1% | 0.902 | 2.91× | 1.63× | 16.1% | 1.096 | 1.038 |
| gasLimit desc (Ethrex, Nethermind) | 14171 | 6.27x | +1.6% | 0.899 | 5.45× | 1.65× | 11.2% | 1.007 | 1.000 |
| gasLimit desc, same contract kept apart | 14217 | 6.29x | +1.9% | 0.900 | 5.43× | 1.64× | 11.6% | 1.004 | 1.000 |
| gasLimit desc, heavy and light alternated | 14785 | 6.55x | +6.0% | 0.907 | 3.46× | 1.65× | 11.5% | 1.012 | 1.001 |
| balance-diff desc | 14216 | 6.29x | +1.9% | 0.900 | 5.77× | 1.64× | 10.5% | 1.000 | 1.001 |
| GARET prediction desc | 14191 | 6.28x | +1.8% | 0.900 | 5.64× | 1.64× | 11.2% | 1.016 | 1.012 |
| oracle gasUsed desc | 14280 | 6.32x | +2.4% | 0.900 | 5.84× | 1.65× | 9.6% | 1.000 | 1.001 |
| oracle measured time desc | 14223 | 6.30x | +2.0% | 0.900 | 5.95× | 1.64× | 10.2% | 1.000 | 1.002 |
