## Wall-clock check (revm, in memory, 12 threads available)

- input: data/exec-26588874.jsonl; evaluated blocks: 37 (8 mainnet block(s) merged into each), 68328 txs; contract code shared between txs, as revm and clients cache it
- EVM: built for every tx
- txs claimed from the shared counter: 1 at a time
- thread QoS: unchanged
- re-execution matches the receipt: gas used 99.99% of txs, success flag 100.00%
- one thread, each tx alone (median of 5): 2452 Mgas/s; whole block in order: 2300 Mgas/s
- refunds: 26.9% of txs, Σ refund 6.39% of Σ gas used; EIP-8037 model: 32.1% of txs create state, extra state gas 70.6% of Σ gas used
- gas as a time proxy, Σ|time − gas·T/G| / T per block: 58.4%
- small txs (gasUsed ≤ 60000): 4% of the single-tx time; whole blocks on one thread take 1.22× (small) and 1.06× (rest) their single-tx time
- slower than their gas says (callee:selector, Σ excess share of block time, ns/gas vs window):
  - `0xBa08ef4193a12BE61A768fd96e625b541702828F:656a7675`: 0.74 blocks' worth, 12.4× the average ns/gas
  - `0xE37A2663Cc9c119BA41572C40fAb0bbb23a5402f:5de4c42e`: 0.57 blocks' worth, 10.7× the average ns/gas
  - `0x0000000071727De22E5E9d8BAf0edAc6f37da032:765e827f`: 0.48 blocks' worth, 1.7× the average ns/gas
  - `0x169332Ae7D143E4B5c6baEdb2FEF77BFBdDB4011:8cae1374`: 0.36 blocks' worth, 1.2× the average ns/gas
  - `0x3B4D794a66304F130a4Db8F2551B0070dfCf5ca7:23ff50e1`: 0.35 blocks' worth, 13.1× the average ns/gas
- first execution of each tx vs the median of the next 5 (cold vs warm caches): small 1.26×, rest 1.08×

### 4 threads

Lower bound from the measured single-tx times: 3.94x over one thread. M = (T − A) / (T − L) per block, averaged: T one thread, A this run, L the longest tx alone. Exec time: time spent executing txs, summed over threads, over their single-tx time. Idle: share of thread time not executing a tx (queue, barrier, and the uneven finish).

| order | Mgas/s | speedup vs 1 thread | vs block order | M | exec time: small txs | exec time: rest | idle | model on measured times: makespan/bound | model on gas: makespan/bound |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| block order — OLS (Reth, Geth, Besu) | 8254 | 3.59x | +0.0% | 0.770 | 1.62× | 1.14× | 2.8% | 1.023 | 1.019 |
| shuffled (control: block order without its locality) | 8049 | 3.50x | -2.5% | 0.764 | 1.57× | 1.13× | 5.5% | 1.052 | 1.023 |
| gasLimit > 4M first (Besu PR #11916) | 8314 | 3.62x | +0.7% | 0.773 | 1.67× | 1.14× | 1.8% | 1.012 | 1.004 |
| gasLimit desc (Ethrex, Nethermind) | 8158 | 3.55x | -1.2% | 0.766 | 2.38× | 1.14× | 0.8% | 1.000 | 1.000 |
| gasLimit desc, same contract kept apart | 8184 | 3.56x | -0.9% | 0.767 | 2.35× | 1.14× | 0.5% | 1.000 | 1.000 |
| gasLimit desc, heavy and light alternated | 8317 | 3.62x | +0.8% | 0.773 | 1.83× | 1.14× | 0.7% | 1.000 | 1.000 |
| balance-diff desc | 8141 | 3.54x | -1.4% | 0.766 | 2.44× | 1.14× | 0.6% | 1.000 | 1.000 |
| GARET prediction desc | 8164 | 3.55x | -1.1% | 0.767 | 2.39× | 1.14× | 0.6% | 1.002 | 1.000 |
| oracle gasUsed desc (= C, gas used from the BAL) | 8136 | 3.54x | -1.4% | 0.766 | 2.44× | 1.14× | 0.7% | 1.000 | 1.000 |
| oracle measured time desc | 8124 | 3.53x | -1.6% | 0.765 | 2.47× | 1.14× | 0.6% | 1.000 | 1.000 |
| pre-refund gas desc (EIP-7778 block gas) | 8122 | 3.53x | -1.6% | 0.765 | 2.45× | 1.15× | 0.4% | 1.000 | 1.000 |
| gas used with EIP-8037 state gas desc (model) | 8148 | 3.54x | -1.3% | 0.766 | 2.39× | 1.14× | 0.6% | 1.000 | 1.000 |

### 8 threads

Lower bound from the measured single-tx times: 7.23x over one thread. M = (T − A) / (T − L) per block, averaged: T one thread, A this run, L the longest tx alone. Exec time: time spent executing txs, summed over threads, over their single-tx time. Idle: share of thread time not executing a tx (queue, barrier, and the uneven finish).

| order | Mgas/s | speedup vs 1 thread | vs block order | M | exec time: small txs | exec time: rest | idle | model on measured times: makespan/bound | model on gas: makespan/bound |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| block order — OLS (Reth, Geth, Besu) | 12405 | 5.39x | +0.0% | 0.871 | 2.25× | 1.35× | 12.6% | 1.102 | 1.076 |
| shuffled (control: block order without its locality) | 11941 | 5.19x | -3.7% | 0.865 | 2.09× | 1.34× | 16.6% | 1.171 | 1.096 |
| gasLimit > 4M first (Besu PR #11916) | 12772 | 5.55x | +3.0% | 0.877 | 2.29× | 1.37× | 8.5% | 1.047 | 1.019 |
| gasLimit desc (Ethrex, Nethermind) | 12542 | 5.45x | +1.1% | 0.873 | 4.06× | 1.37× | 5.5% | 1.001 | 1.000 |
| gasLimit desc, same contract kept apart | 12511 | 5.44x | +0.9% | 0.873 | 4.01× | 1.36× | 6.0% | 1.001 | 1.000 |
| gasLimit desc, heavy and light alternated | 13038 | 5.67x | +5.1% | 0.881 | 2.64× | 1.37× | 5.2% | 1.003 | 1.001 |
| balance-diff desc | 12507 | 5.44x | +0.8% | 0.873 | 4.25× | 1.37× | 5.2% | 1.000 | 1.000 |
| GARET prediction desc | 12486 | 5.43x | +0.6% | 0.872 | 4.10× | 1.37× | 5.7% | 1.007 | 1.001 |
| oracle gasUsed desc (= C, gas used from the BAL) | 12470 | 5.42x | +0.5% | 0.872 | 4.26× | 1.36× | 5.8% | 1.000 | 1.000 |
| oracle measured time desc | 12441 | 5.41x | +0.3% | 0.872 | 4.34× | 1.37× | 5.5% | 1.000 | 1.000 |
| pre-refund gas desc (EIP-7778 block gas) | 12421 | 5.40x | +0.1% | 0.871 | 4.25× | 1.37× | 5.9% | 1.000 | 1.000 |
| gas used with EIP-8037 state gas desc (model) | 12489 | 5.43x | +0.7% | 0.873 | 4.08× | 1.36× | 6.1% | 1.000 | 1.000 |

### 12 threads

Lower bound from the measured single-tx times: 9.69x over one thread. M = (T − A) / (T − L) per block, averaged: T one thread, A this run, L the longest tx alone. Exec time: time spent executing txs, summed over threads, over their single-tx time. Idle: share of thread time not executing a tx (queue, barrier, and the uneven finish).

| order | Mgas/s | speedup vs 1 thread | vs block order | M | exec time: small txs | exec time: rest | idle | model on measured times: makespan/bound | model on gas: makespan/bound |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| block order — OLS (Reth, Geth, Besu) | 14100 | 6.13x | +0.0% | 0.896 | 3.00× | 1.62× | 19.7% | 1.176 | 1.153 |
| shuffled (control: block order without its locality) | 13475 | 5.86x | -4.4% | 0.889 | 2.75× | 1.60× | 24.6% | 1.270 | 1.187 |
| gasLimit > 4M first (Besu PR #11916) | 14605 | 6.35x | +3.6% | 0.902 | 2.93× | 1.69× | 13.8% | 1.098 | 1.038 |
| gasLimit desc (Ethrex, Nethermind) | 14453 | 6.28x | +2.5% | 0.900 | 5.68× | 1.66× | 10.4% | 1.012 | 1.000 |
| gasLimit desc, same contract kept apart | 14394 | 6.26x | +2.1% | 0.899 | 5.63× | 1.66× | 10.9% | 1.005 | 1.000 |
| gasLimit desc, heavy and light alternated | 14876 | 6.47x | +5.5% | 0.905 | 3.51× | 1.66× | 12.1% | 1.017 | 1.001 |
| balance-diff desc | 14290 | 6.21x | +1.3% | 0.898 | 5.97× | 1.66× | 10.5% | 1.007 | 1.001 |
| GARET prediction desc | 14131 | 6.14x | +0.2% | 0.896 | 5.79× | 1.66× | 11.9% | 1.020 | 1.012 |
| oracle gasUsed desc (= C, gas used from the BAL) | 14379 | 6.25x | +2.0% | 0.899 | 6.01× | 1.66× | 9.8% | 1.006 | 1.001 |
| oracle measured time desc | 14364 | 6.25x | +1.9% | 0.899 | 6.13× | 1.67× | 9.3% | 1.000 | 1.002 |
| pre-refund gas desc (EIP-7778 block gas) | 14179 | 6.17x | +0.6% | 0.897 | 6.02× | 1.67× | 11.0% | 1.006 | 1.000 |
| gas used with EIP-8037 state gas desc (model) | 14367 | 6.25x | +1.9% | 0.899 | 5.70× | 1.66× | 10.6% | 1.006 | 1.000 |
