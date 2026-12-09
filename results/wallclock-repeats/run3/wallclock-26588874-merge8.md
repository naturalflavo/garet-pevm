## Wall-clock check (revm, in memory, 12 threads available)

- input: data/exec-26588874.jsonl; evaluated blocks: 37 (8 mainnet block(s) merged into each), 68328 txs; contract code shared between txs, as revm and clients cache it
- re-execution matches the receipt: gas used 99.99% of txs, success flag 100.00%
- one thread, each tx alone (median of 5): 2415 Mgas/s; whole block in order: 2250 Mgas/s
- gas as a time proxy, Σ|time − gas·T/G| / T per block: 58.0%
- small txs (gasUsed ≤ 60000): 4% of the single-tx time; whole blocks on one thread take 1.23× (small) and 1.07× (rest) their single-tx time
- slower than their gas says (callee:selector, Σ excess share of block time, ns/gas vs window):
  - `0xBa08ef4193a12BE61A768fd96e625b541702828F:656a7675`: 0.74 blocks' worth, 12.2× the average ns/gas
  - `0xE37A2663Cc9c119BA41572C40fAb0bbb23a5402f:5de4c42e`: 0.54 blocks' worth, 9.9× the average ns/gas
  - `0x0000000071727De22E5E9d8BAf0edAc6f37da032:765e827f`: 0.48 blocks' worth, 1.7× the average ns/gas
  - `0x169332Ae7D143E4B5c6baEdb2FEF77BFBdDB4011:8cae1374`: 0.36 blocks' worth, 1.2× the average ns/gas
  - `0x3B4D794a66304F130a4Db8F2551B0070dfCf5ca7:23ff50e1`: 0.35 blocks' worth, 13.1× the average ns/gas

### 2 threads

Lower bound from the measured single-tx times: 2.00x over one thread. M = (T − A) / (T − L) per block, averaged: T one thread, A this run, L the longest tx alone. Exec time: time spent executing txs, summed over threads, over their single-tx time. Idle: share of thread time not executing a tx (queue, barrier, and the uneven finish).

| order | Mgas/s | speedup vs 1 thread | vs block order | M | exec time: small txs | exec time: rest | idle | model on measured times: makespan/bound | model on gas: makespan/bound |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| block order — OLS (Reth, Geth, Besu) | 4367 | 1.94x | +0.0% | 0.516 | 1.33× | 1.10× | -0.2% | 1.004 | 1.002 |
| shuffled (control: block order without its locality) | 4343 | 1.93x | -0.5% | 0.513 | 1.41× | 1.10× | 0.2% | 1.007 | 1.004 |
| gasLimit > 4M first (Besu PR #11916) | 4396 | 1.95x | +0.7% | 0.520 | 1.34× | 1.09× | -0.4% | 1.002 | 1.000 |
| gasLimit desc (Ethrex, Nethermind) | 4334 | 1.93x | -0.8% | 0.512 | 1.59× | 1.10× | -0.4% | 1.000 | 1.000 |
| gasLimit desc, same contract kept apart | 4327 | 1.92x | -0.9% | 0.511 | 1.60× | 1.10× | -0.4% | 1.000 | 1.000 |
| balance-diff desc | 4323 | 1.92x | -1.0% | 0.511 | 1.61× | 1.11× | -1.1% | 1.000 | 1.000 |
| GARET prediction desc | 4329 | 1.92x | -0.9% | 0.511 | 1.58× | 1.11× | -1.0% | 1.000 | 1.000 |
| oracle gasUsed desc | 4317 | 1.92x | -1.1% | 0.510 | 1.60× | 1.11× | -0.7% | 1.000 | 1.000 |
| oracle measured time desc | 4312 | 1.92x | -1.3% | 0.509 | 1.61× | 1.10× | -0.5% | 1.000 | 1.000 |

### 4 threads

Lower bound from the measured single-tx times: 3.94x over one thread. M = (T − A) / (T − L) per block, averaged: T one thread, A this run, L the longest tx alone. Exec time: time spent executing txs, summed over threads, over their single-tx time. Idle: share of thread time not executing a tx (queue, barrier, and the uneven finish).

| order | Mgas/s | speedup vs 1 thread | vs block order | M | exec time: small txs | exec time: rest | idle | model on measured times: makespan/bound | model on gas: makespan/bound |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| block order — OLS (Reth, Geth, Besu) | 8232 | 3.66x | +0.0% | 0.775 | 1.50× | 1.14× | 1.3% | 1.023 | 1.019 |
| shuffled (control: block order without its locality) | 8020 | 3.56x | -2.6% | 0.768 | 1.50× | 1.12× | 5.4% | 1.051 | 1.023 |
| gasLimit > 4M first (Besu PR #11916) | 8300 | 3.69x | +0.8% | 0.777 | 1.53× | 1.13× | 1.8% | 1.012 | 1.004 |
| gasLimit desc (Ethrex, Nethermind) | 8235 | 3.66x | +0.0% | 0.774 | 2.00× | 1.13× | 0.6% | 1.000 | 1.000 |
| gasLimit desc, same contract kept apart | 8241 | 3.66x | +0.1% | 0.775 | 1.97× | 1.14× | -0.4% | 1.000 | 1.000 |
| balance-diff desc | 8194 | 3.64x | -0.5% | 0.773 | 2.03× | 1.14× | -0.2% | 1.000 | 1.000 |
| GARET prediction desc | 8208 | 3.65x | -0.3% | 0.773 | 2.01× | 1.14× | -0.1% | 1.002 | 1.000 |
| oracle gasUsed desc | 8193 | 3.64x | -0.5% | 0.773 | 2.05× | 1.15× | -0.4% | 1.000 | 1.000 |
| oracle measured time desc | 8199 | 3.64x | -0.4% | 0.773 | 2.05× | 1.14× | -0.1% | 1.000 | 1.000 |

### 6 threads

Lower bound from the measured single-tx times: 5.71x over one thread. M = (T − A) / (T − L) per block, averaged: T one thread, A this run, L the longest tx alone. Exec time: time spent executing txs, summed over threads, over their single-tx time. Idle: share of thread time not executing a tx (queue, barrier, and the uneven finish).

| order | Mgas/s | speedup vs 1 thread | vs block order | M | exec time: small txs | exec time: rest | idle | model on measured times: makespan/bound | model on gas: makespan/bound |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| block order — OLS (Reth, Geth, Besu) | 11412 | 5.07x | +0.0% | 0.857 | 1.66× | 1.17× | 6.1% | 1.064 | 1.043 |
| shuffled (control: block order without its locality) | 10875 | 4.83x | -4.7% | 0.847 | 1.59× | 1.16× | 11.7% | 1.113 | 1.055 |
| gasLimit > 4M first (Besu PR #11916) | 11641 | 5.17x | +2.0% | 0.860 | 1.67× | 1.16× | 5.4% | 1.031 | 1.011 |
| gasLimit desc (Ethrex, Nethermind) | 11561 | 5.14x | +1.3% | 0.859 | 2.40× | 1.17× | 2.8% | 1.002 | 1.000 |
| gasLimit desc, same contract kept apart | 11571 | 5.14x | +1.4% | 0.859 | 2.42× | 1.17× | 2.4% | 1.002 | 1.000 |
| balance-diff desc | 11629 | 5.17x | +1.9% | 0.860 | 2.47× | 1.21× | -1.2% | 1.000 | 1.000 |
| GARET prediction desc | 11627 | 5.17x | +1.9% | 0.860 | 2.40× | 1.19× | 0.1% | 1.004 | 1.000 |
| oracle gasUsed desc | 11620 | 5.16x | +1.8% | 0.860 | 2.45× | 1.17× | 1.5% | 1.000 | 1.000 |
| oracle measured time desc | 11518 | 5.12x | +0.9% | 0.858 | 2.54× | 1.19× | 0.9% | 1.000 | 1.000 |

### 8 threads

Lower bound from the measured single-tx times: 7.24x over one thread. M = (T − A) / (T − L) per block, averaged: T one thread, A this run, L the longest tx alone. Exec time: time spent executing txs, summed over threads, over their single-tx time. Idle: share of thread time not executing a tx (queue, barrier, and the uneven finish).

| order | Mgas/s | speedup vs 1 thread | vs block order | M | exec time: small txs | exec time: rest | idle | model on measured times: makespan/bound | model on gas: makespan/bound |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| block order — OLS (Reth, Geth, Besu) | 12434 | 5.53x | +0.0% | 0.875 | 2.07× | 1.33× | 12.2% | 1.102 | 1.076 |
| shuffled (control: block order without its locality) | 11858 | 5.27x | -4.6% | 0.866 | 1.97× | 1.33× | 16.9% | 1.170 | 1.096 |
| gasLimit > 4M first (Besu PR #11916) | 12819 | 5.70x | +3.1% | 0.880 | 2.10× | 1.34× | 8.9% | 1.046 | 1.019 |
| gasLimit desc (Ethrex, Nethermind) | 12681 | 5.64x | +2.0% | 0.878 | 3.73× | 1.34× | 5.4% | 1.001 | 1.000 |
| gasLimit desc, same contract kept apart | 12574 | 5.59x | +1.1% | 0.876 | 3.70× | 1.34× | 6.2% | 1.001 | 1.000 |
| balance-diff desc | 12455 | 5.54x | +0.2% | 0.875 | 3.91× | 1.35× | 6.2% | 1.000 | 1.000 |
| GARET prediction desc | 12505 | 5.56x | +0.6% | 0.875 | 3.75× | 1.35× | 6.2% | 1.007 | 1.001 |
| oracle gasUsed desc | 12462 | 5.54x | +0.2% | 0.874 | 3.92× | 1.35× | 5.6% | 1.000 | 1.000 |
| oracle measured time desc | 12600 | 5.60x | +1.3% | 0.876 | 4.01× | 1.35× | 4.8% | 1.000 | 1.000 |

### 12 threads

Lower bound from the measured single-tx times: 9.76x over one thread. M = (T − A) / (T − L) per block, averaged: T one thread, A this run, L the longest tx alone. Exec time: time spent executing txs, summed over threads, over their single-tx time. Idle: share of thread time not executing a tx (queue, barrier, and the uneven finish).

| order | Mgas/s | speedup vs 1 thread | vs block order | M | exec time: small txs | exec time: rest | idle | model on measured times: makespan/bound | model on gas: makespan/bound |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| block order — OLS (Reth, Geth, Besu) | 14099 | 6.27x | +0.0% | 0.898 | 2.78× | 1.60× | 19.5% | 1.173 | 1.153 |
| shuffled (control: block order without its locality) | 13341 | 5.93x | -5.4% | 0.890 | 2.69× | 1.60× | 24.2% | 1.275 | 1.187 |
| gasLimit > 4M first (Besu PR #11916) | 14793 | 6.57x | +4.9% | 0.906 | 2.72× | 1.62× | 14.9% | 1.096 | 1.038 |
| gasLimit desc (Ethrex, Nethermind) | 14727 | 6.55x | +4.4% | 0.905 | 5.58× | 1.64× | 8.2% | 1.008 | 1.000 |
| gasLimit desc, same contract kept apart | 14428 | 6.41x | +2.3% | 0.902 | 5.52× | 1.66× | 9.3% | 1.005 | 1.000 |
| balance-diff desc | 14269 | 6.34x | +1.2% | 0.900 | 5.90× | 1.64× | 10.3% | 1.000 | 1.001 |
| GARET prediction desc | 14329 | 6.37x | +1.6% | 0.900 | 5.66× | 1.63× | 11.0% | 1.019 | 1.012 |
| oracle gasUsed desc | 14263 | 6.34x | +1.2% | 0.899 | 5.84× | 1.65× | 10.3% | 1.000 | 1.001 |
| oracle measured time desc | 14350 | 6.38x | +1.8% | 0.900 | 6.10× | 1.67× | 8.1% | 1.000 | 1.002 |
