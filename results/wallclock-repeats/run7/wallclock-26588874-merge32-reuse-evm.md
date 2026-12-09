## Wall-clock check (revm, in memory, 12 threads available)

- input: data/exec-26588874.jsonl; evaluated blocks: 9 (32 mainnet block(s) merged into each), 66329 txs; contract code shared between txs, as revm and clients cache it
- EVM: one per thread, reused for every tx (--reuse-evm)
- re-execution matches the receipt: gas used 99.99% of txs, success flag 100.00%
- one thread, each tx alone (median of 5): 2598 Mgas/s; whole block in order: 2425 Mgas/s
- gas as a time proxy, Σ|time − gas·T/G| / T per block: 60.1%
- small txs (gasUsed ≤ 60000): 3% of the single-tx time; whole blocks on one thread take 1.26× (small) and 1.07× (rest) their single-tx time
- slower than their gas says (callee:selector, Σ excess share of block time, ns/gas vs window):
  - `0xE37A2663Cc9c119BA41572C40fAb0bbb23a5402f:5de4c42e`: 0.17 blocks' worth, 10.5× the average ns/gas
  - `0xBa08ef4193a12BE61A768fd96e625b541702828F:656a7675`: 0.17 blocks' worth, 12.2× the average ns/gas
  - `0x0000000071727De22E5E9d8BAf0edAc6f37da032:765e827f`: 0.12 blocks' worth, 1.7× the average ns/gas
  - `0x169332Ae7D143E4B5c6baEdb2FEF77BFBdDB4011:8cae1374`: 0.11 blocks' worth, 1.3× the average ns/gas
  - `0x3B4D794a66304F130a4Db8F2551B0070dfCf5ca7:23ff50e1`: 0.08 blocks' worth, 13.8× the average ns/gas

### 4 threads

Lower bound from the measured single-tx times: 4.00x over one thread. M = (T − A) / (T − L) per block, averaged: T one thread, A this run, L the longest tx alone. Exec time: time spent executing txs, summed over threads, over their single-tx time. Idle: share of thread time not executing a tx (queue, barrier, and the uneven finish).

| order | Mgas/s | speedup vs 1 thread | vs block order | M | exec time: small txs | exec time: rest | idle | model on measured times: makespan/bound | model on gas: makespan/bound |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| block order — OLS (Reth, Geth, Besu) | 8935 | 3.68x | +0.0% | 0.750 | 1.44× | 1.15× | 0.0% | 1.009 | 1.004 |
| shuffled (control: block order without its locality) | 8617 | 3.55x | -3.6% | 0.740 | 1.64× | 1.15× | 3.4% | 1.042 | 1.005 |
| gasLimit > 4M first (Besu PR #11916) | 8937 | 3.69x | +0.0% | 0.750 | 1.46× | 1.15× | 0.5% | 1.009 | 1.001 |
| gasLimit desc (Ethrex, Nethermind) | 8949 | 3.69x | +0.2% | 0.750 | 1.61× | 1.15× | -0.2% | 1.000 | 1.000 |
| gasLimit desc, same contract kept apart | 8942 | 3.69x | +0.1% | 0.750 | 1.62× | 1.15× | -0.1% | 1.000 | 1.000 |
| gasLimit desc, heavy and light alternated | 8959 | 3.70x | +0.3% | 0.751 | 1.51× | 1.15× | 0.1% | 1.000 | 1.000 |
| balance-diff desc | 8928 | 3.68x | -0.1% | 0.750 | 1.60× | 1.15× | -0.1% | 1.000 | 1.000 |
| GARET prediction desc | 8933 | 3.68x | -0.0% | 0.750 | 1.60× | 1.15× | 0.0% | 1.000 | 1.000 |
| oracle gasUsed desc | 8928 | 3.68x | -0.1% | 0.750 | 1.61× | 1.16× | -0.4% | 1.000 | 1.000 |
| oracle measured time desc | 8930 | 3.68x | -0.1% | 0.750 | 1.62× | 1.20× | -4.3% | 1.000 | 1.000 |

### 8 threads

Lower bound from the measured single-tx times: 8.00x over one thread. M = (T − A) / (T − L) per block, averaged: T one thread, A this run, L the longest tx alone. Exec time: time spent executing txs, summed over threads, over their single-tx time. Idle: share of thread time not executing a tx (queue, barrier, and the uneven finish).

| order | Mgas/s | speedup vs 1 thread | vs block order | M | exec time: small txs | exec time: rest | idle | model on measured times: makespan/bound | model on gas: makespan/bound |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| block order — OLS (Reth, Geth, Besu) | 14467 | 5.97x | +0.0% | 0.857 | 1.77× | 1.38× | 3.4% | 1.057 | 1.019 |
| shuffled (control: block order without its locality) | 13717 | 5.66x | -5.2% | 0.848 | 1.96× | 1.38× | 7.5% | 1.121 | 1.024 |
| gasLimit > 4M first (Besu PR #11916) | 14614 | 6.03x | +1.0% | 0.859 | 1.80× | 1.39× | 1.6% | 1.037 | 1.006 |
| gasLimit desc (Ethrex, Nethermind) | 14569 | 6.01x | +0.7% | 0.858 | 2.98× | 1.40× | -1.4% | 1.000 | 1.000 |
| gasLimit desc, same contract kept apart | 14625 | 6.03x | +1.1% | 0.859 | 2.91× | 1.38× | -0.1% | 1.000 | 1.000 |
| gasLimit desc, heavy and light alternated | 14899 | 6.14x | +3.0% | 0.862 | 1.90× | 1.38× | -0.2% | 1.000 | 1.000 |
| balance-diff desc | 14544 | 6.00x | +0.5% | 0.858 | 3.06× | 1.38× | -0.0% | 1.000 | 1.000 |
| GARET prediction desc | 14521 | 5.99x | +0.4% | 0.858 | 2.96× | 1.39× | -0.0% | 1.003 | 1.000 |
| oracle gasUsed desc | 14493 | 5.98x | +0.2% | 0.857 | 3.08× | 1.39× | -0.1% | 1.000 | 1.000 |
| oracle measured time desc | 14531 | 5.99x | +0.4% | 0.858 | 3.08× | 1.39× | -0.3% | 1.000 | 1.000 |

### 12 threads

Lower bound from the measured single-tx times: 12.00x over one thread. M = (T − A) / (T − L) per block, averaged: T one thread, A this run, L the longest tx alone. Exec time: time spent executing txs, summed over threads, over their single-tx time. Idle: share of thread time not executing a tx (queue, barrier, and the uneven finish).

| order | Mgas/s | speedup vs 1 thread | vs block order | M | exec time: small txs | exec time: rest | idle | model on measured times: makespan/bound | model on gas: makespan/bound |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| block order — OLS (Reth, Geth, Besu) | 17283 | 7.13x | +0.0% | 0.885 | 2.21× | 1.69× | 5.3% | 1.114 | 1.039 |
| shuffled (control: block order without its locality) | 16250 | 6.70x | -6.0% | 0.876 | 2.42× | 1.68× | 11.3% | 1.209 | 1.048 |
| gasLimit > 4M first (Besu PR #11916) | 17618 | 7.27x | +1.9% | 0.888 | 2.26× | 1.70× | 3.2% | 1.067 | 1.012 |
| gasLimit desc (Ethrex, Nethermind) | 17603 | 7.26x | +1.8% | 0.888 | 4.37× | 1.71× | -0.8% | 1.000 | 1.000 |
| gasLimit desc, same contract kept apart | 17666 | 7.29x | +2.2% | 0.888 | 4.23× | 1.69× | 0.1% | 1.000 | 1.000 |
| gasLimit desc, heavy and light alternated | 18022 | 7.43x | +4.3% | 0.891 | 2.39× | 1.72× | -0.6% | 1.000 | 1.000 |
| balance-diff desc | 17461 | 7.20x | +1.0% | 0.887 | 4.55× | 1.71× | -0.5% | 1.000 | 1.000 |
| GARET prediction desc | 17445 | 7.19x | +0.9% | 0.886 | 4.37× | 1.71× | 0.1% | 1.011 | 1.000 |
| oracle gasUsed desc | 17453 | 7.20x | +1.0% | 0.887 | 4.56× | 1.71× | -0.1% | 1.000 | 1.000 |
| oracle measured time desc | 17382 | 7.17x | +0.6% | 0.886 | 4.64× | 1.75× | -2.0% | 1.000 | 1.000 |
