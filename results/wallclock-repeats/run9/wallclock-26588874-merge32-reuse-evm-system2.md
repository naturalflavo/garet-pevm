## Wall-clock check (revm, in memory, 12 threads available)

- input: data/exec-26588874.jsonl; evaluated blocks: 9 (32 mainnet block(s) merged into each), 66329 txs; contract code shared between txs, as revm and clients cache it
- EVM: one per thread, reused for every tx (--reuse-evm)
- txs claimed from the shared counter: 1 at a time
- re-execution matches the receipt: gas used 99.99% of txs, success flag 100.00%
- one thread, each tx alone (median of 5): 2502 Mgas/s; whole block in order: 2339 Mgas/s
- gas as a time proxy, Σ|time − gas·T/G| / T per block: 60.0%
- small txs (gasUsed ≤ 60000): 3% of the single-tx time; whole blocks on one thread take 1.29× (small) and 1.07× (rest) their single-tx time
- slower than their gas says (callee:selector, Σ excess share of block time, ns/gas vs window):
  - `0xE37A2663Cc9c119BA41572C40fAb0bbb23a5402f:5de4c42e`: 0.16 blocks' worth, 10.2× the average ns/gas
  - `0xBa08ef4193a12BE61A768fd96e625b541702828F:656a7675`: 0.16 blocks' worth, 12.5× the average ns/gas
  - `0x0000000071727De22E5E9d8BAf0edAc6f37da032:765e827f`: 0.11 blocks' worth, 1.7× the average ns/gas
  - `0x169332Ae7D143E4B5c6baEdb2FEF77BFBdDB4011:8cae1374`: 0.11 blocks' worth, 1.3× the average ns/gas
  - `0x3B4D794a66304F130a4Db8F2551B0070dfCf5ca7:23ff50e1`: 0.08 blocks' worth, 13.7× the average ns/gas

### 4 threads

Lower bound from the measured single-tx times: 4.00x over one thread. M = (T − A) / (T − L) per block, averaged: T one thread, A this run, L the longest tx alone. Exec time: time spent executing txs, summed over threads, over their single-tx time. Idle: share of thread time not executing a tx (queue, barrier, and the uneven finish).

| order | Mgas/s | speedup vs 1 thread | vs block order | M | exec time: small txs | exec time: rest | idle | model on measured times: makespan/bound | model on gas: makespan/bound |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| block order — OLS (Reth, Geth, Besu) | 8862 | 3.79x | +0.0% | 0.758 | 1.52× | 1.22× | -8.4% | 1.007 | 1.004 |
| shuffled (control: block order without its locality) | 8512 | 3.64x | -4.0% | 0.747 | 1.70× | 1.19× | -2.6% | 1.041 | 1.005 |
| gasLimit > 4M first (Besu PR #11916) | 8836 | 3.78x | -0.3% | 0.757 | 1.46× | 1.17× | -3.9% | 1.008 | 1.001 |
| gasLimit desc (Ethrex, Nethermind) | 8848 | 3.78x | -0.2% | 0.757 | 1.62× | 1.14× | -1.9% | 1.000 | 1.000 |
| gasLimit desc, same contract kept apart | 8816 | 3.77x | -0.5% | 0.756 | 1.59× | 1.13× | -1.1% | 1.000 | 1.000 |
| gasLimit desc, heavy and light alternated | 8826 | 3.77x | -0.4% | 0.757 | 1.51× | 1.14× | -1.1% | 1.000 | 1.000 |
| balance-diff desc | 8824 | 3.77x | -0.4% | 0.756 | 1.59× | 1.13× | -1.2% | 1.000 | 1.000 |
| GARET prediction desc | 8801 | 3.76x | -0.7% | 0.756 | 1.76× | 1.17× | -4.6% | 1.000 | 1.000 |
| oracle gasUsed desc | 8867 | 3.79x | +0.0% | 0.758 | 1.60× | 1.17× | -5.0% | 1.000 | 1.000 |
| oracle measured time desc | 8855 | 3.79x | -0.1% | 0.757 | 1.59× | 1.14× | -1.9% | 1.000 | 1.000 |

### 6 threads

Lower bound from the measured single-tx times: 6.00x over one thread. M = (T − A) / (T − L) per block, averaged: T one thread, A this run, L the longest tx alone. Exec time: time spent executing txs, summed over threads, over their single-tx time. Idle: share of thread time not executing a tx (queue, barrier, and the uneven finish).

| order | Mgas/s | speedup vs 1 thread | vs block order | M | exec time: small txs | exec time: rest | idle | model on measured times: makespan/bound | model on gas: makespan/bound |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| block order — OLS (Reth, Geth, Besu) | 12670 | 5.42x | +0.0% | 0.839 | 1.55× | 1.23× | -4.3% | 1.027 | 1.009 |
| shuffled (control: block order without its locality) | 12090 | 5.17x | -4.6% | 0.830 | 1.69× | 1.19× | 2.8% | 1.078 | 1.013 |
| gasLimit > 4M first (Besu PR #11916) | 12608 | 5.39x | -0.5% | 0.838 | 1.55× | 1.21× | -2.2% | 1.020 | 1.003 |
| gasLimit desc (Ethrex, Nethermind) | 12959 | 5.54x | +2.3% | 0.843 | 1.93× | 1.18× | -3.7% | 1.000 | 1.000 |
| gasLimit desc, same contract kept apart | 12834 | 5.49x | +1.3% | 0.842 | 1.89× | 1.17× | -2.0% | 1.000 | 1.000 |
| gasLimit desc, heavy and light alternated | 13000 | 5.56x | +2.6% | 0.844 | 1.68× | 1.26× | -10.3% | 1.000 | 1.000 |
| balance-diff desc | 12792 | 5.47x | +1.0% | 0.841 | 2.03× | 1.27× | -10.2% | 1.000 | 1.000 |
| GARET prediction desc | 12788 | 5.47x | +0.9% | 0.841 | 1.93× | 1.22× | -5.7% | 1.000 | 1.000 |
| oracle gasUsed desc | 12638 | 5.40x | -0.3% | 0.839 | 2.22× | 1.21× | -4.2% | 1.000 | 1.000 |
| oracle measured time desc | 12729 | 5.44x | +0.5% | 0.840 | 1.98× | 1.31× | -12.4% | 1.000 | 1.000 |

### 8 threads

Lower bound from the measured single-tx times: 8.00x over one thread. M = (T − A) / (T − L) per block, averaged: T one thread, A this run, L the longest tx alone. Exec time: time spent executing txs, summed over threads, over their single-tx time. Idle: share of thread time not executing a tx (queue, barrier, and the uneven finish).

| order | Mgas/s | speedup vs 1 thread | vs block order | M | exec time: small txs | exec time: rest | idle | model on measured times: makespan/bound | model on gas: makespan/bound |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| block order — OLS (Reth, Geth, Besu) | 13798 | 5.90x | +0.0% | 0.854 | 2.46× | 1.73× | -20.7% | 1.053 | 1.019 |
| shuffled (control: block order without its locality) | 12124 | 5.18x | -12.1% | 0.828 | 2.31× | 1.59× | 2.2% | 1.121 | 1.024 |
| gasLimit > 4M first (Besu PR #11916) | 13079 | 5.59x | -5.2% | 0.843 | 2.01× | 1.56× | -2.9% | 1.033 | 1.006 |
| gasLimit desc (Ethrex, Nethermind) | 12909 | 5.52x | -6.4% | 0.841 | 3.15× | 1.55× | -2.8% | 1.000 | 1.000 |
| gasLimit desc, same contract kept apart | 13155 | 5.63x | -4.7% | 0.844 | 3.03× | 1.51× | -2.1% | 1.000 | 1.000 |
| gasLimit desc, heavy and light alternated | 13920 | 5.95x | +0.9% | 0.855 | 2.01× | 1.43× | -0.6% | 1.000 | 1.000 |
| balance-diff desc | 12680 | 5.42x | -8.1% | 0.837 | 3.18× | 1.57× | -2.3% | 1.000 | 1.000 |
| GARET prediction desc | 13929 | 5.96x | +0.9% | 0.856 | 3.17× | 1.48× | -6.4% | 1.002 | 1.000 |
| oracle gasUsed desc | 14048 | 6.01x | +1.8% | 0.857 | 3.20× | 1.48× | -7.1% | 1.000 | 1.000 |
| oracle measured time desc | 14015 | 5.99x | +1.6% | 0.857 | 3.36× | 1.78× | -28.1% | 1.000 | 1.000 |
