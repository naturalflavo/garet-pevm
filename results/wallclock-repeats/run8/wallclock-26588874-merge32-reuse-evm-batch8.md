## Wall-clock check (revm, in memory, 12 threads available)

- input: data/exec-26588874.jsonl; evaluated blocks: 9 (32 mainnet block(s) merged into each), 66329 txs; contract code shared between txs, as revm and clients cache it
- EVM: one per thread, reused for every tx (--reuse-evm)
- txs claimed from the shared counter: 8 at a time
- re-execution matches the receipt: gas used 99.99% of txs, success flag 100.00%
- one thread, each tx alone (median of 5): 2489 Mgas/s; whole block in order: 2303 Mgas/s
- gas as a time proxy, Σ|time − gas·T/G| / T per block: 60.0%
- small txs (gasUsed ≤ 60000): 3% of the single-tx time; whole blocks on one thread take 1.28× (small) and 1.08× (rest) their single-tx time
- slower than their gas says (callee:selector, Σ excess share of block time, ns/gas vs window):
  - `0xE37A2663Cc9c119BA41572C40fAb0bbb23a5402f:5de4c42e`: 0.17 blocks' worth, 10.3× the average ns/gas
  - `0xBa08ef4193a12BE61A768fd96e625b541702828F:656a7675`: 0.16 blocks' worth, 12.1× the average ns/gas
  - `0x0000000071727De22E5E9d8BAf0edAc6f37da032:765e827f`: 0.12 blocks' worth, 1.7× the average ns/gas
  - `0x169332Ae7D143E4B5c6baEdb2FEF77BFBdDB4011:8cae1374`: 0.11 blocks' worth, 1.3× the average ns/gas
  - `0x3B4D794a66304F130a4Db8F2551B0070dfCf5ca7:23ff50e1`: 0.08 blocks' worth, 13.6× the average ns/gas

### 4 threads

Lower bound from the measured single-tx times: 4.00x over one thread. M = (T − A) / (T − L) per block, averaged: T one thread, A this run, L the longest tx alone. Exec time: time spent executing txs, summed over threads, over their single-tx time. Idle: share of thread time not executing a tx (queue, barrier, and the uneven finish).

| order | Mgas/s | speedup vs 1 thread | vs block order | M | exec time: small txs | exec time: rest | idle | model on measured times: makespan/bound | model on gas: makespan/bound |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| block order — OLS (Reth, Geth, Besu) | 8186 | 3.55x | +0.0% | 0.740 | 1.57× | 1.28× | -5.9% | 1.007 | 1.004 |
| shuffled (control: block order without its locality) | 8000 | 3.47x | -2.3% | 0.733 | 1.72× | 1.20× | 2.4% | 1.041 | 1.005 |
| gasLimit > 4M first (Besu PR #11916) | 8366 | 3.63x | +2.2% | 0.746 | 1.64× | 1.25× | -6.4% | 1.008 | 1.001 |
| gasLimit desc (Ethrex, Nethermind) | 8555 | 3.71x | +4.5% | 0.752 | 1.60× | 1.18× | -2.3% | 1.000 | 1.000 |
| gasLimit desc, same contract kept apart | 8102 | 3.52x | -1.0% | 0.738 | 1.72× | 1.24× | -1.7% | 1.000 | 1.000 |
| gasLimit desc, heavy and light alternated | 8601 | 3.73x | +5.1% | 0.754 | 1.52× | 1.18× | -3.0% | 1.000 | 1.000 |
| balance-diff desc | 8594 | 3.73x | +5.0% | 0.753 | 1.59× | 1.18× | -2.9% | 1.000 | 1.000 |
| GARET prediction desc | 8455 | 3.67x | +3.3% | 0.749 | 1.57× | 1.17× | -0.0% | 1.000 | 1.000 |
| oracle gasUsed desc | 8476 | 3.68x | +3.5% | 0.750 | 1.57× | 1.17× | -0.8% | 1.000 | 1.000 |
| oracle measured time desc | 8456 | 3.67x | +3.3% | 0.749 | 1.81× | 1.18× | -1.7% | 1.000 | 1.000 |

### 6 threads

Lower bound from the measured single-tx times: 6.00x over one thread. M = (T − A) / (T − L) per block, averaged: T one thread, A this run, L the longest tx alone. Exec time: time spent executing txs, summed over threads, over their single-tx time. Idle: share of thread time not executing a tx (queue, barrier, and the uneven finish).

| order | Mgas/s | speedup vs 1 thread | vs block order | M | exec time: small txs | exec time: rest | idle | model on measured times: makespan/bound | model on gas: makespan/bound |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| block order — OLS (Reth, Geth, Besu) | 12001 | 5.21x | +0.0% | 0.831 | 1.74× | 1.45× | -17.1% | 1.027 | 1.009 |
| shuffled (control: block order without its locality) | 11465 | 4.98x | -4.5% | 0.822 | 1.97× | 1.45× | -12.6% | 1.077 | 1.013 |
| gasLimit > 4M first (Besu PR #11916) | 12174 | 5.29x | +1.4% | 0.834 | 1.63× | 1.39× | -13.7% | 1.020 | 1.003 |
| gasLimit desc (Ethrex, Nethermind) | 12491 | 5.42x | +4.1% | 0.839 | 1.95× | 1.38× | -16.9% | 1.000 | 1.000 |
| gasLimit desc, same contract kept apart | 11884 | 5.16x | -1.0% | 0.830 | 2.06× | 1.46× | -17.5% | 1.000 | 1.000 |
| gasLimit desc, heavy and light alternated | 12214 | 5.30x | +1.8% | 0.835 | 1.71× | 1.39× | -14.3% | 1.000 | 1.000 |
| balance-diff desc | 12458 | 5.41x | +3.8% | 0.839 | 1.89× | 1.32× | -11.1% | 1.000 | 1.000 |
| GARET prediction desc | 12361 | 5.37x | +3.0% | 0.837 | 2.04× | 1.37× | -14.8% | 1.000 | 1.000 |
| oracle gasUsed desc | 12232 | 5.31x | +1.9% | 0.835 | 2.04× | 1.50× | -23.8% | 1.000 | 1.000 |
| oracle measured time desc | 11724 | 5.09x | -2.3% | 0.827 | 2.11× | 1.50× | -18.8% | 1.000 | 1.000 |

### 8 threads

Lower bound from the measured single-tx times: 8.00x over one thread. M = (T − A) / (T − L) per block, averaged: T one thread, A this run, L the longest tx alone. Exec time: time spent executing txs, summed over threads, over their single-tx time. Idle: share of thread time not executing a tx (queue, barrier, and the uneven finish).

| order | Mgas/s | speedup vs 1 thread | vs block order | M | exec time: small txs | exec time: rest | idle | model on measured times: makespan/bound | model on gas: makespan/bound |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| block order — OLS (Reth, Geth, Besu) | 13087 | 5.68x | +0.0% | 0.848 | 1.89× | 1.50× | 0.5% | 1.053 | 1.019 |
| shuffled (control: block order without its locality) | 12721 | 5.52x | -2.8% | 0.843 | 2.18× | 1.58× | -1.9% | 1.120 | 1.024 |
| gasLimit > 4M first (Besu PR #11916) | 13522 | 5.87x | +3.3% | 0.854 | 1.83× | 1.50× | -2.7% | 1.033 | 1.006 |
| gasLimit desc (Ethrex, Nethermind) | 13391 | 5.81x | +2.3% | 0.852 | 2.92× | 1.48× | -2.3% | 1.000 | 1.000 |
| gasLimit desc, same contract kept apart | 13443 | 5.84x | +2.7% | 0.853 | 3.04× | 1.66× | -14.6% | 1.000 | 1.000 |
| gasLimit desc, heavy and light alternated | 13743 | 5.97x | +5.0% | 0.857 | 1.92× | 1.47× | -2.3% | 1.000 | 1.000 |
| balance-diff desc | 13547 | 5.88x | +3.5% | 0.854 | 2.89× | 1.44× | -0.9% | 1.000 | 1.000 |
| GARET prediction desc | 13629 | 5.92x | +4.1% | 0.855 | 2.83× | 1.44× | -1.3% | 1.003 | 1.000 |
| oracle gasUsed desc | 13571 | 5.89x | +3.7% | 0.854 | 2.97× | 1.45× | -1.8% | 1.000 | 1.000 |
| oracle measured time desc | 12778 | 5.55x | -2.4% | 0.843 | 3.06× | 1.44× | 4.9% | 1.000 | 1.000 |
