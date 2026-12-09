## Wall-clock check (revm, in memory, 12 threads available)

- input: data/exec-26588874.jsonl; evaluated blocks: 9 (32 mainnet block(s) merged into each), 66329 txs; contract code shared between txs, as revm and clients cache it
- EVM: one per thread, reused for every tx (--reuse-evm)
- txs claimed from the shared counter: 8 at a time
- re-execution matches the receipt: gas used 99.99% of txs, success flag 100.00%
- one thread, each tx alone (median of 5): 2514 Mgas/s; whole block in order: 2334 Mgas/s
- gas as a time proxy, Σ|time − gas·T/G| / T per block: 59.9%
- small txs (gasUsed ≤ 60000): 3% of the single-tx time; whole blocks on one thread take 1.28× (small) and 1.07× (rest) their single-tx time
- slower than their gas says (callee:selector, Σ excess share of block time, ns/gas vs window):
  - `0xE37A2663Cc9c119BA41572C40fAb0bbb23a5402f:5de4c42e`: 0.16 blocks' worth, 10.2× the average ns/gas
  - `0xBa08ef4193a12BE61A768fd96e625b541702828F:656a7675`: 0.16 blocks' worth, 12.3× the average ns/gas
  - `0x0000000071727De22E5E9d8BAf0edAc6f37da032:765e827f`: 0.12 blocks' worth, 1.7× the average ns/gas
  - `0x169332Ae7D143E4B5c6baEdb2FEF77BFBdDB4011:8cae1374`: 0.11 blocks' worth, 1.3× the average ns/gas
  - `0x3B4D794a66304F130a4Db8F2551B0070dfCf5ca7:23ff50e1`: 0.08 blocks' worth, 13.6× the average ns/gas

### 4 threads

Lower bound from the measured single-tx times: 4.00x over one thread. M = (T − A) / (T − L) per block, averaged: T one thread, A this run, L the longest tx alone. Exec time: time spent executing txs, summed over threads, over their single-tx time. Idle: share of thread time not executing a tx (queue, barrier, and the uneven finish).

| order | Mgas/s | speedup vs 1 thread | vs block order | M | exec time: small txs | exec time: rest | idle | model on measured times: makespan/bound | model on gas: makespan/bound |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| block order — OLS (Reth, Geth, Besu) | 8686 | 3.72x | +0.0% | 0.752 | 1.41× | 1.14× | 1.2% | 1.008 | 1.004 |
| shuffled (control: block order without its locality) | 8412 | 3.60x | -3.2% | 0.744 | 1.62× | 1.14× | 3.6% | 1.041 | 1.005 |
| gasLimit > 4M first (Besu PR #11916) | 8755 | 3.75x | +0.8% | 0.755 | 1.41× | 1.13× | 0.7% | 1.008 | 1.001 |
| gasLimit desc (Ethrex, Nethermind) | 8821 | 3.78x | +1.6% | 0.757 | 1.57× | 1.13× | -0.5% | 1.000 | 1.000 |
| gasLimit desc, same contract kept apart | 8721 | 3.74x | +0.4% | 0.754 | 1.65× | 1.15× | -0.8% | 1.000 | 1.000 |
| gasLimit desc, heavy and light alternated | 8795 | 3.77x | +1.3% | 0.756 | 1.50× | 1.14× | -0.9% | 1.000 | 1.000 |
| balance-diff desc | 8801 | 3.77x | +1.3% | 0.756 | 1.56× | 1.13× | -0.2% | 1.000 | 1.000 |
| GARET prediction desc | 8794 | 3.77x | +1.2% | 0.756 | 1.55× | 1.14× | -0.3% | 1.000 | 1.000 |
| oracle gasUsed desc | 8816 | 3.78x | +1.5% | 0.757 | 1.57× | 1.14× | -0.6% | 1.000 | 1.000 |
| oracle measured time desc | 8762 | 3.75x | +0.9% | 0.755 | 1.59× | 1.14× | -0.8% | 1.000 | 1.000 |

### 6 threads

Lower bound from the measured single-tx times: 6.00x over one thread. M = (T − A) / (T − L) per block, averaged: T one thread, A this run, L the longest tx alone. Exec time: time spent executing txs, summed over threads, over their single-tx time. Idle: share of thread time not executing a tx (queue, barrier, and the uneven finish).

| order | Mgas/s | speedup vs 1 thread | vs block order | M | exec time: small txs | exec time: rest | idle | model on measured times: makespan/bound | model on gas: makespan/bound |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| block order — OLS (Reth, Geth, Besu) | 12420 | 5.32x | +0.0% | 0.835 | 1.47× | 1.18× | 2.1% | 1.028 | 1.009 |
| shuffled (control: block order without its locality) | 11885 | 5.09x | -4.3% | 0.827 | 1.68× | 1.18× | 6.0% | 1.077 | 1.013 |
| gasLimit > 4M first (Besu PR #11916) | 12551 | 5.38x | +1.1% | 0.838 | 1.49× | 1.19× | 0.2% | 1.020 | 1.003 |
| gasLimit desc (Ethrex, Nethermind) | 12753 | 5.46x | +2.7% | 0.841 | 1.88× | 1.18× | -1.4% | 1.000 | 1.000 |
| gasLimit desc, same contract kept apart | 12496 | 5.35x | +0.6% | 0.837 | 1.96× | 1.20× | -0.8% | 1.000 | 1.000 |
| gasLimit desc, heavy and light alternated | 12560 | 5.38x | +1.1% | 0.838 | 1.56× | 1.19× | 0.1% | 1.000 | 1.000 |
| balance-diff desc | 12717 | 5.45x | +2.4% | 0.840 | 1.80× | 1.18× | -0.6% | 1.000 | 1.000 |
| GARET prediction desc | 12769 | 5.47x | +2.8% | 0.841 | 1.81× | 1.17× | -0.7% | 1.000 | 1.000 |
| oracle gasUsed desc | 12764 | 5.47x | +2.8% | 0.841 | 1.87× | 1.17× | -0.5% | 1.000 | 1.000 |
| oracle measured time desc | 12457 | 5.34x | +0.3% | 0.836 | 1.89× | 1.17× | 1.4% | 1.000 | 1.000 |

### 8 threads

Lower bound from the measured single-tx times: 8.00x over one thread. M = (T − A) / (T − L) per block, averaged: T one thread, A this run, L the longest tx alone. Exec time: time spent executing txs, summed over threads, over their single-tx time. Idle: share of thread time not executing a tx (queue, barrier, and the uneven finish).

| order | Mgas/s | speedup vs 1 thread | vs block order | M | exec time: small txs | exec time: rest | idle | model on measured times: makespan/bound | model on gas: makespan/bound |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| block order — OLS (Reth, Geth, Besu) | 13794 | 5.91x | +0.0% | 0.855 | 1.76× | 1.37× | 5.0% | 1.055 | 1.019 |
| shuffled (control: block order without its locality) | 13261 | 5.68x | -3.9% | 0.848 | 1.98× | 1.38× | 7.7% | 1.120 | 1.024 |
| gasLimit > 4M first (Besu PR #11916) | 14141 | 6.06x | +2.5% | 0.859 | 1.76× | 1.39× | 1.7% | 1.034 | 1.006 |
| gasLimit desc (Ethrex, Nethermind) | 14209 | 6.09x | +3.0% | 0.860 | 2.93× | 1.39× | -1.1% | 1.000 | 1.000 |
| gasLimit desc, same contract kept apart | 14127 | 6.05x | +2.4% | 0.859 | 2.96× | 1.41× | -2.3% | 1.000 | 1.000 |
| gasLimit desc, heavy and light alternated | 14464 | 6.20x | +4.9% | 0.863 | 1.84× | 1.39× | -0.9% | 1.000 | 1.000 |
| balance-diff desc | 14213 | 6.09x | +3.0% | 0.860 | 2.94× | 1.39× | -1.6% | 1.000 | 1.000 |
| GARET prediction desc | 14155 | 6.06x | +2.6% | 0.859 | 2.85× | 1.39× | -0.6% | 1.003 | 1.000 |
| oracle gasUsed desc | 14119 | 6.05x | +2.4% | 0.859 | 2.99× | 1.39× | -1.0% | 1.000 | 1.000 |
| oracle measured time desc | 13371 | 5.73x | -3.1% | 0.849 | 3.03× | 1.38× | 4.9% | 1.000 | 1.000 |
