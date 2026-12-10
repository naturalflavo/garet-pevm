## Wall-clock check (revm, in memory, 12 threads available)

- input: data/exec-26588874.jsonl; evaluated blocks: 9 (32 mainnet block(s) merged into each), 66329 txs; contract code shared between txs, as revm and clients cache it
- EVM: one per thread, reused for every tx (--reuse-evm)
- txs claimed from the shared counter: 1 at a time
- re-execution matches the receipt: gas used 99.99% of txs, success flag 100.00%
- one thread, each tx alone (median of 5): 2525 Mgas/s; whole block in order: 2312 Mgas/s
- gas as a time proxy, Σ|time − gas·T/G| / T per block: 60.6%
- small txs (gasUsed ≤ 60000): 3% of the single-tx time; whole blocks on one thread take 1.35× (small) and 1.10× (rest) their single-tx time
- slower than their gas says (callee:selector, Σ excess share of block time, ns/gas vs window):
  - `0xE37A2663Cc9c119BA41572C40fAb0bbb23a5402f:5de4c42e`: 0.19 blocks' worth, 11.8× the average ns/gas
  - `0xBa08ef4193a12BE61A768fd96e625b541702828F:656a7675`: 0.17 blocks' worth, 12.6× the average ns/gas
  - `0x0000000071727De22E5E9d8BAf0edAc6f37da032:765e827f`: 0.12 blocks' worth, 1.7× the average ns/gas
  - `0x169332Ae7D143E4B5c6baEdb2FEF77BFBdDB4011:8cae1374`: 0.12 blocks' worth, 1.3× the average ns/gas
  - `0x3B4D794a66304F130a4Db8F2551B0070dfCf5ca7:23ff50e1`: 0.08 blocks' worth, 13.8× the average ns/gas

### 4 threads

Lower bound from the measured single-tx times: 4.00x over one thread. M = (T − A) / (T − L) per block, averaged: T one thread, A this run, L the longest tx alone. Exec time: time spent executing txs, summed over threads, over their single-tx time. Idle: share of thread time not executing a tx (queue, barrier, and the uneven finish).

| order | Mgas/s | speedup vs 1 thread | vs block order | M | exec time: small txs | exec time: rest | idle | model on measured times: makespan/bound | model on gas: makespan/bound |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| block order — OLS (Reth, Geth, Besu) | 8998 | 3.89x | +0.0% | 0.764 | 1.41× | 1.14× | -2.3% | 1.015 | 1.004 |
| shuffled (control: block order without its locality) | 8588 | 3.72x | -4.6% | 0.752 | 1.56× | 1.13× | 3.2% | 1.041 | 1.005 |
| gasLimit > 4M first (Besu PR #11916) | 9050 | 3.92x | +0.6% | 0.766 | 1.37× | 1.11× | -0.2% | 1.015 | 1.001 |
| gasLimit desc (Ethrex, Nethermind) | 9122 | 3.95x | +1.4% | 0.768 | 1.49× | 1.11× | -1.2% | 1.000 | 1.000 |
| gasLimit desc, same contract kept apart | 9076 | 3.93x | +0.9% | 0.767 | 1.51× | 1.14× | -3.5% | 1.000 | 1.000 |
| gasLimit desc, heavy and light alternated | 8984 | 3.89x | -0.2% | 0.764 | 1.37× | 1.14× | -2.2% | 1.000 | 1.000 |
| balance-diff desc | 9054 | 3.92x | +0.6% | 0.766 | 1.51× | 1.11× | -0.3% | 1.000 | 1.000 |
| GARET prediction desc | 9012 | 3.90x | +0.2% | 0.765 | 1.47× | 1.11× | -0.2% | 1.000 | 1.000 |
| oracle gasUsed desc | 9046 | 3.91x | +0.5% | 0.766 | 1.48× | 1.11× | -0.6% | 1.000 | 1.000 |
| oracle measured time desc | 9137 | 3.95x | +1.5% | 0.769 | 1.48× | 1.10× | -0.8% | 1.000 | 1.000 |

### 6 threads

Lower bound from the measured single-tx times: 6.00x over one thread. M = (T − A) / (T − L) per block, averaged: T one thread, A this run, L the longest tx alone. Exec time: time spent executing txs, summed over threads, over their single-tx time. Idle: share of thread time not executing a tx (queue, barrier, and the uneven finish).

| order | Mgas/s | speedup vs 1 thread | vs block order | M | exec time: small txs | exec time: rest | idle | model on measured times: makespan/bound | model on gas: makespan/bound |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| block order — OLS (Reth, Geth, Besu) | 13062 | 5.65x | +0.0% | 0.847 | 1.44× | 1.15× | 0.1% | 1.034 | 1.009 |
| shuffled (control: block order without its locality) | 12536 | 5.42x | -4.0% | 0.839 | 1.57× | 1.14× | 5.0% | 1.078 | 1.013 |
| gasLimit > 4M first (Besu PR #11916) | 13236 | 5.73x | +1.3% | 0.849 | 1.43× | 1.14× | -0.5% | 1.033 | 1.003 |
| gasLimit desc (Ethrex, Nethermind) | 13210 | 5.71x | +1.1% | 0.849 | 1.89× | 1.20× | -6.1% | 1.000 | 1.000 |
| gasLimit desc, same contract kept apart | 13140 | 5.68x | +0.6% | 0.848 | 1.84× | 1.17× | -3.3% | 1.000 | 1.000 |
| gasLimit desc, heavy and light alternated | 13178 | 5.70x | +0.9% | 0.848 | 1.46× | 1.17× | -2.1% | 1.000 | 1.000 |
| balance-diff desc | 13178 | 5.70x | +0.9% | 0.849 | 1.86× | 1.14× | -1.3% | 1.000 | 1.000 |
| GARET prediction desc | 13296 | 5.75x | +1.8% | 0.850 | 1.82× | 1.16× | -3.5% | 1.000 | 1.000 |
| oracle gasUsed desc | 13181 | 5.70x | +0.9% | 0.848 | 1.89× | 1.17× | -3.5% | 1.000 | 1.000 |
| oracle measured time desc | 13116 | 5.67x | +0.4% | 0.848 | 1.89× | 1.15× | -1.2% | 1.000 | 1.000 |

### 8 threads

Lower bound from the measured single-tx times: 8.00x over one thread. M = (T − A) / (T − L) per block, averaged: T one thread, A this run, L the longest tx alone. Exec time: time spent executing txs, summed over threads, over their single-tx time. Idle: share of thread time not executing a tx (queue, barrier, and the uneven finish).

| order | Mgas/s | speedup vs 1 thread | vs block order | M | exec time: small txs | exec time: rest | idle | model on measured times: makespan/bound | model on gas: makespan/bound |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| block order — OLS (Reth, Geth, Besu) | 14788 | 6.40x | +0.0% | 0.868 | 1.70× | 1.32× | 2.3% | 1.055 | 1.019 |
| shuffled (control: block order without its locality) | 14213 | 6.15x | -3.9% | 0.862 | 1.94× | 1.37× | 2.6% | 1.121 | 1.024 |
| gasLimit > 4M first (Besu PR #11916) | 15179 | 6.57x | +2.6% | 0.872 | 1.86× | 1.49× | -13.1% | 1.051 | 1.006 |
| gasLimit desc (Ethrex, Nethermind) | 15174 | 6.56x | +2.6% | 0.872 | 2.92× | 1.42× | -9.9% | 1.000 | 1.000 |
| gasLimit desc, same contract kept apart | 15204 | 6.58x | +2.8% | 0.873 | 2.83× | 1.36× | -5.9% | 1.000 | 1.000 |
| gasLimit desc, heavy and light alternated | 15510 | 6.71x | +4.9% | 0.876 | 1.73× | 1.33× | -3.0% | 1.001 | 1.000 |
| balance-diff desc | 15001 | 6.49x | +1.4% | 0.870 | 2.97× | 1.33× | -2.5% | 1.000 | 1.000 |
| GARET prediction desc | 15044 | 6.51x | +1.7% | 0.871 | 2.90× | 1.33× | -2.6% | 1.003 | 1.000 |
| oracle gasUsed desc | 15011 | 6.49x | +1.5% | 0.870 | 3.02× | 1.33× | -2.4% | 1.000 | 1.000 |
| oracle measured time desc | 14869 | 6.43x | +0.5% | 0.869 | 3.01× | 1.34× | -1.8% | 1.000 | 1.000 |
