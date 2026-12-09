## Wall-clock check (revm, in memory, 12 threads available)

- input: data/exec-26588874.jsonl; evaluated blocks: 37 (8 mainnet block(s) merged into each), 68328 txs; contract code shared between txs, as revm and clients cache it
- re-execution matches the receipt: gas used 99.99% of txs, success flag 100.00%
- one thread, each tx alone (median of 5): 2400 Mgas/s; whole block in order: 2244 Mgas/s
- gas as a time proxy, Σ|time − gas·T/G| / T per block: 57.9%
- small txs (gasUsed ≤ 60000): 4% of the single-tx time; whole blocks on one thread take 1.22× (small) and 1.06× (rest) their single-tx time
- slower than their gas says (callee:selector, Σ excess share of block time, ns/gas vs window):
  - `0xBa08ef4193a12BE61A768fd96e625b541702828F:656a7675`: 0.74 blocks' worth, 12.2× the average ns/gas
  - `0xE37A2663Cc9c119BA41572C40fAb0bbb23a5402f:5de4c42e`: 0.53 blocks' worth, 9.8× the average ns/gas
  - `0x0000000071727De22E5E9d8BAf0edAc6f37da032:765e827f`: 0.48 blocks' worth, 1.7× the average ns/gas
  - `0x169332Ae7D143E4B5c6baEdb2FEF77BFBdDB4011:8cae1374`: 0.38 blocks' worth, 1.2× the average ns/gas
  - `0x3B4D794a66304F130a4Db8F2551B0070dfCf5ca7:23ff50e1`: 0.34 blocks' worth, 12.8× the average ns/gas

### 4 threads

Lower bound from the measured single-tx times: 3.94x over one thread. M = (T − A) / (T − L) per block, averaged: T one thread, A this run, L the longest tx alone. Exec time: time spent executing txs, summed over threads, over their single-tx time. Idle: share of thread time not executing a tx (queue, barrier, and the uneven finish).

| order | Mgas/s | speedup vs 1 thread | vs block order | M | exec time: small txs | exec time: rest | idle | model on measured times: makespan/bound | model on gas: makespan/bound |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| block order — OLS (Reth, Geth, Besu) | 8191 | 3.65x | +0.0% | 0.774 | 1.60× | 1.12× | 2.4% | 1.023 | 1.019 |
| shuffled (control: block order without its locality) | 7999 | 3.57x | -2.3% | 0.767 | 1.54× | 1.12× | 5.4% | 1.051 | 1.023 |
| gasLimit > 4M first (Besu PR #11916) | 8269 | 3.69x | +1.0% | 0.776 | 1.65× | 1.12× | 1.3% | 1.012 | 1.004 |
| gasLimit desc (Ethrex, Nethermind) | 8098 | 3.61x | -1.1% | 0.770 | 2.37× | 1.13× | 0.4% | 1.000 | 1.000 |
| gasLimit desc, same contract kept apart | 8113 | 3.62x | -1.0% | 0.770 | 2.32× | 1.14× | -0.1% | 1.000 | 1.000 |
| gasLimit desc, heavy and light alternated | 8263 | 3.68x | +0.9% | 0.776 | 1.81× | 1.13× | 0.3% | 1.000 | 1.000 |
| balance-diff desc | 8074 | 3.60x | -1.4% | 0.769 | 2.42× | 1.13× | 0.7% | 1.000 | 1.000 |
| GARET prediction desc | 8091 | 3.61x | -1.2% | 0.769 | 2.36× | 1.13× | 0.6% | 1.002 | 1.000 |
| oracle gasUsed desc | 8065 | 3.59x | -1.5% | 0.768 | 2.42× | 1.13× | 0.7% | 1.000 | 1.000 |
| oracle measured time desc | 8060 | 3.59x | -1.6% | 0.768 | 2.44× | 1.13× | 0.7% | 1.000 | 1.000 |

### 8 threads

Lower bound from the measured single-tx times: 7.24x over one thread. M = (T − A) / (T − L) per block, averaged: T one thread, A this run, L the longest tx alone. Exec time: time spent executing txs, summed over threads, over their single-tx time. Idle: share of thread time not executing a tx (queue, barrier, and the uneven finish).

| order | Mgas/s | speedup vs 1 thread | vs block order | M | exec time: small txs | exec time: rest | idle | model on measured times: makespan/bound | model on gas: makespan/bound |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| block order — OLS (Reth, Geth, Besu) | 12347 | 5.50x | +0.0% | 0.873 | 2.22× | 1.32× | 12.4% | 1.102 | 1.076 |
| shuffled (control: block order without its locality) | 11918 | 5.31x | -3.5% | 0.867 | 2.04× | 1.31× | 17.0% | 1.167 | 1.096 |
| gasLimit > 4M first (Besu PR #11916) | 12736 | 5.68x | +3.2% | 0.879 | 2.26× | 1.32× | 9.6% | 1.045 | 1.019 |
| gasLimit desc (Ethrex, Nethermind) | 12573 | 5.60x | +1.8% | 0.876 | 4.00× | 1.33× | 5.3% | 1.001 | 1.000 |
| gasLimit desc, same contract kept apart | 12515 | 5.58x | +1.4% | 0.876 | 3.96× | 1.32× | 6.5% | 1.001 | 1.000 |
| gasLimit desc, heavy and light alternated | 12941 | 5.77x | +4.8% | 0.882 | 2.63× | 1.33× | 6.6% | 1.003 | 1.001 |
| balance-diff desc | 12539 | 5.59x | +1.6% | 0.876 | 4.19× | 1.33× | 5.3% | 1.000 | 1.000 |
| GARET prediction desc | 12407 | 5.53x | +0.5% | 0.874 | 4.05× | 1.33× | 6.8% | 1.006 | 1.001 |
| oracle gasUsed desc | 12452 | 5.55x | +0.9% | 0.875 | 4.21× | 1.33× | 5.8% | 1.000 | 1.000 |
| oracle measured time desc | 12395 | 5.52x | +0.4% | 0.874 | 4.28× | 1.34× | 5.3% | 1.000 | 1.000 |

### 12 threads

Lower bound from the measured single-tx times: 9.79x over one thread. M = (T − A) / (T − L) per block, averaged: T one thread, A this run, L the longest tx alone. Exec time: time spent executing txs, summed over threads, over their single-tx time. Idle: share of thread time not executing a tx (queue, barrier, and the uneven finish).

| order | Mgas/s | speedup vs 1 thread | vs block order | M | exec time: small txs | exec time: rest | idle | model on measured times: makespan/bound | model on gas: makespan/bound |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| block order — OLS (Reth, Geth, Besu) | 14224 | 6.34x | +0.0% | 0.899 | 2.93× | 1.57× | 19.5% | 1.174 | 1.153 |
| shuffled (control: block order without its locality) | 13493 | 6.01x | -5.1% | 0.891 | 2.70× | 1.56× | 24.8% | 1.272 | 1.187 |
| gasLimit > 4M first (Besu PR #11916) | 14696 | 6.55x | +3.3% | 0.905 | 2.88× | 1.62× | 14.9% | 1.096 | 1.038 |
| gasLimit desc (Ethrex, Nethermind) | 14265 | 6.36x | +0.3% | 0.900 | 5.57× | 1.63× | 11.1% | 1.007 | 1.000 |
| gasLimit desc, same contract kept apart | 14385 | 6.41x | +1.1% | 0.901 | 5.56× | 1.61× | 11.1% | 1.004 | 1.000 |
| gasLimit desc, heavy and light alternated | 15057 | 6.71x | +5.9% | 0.909 | 3.49× | 1.62× | 11.3% | 1.012 | 1.001 |
| balance-diff desc | 14436 | 6.43x | +1.5% | 0.902 | 5.93× | 1.62× | 9.7% | 1.000 | 1.001 |
| GARET prediction desc | 14343 | 6.39x | +0.8% | 0.901 | 5.69× | 1.63× | 10.2% | 1.015 | 1.012 |
| oracle gasUsed desc | 14411 | 6.42x | +1.3% | 0.902 | 5.93× | 1.62× | 9.9% | 1.000 | 1.001 |
| oracle measured time desc | 14351 | 6.40x | +0.9% | 0.901 | 6.08× | 1.62× | 10.1% | 1.000 | 1.002 |
