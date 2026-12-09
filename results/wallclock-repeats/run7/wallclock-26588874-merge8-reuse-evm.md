## Wall-clock check (revm, in memory, 12 threads available)

- input: data/exec-26588874.jsonl; evaluated blocks: 37 (8 mainnet block(s) merged into each), 68328 txs; contract code shared between txs, as revm and clients cache it
- EVM: one per thread, reused for every tx (--reuse-evm)
- re-execution matches the receipt: gas used 99.99% of txs, success flag 100.00%
- one thread, each tx alone (median of 5): 2487 Mgas/s; whole block in order: 2321 Mgas/s
- gas as a time proxy, Σ|time − gas·T/G| / T per block: 61.1%
- small txs (gasUsed ≤ 60000): 3% of the single-tx time; whole blocks on one thread take 1.30× (small) and 1.08× (rest) their single-tx time
- slower than their gas says (callee:selector, Σ excess share of block time, ns/gas vs window):
  - `0xBa08ef4193a12BE61A768fd96e625b541702828F:656a7675`: 0.75 blocks' worth, 12.5× the average ns/gas
  - `0xE37A2663Cc9c119BA41572C40fAb0bbb23a5402f:5de4c42e`: 0.55 blocks' worth, 10.1× the average ns/gas
  - `0x0000000071727De22E5E9d8BAf0edAc6f37da032:765e827f`: 0.49 blocks' worth, 1.7× the average ns/gas
  - `0x169332Ae7D143E4B5c6baEdb2FEF77BFBdDB4011:8cae1374`: 0.44 blocks' worth, 1.3× the average ns/gas
  - `0x3B4D794a66304F130a4Db8F2551B0070dfCf5ca7:23ff50e1`: 0.36 blocks' worth, 13.4× the average ns/gas

### 4 threads

Lower bound from the measured single-tx times: 3.94x over one thread. M = (T − A) / (T − L) per block, averaged: T one thread, A this run, L the longest tx alone. Exec time: time spent executing txs, summed over threads, over their single-tx time. Idle: share of thread time not executing a tx (queue, barrier, and the uneven finish).

| order | Mgas/s | speedup vs 1 thread | vs block order | M | exec time: small txs | exec time: rest | idle | model on measured times: makespan/bound | model on gas: makespan/bound |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| block order — OLS (Reth, Geth, Besu) | 8521 | 3.67x | +0.0% | 0.778 | 1.37× | 1.13× | 2.9% | 1.025 | 1.019 |
| shuffled (control: block order without its locality) | 8225 | 3.54x | -3.5% | 0.768 | 1.51× | 1.13× | 5.6% | 1.054 | 1.023 |
| gasLimit > 4M first (Besu PR #11916) | 8615 | 3.71x | +1.1% | 0.781 | 1.40× | 1.14× | 0.7% | 1.014 | 1.004 |
| gasLimit desc (Ethrex, Nethermind) | 8664 | 3.73x | +1.7% | 0.783 | 1.56× | 1.16× | -1.7% | 1.000 | 1.000 |
| gasLimit desc, same contract kept apart | 8651 | 3.73x | +1.5% | 0.782 | 1.55× | 1.14× | -0.0% | 1.000 | 1.000 |
| gasLimit desc, heavy and light alternated | 8703 | 3.75x | +2.1% | 0.784 | 1.43× | 1.14× | -0.5% | 1.000 | 1.000 |
| balance-diff desc | 8629 | 3.72x | +1.3% | 0.782 | 1.54× | 1.13× | 0.6% | 1.000 | 1.000 |
| GARET prediction desc | 8594 | 3.70x | +0.9% | 0.780 | 1.53× | 1.15× | 0.0% | 1.003 | 1.000 |
| oracle gasUsed desc | 8624 | 3.72x | +1.2% | 0.781 | 1.56× | 1.15× | -0.3% | 1.000 | 1.000 |
| oracle measured time desc | 8646 | 3.73x | +1.5% | 0.782 | 1.55× | 1.14× | 0.1% | 1.000 | 1.000 |

### 8 threads

Lower bound from the measured single-tx times: 7.21x over one thread. M = (T − A) / (T − L) per block, averaged: T one thread, A this run, L the longest tx alone. Exec time: time spent executing txs, summed over threads, over their single-tx time. Idle: share of thread time not executing a tx (queue, barrier, and the uneven finish).

| order | Mgas/s | speedup vs 1 thread | vs block order | M | exec time: small txs | exec time: rest | idle | model on measured times: makespan/bound | model on gas: makespan/bound |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| block order — OLS (Reth, Geth, Besu) | 12481 | 5.38x | +0.0% | 0.872 | 1.76× | 1.38× | 12.8% | 1.107 | 1.076 |
| shuffled (control: block order without its locality) | 11881 | 5.12x | -4.8% | 0.863 | 1.90× | 1.37× | 17.0% | 1.176 | 1.096 |
| gasLimit > 4M first (Besu PR #11916) | 12939 | 5.58x | +3.7% | 0.879 | 1.78× | 1.44× | 5.9% | 1.050 | 1.019 |
| gasLimit desc (Ethrex, Nethermind) | 12845 | 5.53x | +2.9% | 0.878 | 2.81× | 1.45× | 3.6% | 1.001 | 1.000 |
| gasLimit desc, same contract kept apart | 13094 | 5.64x | +4.9% | 0.881 | 2.66× | 1.41× | 5.1% | 1.001 | 1.000 |
| gasLimit desc, heavy and light alternated | 13144 | 5.66x | +5.3% | 0.882 | 1.84× | 1.41× | 5.8% | 1.003 | 1.001 |
| balance-diff desc | 13157 | 5.67x | +5.4% | 0.882 | 2.87× | 1.39× | 5.4% | 1.001 | 1.000 |
| GARET prediction desc | 12862 | 5.54x | +3.1% | 0.878 | 2.71× | 1.40× | 7.3% | 1.009 | 1.001 |
| oracle gasUsed desc | 12853 | 5.54x | +3.0% | 0.878 | 2.91× | 1.41× | 5.9% | 1.000 | 1.000 |
| oracle measured time desc | 13068 | 5.63x | +4.7% | 0.881 | 3.00× | 1.38× | 6.2% | 1.000 | 1.000 |

### 12 threads

Lower bound from the measured single-tx times: 9.67x over one thread. M = (T − A) / (T − L) per block, averaged: T one thread, A this run, L the longest tx alone. Exec time: time spent executing txs, summed over threads, over their single-tx time. Idle: share of thread time not executing a tx (queue, barrier, and the uneven finish).

| order | Mgas/s | speedup vs 1 thread | vs block order | M | exec time: small txs | exec time: rest | idle | model on measured times: makespan/bound | model on gas: makespan/bound |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| block order — OLS (Reth, Geth, Besu) | 14324 | 6.17x | +0.0% | 0.898 | 2.22× | 1.64× | 20.3% | 1.177 | 1.153 |
| shuffled (control: block order without its locality) | 13619 | 5.87x | -4.9% | 0.890 | 2.36× | 1.63× | 24.5% | 1.278 | 1.187 |
| gasLimit > 4M first (Besu PR #11916) | 14899 | 6.42x | +4.0% | 0.904 | 2.16× | 1.67× | 16.1% | 1.103 | 1.038 |
| gasLimit desc (Ethrex, Nethermind) | 15029 | 6.48x | +4.9% | 0.906 | 3.90× | 1.69× | 11.9% | 1.018 | 1.000 |
| gasLimit desc, same contract kept apart | 15100 | 6.51x | +5.4% | 0.906 | 3.81× | 1.69× | 11.5% | 1.012 | 1.000 |
| gasLimit desc, heavy and light alternated | 15597 | 6.72x | +8.9% | 0.912 | 2.25× | 1.72× | 9.2% | 1.020 | 1.001 |
| balance-diff desc | 15328 | 6.60x | +7.0% | 0.909 | 4.10× | 1.70× | 9.2% | 1.003 | 1.001 |
| GARET prediction desc | 15044 | 6.48x | +5.0% | 0.906 | 3.90× | 1.69× | 11.6% | 1.020 | 1.012 |
| oracle gasUsed desc | 15138 | 6.52x | +5.7% | 0.907 | 4.15× | 1.69× | 10.7% | 1.003 | 1.001 |
| oracle measured time desc | 15101 | 6.51x | +5.4% | 0.907 | 4.31× | 1.69× | 10.6% | 1.000 | 1.002 |
