## Wall-clock check (revm, in memory, 12 threads available)

- input: data/exec-26588874.jsonl; evaluated blocks: 9 (32 mainnet block(s) merged into each), 66329 txs; contract code shared between txs, as revm and clients cache it
- EVM: one per thread, reused for every tx (--reuse-evm)
- txs claimed from the shared counter: 1 at a time
- re-execution matches the receipt: gas used 99.99% of txs, success flag 100.00%
- one thread, each tx alone (median of 5): 2427 Mgas/s; whole block in order: 2190 Mgas/s
- gas as a time proxy, Σ|time − gas·T/G| / T per block: 60.4%
- small txs (gasUsed ≤ 60000): 3% of the single-tx time; whole blocks on one thread take 1.46× (small) and 1.16× (rest) their single-tx time
- slower than their gas says (callee:selector, Σ excess share of block time, ns/gas vs window):
  - `0xBa08ef4193a12BE61A768fd96e625b541702828F:656a7675`: 0.16 blocks' worth, 11.8× the average ns/gas
  - `0xE37A2663Cc9c119BA41572C40fAb0bbb23a5402f:5de4c42e`: 0.16 blocks' worth, 10.2× the average ns/gas
  - `0x0000000071727De22E5E9d8BAf0edAc6f37da032:765e827f`: 0.11 blocks' worth, 1.7× the average ns/gas
  - `0x169332Ae7D143E4B5c6baEdb2FEF77BFBdDB4011:8cae1374`: 0.11 blocks' worth, 1.3× the average ns/gas
  - `0x3B4D794a66304F130a4Db8F2551B0070dfCf5ca7:23ff50e1`: 0.09 blocks' worth, 15.2× the average ns/gas

### 4 threads

Lower bound from the measured single-tx times: 4.00x over one thread. M = (T − A) / (T − L) per block, averaged: T one thread, A this run, L the longest tx alone. Exec time: time spent executing txs, summed over threads, over their single-tx time. Idle: share of thread time not executing a tx (queue, barrier, and the uneven finish).

| order | Mgas/s | speedup vs 1 thread | vs block order | M | exec time: small txs | exec time: rest | idle | model on measured times: makespan/bound | model on gas: makespan/bound |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| block order — OLS (Reth, Geth, Besu) | 8473 | 3.87x | +0.0% | 0.761 | 1.47× | 1.16× | -2.3% | 1.008 | 1.004 |
| shuffled (control: block order without its locality) | 8144 | 3.72x | -3.9% | 0.750 | 1.75× | 1.20× | -1.8% | 1.042 | 1.005 |
| gasLimit > 4M first (Besu PR #11916) | 8242 | 3.76x | -2.7% | 0.754 | 1.49× | 1.18× | -1.2% | 1.009 | 1.001 |
| gasLimit desc (Ethrex, Nethermind) | 8246 | 3.77x | -2.7% | 0.754 | 1.66× | 1.19× | -2.6% | 1.000 | 1.000 |
| gasLimit desc, same contract kept apart | 8321 | 3.80x | -1.8% | 0.756 | 1.81× | 1.19× | -3.6% | 1.000 | 1.000 |
| gasLimit desc, heavy and light alternated | 8091 | 3.70x | -4.5% | 0.748 | 1.59× | 1.22× | -2.5% | 1.000 | 1.000 |
| balance-diff desc | 8428 | 3.85x | -0.5% | 0.759 | 1.63× | 1.18× | -3.1% | 1.000 | 1.000 |
| GARET prediction desc | 8438 | 3.85x | -0.4% | 0.760 | 1.64× | 1.16× | -1.6% | 1.000 | 1.000 |
| oracle gasUsed desc | 8345 | 3.81x | -1.5% | 0.757 | 1.70× | 1.19× | -3.7% | 1.000 | 1.000 |
| oracle measured time desc | 8466 | 3.87x | -0.1% | 0.760 | 1.64× | 1.19× | -4.8% | 1.000 | 1.000 |

### 6 threads

Lower bound from the measured single-tx times: 6.00x over one thread. M = (T − A) / (T − L) per block, averaged: T one thread, A this run, L the longest tx alone. Exec time: time spent executing txs, summed over threads, over their single-tx time. Idle: share of thread time not executing a tx (queue, barrier, and the uneven finish).

| order | Mgas/s | speedup vs 1 thread | vs block order | M | exec time: small txs | exec time: rest | idle | model on measured times: makespan/bound | model on gas: makespan/bound |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| block order — OLS (Reth, Geth, Besu) | 11830 | 5.40x | +0.0% | 0.837 | 1.62× | 1.27× | -3.9% | 1.029 | 1.009 |
| shuffled (control: block order without its locality) | 11241 | 5.13x | -5.0% | 0.827 | 1.81× | 1.24× | 3.3% | 1.079 | 1.013 |
| gasLimit > 4M first (Besu PR #11916) | 11754 | 5.37x | -0.6% | 0.836 | 1.67× | 1.27× | -3.0% | 1.022 | 1.003 |
| gasLimit desc (Ethrex, Nethermind) | 12069 | 5.51x | +2.0% | 0.841 | 2.02× | 1.26× | -6.6% | 1.000 | 1.000 |
| gasLimit desc, same contract kept apart | 11855 | 5.41x | +0.2% | 0.838 | 2.17× | 1.31× | -8.6% | 1.000 | 1.000 |
| gasLimit desc, heavy and light alternated | 11853 | 5.41x | +0.2% | 0.838 | 1.75× | 1.28× | -5.4% | 1.000 | 1.000 |
| balance-diff desc | 11699 | 5.34x | -1.1% | 0.836 | 2.25× | 1.38× | -12.6% | 1.000 | 1.000 |
| GARET prediction desc | 11741 | 5.36x | -0.8% | 0.836 | 2.10× | 1.38× | -12.6% | 1.000 | 1.000 |
| oracle gasUsed desc | 11753 | 5.37x | -0.6% | 0.836 | 2.02× | 1.28× | -4.7% | 1.000 | 1.000 |
| oracle measured time desc | 11820 | 5.40x | -0.1% | 0.837 | 2.04× | 1.26× | -4.0% | 1.000 | 1.000 |

### 8 threads

Lower bound from the measured single-tx times: 8.00x over one thread. M = (T − A) / (T − L) per block, averaged: T one thread, A this run, L the longest tx alone. Exec time: time spent executing txs, summed over threads, over their single-tx time. Idle: share of thread time not executing a tx (queue, barrier, and the uneven finish).

| order | Mgas/s | speedup vs 1 thread | vs block order | M | exec time: small txs | exec time: rest | idle | model on measured times: makespan/bound | model on gas: makespan/bound |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| block order — OLS (Reth, Geth, Besu) | 13182 | 6.02x | +0.0% | 0.857 | 1.91× | 1.47× | -0.7% | 1.055 | 1.019 |
| shuffled (control: block order without its locality) | 12686 | 5.79x | -3.8% | 0.850 | 2.16× | 1.49× | 1.6% | 1.122 | 1.024 |
| gasLimit > 4M first (Besu PR #11916) | 13514 | 6.17x | +2.5% | 0.861 | 1.93× | 1.47× | -3.5% | 1.036 | 1.006 |
| gasLimit desc (Ethrex, Nethermind) | 13412 | 6.13x | +1.7% | 0.860 | 3.02× | 1.46× | -4.1% | 1.000 | 1.000 |
| gasLimit desc, same contract kept apart | 13260 | 6.06x | +0.6% | 0.858 | 2.93× | 1.45× | -1.8% | 1.000 | 1.000 |
| gasLimit desc, heavy and light alternated | 13452 | 6.14x | +2.0% | 0.861 | 2.13× | 1.47× | -3.4% | 1.000 | 1.000 |
| balance-diff desc | 13063 | 5.97x | -0.9% | 0.856 | 3.08× | 1.46× | -1.0% | 1.000 | 1.000 |
| GARET prediction desc | 13342 | 6.09x | +1.2% | 0.859 | 3.16× | 1.47× | -4.5% | 1.003 | 1.000 |
| oracle gasUsed desc | 13388 | 6.11x | +1.6% | 0.860 | 3.14× | 1.60× | -13.2% | 1.000 | 1.000 |
| oracle measured time desc | 13127 | 6.00x | -0.4% | 0.857 | 3.11× | 1.47× | -2.4% | 1.000 | 1.000 |
