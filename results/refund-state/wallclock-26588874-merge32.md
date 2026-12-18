## Wall-clock check (revm, in memory, 12 threads available)

- input: data/exec-26588874.jsonl; evaluated blocks: 9 (32 mainnet block(s) merged into each), 66329 txs; contract code shared between txs, as revm and clients cache it
- EVM: built for every tx
- txs claimed from the shared counter: 1 at a time
- thread QoS: unchanged
- re-execution matches the receipt: gas used 99.99% of txs, success flag 100.00%
- one thread, each tx alone (median of 5): 2476 Mgas/s; whole block in order: 2311 Mgas/s
- refunds: 26.9% of txs, Σ refund 6.39% of Σ gas used; EIP-8037 model: 32.1% of txs create state, extra state gas 70.6% of Σ gas used
- gas as a time proxy, Σ|time − gas·T/G| / T per block: 57.2%
- small txs (gasUsed ≤ 60000): 4% of the single-tx time; whole blocks on one thread take 1.23× (small) and 1.07× (rest) their single-tx time
- slower than their gas says (callee:selector, Σ excess share of block time, ns/gas vs window):
  - `0xBa08ef4193a12BE61A768fd96e625b541702828F:656a7675`: 0.16 blocks' worth, 12.1× the average ns/gas
  - `0xE37A2663Cc9c119BA41572C40fAb0bbb23a5402f:5de4c42e`: 0.16 blocks' worth, 10.0× the average ns/gas
  - `0x0000000071727De22E5E9d8BAf0edAc6f37da032:765e827f`: 0.11 blocks' worth, 1.7× the average ns/gas
  - `0x169332Ae7D143E4B5c6baEdb2FEF77BFBdDB4011:8cae1374`: 0.09 blocks' worth, 1.2× the average ns/gas
  - `0x3B4D794a66304F130a4Db8F2551B0070dfCf5ca7:23ff50e1`: 0.08 blocks' worth, 13.2× the average ns/gas
- first execution of each tx vs the median of the next 5 (cold vs warm caches): small 1.28×, rest 1.08×

### 4 threads

Lower bound from the measured single-tx times: 4.00x over one thread. M = (T − A) / (T − L) per block, averaged: T one thread, A this run, L the longest tx alone. Exec time: time spent executing txs, summed over threads, over their single-tx time. Idle: share of thread time not executing a tx (queue, barrier, and the uneven finish).

| order | Mgas/s | speedup vs 1 thread | vs block order | M | exec time: small txs | exec time: rest | idle | model on measured times: makespan/bound | model on gas: makespan/bound |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| block order — OLS (Reth, Geth, Besu) | 8572 | 3.71x | +0.0% | 0.751 | 1.58× | 1.14× | -0.2% | 1.007 | 1.004 |
| shuffled (control: block order without its locality) | 8319 | 3.60x | -2.9% | 0.743 | 1.60× | 1.13× | 3.3% | 1.041 | 1.005 |
| gasLimit > 4M first (Besu PR #11916) | 8547 | 3.70x | -0.3% | 0.750 | 1.63× | 1.13× | 0.5% | 1.007 | 1.001 |
| gasLimit desc (Ethrex, Nethermind) | 8376 | 3.62x | -2.3% | 0.745 | 2.25× | 1.14× | -0.2% | 1.000 | 1.000 |
| gasLimit desc, same contract kept apart | 8376 | 3.63x | -2.3% | 0.745 | 2.22× | 1.14× | -0.1% | 1.000 | 1.000 |
| gasLimit desc, heavy and light alternated | 8526 | 3.69x | -0.5% | 0.750 | 1.81× | 1.14× | -0.3% | 1.000 | 1.000 |
| balance-diff desc | 8362 | 3.62x | -2.4% | 0.744 | 2.30× | 1.14× | -0.1% | 1.000 | 1.000 |
| GARET prediction desc | 8373 | 3.62x | -2.3% | 0.745 | 2.24× | 1.14× | -0.7% | 1.000 | 1.000 |
| oracle gasUsed desc (= C, gas used from the BAL) | 8350 | 3.61x | -2.6% | 0.744 | 2.29× | 1.14× | -0.2% | 1.000 | 1.000 |
| oracle measured time desc | 8360 | 3.62x | -2.5% | 0.744 | 2.29× | 1.14× | -0.1% | 1.000 | 1.000 |
| pre-refund gas desc (EIP-7778 block gas) | 8352 | 3.61x | -2.6% | 0.744 | 2.30× | 1.14× | -0.1% | 1.000 | 1.000 |
| gas used with EIP-8037 state gas desc (model) | 8327 | 3.60x | -2.9% | 0.743 | 2.28× | 1.15× | -1.0% | 1.000 | 1.000 |

### 8 threads

Lower bound from the measured single-tx times: 8.00x over one thread. M = (T − A) / (T − L) per block, averaged: T one thread, A this run, L the longest tx alone. Exec time: time spent executing txs, summed over threads, over their single-tx time. Idle: share of thread time not executing a tx (queue, barrier, and the uneven finish).

| order | Mgas/s | speedup vs 1 thread | vs block order | M | exec time: small txs | exec time: rest | idle | model on measured times: makespan/bound | model on gas: makespan/bound |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| block order — OLS (Reth, Geth, Besu) | 13900 | 6.02x | +0.0% | 0.857 | 2.15× | 1.34× | 3.2% | 1.051 | 1.019 |
| shuffled (control: block order without its locality) | 13316 | 5.76x | -4.2% | 0.850 | 2.06× | 1.34× | 8.1% | 1.118 | 1.024 |
| gasLimit > 4M first (Besu PR #11916) | 13986 | 6.05x | +0.6% | 0.859 | 2.26× | 1.35× | 2.2% | 1.032 | 1.006 |
| gasLimit desc (Ethrex, Nethermind) | 13501 | 5.84x | -2.9% | 0.852 | 4.04× | 1.35× | 0.0% | 1.000 | 1.000 |
| gasLimit desc, same contract kept apart | 13560 | 5.87x | -2.4% | 0.853 | 3.99× | 1.35× | 0.0% | 1.000 | 1.000 |
| gasLimit desc, heavy and light alternated | 14035 | 6.07x | +1.0% | 0.859 | 2.68× | 1.35× | -0.0% | 1.000 | 1.000 |
| balance-diff desc | 13426 | 5.81x | -3.4% | 0.851 | 4.20× | 1.38× | -1.8% | 1.000 | 1.000 |
| GARET prediction desc | 13386 | 5.79x | -3.7% | 0.851 | 4.06× | 1.36× | 0.2% | 1.000 | 1.000 |
| oracle gasUsed desc (= C, gas used from the BAL) | 13435 | 5.81x | -3.3% | 0.852 | 4.18× | 1.36× | -0.3% | 1.000 | 1.000 |
| oracle measured time desc | 13383 | 5.79x | -3.7% | 0.851 | 4.22× | 1.36× | -0.2% | 1.000 | 1.000 |
| pre-refund gas desc (EIP-7778 block gas) | 13409 | 5.80x | -3.5% | 0.851 | 4.29× | 1.36× | -0.7% | 1.000 | 1.000 |
| gas used with EIP-8037 state gas desc (model) | 13391 | 5.79x | -3.7% | 0.851 | 4.10× | 1.37× | -0.8% | 1.000 | 1.000 |

### 12 threads

Lower bound from the measured single-tx times: 12.00x over one thread. M = (T − A) / (T − L) per block, averaged: T one thread, A this run, L the longest tx alone. Exec time: time spent executing txs, summed over threads, over their single-tx time. Idle: share of thread time not executing a tx (queue, barrier, and the uneven finish).

| order | Mgas/s | speedup vs 1 thread | vs block order | M | exec time: small txs | exec time: rest | idle | model on measured times: makespan/bound | model on gas: makespan/bound |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| block order — OLS (Reth, Geth, Besu) | 16577 | 7.17x | +0.0% | 0.885 | 2.81× | 1.64× | 5.5% | 1.105 | 1.039 |
| shuffled (control: block order without its locality) | 15873 | 6.87x | -4.2% | 0.879 | 2.67× | 1.63× | 10.6% | 1.203 | 1.048 |
| gasLimit > 4M first (Besu PR #11916) | 16843 | 7.29x | +1.6% | 0.887 | 2.93× | 1.65× | 3.4% | 1.059 | 1.012 |
| gasLimit desc (Ethrex, Nethermind) | 16113 | 6.97x | -2.8% | 0.881 | 5.85× | 1.67× | -0.1% | 1.000 | 1.000 |
| gasLimit desc, same contract kept apart | 16255 | 7.03x | -1.9% | 0.882 | 5.77× | 1.67× | -0.8% | 1.000 | 1.000 |
| gasLimit desc, heavy and light alternated | 16940 | 7.33x | +2.2% | 0.888 | 3.68× | 1.69× | -1.2% | 1.000 | 1.000 |
| balance-diff desc | 16002 | 6.92x | -3.5% | 0.880 | 6.07× | 1.69× | -1.3% | 1.000 | 1.000 |
| GARET prediction desc | 16034 | 6.94x | -3.3% | 0.880 | 5.91× | 1.68× | -0.3% | 1.006 | 1.000 |
| oracle gasUsed desc (= C, gas used from the BAL) | 16042 | 6.94x | -3.2% | 0.880 | 6.10× | 1.67× | -0.5% | 1.000 | 1.000 |
| oracle measured time desc | 16043 | 6.94x | -3.2% | 0.880 | 6.13× | 1.67× | -0.4% | 1.000 | 1.000 |
| pre-refund gas desc (EIP-7778 block gas) | 15973 | 6.91x | -3.6% | 0.880 | 6.07× | 1.67× | -0.2% | 1.000 | 1.000 |
| gas used with EIP-8037 state gas desc (model) | 16063 | 6.95x | -3.1% | 0.880 | 5.94× | 1.67× | -0.1% | 1.000 | 1.000 |
