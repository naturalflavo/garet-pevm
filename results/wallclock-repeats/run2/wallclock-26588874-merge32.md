## Wall-clock check (revm, in memory, 12 threads available)

- input: data/exec-26588874.jsonl; evaluated blocks: 9 (32 mainnet block(s) merged into each), 66329 txs
- re-execution matches the receipt: gas used 99.99% of txs, success flag 100.00%
- one thread, each tx alone (median of 5): 2417 Mgas/s; whole block in order: 2230 Mgas/s
- gas as a time proxy, Σ|time − gas·T/G| / T per block: 57.7%
- slower than their gas says (callee:selector, Σ excess share of block time, ns/gas vs window):
  - `0xE37A2663Cc9c119BA41572C40fAb0bbb23a5402f:5de4c42e`: 0.16 blocks' worth, 10.1× the average ns/gas
  - `0xBa08ef4193a12BE61A768fd96e625b541702828F:656a7675`: 0.16 blocks' worth, 12.1× the average ns/gas
  - `0x0000000071727De22E5E9d8BAf0edAc6f37da032:765e827f`: 0.11 blocks' worth, 1.7× the average ns/gas
  - `0x3B4D794a66304F130a4Db8F2551B0070dfCf5ca7:23ff50e1`: 0.08 blocks' worth, 13.4× the average ns/gas
  - `0x169332Ae7D143E4B5c6baEdb2FEF77BFBdDB4011:8cae1374`: 0.07 blocks' worth, 1.2× the average ns/gas

### 2 threads

Lower bound from the measured single-tx times: 2.00x over one thread. M = (T − A) / (T − L) per block, averaged: T one thread, A this run, L the longest tx alone.

| order | Mgas/s | speedup vs 1 thread | vs block order | M | model on measured times: makespan/bound | model on gas: makespan/bound |
|---|---:|---:|---:|---:|---:|---:|
| block order — OLS (Reth, Geth, Besu) | 4267 | 1.91x | +0.0% | 0.491 | 1.001 | 1.000 |
| shuffled (control: block order without its locality) | 4205 | 1.89x | -1.5% | 0.483 | 1.011 | 1.000 |
| gasLimit > 4M first (Besu PR #11916) | 4342 | 1.95x | +1.7% | 0.500 | 1.001 | 1.000 |
| gasLimit desc (Ethrex, Nethermind) | 4243 | 1.90x | -0.6% | 0.487 | 1.000 | 1.000 |
| balance-diff desc | 4264 | 1.91x | -0.1% | 0.490 | 1.000 | 1.000 |
| GARET prediction desc | 4278 | 1.92x | +0.3% | 0.492 | 1.000 | 1.000 |
| oracle gasUsed desc | 4273 | 1.92x | +0.1% | 0.491 | 1.000 | 1.000 |
| oracle measured time desc | 4295 | 1.93x | +0.7% | 0.494 | 1.000 | 1.000 |

### 4 threads

Lower bound from the measured single-tx times: 4.00x over one thread. M = (T − A) / (T − L) per block, averaged: T one thread, A this run, L the longest tx alone.

| order | Mgas/s | speedup vs 1 thread | vs block order | M | model on measured times: makespan/bound | model on gas: makespan/bound |
|---|---:|---:|---:|---:|---:|---:|
| block order — OLS (Reth, Geth, Besu) | 8305 | 3.72x | +0.0% | 0.752 | 1.008 | 1.004 |
| shuffled (control: block order without its locality) | 7972 | 3.57x | -4.0% | 0.741 | 1.040 | 1.005 |
| gasLimit > 4M first (Besu PR #11916) | 8238 | 3.69x | -0.8% | 0.750 | 1.008 | 1.001 |
| gasLimit desc (Ethrex, Nethermind) | 8172 | 3.66x | -1.6% | 0.747 | 1.000 | 1.000 |
| balance-diff desc | 8140 | 3.65x | -2.0% | 0.746 | 1.000 | 1.000 |
| GARET prediction desc | 8104 | 3.63x | -2.4% | 0.745 | 1.000 | 1.000 |
| oracle gasUsed desc | 8007 | 3.59x | -3.6% | 0.742 | 1.000 | 1.000 |
| oracle measured time desc | 8105 | 3.63x | -2.4% | 0.745 | 1.000 | 1.000 |

### 6 threads

Lower bound from the measured single-tx times: 6.00x over one thread. M = (T − A) / (T − L) per block, averaged: T one thread, A this run, L the longest tx alone.

| order | Mgas/s | speedup vs 1 thread | vs block order | M | model on measured times: makespan/bound | model on gas: makespan/bound |
|---|---:|---:|---:|---:|---:|---:|
| block order — OLS (Reth, Geth, Besu) | 11867 | 5.32x | +0.0% | 0.835 | 1.028 | 1.009 |
| shuffled (control: block order without its locality) | 11267 | 5.05x | -5.1% | 0.825 | 1.075 | 1.013 |
| gasLimit > 4M first (Besu PR #11916) | 11662 | 5.23x | -1.7% | 0.832 | 1.021 | 1.003 |
| gasLimit desc (Ethrex, Nethermind) | 11547 | 5.18x | -2.7% | 0.829 | 1.000 | 1.000 |
| balance-diff desc | 11497 | 5.15x | -3.1% | 0.829 | 1.000 | 1.000 |
| GARET prediction desc | 11295 | 5.06x | -4.8% | 0.825 | 1.000 | 1.000 |
| oracle gasUsed desc | 11277 | 5.06x | -5.0% | 0.825 | 1.000 | 1.000 |
| oracle measured time desc | 11290 | 5.06x | -4.9% | 0.825 | 1.000 | 1.000 |

### 8 threads

Lower bound from the measured single-tx times: 8.00x over one thread. M = (T − A) / (T − L) per block, averaged: T one thread, A this run, L the longest tx alone.

| order | Mgas/s | speedup vs 1 thread | vs block order | M | model on measured times: makespan/bound | model on gas: makespan/bound |
|---|---:|---:|---:|---:|---:|---:|
| block order — OLS (Reth, Geth, Besu) | 13026 | 5.84x | +0.0% | 0.852 | 1.053 | 1.019 |
| shuffled (control: block order without its locality) | 12578 | 5.64x | -3.4% | 0.846 | 1.117 | 1.024 |
| gasLimit > 4M first (Besu PR #11916) | 13291 | 5.96x | +2.0% | 0.856 | 1.034 | 1.006 |
| gasLimit desc (Ethrex, Nethermind) | 12674 | 5.68x | -2.7% | 0.847 | 1.000 | 1.000 |
| balance-diff desc | 12478 | 5.59x | -4.2% | 0.844 | 1.000 | 1.000 |
| GARET prediction desc | 12726 | 5.71x | -2.3% | 0.848 | 1.000 | 1.000 |
| oracle gasUsed desc | 12623 | 5.66x | -3.1% | 0.847 | 1.000 | 1.000 |
| oracle measured time desc | 12736 | 5.71x | -2.2% | 0.848 | 1.000 | 1.000 |

### 12 threads

Lower bound from the measured single-tx times: 12.00x over one thread. M = (T − A) / (T − L) per block, averaged: T one thread, A this run, L the longest tx alone.

| order | Mgas/s | speedup vs 1 thread | vs block order | M | model on measured times: makespan/bound | model on gas: makespan/bound |
|---|---:|---:|---:|---:|---:|---:|
| block order — OLS (Reth, Geth, Besu) | 14791 | 6.63x | +0.0% | 0.873 | 1.108 | 1.039 |
| shuffled (control: block order without its locality) | 14524 | 6.51x | -1.8% | 0.871 | 1.202 | 1.048 |
| gasLimit > 4M first (Besu PR #11916) | 15050 | 6.75x | +1.7% | 0.875 | 1.062 | 1.012 |
| gasLimit desc (Ethrex, Nethermind) | 14166 | 6.35x | -4.2% | 0.866 | 1.000 | 1.000 |
| balance-diff desc | 14880 | 6.67x | +0.6% | 0.874 | 1.000 | 1.000 |
| GARET prediction desc | 14989 | 6.72x | +1.3% | 0.875 | 1.006 | 1.000 |
| oracle gasUsed desc | 14873 | 6.67x | +0.6% | 0.874 | 1.000 | 1.000 |
| oracle measured time desc | 14708 | 6.59x | -0.6% | 0.872 | 1.000 | 1.000 |
