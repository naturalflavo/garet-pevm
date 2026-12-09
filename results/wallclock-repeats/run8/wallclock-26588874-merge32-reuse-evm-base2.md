## Wall-clock check (revm, in memory, 12 threads available)

- input: data/exec-26588874.jsonl; evaluated blocks: 9 (32 mainnet block(s) merged into each), 66329 txs; contract code shared between txs, as revm and clients cache it
- EVM: one per thread, reused for every tx (--reuse-evm)
- txs claimed from the shared counter: 1 at a time
- re-execution matches the receipt: gas used 99.99% of txs, success flag 100.00%
- one thread, each tx alone (median of 5): 2468 Mgas/s; whole block in order: 2233 Mgas/s
- gas as a time proxy, Σ|time − gas·T/G| / T per block: 60.0%
- small txs (gasUsed ≤ 60000): 3% of the single-tx time; whole blocks on one thread take 1.34× (small) and 1.11× (rest) their single-tx time
- slower than their gas says (callee:selector, Σ excess share of block time, ns/gas vs window):
  - `0xE37A2663Cc9c119BA41572C40fAb0bbb23a5402f:5de4c42e`: 0.17 blocks' worth, 10.4× the average ns/gas
  - `0xBa08ef4193a12BE61A768fd96e625b541702828F:656a7675`: 0.17 blocks' worth, 12.3× the average ns/gas
  - `0x0000000071727De22E5E9d8BAf0edAc6f37da032:765e827f`: 0.11 blocks' worth, 1.7× the average ns/gas
  - `0x169332Ae7D143E4B5c6baEdb2FEF77BFBdDB4011:8cae1374`: 0.11 blocks' worth, 1.3× the average ns/gas
  - `0x3B4D794a66304F130a4Db8F2551B0070dfCf5ca7:23ff50e1`: 0.08 blocks' worth, 13.8× the average ns/gas

### 4 threads

Lower bound from the measured single-tx times: 4.00x over one thread. M = (T − A) / (T − L) per block, averaged: T one thread, A this run, L the longest tx alone. Exec time: time spent executing txs, summed over threads, over their single-tx time. Idle: share of thread time not executing a tx (queue, barrier, and the uneven finish).

| order | Mgas/s | speedup vs 1 thread | vs block order | M | exec time: small txs | exec time: rest | idle | model on measured times: makespan/bound | model on gas: makespan/bound |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| block order — OLS (Reth, Geth, Besu) | 8473 | 3.80x | +0.0% | 0.757 | 1.42× | 1.15× | 1.0% | 1.008 | 1.004 |
| shuffled (control: block order without its locality) | 8197 | 3.67x | -3.3% | 0.747 | 1.65× | 1.16× | 2.2% | 1.041 | 1.005 |
| gasLimit > 4M first (Besu PR #11916) | 8502 | 3.81x | +0.3% | 0.758 | 1.49× | 1.17× | -1.8% | 1.008 | 1.001 |
| gasLimit desc (Ethrex, Nethermind) | 8556 | 3.83x | +1.0% | 0.759 | 1.62× | 1.18× | -3.1% | 1.000 | 1.000 |
| gasLimit desc, same contract kept apart | 8484 | 3.80x | +0.1% | 0.757 | 1.63× | 1.17× | -1.3% | 1.000 | 1.000 |
| gasLimit desc, heavy and light alternated | 8503 | 3.81x | +0.4% | 0.758 | 1.55× | 1.17× | -1.9% | 1.000 | 1.000 |
| balance-diff desc | 8346 | 3.74x | -1.5% | 0.753 | 1.71× | 1.20× | -2.4% | 1.000 | 1.000 |
| GARET prediction desc | 8407 | 3.77x | -0.8% | 0.755 | 1.63× | 1.19× | -2.1% | 1.000 | 1.000 |
| oracle gasUsed desc | 8494 | 3.80x | +0.2% | 0.757 | 1.65× | 1.16× | -1.3% | 1.000 | 1.000 |
| oracle measured time desc | 8529 | 3.82x | +0.7% | 0.758 | 1.61× | 1.16× | -1.0% | 1.000 | 1.000 |

### 6 threads

Lower bound from the measured single-tx times: 6.00x over one thread. M = (T − A) / (T − L) per block, averaged: T one thread, A this run, L the longest tx alone. Exec time: time spent executing txs, summed over threads, over their single-tx time. Idle: share of thread time not executing a tx (queue, barrier, and the uneven finish).

| order | Mgas/s | speedup vs 1 thread | vs block order | M | exec time: small txs | exec time: rest | idle | model on measured times: makespan/bound | model on gas: makespan/bound |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| block order — OLS (Reth, Geth, Besu) | 11621 | 5.21x | +0.0% | 0.831 | 1.61× | 1.28× | -1.4% | 1.028 | 1.009 |
| shuffled (control: block order without its locality) | 11046 | 4.95x | -5.0% | 0.820 | 1.81× | 1.27× | 4.0% | 1.077 | 1.013 |
| gasLimit > 4M first (Besu PR #11916) | 11608 | 5.20x | -0.1% | 0.831 | 1.63× | 1.29× | -2.0% | 1.021 | 1.003 |
| gasLimit desc (Ethrex, Nethermind) | 11396 | 5.10x | -1.9% | 0.827 | 2.11× | 1.31× | -2.9% | 1.000 | 1.000 |
| gasLimit desc, same contract kept apart | 11342 | 5.08x | -2.4% | 0.826 | 2.24× | 1.37× | -7.1% | 1.000 | 1.000 |
| gasLimit desc, heavy and light alternated | 11671 | 5.23x | +0.4% | 0.831 | 2.00× | 1.38× | -10.0% | 1.000 | 1.000 |
| balance-diff desc | 11663 | 5.22x | +0.4% | 0.831 | 2.32× | 1.38× | -10.5% | 1.000 | 1.000 |
| GARET prediction desc | 11548 | 5.17x | -0.6% | 0.830 | 2.12× | 1.36× | -7.5% | 1.000 | 1.000 |
| oracle gasUsed desc | 11493 | 5.15x | -1.1% | 0.829 | 2.19× | 1.31× | -3.4% | 1.000 | 1.000 |
| oracle measured time desc | 11384 | 5.10x | -2.0% | 0.827 | 2.15× | 1.29× | -1.4% | 1.000 | 1.000 |

### 8 threads

Lower bound from the measured single-tx times: 8.00x over one thread. M = (T − A) / (T − L) per block, averaged: T one thread, A this run, L the longest tx alone. Exec time: time spent executing txs, summed over threads, over their single-tx time. Idle: share of thread time not executing a tx (queue, barrier, and the uneven finish).

| order | Mgas/s | speedup vs 1 thread | vs block order | M | exec time: small txs | exec time: rest | idle | model on measured times: makespan/bound | model on gas: makespan/bound |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| block order — OLS (Reth, Geth, Besu) | 13171 | 5.90x | +0.0% | 0.854 | 1.86× | 1.46× | 1.8% | 1.055 | 1.019 |
| shuffled (control: block order without its locality) | 12539 | 5.62x | -4.8% | 0.845 | 2.08× | 1.46× | 6.4% | 1.120 | 1.024 |
| gasLimit > 4M first (Besu PR #11916) | 13269 | 5.94x | +0.7% | 0.855 | 1.90× | 1.46× | 0.9% | 1.035 | 1.006 |
| gasLimit desc (Ethrex, Nethermind) | 13079 | 5.86x | -0.7% | 0.853 | 3.17× | 1.50× | -2.3% | 1.000 | 1.000 |
| gasLimit desc, same contract kept apart | 13269 | 5.94x | +0.7% | 0.855 | 2.98× | 1.51× | -4.4% | 1.000 | 1.000 |
| gasLimit desc, heavy and light alternated | 13372 | 5.99x | +1.5% | 0.856 | 2.01× | 1.47× | -0.9% | 1.000 | 1.000 |
| balance-diff desc | 12949 | 5.80x | -1.7% | 0.851 | 3.17× | 1.53× | -3.6% | 1.000 | 1.000 |
| GARET prediction desc | 13142 | 5.89x | -0.2% | 0.853 | 3.03× | 1.46× | -0.3% | 1.003 | 1.000 |
| oracle gasUsed desc | 13295 | 5.95x | +0.9% | 0.855 | 3.17× | 1.48× | -2.9% | 1.000 | 1.000 |
| oracle measured time desc | 13021 | 5.83x | -1.1% | 0.852 | 3.18× | 1.47× | -0.2% | 1.000 | 1.000 |
