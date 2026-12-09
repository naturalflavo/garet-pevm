## Wall-clock check (revm, in memory, 12 threads available)

- input: data/exec-26588874.jsonl; evaluated blocks: 9 (32 mainnet block(s) merged into each), 66329 txs; contract code shared between txs, as revm and clients cache it
- re-execution matches the receipt: gas used 99.99% of txs, success flag 100.00%
- one thread, each tx alone (median of 5): 2460 Mgas/s; whole block in order: 2288 Mgas/s
- gas as a time proxy, Σ|time − gas·T/G| / T per block: 56.9%
- small txs (gasUsed ≤ 60000): 4% of the single-tx time; whole blocks on one thread take 1.23× (small) and 1.07× (rest) their single-tx time
- slower than their gas says (callee:selector, Σ excess share of block time, ns/gas vs window):
  - `0xE37A2663Cc9c119BA41572C40fAb0bbb23a5402f:5de4c42e`: 0.16 blocks' worth, 10.1× the average ns/gas
  - `0xBa08ef4193a12BE61A768fd96e625b541702828F:656a7675`: 0.16 blocks' worth, 12.1× the average ns/gas
  - `0x0000000071727De22E5E9d8BAf0edAc6f37da032:765e827f`: 0.11 blocks' worth, 1.7× the average ns/gas
  - `0x169332Ae7D143E4B5c6baEdb2FEF77BFBdDB4011:8cae1374`: 0.08 blocks' worth, 1.2× the average ns/gas
  - `0x3B4D794a66304F130a4Db8F2551B0070dfCf5ca7:23ff50e1`: 0.08 blocks' worth, 13.3× the average ns/gas

### 2 threads

Lower bound from the measured single-tx times: 2.00x over one thread. M = (T − A) / (T − L) per block, averaged: T one thread, A this run, L the longest tx alone. Exec time: time spent executing txs, summed over threads, over their single-tx time. Idle: share of thread time not executing a tx (queue, barrier, and the uneven finish).

| order | Mgas/s | speedup vs 1 thread | vs block order | M | exec time: small txs | exec time: rest | idle | model on measured times: makespan/bound | model on gas: makespan/bound |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| block order — OLS (Reth, Geth, Besu) | 4448 | 1.94x | +0.0% | 0.499 | 1.35× | 1.10× | -0.8% | 1.001 | 1.000 |
| shuffled (control: block order without its locality) | 4346 | 1.90x | -2.3% | 0.487 | 1.48× | 1.11× | 0.6% | 1.011 | 1.000 |
| gasLimit > 4M first (Besu PR #11916) | 4435 | 1.94x | -0.3% | 0.497 | 1.36× | 1.10× | -0.2% | 1.001 | 1.000 |
| gasLimit desc (Ethrex, Nethermind) | 4404 | 1.92x | -1.0% | 0.494 | 1.60× | 1.10× | -0.6% | 1.000 | 1.000 |
| gasLimit desc, same contract kept apart | 4402 | 1.92x | -1.0% | 0.493 | 1.60× | 1.10× | -0.6% | 1.000 | 1.000 |
| balance-diff desc | 4403 | 1.92x | -1.0% | 0.494 | 1.60× | 1.10× | -0.6% | 1.000 | 1.000 |
| GARET prediction desc | 4405 | 1.93x | -1.0% | 0.494 | 1.62× | 1.11× | -1.4% | 1.000 | 1.000 |
| oracle gasUsed desc | 4383 | 1.92x | -1.5% | 0.491 | 1.60× | 1.13× | -2.4% | 1.000 | 1.000 |
| oracle measured time desc | 4390 | 1.92x | -1.3% | 0.492 | 1.60× | 1.11× | -0.6% | 1.000 | 1.000 |

### 4 threads

Lower bound from the measured single-tx times: 4.00x over one thread. M = (T − A) / (T − L) per block, averaged: T one thread, A this run, L the longest tx alone. Exec time: time spent executing txs, summed over threads, over their single-tx time. Idle: share of thread time not executing a tx (queue, barrier, and the uneven finish).

| order | Mgas/s | speedup vs 1 thread | vs block order | M | exec time: small txs | exec time: rest | idle | model on measured times: makespan/bound | model on gas: makespan/bound |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| block order — OLS (Reth, Geth, Besu) | 8547 | 3.74x | +0.0% | 0.753 | 1.50× | 1.14× | -0.6% | 1.007 | 1.004 |
| shuffled (control: block order without its locality) | 8262 | 3.61x | -3.3% | 0.743 | 1.56× | 1.14× | 3.1% | 1.040 | 1.005 |
| gasLimit > 4M first (Besu PR #11916) | 8530 | 3.73x | -0.2% | 0.752 | 1.56× | 1.14× | -0.6% | 1.008 | 1.001 |
| gasLimit desc (Ethrex, Nethermind) | 8435 | 3.69x | -1.3% | 0.749 | 2.03× | 1.14× | -1.3% | 1.000 | 1.000 |
| gasLimit desc, same contract kept apart | 8428 | 3.68x | -1.4% | 0.749 | 1.97× | 1.14× | -0.9% | 1.000 | 1.000 |
| balance-diff desc | 8407 | 3.67x | -1.6% | 0.748 | 2.01× | 1.14× | -0.8% | 1.000 | 1.000 |
| GARET prediction desc | 8421 | 3.68x | -1.5% | 0.749 | 1.99× | 1.14× | -0.8% | 1.000 | 1.000 |
| oracle gasUsed desc | 8408 | 3.68x | -1.6% | 0.748 | 2.00× | 1.14× | -1.0% | 1.000 | 1.000 |
| oracle measured time desc | 8408 | 3.67x | -1.6% | 0.748 | 2.00× | 1.14× | -0.4% | 1.000 | 1.000 |

### 6 threads

Lower bound from the measured single-tx times: 6.00x over one thread. M = (T − A) / (T − L) per block, averaged: T one thread, A this run, L the longest tx alone. Exec time: time spent executing txs, summed over threads, over their single-tx time. Idle: share of thread time not executing a tx (queue, barrier, and the uneven finish).

| order | Mgas/s | speedup vs 1 thread | vs block order | M | exec time: small txs | exec time: rest | idle | model on measured times: makespan/bound | model on gas: makespan/bound |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| block order — OLS (Reth, Geth, Besu) | 12307 | 5.38x | +0.0% | 0.837 | 1.62× | 1.16× | 1.3% | 1.027 | 1.009 |
| shuffled (control: block order without its locality) | 11815 | 5.16x | -4.0% | 0.829 | 1.66× | 1.17× | 4.5% | 1.075 | 1.013 |
| gasLimit > 4M first (Besu PR #11916) | 12361 | 5.40x | +0.4% | 0.838 | 1.69× | 1.18× | -0.4% | 1.020 | 1.003 |
| gasLimit desc (Ethrex, Nethermind) | 12123 | 5.30x | -1.5% | 0.834 | 2.39× | 1.19× | -2.3% | 1.000 | 1.000 |
| gasLimit desc, same contract kept apart | 12234 | 5.35x | -0.6% | 0.836 | 2.36× | 1.19× | -3.2% | 1.000 | 1.000 |
| balance-diff desc | 12112 | 5.29x | -1.6% | 0.834 | 2.39× | 1.18× | -1.3% | 1.000 | 1.000 |
| GARET prediction desc | 12072 | 5.28x | -1.9% | 0.833 | 2.38× | 1.19× | -1.3% | 1.000 | 1.000 |
| oracle gasUsed desc | 12112 | 5.29x | -1.6% | 0.834 | 2.39× | 1.19× | -1.7% | 1.000 | 1.000 |
| oracle measured time desc | 12260 | 5.36x | -0.4% | 0.836 | 2.39× | 1.17× | -1.9% | 1.000 | 1.000 |

### 8 threads

Lower bound from the measured single-tx times: 8.00x over one thread. M = (T − A) / (T − L) per block, averaged: T one thread, A this run, L the longest tx alone. Exec time: time spent executing txs, summed over threads, over their single-tx time. Idle: share of thread time not executing a tx (queue, barrier, and the uneven finish).

| order | Mgas/s | speedup vs 1 thread | vs block order | M | exec time: small txs | exec time: rest | idle | model on measured times: makespan/bound | model on gas: makespan/bound |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| block order — OLS (Reth, Geth, Besu) | 14008 | 6.12x | +0.0% | 0.860 | 2.00× | 1.34× | 2.3% | 1.052 | 1.019 |
| shuffled (control: block order without its locality) | 13409 | 5.86x | -4.3% | 0.853 | 2.00× | 1.36× | 5.4% | 1.117 | 1.024 |
| gasLimit > 4M first (Besu PR #11916) | 14146 | 6.18x | +1.0% | 0.862 | 2.11× | 1.35× | 0.8% | 1.033 | 1.006 |
| gasLimit desc (Ethrex, Nethermind) | 13733 | 6.00x | -2.0% | 0.857 | 3.58× | 1.35× | -0.8% | 1.000 | 1.000 |
| gasLimit desc, same contract kept apart | 13799 | 6.03x | -1.5% | 0.858 | 3.56× | 1.34× | -0.8% | 1.000 | 1.000 |
| balance-diff desc | 13668 | 5.97x | -2.4% | 0.856 | 3.71× | 1.35× | -0.9% | 1.000 | 1.000 |
| GARET prediction desc | 13641 | 5.96x | -2.6% | 0.856 | 3.67× | 1.35× | -0.4% | 1.000 | 1.000 |
| oracle gasUsed desc | 13710 | 5.99x | -2.1% | 0.856 | 3.74× | 1.35× | -1.5% | 1.000 | 1.000 |
| oracle measured time desc | 13693 | 5.98x | -2.3% | 0.856 | 3.76× | 1.36× | -1.6% | 1.000 | 1.000 |

### 12 threads

Lower bound from the measured single-tx times: 12.00x over one thread. M = (T − A) / (T − L) per block, averaged: T one thread, A this run, L the longest tx alone. Exec time: time spent executing txs, summed over threads, over their single-tx time. Idle: share of thread time not executing a tx (queue, barrier, and the uneven finish).

| order | Mgas/s | speedup vs 1 thread | vs block order | M | exec time: small txs | exec time: rest | idle | model on measured times: makespan/bound | model on gas: makespan/bound |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| block order — OLS (Reth, Geth, Besu) | 16263 | 7.11x | +0.0% | 0.883 | 2.77× | 1.72× | 2.9% | 1.108 | 1.039 |
| shuffled (control: block order without its locality) | 15237 | 6.66x | -6.3% | 0.874 | 2.65× | 1.70× | 10.1% | 1.202 | 1.048 |
| gasLimit > 4M first (Besu PR #11916) | 16863 | 7.37x | +3.7% | 0.889 | 2.80× | 1.68× | 1.4% | 1.060 | 1.012 |
| gasLimit desc (Ethrex, Nethermind) | 15979 | 6.98x | -1.8% | 0.881 | 5.56× | 1.70× | -0.9% | 1.000 | 1.000 |
| gasLimit desc, same contract kept apart | 16103 | 7.04x | -1.0% | 0.882 | 5.46× | 1.71× | -2.1% | 1.000 | 1.000 |
| balance-diff desc | 15890 | 6.94x | -2.3% | 0.880 | 5.70× | 1.72× | -2.1% | 1.000 | 1.000 |
| GARET prediction desc | 15869 | 6.94x | -2.4% | 0.880 | 5.60× | 1.72× | -1.7% | 1.006 | 1.000 |
| oracle gasUsed desc | 15969 | 6.98x | -1.8% | 0.881 | 5.81× | 1.74× | -3.6% | 1.000 | 1.000 |
| oracle measured time desc | 15816 | 6.91x | -2.8% | 0.879 | 5.80× | 1.69× | -0.3% | 1.000 | 1.000 |
