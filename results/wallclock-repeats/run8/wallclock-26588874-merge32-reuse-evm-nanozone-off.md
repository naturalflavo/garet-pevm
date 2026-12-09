## Wall-clock check (revm, in memory, 12 threads available)

- input: data/exec-26588874.jsonl; evaluated blocks: 9 (32 mainnet block(s) merged into each), 66329 txs; contract code shared between txs, as revm and clients cache it
- EVM: one per thread, reused for every tx (--reuse-evm)
- txs claimed from the shared counter: 1 at a time
- re-execution matches the receipt: gas used 99.99% of txs, success flag 100.00%
- one thread, each tx alone (median of 5): 2519 Mgas/s; whole block in order: 2351 Mgas/s
- gas as a time proxy, Σ|time − gas·T/G| / T per block: 60.0%
- small txs (gasUsed ≤ 60000): 3% of the single-tx time; whole blocks on one thread take 1.27× (small) and 1.07× (rest) their single-tx time
- slower than their gas says (callee:selector, Σ excess share of block time, ns/gas vs window):
  - `0xBa08ef4193a12BE61A768fd96e625b541702828F:656a7675`: 0.17 blocks' worth, 12.4× the average ns/gas
  - `0xE37A2663Cc9c119BA41572C40fAb0bbb23a5402f:5de4c42e`: 0.16 blocks' worth, 10.2× the average ns/gas
  - `0x0000000071727De22E5E9d8BAf0edAc6f37da032:765e827f`: 0.12 blocks' worth, 1.7× the average ns/gas
  - `0x169332Ae7D143E4B5c6baEdb2FEF77BFBdDB4011:8cae1374`: 0.11 blocks' worth, 1.3× the average ns/gas
  - `0x3B4D794a66304F130a4Db8F2551B0070dfCf5ca7:23ff50e1`: 0.08 blocks' worth, 13.5× the average ns/gas

### 4 threads

Lower bound from the measured single-tx times: 4.00x over one thread. M = (T − A) / (T − L) per block, averaged: T one thread, A this run, L the longest tx alone. Exec time: time spent executing txs, summed over threads, over their single-tx time. Idle: share of thread time not executing a tx (queue, barrier, and the uneven finish).

| order | Mgas/s | speedup vs 1 thread | vs block order | M | exec time: small txs | exec time: rest | idle | model on measured times: makespan/bound | model on gas: makespan/bound |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| block order — OLS (Reth, Geth, Besu) | 8694 | 3.70x | +0.0% | 0.751 | 1.42× | 1.15× | 0.2% | 1.007 | 1.004 |
| shuffled (control: block order without its locality) | 8384 | 3.57x | -3.6% | 0.741 | 1.67× | 1.18× | 0.4% | 1.042 | 1.005 |
| gasLimit > 4M first (Besu PR #11916) | 8662 | 3.68x | -0.4% | 0.750 | 1.48× | 1.20× | -3.5% | 1.008 | 1.001 |
| gasLimit desc (Ethrex, Nethermind) | 8690 | 3.70x | -0.0% | 0.751 | 1.61× | 1.15× | -0.6% | 1.000 | 1.000 |
| gasLimit desc, same contract kept apart | 8690 | 3.70x | -0.0% | 0.751 | 1.61× | 1.15× | -0.2% | 1.000 | 1.000 |
| gasLimit desc, heavy and light alternated | 8736 | 3.72x | +0.5% | 0.752 | 1.50× | 1.15× | -0.7% | 1.000 | 1.000 |
| balance-diff desc | 8683 | 3.69x | -0.1% | 0.751 | 1.61× | 1.15× | -0.3% | 1.000 | 1.000 |
| GARET prediction desc | 8673 | 3.69x | -0.2% | 0.750 | 1.59× | 1.15× | -0.3% | 1.000 | 1.000 |
| oracle gasUsed desc | 8655 | 3.68x | -0.4% | 0.750 | 1.62× | 1.16× | -0.6% | 1.000 | 1.000 |
| oracle measured time desc | 8673 | 3.69x | -0.2% | 0.750 | 1.62× | 1.16× | -1.3% | 1.000 | 1.000 |

### 6 threads

Lower bound from the measured single-tx times: 6.00x over one thread. M = (T − A) / (T − L) per block, averaged: T one thread, A this run, L the longest tx alone. Exec time: time spent executing txs, summed over threads, over their single-tx time. Idle: share of thread time not executing a tx (queue, barrier, and the uneven finish).

| order | Mgas/s | speedup vs 1 thread | vs block order | M | exec time: small txs | exec time: rest | idle | model on measured times: makespan/bound | model on gas: makespan/bound |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| block order — OLS (Reth, Geth, Besu) | 12369 | 5.26x | +0.0% | 0.834 | 1.54× | 1.22× | -0.4% | 1.026 | 1.009 |
| shuffled (control: block order without its locality) | 11820 | 5.03x | -4.4% | 0.825 | 1.73× | 1.21× | 3.9% | 1.078 | 1.013 |
| gasLimit > 4M first (Besu PR #11916) | 12435 | 5.29x | +0.5% | 0.835 | 1.54× | 1.21× | -0.5% | 1.020 | 1.003 |
| gasLimit desc (Ethrex, Nethermind) | 12424 | 5.28x | +0.4% | 0.834 | 1.92× | 1.22× | -2.1% | 1.000 | 1.000 |
| gasLimit desc, same contract kept apart | 12573 | 5.35x | +1.7% | 0.837 | 1.92× | 1.20× | -1.7% | 1.000 | 1.000 |
| gasLimit desc, heavy and light alternated | 12568 | 5.35x | +1.6% | 0.837 | 1.62× | 1.21× | -1.4% | 1.000 | 1.000 |
| balance-diff desc | 12566 | 5.35x | +1.6% | 0.837 | 1.97× | 1.20× | -1.7% | 1.000 | 1.000 |
| GARET prediction desc | 12442 | 5.29x | +0.6% | 0.835 | 1.94× | 1.22× | -1.8% | 1.000 | 1.000 |
| oracle gasUsed desc | 12654 | 5.38x | +2.3% | 0.838 | 1.90× | 1.20× | -1.8% | 1.000 | 1.000 |
| oracle measured time desc | 12452 | 5.30x | +0.7% | 0.835 | 1.98× | 1.19× | -0.1% | 1.000 | 1.000 |

### 8 threads

Lower bound from the measured single-tx times: 8.00x over one thread. M = (T − A) / (T − L) per block, averaged: T one thread, A this run, L the longest tx alone. Exec time: time spent executing txs, summed over threads, over their single-tx time. Idle: share of thread time not executing a tx (queue, barrier, and the uneven finish).

| order | Mgas/s | speedup vs 1 thread | vs block order | M | exec time: small txs | exec time: rest | idle | model on measured times: makespan/bound | model on gas: makespan/bound |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| block order — OLS (Reth, Geth, Besu) | 13896 | 5.91x | +0.0% | 0.855 | 1.77× | 1.39× | 3.6% | 1.052 | 1.019 |
| shuffled (control: block order without its locality) | 13329 | 5.67x | -4.1% | 0.848 | 1.95× | 1.38× | 7.9% | 1.121 | 1.024 |
| gasLimit > 4M first (Besu PR #11916) | 14001 | 5.96x | +0.8% | 0.857 | 1.83× | 1.40× | 1.8% | 1.033 | 1.006 |
| gasLimit desc (Ethrex, Nethermind) | 13924 | 5.92x | +0.2% | 0.855 | 3.01× | 1.42× | -1.2% | 1.000 | 1.000 |
| gasLimit desc, same contract kept apart | 14089 | 5.99x | +1.4% | 0.858 | 2.96× | 1.41× | -1.6% | 1.000 | 1.000 |
| gasLimit desc, heavy and light alternated | 14245 | 6.06x | +2.5% | 0.859 | 1.95× | 1.43× | -2.3% | 1.000 | 1.000 |
| balance-diff desc | 13937 | 5.93x | +0.3% | 0.856 | 3.11× | 1.42× | -1.4% | 1.000 | 1.000 |
| GARET prediction desc | 13942 | 5.93x | +0.3% | 0.856 | 3.02× | 1.42× | -1.5% | 1.003 | 1.000 |
| oracle gasUsed desc | 13915 | 5.92x | +0.1% | 0.855 | 3.11× | 1.40× | -0.3% | 1.000 | 1.000 |
| oracle measured time desc | 13862 | 5.90x | -0.2% | 0.855 | 3.20× | 1.41× | -0.5% | 1.000 | 1.000 |
