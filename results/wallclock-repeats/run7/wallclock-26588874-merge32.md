## Wall-clock check (revm, in memory, 12 threads available)

- input: data/exec-26588874.jsonl; evaluated blocks: 9 (32 mainnet block(s) merged into each), 66329 txs; contract code shared between txs, as revm and clients cache it
- EVM: built for every tx
- re-execution matches the receipt: gas used 99.99% of txs, success flag 100.00%
- one thread, each tx alone (median of 5): 2438 Mgas/s; whole block in order: 2220 Mgas/s
- gas as a time proxy, Σ|time − gas·T/G| / T per block: 57.0%
- small txs (gasUsed ≤ 60000): 4% of the single-tx time; whole blocks on one thread take 1.31× (small) and 1.12× (rest) their single-tx time
- slower than their gas says (callee:selector, Σ excess share of block time, ns/gas vs window):
  - `0xBa08ef4193a12BE61A768fd96e625b541702828F:656a7675`: 0.16 blocks' worth, 12.4× the average ns/gas
  - `0xE37A2663Cc9c119BA41572C40fAb0bbb23a5402f:5de4c42e`: 0.16 blocks' worth, 10.2× the average ns/gas
  - `0x0000000071727De22E5E9d8BAf0edAc6f37da032:765e827f`: 0.11 blocks' worth, 1.7× the average ns/gas
  - `0x169332Ae7D143E4B5c6baEdb2FEF77BFBdDB4011:8cae1374`: 0.11 blocks' worth, 1.3× the average ns/gas
  - `0x3B4D794a66304F130a4Db8F2551B0070dfCf5ca7:23ff50e1`: 0.08 blocks' worth, 13.3× the average ns/gas

### 4 threads

Lower bound from the measured single-tx times: 4.00x over one thread. M = (T − A) / (T − L) per block, averaged: T one thread, A this run, L the longest tx alone. Exec time: time spent executing txs, summed over threads, over their single-tx time. Idle: share of thread time not executing a tx (queue, barrier, and the uneven finish).

| order | Mgas/s | speedup vs 1 thread | vs block order | M | exec time: small txs | exec time: rest | idle | model on measured times: makespan/bound | model on gas: makespan/bound |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| block order — OLS (Reth, Geth, Besu) | 8434 | 3.80x | +0.0% | 0.757 | 1.52× | 1.15× | -0.7% | 1.007 | 1.004 |
| shuffled (control: block order without its locality) | 8135 | 3.66x | -3.5% | 0.747 | 1.58× | 1.14× | 3.3% | 1.042 | 1.005 |
| gasLimit > 4M first (Besu PR #11916) | 8388 | 3.78x | -0.5% | 0.755 | 1.57× | 1.15× | -0.2% | 1.008 | 1.001 |
| gasLimit desc (Ethrex, Nethermind) | 8257 | 3.72x | -2.1% | 0.751 | 2.08× | 1.17× | -2.5% | 1.000 | 1.000 |
| gasLimit desc, same contract kept apart | 8254 | 3.72x | -2.1% | 0.751 | 2.06× | 1.19× | -4.1% | 1.000 | 1.000 |
| gasLimit desc, heavy and light alternated | 8394 | 3.78x | -0.5% | 0.756 | 1.76× | 1.16× | -2.4% | 1.000 | 1.000 |
| balance-diff desc | 8293 | 3.74x | -1.7% | 0.752 | 2.17× | 1.16× | -2.7% | 1.000 | 1.000 |
| GARET prediction desc | 8327 | 3.75x | -1.3% | 0.753 | 2.05× | 1.19× | -5.2% | 1.000 | 1.000 |
| oracle gasUsed desc | 8265 | 3.72x | -2.0% | 0.751 | 2.05× | 1.17× | -2.3% | 1.000 | 1.000 |
| oracle measured time desc | 8247 | 3.71x | -2.2% | 0.751 | 2.05× | 1.16× | -1.4% | 1.000 | 1.000 |

### 8 threads

Lower bound from the measured single-tx times: 8.00x over one thread. M = (T − A) / (T − L) per block, averaged: T one thread, A this run, L the longest tx alone. Exec time: time spent executing txs, summed over threads, over their single-tx time. Idle: share of thread time not executing a tx (queue, barrier, and the uneven finish).

| order | Mgas/s | speedup vs 1 thread | vs block order | M | exec time: small txs | exec time: rest | idle | model on measured times: makespan/bound | model on gas: makespan/bound |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| block order — OLS (Reth, Geth, Besu) | 13602 | 6.13x | +0.0% | 0.860 | 2.05× | 1.36× | 3.0% | 1.050 | 1.019 |
| shuffled (control: block order without its locality) | 12918 | 5.82x | -5.0% | 0.852 | 2.06× | 1.37× | 7.0% | 1.120 | 1.024 |
| gasLimit > 4M first (Besu PR #11916) | 13776 | 6.21x | +1.3% | 0.862 | 2.17× | 1.39× | -0.3% | 1.033 | 1.006 |
| gasLimit desc (Ethrex, Nethermind) | 13396 | 6.03x | -1.5% | 0.857 | 3.67× | 1.38× | -1.6% | 1.000 | 1.000 |
| gasLimit desc, same contract kept apart | 13411 | 6.04x | -1.4% | 0.857 | 3.58× | 1.37× | -0.8% | 1.000 | 1.000 |
| gasLimit desc, heavy and light alternated | 13906 | 6.26x | +2.2% | 0.863 | 2.45× | 1.37× | -1.1% | 1.000 | 1.000 |
| balance-diff desc | 13238 | 5.96x | -2.7% | 0.855 | 3.74× | 1.39× | -1.0% | 1.000 | 1.000 |
| GARET prediction desc | 13407 | 6.04x | -1.4% | 0.857 | 3.69× | 1.38× | -1.5% | 1.000 | 1.000 |
| oracle gasUsed desc | 13376 | 6.02x | -1.7% | 0.857 | 3.76× | 1.37× | -1.3% | 1.000 | 1.000 |
| oracle measured time desc | 13409 | 6.04x | -1.4% | 0.857 | 3.75× | 1.37× | -1.1% | 1.000 | 1.000 |

### 12 threads

Lower bound from the measured single-tx times: 12.00x over one thread. M = (T − A) / (T − L) per block, averaged: T one thread, A this run, L the longest tx alone. Exec time: time spent executing txs, summed over threads, over their single-tx time. Idle: share of thread time not executing a tx (queue, barrier, and the uneven finish).

| order | Mgas/s | speedup vs 1 thread | vs block order | M | exec time: small txs | exec time: rest | idle | model on measured times: makespan/bound | model on gas: makespan/bound |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| block order — OLS (Reth, Geth, Besu) | 15778 | 7.11x | +0.0% | 0.883 | 2.76× | 1.74× | 3.9% | 1.104 | 1.039 |
| shuffled (control: block order without its locality) | 15219 | 6.86x | -3.5% | 0.878 | 2.63× | 1.69× | 10.1% | 1.206 | 1.048 |
| gasLimit > 4M first (Besu PR #11916) | 16029 | 7.22x | +1.6% | 0.886 | 2.93× | 1.77× | 0.5% | 1.061 | 1.012 |
| gasLimit desc (Ethrex, Nethermind) | 15687 | 7.07x | -0.6% | 0.882 | 5.56× | 1.78× | -4.3% | 1.000 | 1.000 |
| gasLimit desc, same contract kept apart | 15233 | 6.86x | -3.5% | 0.878 | 5.49× | 1.84× | -4.2% | 1.000 | 1.000 |
| gasLimit desc, heavy and light alternated | 15877 | 7.15x | +0.6% | 0.884 | 3.51× | 1.82× | -2.7% | 1.000 | 1.000 |
| balance-diff desc | 15164 | 6.83x | -3.9% | 0.877 | 5.69× | 1.77× | -0.6% | 1.000 | 1.000 |
| GARET prediction desc | 15803 | 7.12x | +0.2% | 0.883 | 5.54× | 1.75× | -3.4% | 1.005 | 1.000 |
| oracle gasUsed desc | 15560 | 7.01x | -1.4% | 0.881 | 5.75× | 1.81× | -5.5% | 1.000 | 1.000 |
| oracle measured time desc | 15300 | 6.89x | -3.0% | 0.878 | 5.71× | 1.79× | -2.5% | 1.000 | 1.000 |
