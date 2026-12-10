## Wall-clock check (revm, in memory, 12 threads available)

- input: data/exec-26588874.jsonl; evaluated blocks: 9 (32 mainnet block(s) merged into each), 66329 txs; contract code shared between txs, as revm and clients cache it
- EVM: one per thread, reused for every tx (--reuse-evm)
- txs claimed from the shared counter: 1 at a time
- re-execution matches the receipt: gas used 99.99% of txs, success flag 100.00%
- one thread, each tx alone (median of 5): 2417 Mgas/s; whole block in order: 2213 Mgas/s
- gas as a time proxy, Σ|time − gas·T/G| / T per block: 61.2%
- small txs (gasUsed ≤ 60000): 3% of the single-tx time; whole blocks on one thread take 1.43× (small) and 1.12× (rest) their single-tx time
- slower than their gas says (callee:selector, Σ excess share of block time, ns/gas vs window):
  - `0xE37A2663Cc9c119BA41572C40fAb0bbb23a5402f:5de4c42e`: 0.17 blocks' worth, 10.4× the average ns/gas
  - `0xBa08ef4193a12BE61A768fd96e625b541702828F:656a7675`: 0.17 blocks' worth, 12.1× the average ns/gas
  - `0x0000000071727De22E5E9d8BAf0edAc6f37da032:765e827f`: 0.12 blocks' worth, 1.7× the average ns/gas
  - `0x169332Ae7D143E4B5c6baEdb2FEF77BFBdDB4011:8cae1374`: 0.11 blocks' worth, 1.3× the average ns/gas
  - `0x3B4D794a66304F130a4Db8F2551B0070dfCf5ca7:23ff50e1`: 0.09 blocks' worth, 13.9× the average ns/gas

### 4 threads

Lower bound from the measured single-tx times: 4.00x over one thread. M = (T − A) / (T − L) per block, averaged: T one thread, A this run, L the longest tx alone. Exec time: time spent executing txs, summed over threads, over their single-tx time. Idle: share of thread time not executing a tx (queue, barrier, and the uneven finish).

| order | Mgas/s | speedup vs 1 thread | vs block order | M | exec time: small txs | exec time: rest | idle | model on measured times: makespan/bound | model on gas: makespan/bound |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| block order — OLS (Reth, Geth, Besu) | 8551 | 3.86x | +0.0% | 0.763 | 1.62× | 1.25× | -11.9% | 1.008 | 1.004 |
| shuffled (control: block order without its locality) | 7935 | 3.59x | -7.2% | 0.742 | 1.70× | 1.20× | 0.6% | 1.043 | 1.005 |
| gasLimit > 4M first (Besu PR #11916) | 8175 | 3.69x | -4.4% | 0.751 | 1.48× | 1.19× | -1.3% | 1.009 | 1.001 |
| gasLimit desc (Ethrex, Nethermind) | 8349 | 3.77x | -2.4% | 0.757 | 1.69× | 1.20× | -4.8% | 1.000 | 1.000 |
| gasLimit desc, same contract kept apart | 8425 | 3.81x | -1.5% | 0.759 | 1.61× | 1.20× | -5.8% | 1.000 | 1.000 |
| gasLimit desc, heavy and light alternated | 8547 | 3.86x | -0.0% | 0.763 | 1.50× | 1.18× | -5.4% | 1.000 | 1.000 |
| balance-diff desc | 7964 | 3.60x | -6.9% | 0.743 | 1.77× | 1.23× | -2.4% | 1.000 | 1.000 |
| GARET prediction desc | 7979 | 3.61x | -6.7% | 0.744 | 1.68× | 1.20× | -0.1% | 1.000 | 1.000 |
| oracle gasUsed desc | 8086 | 3.65x | -5.4% | 0.748 | 1.60× | 1.21× | -1.7% | 1.000 | 1.000 |
| oracle measured time desc | 8504 | 3.84x | -0.5% | 0.761 | 2.45× | 1.32× | -19.0% | 1.000 | 1.000 |

### 6 threads

Lower bound from the measured single-tx times: 6.00x over one thread. M = (T − A) / (T − L) per block, averaged: T one thread, A this run, L the longest tx alone. Exec time: time spent executing txs, summed over threads, over their single-tx time. Idle: share of thread time not executing a tx (queue, barrier, and the uneven finish).

| order | Mgas/s | speedup vs 1 thread | vs block order | M | exec time: small txs | exec time: rest | idle | model on measured times: makespan/bound | model on gas: makespan/bound |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| block order — OLS (Reth, Geth, Besu) | 12019 | 5.43x | +0.0% | 0.840 | 1.57× | 1.24× | -3.3% | 1.028 | 1.009 |
| shuffled (control: block order without its locality) | 11301 | 5.11x | -6.0% | 0.828 | 1.79× | 1.26× | 0.8% | 1.081 | 1.013 |
| gasLimit > 4M first (Besu PR #11916) | 11889 | 5.37x | -1.1% | 0.838 | 1.59× | 1.28× | -5.8% | 1.022 | 1.003 |
| gasLimit desc (Ethrex, Nethermind) | 11085 | 5.01x | -7.8% | 0.825 | 2.18× | 1.49× | -15.5% | 1.000 | 1.000 |
| gasLimit desc, same contract kept apart | 10722 | 4.85x | -10.8% | 0.818 | 2.09× | 1.33× | 0.1% | 1.000 | 1.000 |
| gasLimit desc, heavy and light alternated | 11435 | 5.17x | -4.9% | 0.831 | 1.62× | 1.28× | -2.0% | 1.000 | 1.000 |
| balance-diff desc | 10893 | 4.92x | -9.4% | 0.821 | 2.67× | 1.29× | -0.1% | 1.000 | 1.000 |
| GARET prediction desc | 11582 | 5.23x | -3.6% | 0.833 | 2.26× | 1.38× | -12.3% | 1.000 | 1.000 |
| oracle gasUsed desc | 11538 | 5.21x | -4.0% | 0.832 | 2.15× | 1.40× | -13.2% | 1.000 | 1.000 |
| oracle measured time desc | 11837 | 5.35x | -1.5% | 0.837 | 2.06× | 1.33× | -10.2% | 1.000 | 1.000 |

### 8 threads

Lower bound from the measured single-tx times: 8.00x over one thread. M = (T − A) / (T − L) per block, averaged: T one thread, A this run, L the longest tx alone. Exec time: time spent executing txs, summed over threads, over their single-tx time. Idle: share of thread time not executing a tx (queue, barrier, and the uneven finish).

| order | Mgas/s | speedup vs 1 thread | vs block order | M | exec time: small txs | exec time: rest | idle | model on measured times: makespan/bound | model on gas: makespan/bound |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| block order — OLS (Reth, Geth, Besu) | 13430 | 6.07x | +0.0% | 0.859 | 3.10× | 1.63× | -16.3% | 1.055 | 1.019 |
| shuffled (control: block order without its locality) | 13002 | 5.88x | -3.2% | 0.854 | 2.30× | 1.68× | -13.9% | 1.125 | 1.024 |
| gasLimit > 4M first (Besu PR #11916) | 13708 | 6.19x | +2.1% | 0.863 | 1.93× | 1.49× | -6.6% | 1.036 | 1.006 |
| gasLimit desc (Ethrex, Nethermind) | 13780 | 6.23x | +2.6% | 0.864 | 2.89× | 1.44× | -5.2% | 1.000 | 1.000 |
| gasLimit desc, same contract kept apart | 14011 | 6.33x | +4.3% | 0.866 | 2.93× | 1.43× | -6.6% | 1.000 | 1.000 |
| gasLimit desc, heavy and light alternated | 13534 | 6.12x | +0.8% | 0.861 | 1.90× | 1.42× | -0.5% | 1.000 | 1.000 |
| balance-diff desc | 13370 | 6.04x | -0.4% | 0.858 | 3.04× | 1.44× | -2.9% | 1.000 | 1.000 |
| GARET prediction desc | 13637 | 6.16x | +1.5% | 0.862 | 2.89× | 1.47× | -6.5% | 1.003 | 1.000 |
| oracle gasUsed desc | 14041 | 6.35x | +4.6% | 0.867 | 3.06× | 1.39× | -4.1% | 1.000 | 1.000 |
| oracle measured time desc | 13619 | 6.15x | +1.4% | 0.862 | 2.96× | 1.42× | -3.3% | 1.000 | 1.000 |
