## Wall-clock check (revm, in memory, 12 threads available)

- input: data/exec-26588874.jsonl; evaluated blocks: 9 (32 mainnet block(s) merged into each), 66329 txs; contract code shared between txs, as revm and clients cache it
- re-execution matches the receipt: gas used 99.99% of txs, success flag 100.00%
- one thread, each tx alone (median of 5): 2456 Mgas/s; whole block in order: 2278 Mgas/s
- gas as a time proxy, Σ|time − gas·T/G| / T per block: 56.7%
- small txs (gasUsed ≤ 60000): 4% of the single-tx time; whole blocks on one thread take 1.23× (small) and 1.07× (rest) their single-tx time
- slower than their gas says (callee:selector, Σ excess share of block time, ns/gas vs window):
  - `0xBa08ef4193a12BE61A768fd96e625b541702828F:656a7675`: 0.16 blocks' worth, 12.2× the average ns/gas
  - `0xE37A2663Cc9c119BA41572C40fAb0bbb23a5402f:5de4c42e`: 0.16 blocks' worth, 10.0× the average ns/gas
  - `0x0000000071727De22E5E9d8BAf0edAc6f37da032:765e827f`: 0.11 blocks' worth, 1.7× the average ns/gas
  - `0x169332Ae7D143E4B5c6baEdb2FEF77BFBdDB4011:8cae1374`: 0.09 blocks' worth, 1.2× the average ns/gas
  - `0x3B4D794a66304F130a4Db8F2551B0070dfCf5ca7:23ff50e1`: 0.08 blocks' worth, 12.9× the average ns/gas

### 2 threads

Lower bound from the measured single-tx times: 2.00x over one thread. M = (T − A) / (T − L) per block, averaged: T one thread, A this run, L the longest tx alone. Exec time: time spent executing txs, summed over threads, over their single-tx time. Idle: share of thread time not executing a tx (queue, barrier, and the uneven finish).

| order | Mgas/s | speedup vs 1 thread | vs block order | M | exec time: small txs | exec time: rest | idle | model on measured times: makespan/bound | model on gas: makespan/bound |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| block order — OLS (Reth, Geth, Besu) | 4407 | 1.93x | +0.0% | 0.497 | 1.34× | 1.10× | -0.0% | 1.001 | 1.000 |
| shuffled (control: block order without its locality) | 4331 | 1.90x | -1.7% | 0.488 | 1.47× | 1.11× | 0.9% | 1.011 | 1.000 |
| gasLimit > 4M first (Besu PR #11916) | 4424 | 1.94x | +0.4% | 0.499 | 1.36× | 1.11× | -0.6% | 1.001 | 1.000 |
| gasLimit desc (Ethrex, Nethermind) | 4383 | 1.92x | -0.5% | 0.494 | 1.58× | 1.10× | -0.1% | 1.000 | 1.000 |
| gasLimit desc, same contract kept apart | 4380 | 1.92x | -0.6% | 0.493 | 1.58× | 1.10× | -0.3% | 1.000 | 1.000 |
| gasLimit desc, heavy and light alternated | 4402 | 1.93x | -0.1% | 0.496 | 1.48× | 1.10× | -0.5% | 1.000 | 1.000 |
| balance-diff desc | 4381 | 1.92x | -0.6% | 0.493 | 1.58× | 1.12× | -1.3% | 1.000 | 1.000 |
| GARET prediction desc | 4368 | 1.92x | -0.9% | 0.492 | 1.58× | 1.11× | -0.1% | 1.000 | 1.000 |
| oracle gasUsed desc | 4362 | 1.92x | -1.0% | 0.491 | 1.62× | 1.11× | -0.3% | 1.000 | 1.000 |
| oracle measured time desc | 4366 | 1.92x | -0.9% | 0.492 | 1.59× | 1.11× | -0.2% | 1.000 | 1.000 |

### 4 threads

Lower bound from the measured single-tx times: 4.00x over one thread. M = (T − A) / (T − L) per block, averaged: T one thread, A this run, L the longest tx alone. Exec time: time spent executing txs, summed over threads, over their single-tx time. Idle: share of thread time not executing a tx (queue, barrier, and the uneven finish).

| order | Mgas/s | speedup vs 1 thread | vs block order | M | exec time: small txs | exec time: rest | idle | model on measured times: makespan/bound | model on gas: makespan/bound |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| block order — OLS (Reth, Geth, Besu) | 8494 | 3.73x | +0.0% | 0.752 | 1.49× | 1.14× | 0.4% | 1.006 | 1.004 |
| shuffled (control: block order without its locality) | 8220 | 3.61x | -3.2% | 0.743 | 1.56× | 1.14× | 3.4% | 1.041 | 1.005 |
| gasLimit > 4M first (Besu PR #11916) | 8490 | 3.73x | -0.1% | 0.752 | 1.54× | 1.14× | 0.3% | 1.007 | 1.001 |
| gasLimit desc (Ethrex, Nethermind) | 8356 | 3.67x | -1.6% | 0.748 | 1.97× | 1.14× | -0.4% | 1.000 | 1.000 |
| gasLimit desc, same contract kept apart | 8344 | 3.66x | -1.8% | 0.747 | 1.94× | 1.15× | -0.2% | 1.000 | 1.000 |
| gasLimit desc, heavy and light alternated | 8431 | 3.70x | -0.7% | 0.750 | 1.68× | 1.15× | -0.7% | 1.000 | 1.000 |
| balance-diff desc | 8355 | 3.67x | -1.6% | 0.748 | 1.98× | 1.14× | -0.1% | 1.000 | 1.000 |
| GARET prediction desc | 8348 | 3.67x | -1.7% | 0.748 | 1.96× | 1.14× | -0.1% | 1.000 | 1.000 |
| oracle gasUsed desc | 8351 | 3.67x | -1.7% | 0.748 | 1.98× | 1.15× | -0.5% | 1.000 | 1.000 |
| oracle measured time desc | 8350 | 3.67x | -1.7% | 0.748 | 1.99× | 1.14× | -0.2% | 1.000 | 1.000 |

### 6 threads

Lower bound from the measured single-tx times: 6.00x over one thread. M = (T − A) / (T − L) per block, averaged: T one thread, A this run, L the longest tx alone. Exec time: time spent executing txs, summed over threads, over their single-tx time. Idle: share of thread time not executing a tx (queue, barrier, and the uneven finish).

| order | Mgas/s | speedup vs 1 thread | vs block order | M | exec time: small txs | exec time: rest | idle | model on measured times: makespan/bound | model on gas: makespan/bound |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| block order — OLS (Reth, Geth, Besu) | 12219 | 5.36x | +0.0% | 0.836 | 1.65× | 1.19× | -0.4% | 1.026 | 1.009 |
| shuffled (control: block order without its locality) | 11759 | 5.16x | -3.8% | 0.829 | 1.69× | 1.20× | 2.3% | 1.075 | 1.013 |
| gasLimit > 4M first (Besu PR #11916) | 12274 | 5.39x | +0.5% | 0.837 | 1.67× | 1.18× | 0.3% | 1.019 | 1.003 |
| gasLimit desc (Ethrex, Nethermind) | 12191 | 5.35x | -0.2% | 0.836 | 2.29× | 1.18× | -1.5% | 1.000 | 1.000 |
| gasLimit desc, same contract kept apart | 12207 | 5.36x | -0.1% | 0.836 | 2.22× | 1.17× | -0.5% | 1.000 | 1.000 |
| gasLimit desc, heavy and light alternated | 12401 | 5.44x | +1.5% | 0.839 | 1.79× | 1.17× | -0.5% | 1.000 | 1.000 |
| balance-diff desc | 12227 | 5.37x | +0.1% | 0.837 | 2.27× | 1.16× | -0.6% | 1.000 | 1.000 |
| GARET prediction desc | 12206 | 5.36x | -0.1% | 0.836 | 2.23× | 1.17× | -0.4% | 1.000 | 1.000 |
| oracle gasUsed desc | 12149 | 5.33x | -0.6% | 0.835 | 2.29× | 1.17× | -0.2% | 1.000 | 1.000 |
| oracle measured time desc | 12185 | 5.35x | -0.3% | 0.836 | 2.33× | 1.18× | -1.7% | 1.000 | 1.000 |

### 8 threads

Lower bound from the measured single-tx times: 8.00x over one thread. M = (T − A) / (T − L) per block, averaged: T one thread, A this run, L the longest tx alone. Exec time: time spent executing txs, summed over threads, over their single-tx time. Idle: share of thread time not executing a tx (queue, barrier, and the uneven finish).

| order | Mgas/s | speedup vs 1 thread | vs block order | M | exec time: small txs | exec time: rest | idle | model on measured times: makespan/bound | model on gas: makespan/bound |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| block order — OLS (Reth, Geth, Besu) | 13936 | 6.12x | +0.0% | 0.860 | 2.03× | 1.36× | 1.5% | 1.052 | 1.019 |
| shuffled (control: block order without its locality) | 13219 | 5.80x | -5.1% | 0.851 | 1.99× | 1.34× | 7.9% | 1.117 | 1.024 |
| gasLimit > 4M first (Besu PR #11916) | 13935 | 6.12x | -0.0% | 0.860 | 2.11× | 1.35× | 1.8% | 1.031 | 1.006 |
| gasLimit desc (Ethrex, Nethermind) | 13588 | 5.97x | -2.5% | 0.856 | 3.72× | 1.35× | -0.5% | 1.000 | 1.000 |
| gasLimit desc, same contract kept apart | 13661 | 6.00x | -2.0% | 0.857 | 3.68× | 1.35× | -1.2% | 1.000 | 1.000 |
| gasLimit desc, heavy and light alternated | 14126 | 6.20x | +1.4% | 0.862 | 2.41× | 1.35× | -0.6% | 1.000 | 1.000 |
| balance-diff desc | 13525 | 5.94x | -2.9% | 0.855 | 3.83× | 1.36× | -0.9% | 1.000 | 1.000 |
| GARET prediction desc | 13589 | 5.97x | -2.5% | 0.856 | 3.75× | 1.36× | -1.0% | 1.000 | 1.000 |
| oracle gasUsed desc | 13503 | 5.93x | -3.1% | 0.855 | 3.85× | 1.35× | -0.1% | 1.000 | 1.000 |
| oracle measured time desc | 13507 | 5.93x | -3.1% | 0.855 | 3.89× | 1.35× | -0.6% | 1.000 | 1.000 |

### 12 threads

Lower bound from the measured single-tx times: 12.00x over one thread. M = (T − A) / (T − L) per block, averaged: T one thread, A this run, L the longest tx alone. Exec time: time spent executing txs, summed over threads, over their single-tx time. Idle: share of thread time not executing a tx (queue, barrier, and the uneven finish).

| order | Mgas/s | speedup vs 1 thread | vs block order | M | exec time: small txs | exec time: rest | idle | model on measured times: makespan/bound | model on gas: makespan/bound |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| block order — OLS (Reth, Geth, Besu) | 16364 | 7.18x | +0.0% | 0.885 | 2.71× | 1.67× | 4.7% | 1.106 | 1.039 |
| shuffled (control: block order without its locality) | 15785 | 6.93x | -3.5% | 0.880 | 2.59× | 1.64× | 10.1% | 1.202 | 1.048 |
| gasLimit > 4M first (Besu PR #11916) | 16854 | 7.40x | +3.0% | 0.889 | 2.88× | 1.66× | 1.8% | 1.058 | 1.012 |
| gasLimit desc (Ethrex, Nethermind) | 16176 | 7.10x | -1.1% | 0.883 | 5.93× | 1.66× | -1.4% | 1.000 | 1.000 |
| gasLimit desc, same contract kept apart | 16136 | 7.08x | -1.4% | 0.883 | 5.85× | 1.65× | -0.4% | 1.000 | 1.000 |
| gasLimit desc, heavy and light alternated | 17079 | 7.50x | +4.4% | 0.891 | 3.54× | 1.67× | -1.4% | 1.000 | 1.000 |
| balance-diff desc | 16016 | 7.03x | -2.1% | 0.882 | 6.06× | 1.68× | -1.5% | 1.000 | 1.000 |
| GARET prediction desc | 15811 | 6.94x | -3.4% | 0.880 | 5.91× | 1.70× | -1.1% | 1.006 | 1.000 |
| oracle gasUsed desc | 15936 | 7.00x | -2.6% | 0.881 | 6.14× | 1.67× | -1.0% | 1.000 | 1.000 |
| oracle measured time desc | 16003 | 7.03x | -2.2% | 0.882 | 6.19× | 1.66× | -0.9% | 1.000 | 1.000 |
