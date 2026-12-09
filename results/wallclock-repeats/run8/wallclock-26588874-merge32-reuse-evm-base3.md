## Wall-clock check (revm, in memory, 12 threads available)

- input: data/exec-26588874.jsonl; evaluated blocks: 9 (32 mainnet block(s) merged into each), 66329 txs; contract code shared between txs, as revm and clients cache it
- EVM: one per thread, reused for every tx (--reuse-evm)
- txs claimed from the shared counter: 1 at a time
- re-execution matches the receipt: gas used 99.99% of txs, success flag 100.00%
- one thread, each tx alone (median of 5): 2540 Mgas/s; whole block in order: 2360 Mgas/s
- gas as a time proxy, Σ|time − gas·T/G| / T per block: 59.9%
- small txs (gasUsed ≤ 60000): 3% of the single-tx time; whole blocks on one thread take 1.27× (small) and 1.07× (rest) their single-tx time
- slower than their gas says (callee:selector, Σ excess share of block time, ns/gas vs window):
  - `0xE37A2663Cc9c119BA41572C40fAb0bbb23a5402f:5de4c42e`: 0.16 blocks' worth, 10.3× the average ns/gas
  - `0xBa08ef4193a12BE61A768fd96e625b541702828F:656a7675`: 0.16 blocks' worth, 12.3× the average ns/gas
  - `0x0000000071727De22E5E9d8BAf0edAc6f37da032:765e827f`: 0.12 blocks' worth, 1.7× the average ns/gas
  - `0x169332Ae7D143E4B5c6baEdb2FEF77BFBdDB4011:8cae1374`: 0.12 blocks' worth, 1.3× the average ns/gas
  - `0x3B4D794a66304F130a4Db8F2551B0070dfCf5ca7:23ff50e1`: 0.08 blocks' worth, 13.5× the average ns/gas

### 4 threads

Lower bound from the measured single-tx times: 4.00x over one thread. M = (T − A) / (T − L) per block, averaged: T one thread, A this run, L the longest tx alone. Exec time: time spent executing txs, summed over threads, over their single-tx time. Idle: share of thread time not executing a tx (queue, barrier, and the uneven finish).

| order | Mgas/s | speedup vs 1 thread | vs block order | M | exec time: small txs | exec time: rest | idle | model on measured times: makespan/bound | model on gas: makespan/bound |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| block order — OLS (Reth, Geth, Besu) | 8823 | 3.74x | +0.0% | 0.754 | 1.41× | 1.14× | 0.3% | 1.007 | 1.004 |
| shuffled (control: block order without its locality) | 8491 | 3.60x | -3.8% | 0.743 | 1.61× | 1.14× | 3.4% | 1.041 | 1.005 |
| gasLimit > 4M first (Besu PR #11916) | 8817 | 3.74x | -0.1% | 0.753 | 1.43× | 1.14× | 0.5% | 1.008 | 1.001 |
| gasLimit desc (Ethrex, Nethermind) | 8837 | 3.74x | +0.2% | 0.754 | 1.59× | 1.14× | -0.2% | 1.000 | 1.000 |
| gasLimit desc, same contract kept apart | 8841 | 3.75x | +0.2% | 0.754 | 1.60× | 1.14× | -0.2% | 1.000 | 1.000 |
| gasLimit desc, heavy and light alternated | 8851 | 3.75x | +0.3% | 0.755 | 1.49× | 1.14× | -0.1% | 1.000 | 1.000 |
| balance-diff desc | 8827 | 3.74x | +0.0% | 0.754 | 1.59× | 1.14× | -0.1% | 1.000 | 1.000 |
| GARET prediction desc | 8819 | 3.74x | -0.1% | 0.754 | 1.60× | 1.14× | -0.3% | 1.000 | 1.000 |
| oracle gasUsed desc | 8792 | 3.73x | -0.4% | 0.753 | 1.60× | 1.14× | -0.2% | 1.000 | 1.000 |
| oracle measured time desc | 8802 | 3.73x | -0.2% | 0.753 | 1.60× | 1.14× | -0.3% | 1.000 | 1.000 |

### 6 threads

Lower bound from the measured single-tx times: 6.00x over one thread. M = (T − A) / (T − L) per block, averaged: T one thread, A this run, L the longest tx alone. Exec time: time spent executing txs, summed over threads, over their single-tx time. Idle: share of thread time not executing a tx (queue, barrier, and the uneven finish).

| order | Mgas/s | speedup vs 1 thread | vs block order | M | exec time: small txs | exec time: rest | idle | model on measured times: makespan/bound | model on gas: makespan/bound |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| block order — OLS (Reth, Geth, Besu) | 12816 | 5.43x | +0.0% | 0.839 | 1.47× | 1.16× | 1.4% | 1.027 | 1.009 |
| shuffled (control: block order without its locality) | 12189 | 5.16x | -4.9% | 0.830 | 1.65× | 1.17× | 5.5% | 1.077 | 1.013 |
| gasLimit > 4M first (Besu PR #11916) | 12856 | 5.45x | +0.3% | 0.840 | 1.48× | 1.16× | 1.5% | 1.020 | 1.003 |
| gasLimit desc (Ethrex, Nethermind) | 12900 | 5.47x | +0.7% | 0.841 | 1.90× | 1.18× | -1.3% | 1.000 | 1.000 |
| gasLimit desc, same contract kept apart | 12881 | 5.46x | +0.5% | 0.840 | 1.87× | 1.17× | -0.9% | 1.000 | 1.000 |
| gasLimit desc, heavy and light alternated | 13003 | 5.51x | +1.5% | 0.842 | 1.55× | 1.17× | -0.4% | 1.000 | 1.000 |
| balance-diff desc | 12886 | 5.46x | +0.5% | 0.840 | 1.88× | 1.17× | -0.5% | 1.000 | 1.000 |
| GARET prediction desc | 12887 | 5.46x | +0.6% | 0.840 | 1.88× | 1.17× | -0.7% | 1.000 | 1.000 |
| oracle gasUsed desc | 12856 | 5.45x | +0.3% | 0.840 | 1.88× | 1.17× | -0.2% | 1.000 | 1.000 |
| oracle measured time desc | 12854 | 5.45x | +0.3% | 0.840 | 1.90× | 1.17× | -0.7% | 1.000 | 1.000 |

### 8 threads

Lower bound from the measured single-tx times: 8.00x over one thread. M = (T − A) / (T − L) per block, averaged: T one thread, A this run, L the longest tx alone. Exec time: time spent executing txs, summed over threads, over their single-tx time. Idle: share of thread time not executing a tx (queue, barrier, and the uneven finish).

| order | Mgas/s | speedup vs 1 thread | vs block order | M | exec time: small txs | exec time: rest | idle | model on measured times: makespan/bound | model on gas: makespan/bound |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| block order — OLS (Reth, Geth, Besu) | 14393 | 6.10x | +0.0% | 0.860 | 1.75× | 1.35× | 3.4% | 1.053 | 1.019 |
| shuffled (control: block order without its locality) | 13703 | 5.81x | -4.8% | 0.852 | 1.93× | 1.35× | 7.7% | 1.120 | 1.024 |
| gasLimit > 4M first (Besu PR #11916) | 14485 | 6.14x | +0.6% | 0.861 | 1.78× | 1.36× | 1.9% | 1.033 | 1.006 |
| gasLimit desc (Ethrex, Nethermind) | 14491 | 6.14x | +0.7% | 0.861 | 2.97× | 1.36× | -0.6% | 1.000 | 1.000 |
| gasLimit desc, same contract kept apart | 14582 | 6.18x | +1.3% | 0.862 | 2.93× | 1.35× | -0.1% | 1.000 | 1.000 |
| gasLimit desc, heavy and light alternated | 14848 | 6.29x | +3.2% | 0.865 | 1.87× | 1.36× | -0.5% | 1.000 | 1.000 |
| balance-diff desc | 14487 | 6.14x | +0.6% | 0.861 | 3.10× | 1.36× | -0.6% | 1.000 | 1.000 |
| GARET prediction desc | 14488 | 6.14x | +0.7% | 0.861 | 3.00× | 1.36× | -0.6% | 1.003 | 1.000 |
| oracle gasUsed desc | 14482 | 6.14x | +0.6% | 0.861 | 3.12× | 1.36× | -0.5% | 1.000 | 1.000 |
| oracle measured time desc | 14402 | 6.10x | +0.1% | 0.860 | 3.11× | 1.37× | -0.5% | 1.000 | 1.000 |
