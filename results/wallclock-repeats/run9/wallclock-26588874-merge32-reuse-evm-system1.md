## Wall-clock check (revm, in memory, 12 threads available)

- input: data/exec-26588874.jsonl; evaluated blocks: 9 (32 mainnet block(s) merged into each), 66329 txs; contract code shared between txs, as revm and clients cache it
- EVM: one per thread, reused for every tx (--reuse-evm)
- txs claimed from the shared counter: 1 at a time
- re-execution matches the receipt: gas used 99.99% of txs, success flag 100.00%
- one thread, each tx alone (median of 5): 2392 Mgas/s; whole block in order: 2249 Mgas/s
- gas as a time proxy, Σ|time − gas·T/G| / T per block: 60.7%
- small txs (gasUsed ≤ 60000): 3% of the single-tx time; whole blocks on one thread take 1.35× (small) and 1.08× (rest) their single-tx time
- slower than their gas says (callee:selector, Σ excess share of block time, ns/gas vs window):
  - `0xBa08ef4193a12BE61A768fd96e625b541702828F:656a7675`: 0.18 blocks' worth, 13.2× the average ns/gas
  - `0xE37A2663Cc9c119BA41572C40fAb0bbb23a5402f:5de4c42e`: 0.17 blocks' worth, 10.3× the average ns/gas
  - `0x0000000071727De22E5E9d8BAf0edAc6f37da032:765e827f`: 0.12 blocks' worth, 1.7× the average ns/gas
  - `0x169332Ae7D143E4B5c6baEdb2FEF77BFBdDB4011:8cae1374`: 0.11 blocks' worth, 1.3× the average ns/gas
  - `0x3B4D794a66304F130a4Db8F2551B0070dfCf5ca7:23ff50e1`: 0.08 blocks' worth, 13.8× the average ns/gas

### 4 threads

Lower bound from the measured single-tx times: 4.00x over one thread. M = (T − A) / (T − L) per block, averaged: T one thread, A this run, L the longest tx alone. Exec time: time spent executing txs, summed over threads, over their single-tx time. Idle: share of thread time not executing a tx (queue, barrier, and the uneven finish).

| order | Mgas/s | speedup vs 1 thread | vs block order | M | exec time: small txs | exec time: rest | idle | model on measured times: makespan/bound | model on gas: makespan/bound |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| block order — OLS (Reth, Geth, Besu) | 8557 | 3.80x | +0.0% | 0.761 | 1.43× | 1.12× | -1.1% | 1.008 | 1.004 |
| shuffled (control: block order without its locality) | 8267 | 3.68x | -3.4% | 0.751 | 1.66× | 1.13× | 1.2% | 1.046 | 1.005 |
| gasLimit > 4M first (Besu PR #11916) | 8565 | 3.81x | +0.1% | 0.761 | 1.44× | 1.12× | -1.4% | 1.008 | 1.001 |
| gasLimit desc (Ethrex, Nethermind) | 8472 | 3.77x | -1.0% | 0.758 | 1.67× | 1.14× | -2.0% | 1.000 | 1.000 |
| gasLimit desc, same contract kept apart | 8527 | 3.79x | -0.4% | 0.760 | 1.71× | 1.16× | -4.5% | 1.000 | 1.000 |
| gasLimit desc, heavy and light alternated | 8640 | 3.84x | +1.0% | 0.763 | 1.64× | 1.18× | -7.5% | 1.000 | 1.000 |
| balance-diff desc | 8433 | 3.75x | -1.5% | 0.757 | 1.70× | 1.16× | -3.8% | 1.000 | 1.000 |
| GARET prediction desc | 8256 | 3.67x | -3.5% | 0.751 | 1.68× | 1.16× | -1.2% | 1.000 | 1.000 |
| oracle gasUsed desc | 8516 | 3.79x | -0.5% | 0.760 | 1.63× | 1.15× | -3.8% | 1.000 | 1.000 |
| oracle measured time desc | 8570 | 3.81x | +0.1% | 0.761 | 1.65× | 1.15× | -3.9% | 1.000 | 1.000 |

### 6 threads

Lower bound from the measured single-tx times: 6.00x over one thread. M = (T − A) / (T − L) per block, averaged: T one thread, A this run, L the longest tx alone. Exec time: time spent executing txs, summed over threads, over their single-tx time. Idle: share of thread time not executing a tx (queue, barrier, and the uneven finish).

| order | Mgas/s | speedup vs 1 thread | vs block order | M | exec time: small txs | exec time: rest | idle | model on measured times: makespan/bound | model on gas: makespan/bound |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| block order — OLS (Reth, Geth, Besu) | 11131 | 4.95x | +0.0% | 0.824 | 1.84× | 1.39× | -8.4% | 1.025 | 1.009 |
| shuffled (control: block order without its locality) | 11064 | 4.92x | -0.6% | 0.822 | 2.08× | 1.34× | -5.2% | 1.084 | 1.013 |
| gasLimit > 4M first (Besu PR #11916) | 11237 | 5.00x | +0.9% | 0.825 | 1.72× | 1.32× | -4.0% | 1.020 | 1.003 |
| gasLimit desc (Ethrex, Nethermind) | 11869 | 5.28x | +6.6% | 0.836 | 2.12× | 1.26× | -6.4% | 1.000 | 1.000 |
| gasLimit desc, same contract kept apart | 11508 | 5.12x | +3.4% | 0.830 | 2.33× | 1.45× | -17.9% | 1.000 | 1.000 |
| gasLimit desc, heavy and light alternated | 11676 | 5.19x | +4.9% | 0.833 | 1.94× | 1.34× | -10.7% | 1.000 | 1.000 |
| balance-diff desc | 11668 | 5.19x | +4.8% | 0.833 | 2.21× | 1.29× | -6.9% | 1.000 | 1.000 |
| GARET prediction desc | 11344 | 5.04x | +1.9% | 0.827 | 2.18× | 1.36× | -9.2% | 1.000 | 1.000 |
| oracle gasUsed desc | 10796 | 4.80x | -3.0% | 0.817 | 2.53× | 1.43× | -10.2% | 1.000 | 1.000 |
| oracle measured time desc | 10985 | 4.88x | -1.3% | 0.821 | 2.36× | 1.40× | -9.3% | 1.000 | 1.000 |

### 8 threads

Lower bound from the measured single-tx times: 8.00x over one thread. M = (T − A) / (T − L) per block, averaged: T one thread, A this run, L the longest tx alone. Exec time: time spent executing txs, summed over threads, over their single-tx time. Idle: share of thread time not executing a tx (queue, barrier, and the uneven finish).

| order | Mgas/s | speedup vs 1 thread | vs block order | M | exec time: small txs | exec time: rest | idle | model on measured times: makespan/bound | model on gas: makespan/bound |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| block order — OLS (Reth, Geth, Besu) | 13241 | 5.89x | +0.0% | 0.857 | 1.91× | 1.44× | -0.5% | 1.055 | 1.019 |
| shuffled (control: block order without its locality) | 12572 | 5.59x | -5.1% | 0.847 | 2.11× | 1.42× | 5.3% | 1.132 | 1.024 |
| gasLimit > 4M first (Besu PR #11916) | 12564 | 5.59x | -5.1% | 0.847 | 1.99× | 1.49× | 1.4% | 1.033 | 1.006 |
| gasLimit desc (Ethrex, Nethermind) | 13148 | 5.85x | -0.7% | 0.855 | 3.00× | 1.43× | -1.3% | 1.000 | 1.000 |
| gasLimit desc, same contract kept apart | 13500 | 6.00x | +2.0% | 0.860 | 2.96× | 1.41× | -2.4% | 1.000 | 1.000 |
| gasLimit desc, heavy and light alternated | 13892 | 6.18x | +4.9% | 0.865 | 1.98× | 1.39× | -2.4% | 1.000 | 1.000 |
| balance-diff desc | 13587 | 6.04x | +2.6% | 0.861 | 3.11× | 1.47× | -7.4% | 1.000 | 1.000 |
| GARET prediction desc | 13356 | 5.94x | +0.9% | 0.858 | 3.04× | 1.50× | -7.8% | 1.002 | 1.000 |
| oracle gasUsed desc | 13265 | 5.90x | +0.2% | 0.857 | 3.18× | 1.50× | -7.3% | 1.000 | 1.000 |
| oracle measured time desc | 13517 | 6.01x | +2.1% | 0.860 | 3.14× | 1.41× | -3.3% | 1.000 | 1.000 |
