## Wall-clock check (revm, in memory, 12 threads available)

- input: data/exec-26588874.jsonl; evaluated blocks: 9 (32 mainnet block(s) merged into each), 66329 txs; contract code shared between txs, as revm and clients cache it
- re-execution matches the receipt: gas used 99.99% of txs, success flag 100.00%
- one thread, each tx alone (median of 5): 2472 Mgas/s; whole block in order: 2291 Mgas/s
- gas as a time proxy, Σ|time − gas·T/G| / T per block: 56.9%
- small txs (gasUsed ≤ 60000): 4% of the single-tx time; whole blocks on one thread take 1.24× (small) and 1.07× (rest) their single-tx time
- slower than their gas says (callee:selector, Σ excess share of block time, ns/gas vs window):
  - `0xBa08ef4193a12BE61A768fd96e625b541702828F:656a7675`: 0.16 blocks' worth, 11.9× the average ns/gas
  - `0xE37A2663Cc9c119BA41572C40fAb0bbb23a5402f:5de4c42e`: 0.16 blocks' worth, 9.9× the average ns/gas
  - `0x0000000071727De22E5E9d8BAf0edAc6f37da032:765e827f`: 0.11 blocks' worth, 1.7× the average ns/gas
  - `0x169332Ae7D143E4B5c6baEdb2FEF77BFBdDB4011:8cae1374`: 0.10 blocks' worth, 1.3× the average ns/gas
  - `0x3B4D794a66304F130a4Db8F2551B0070dfCf5ca7:23ff50e1`: 0.08 blocks' worth, 13.4× the average ns/gas

### 4 threads

Lower bound from the measured single-tx times: 4.00x over one thread. M = (T − A) / (T − L) per block, averaged: T one thread, A this run, L the longest tx alone. Exec time: time spent executing txs, summed over threads, over their single-tx time. Idle: share of thread time not executing a tx (queue, barrier, and the uneven finish).

| order | Mgas/s | speedup vs 1 thread | vs block order | M | exec time: small txs | exec time: rest | idle | model on measured times: makespan/bound | model on gas: makespan/bound |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| block order — OLS (Reth, Geth, Besu) | 8461 | 3.69x | +0.0% | 0.750 | 1.58× | 1.15× | 0.2% | 1.007 | 1.004 |
| shuffled (control: block order without its locality) | 8222 | 3.59x | -2.8% | 0.742 | 1.62× | 1.15× | 2.4% | 1.040 | 1.005 |
| gasLimit > 4M first (Besu PR #11916) | 8477 | 3.70x | +0.2% | 0.750 | 1.63× | 1.14× | 0.3% | 1.007 | 1.001 |
| gasLimit desc (Ethrex, Nethermind) | 8325 | 3.63x | -1.6% | 0.745 | 2.22× | 1.14× | -0.2% | 1.000 | 1.000 |
| gasLimit desc, same contract kept apart | 8328 | 3.64x | -1.6% | 0.745 | 2.19× | 1.14× | -0.1% | 1.000 | 1.000 |
| gasLimit desc, heavy and light alternated | 8445 | 3.69x | -0.2% | 0.749 | 1.79× | 1.15× | -0.5% | 1.000 | 1.000 |
| balance-diff desc | 8290 | 3.62x | -2.0% | 0.744 | 2.25× | 1.15× | -0.1% | 1.000 | 1.000 |
| GARET prediction desc | 8301 | 3.62x | -1.9% | 0.744 | 2.24× | 1.15× | -0.8% | 1.000 | 1.000 |
| oracle gasUsed desc | 8280 | 3.61x | -2.1% | 0.743 | 2.27× | 1.16× | -1.3% | 1.000 | 1.000 |
| oracle measured time desc | 8266 | 3.61x | -2.3% | 0.743 | 2.29× | 1.16× | -1.3% | 1.000 | 1.000 |

### 8 threads

Lower bound from the measured single-tx times: 8.00x over one thread. M = (T − A) / (T − L) per block, averaged: T one thread, A this run, L the longest tx alone. Exec time: time spent executing txs, summed over threads, over their single-tx time. Idle: share of thread time not executing a tx (queue, barrier, and the uneven finish).

| order | Mgas/s | speedup vs 1 thread | vs block order | M | exec time: small txs | exec time: rest | idle | model on measured times: makespan/bound | model on gas: makespan/bound |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| block order — OLS (Reth, Geth, Besu) | 13884 | 6.06x | +0.0% | 0.858 | 2.14× | 1.36× | 2.0% | 1.051 | 1.019 |
| shuffled (control: block order without its locality) | 13243 | 5.78x | -4.6% | 0.850 | 2.10× | 1.36× | 6.6% | 1.116 | 1.024 |
| gasLimit > 4M first (Besu PR #11916) | 13843 | 6.04x | -0.3% | 0.858 | 2.35× | 1.43× | -2.9% | 1.033 | 1.006 |
| gasLimit desc (Ethrex, Nethermind) | 13389 | 5.84x | -3.6% | 0.852 | 3.98× | 1.45× | -5.9% | 1.000 | 1.000 |
| gasLimit desc, same contract kept apart | 13374 | 5.84x | -3.7% | 0.852 | 3.91× | 1.37× | -0.4% | 1.000 | 1.000 |
| gasLimit desc, heavy and light alternated | 13877 | 6.06x | -0.1% | 0.858 | 2.65× | 1.38× | -0.5% | 1.000 | 1.000 |
| balance-diff desc | 13447 | 5.87x | -3.1% | 0.853 | 4.08× | 1.36× | -0.7% | 1.000 | 1.000 |
| GARET prediction desc | 13468 | 5.88x | -3.0% | 0.853 | 3.97× | 1.37× | -1.0% | 1.000 | 1.000 |
| oracle gasUsed desc | 13390 | 5.85x | -3.6% | 0.852 | 4.11× | 1.37× | -0.5% | 1.000 | 1.000 |
| oracle measured time desc | 13418 | 5.86x | -3.4% | 0.852 | 4.08× | 1.36× | -0.4% | 1.000 | 1.000 |

### 12 threads

Lower bound from the measured single-tx times: 12.00x over one thread. M = (T − A) / (T − L) per block, averaged: T one thread, A this run, L the longest tx alone. Exec time: time spent executing txs, summed over threads, over their single-tx time. Idle: share of thread time not executing a tx (queue, barrier, and the uneven finish).

| order | Mgas/s | speedup vs 1 thread | vs block order | M | exec time: small txs | exec time: rest | idle | model on measured times: makespan/bound | model on gas: makespan/bound |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| block order — OLS (Reth, Geth, Besu) | 16602 | 7.25x | +0.0% | 0.886 | 2.83× | 1.67× | 3.8% | 1.106 | 1.039 |
| shuffled (control: block order without its locality) | 15872 | 6.93x | -4.4% | 0.880 | 2.65× | 1.65× | 9.5% | 1.201 | 1.048 |
| gasLimit > 4M first (Besu PR #11916) | 16663 | 7.27x | +0.4% | 0.887 | 2.96× | 1.69× | 2.0% | 1.060 | 1.012 |
| gasLimit desc (Ethrex, Nethermind) | 15917 | 6.95x | -4.1% | 0.880 | 5.91× | 1.72× | -1.8% | 1.000 | 1.000 |
| gasLimit desc, same contract kept apart | 16260 | 7.10x | -2.1% | 0.883 | 5.84× | 1.67× | -1.3% | 1.000 | 1.000 |
| gasLimit desc, heavy and light alternated | 16741 | 7.31x | +0.8% | 0.887 | 3.72× | 1.70× | -0.7% | 1.000 | 1.000 |
| balance-diff desc | 15868 | 6.93x | -4.4% | 0.879 | 6.16× | 1.69× | -1.0% | 1.000 | 1.000 |
| GARET prediction desc | 15950 | 6.96x | -3.9% | 0.880 | 5.93× | 1.70× | -1.3% | 1.005 | 1.000 |
| oracle gasUsed desc | 15720 | 6.86x | -5.3% | 0.878 | 6.10× | 1.70× | -0.2% | 1.000 | 1.000 |
| oracle measured time desc | 15852 | 6.92x | -4.5% | 0.879 | 6.20× | 1.68× | -0.2% | 1.000 | 1.000 |
