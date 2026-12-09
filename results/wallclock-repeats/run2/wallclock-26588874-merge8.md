## Wall-clock check (revm, in memory, 12 threads available)

- input: data/exec-26588874.jsonl; evaluated blocks: 37 (8 mainnet block(s) merged into each), 68328 txs
- re-execution matches the receipt: gas used 99.99% of txs, success flag 100.00%
- one thread, each tx alone (median of 5): 2296 Mgas/s; whole block in order: 2185 Mgas/s
- gas as a time proxy, Σ|time − gas·T/G| / T per block: 59.5%
- slower than their gas says (callee:selector, Σ excess share of block time, ns/gas vs window):
  - `0xBa08ef4193a12BE61A768fd96e625b541702828F:656a7675`: 0.74 blocks' worth, 11.6× the average ns/gas
  - `0xE37A2663Cc9c119BA41572C40fAb0bbb23a5402f:5de4c42e`: 0.54 blocks' worth, 9.7× the average ns/gas
  - `0x0000000071727De22E5E9d8BAf0edAc6f37da032:765e827f`: 0.48 blocks' worth, 1.7× the average ns/gas
  - `0x3B4D794a66304F130a4Db8F2551B0070dfCf5ca7:23ff50e1`: 0.38 blocks' worth, 14.2× the average ns/gas
  - `0x169332Ae7D143E4B5c6baEdb2FEF77BFBdDB4011:8cae1374`: 0.33 blocks' worth, 1.1× the average ns/gas

### 2 threads

Lower bound from the measured single-tx times: 2.00x over one thread. M = (T − A) / (T − L) per block, averaged: T one thread, A this run, L the longest tx alone.

| order | Mgas/s | speedup vs 1 thread | vs block order | M | model on measured times: makespan/bound | model on gas: makespan/bound |
|---|---:|---:|---:|---:|---:|---:|
| block order — OLS (Reth, Geth, Besu) | 4183 | 1.91x | +0.0% | 0.511 | 1.004 | 1.002 |
| shuffled (control: block order without its locality) | 4220 | 1.93x | +0.9% | 0.515 | 1.008 | 1.004 |
| gasLimit > 4M first (Besu PR #11916) | 4243 | 1.94x | +1.4% | 0.519 | 1.002 | 1.000 |
| gasLimit desc (Ethrex, Nethermind) | 4193 | 1.92x | +0.2% | 0.512 | 1.000 | 1.000 |
| balance-diff desc | 4210 | 1.93x | +0.6% | 0.514 | 1.000 | 1.000 |
| GARET prediction desc | 4216 | 1.93x | +0.8% | 0.515 | 1.000 | 1.000 |
| oracle gasUsed desc | 4223 | 1.93x | +1.0% | 0.516 | 1.000 | 1.000 |
| oracle measured time desc | 4212 | 1.93x | +0.7% | 0.514 | 1.000 | 1.000 |

### 4 threads

Lower bound from the measured single-tx times: 3.95x over one thread. M = (T − A) / (T − L) per block, averaged: T one thread, A this run, L the longest tx alone.

| order | Mgas/s | speedup vs 1 thread | vs block order | M | model on measured times: makespan/bound | model on gas: makespan/bound |
|---|---:|---:|---:|---:|---:|---:|
| block order — OLS (Reth, Geth, Besu) | 8033 | 3.68x | +0.0% | 0.779 | 1.023 | 1.019 |
| shuffled (control: block order without its locality) | 7808 | 3.57x | -2.8% | 0.771 | 1.057 | 1.023 |
| gasLimit > 4M first (Besu PR #11916) | 8095 | 3.70x | +0.8% | 0.782 | 1.012 | 1.004 |
| gasLimit desc (Ethrex, Nethermind) | 8038 | 3.68x | +0.1% | 0.779 | 1.000 | 1.000 |
| balance-diff desc | 8068 | 3.69x | +0.4% | 0.780 | 1.000 | 1.000 |
| GARET prediction desc | 8029 | 3.67x | -0.0% | 0.779 | 1.002 | 1.000 |
| oracle gasUsed desc | 8006 | 3.66x | -0.3% | 0.778 | 1.000 | 1.000 |
| oracle measured time desc | 7996 | 3.66x | -0.5% | 0.778 | 1.000 | 1.000 |

### 6 threads

Lower bound from the measured single-tx times: 5.72x over one thread. M = (T − A) / (T − L) per block, averaged: T one thread, A this run, L the longest tx alone.

| order | Mgas/s | speedup vs 1 thread | vs block order | M | model on measured times: makespan/bound | model on gas: makespan/bound |
|---|---:|---:|---:|---:|---:|---:|
| block order — OLS (Reth, Geth, Besu) | 10777 | 4.93x | +0.0% | 0.854 | 1.060 | 1.043 |
| shuffled (control: block order without its locality) | 10291 | 4.71x | -4.5% | 0.845 | 1.120 | 1.055 |
| gasLimit > 4M first (Besu PR #11916) | 11018 | 5.04x | +2.2% | 0.859 | 1.030 | 1.011 |
| gasLimit desc (Ethrex, Nethermind) | 10965 | 5.02x | +1.7% | 0.858 | 1.003 | 1.000 |
| balance-diff desc | 10957 | 5.01x | +1.7% | 0.858 | 1.000 | 1.000 |
| GARET prediction desc | 10969 | 5.02x | +1.8% | 0.858 | 1.005 | 1.000 |
| oracle gasUsed desc | 10738 | 4.91x | -0.4% | 0.854 | 1.000 | 1.000 |
| oracle measured time desc | 10952 | 5.01x | +1.6% | 0.858 | 1.000 | 1.000 |

### 8 threads

Lower bound from the measured single-tx times: 7.27x over one thread. M = (T − A) / (T − L) per block, averaged: T one thread, A this run, L the longest tx alone.

| order | Mgas/s | speedup vs 1 thread | vs block order | M | model on measured times: makespan/bound | model on gas: makespan/bound |
|---|---:|---:|---:|---:|---:|---:|
| block order — OLS (Reth, Geth, Besu) | 11653 | 5.33x | +0.0% | 0.872 | 1.100 | 1.076 |
| shuffled (control: block order without its locality) | 10964 | 5.02x | -5.9% | 0.859 | 1.182 | 1.096 |
| gasLimit > 4M first (Besu PR #11916) | 12058 | 5.52x | +3.5% | 0.878 | 1.045 | 1.019 |
| gasLimit desc (Ethrex, Nethermind) | 11856 | 5.43x | +1.7% | 0.875 | 1.005 | 1.000 |
| balance-diff desc | 11754 | 5.38x | +0.9% | 0.873 | 1.001 | 1.000 |
| GARET prediction desc | 11834 | 5.42x | +1.6% | 0.874 | 1.010 | 1.001 |
| oracle gasUsed desc | 11687 | 5.35x | +0.3% | 0.871 | 1.000 | 1.000 |
| oracle measured time desc | 11698 | 5.35x | +0.4% | 0.872 | 1.000 | 1.000 |

### 12 threads

Lower bound from the measured single-tx times: 9.86x over one thread. M = (T − A) / (T − L) per block, averaged: T one thread, A this run, L the longest tx alone.

| order | Mgas/s | speedup vs 1 thread | vs block order | M | model on measured times: makespan/bound | model on gas: makespan/bound |
|---|---:|---:|---:|---:|---:|---:|
| block order — OLS (Reth, Geth, Besu) | 12855 | 5.88x | +0.0% | 0.890 | 1.171 | 1.153 |
| shuffled (control: block order without its locality) | 11522 | 5.27x | -10.4% | 0.871 | 1.299 | 1.187 |
| gasLimit > 4M first (Besu PR #11916) | 12788 | 5.85x | -0.5% | 0.890 | 1.097 | 1.038 |
| gasLimit desc (Ethrex, Nethermind) | 12498 | 5.72x | -2.8% | 0.885 | 1.021 | 1.000 |
| balance-diff desc | 12276 | 5.62x | -4.5% | 0.881 | 1.010 | 1.001 |
| GARET prediction desc | 11978 | 5.48x | -6.8% | 0.877 | 1.026 | 1.012 |
| oracle gasUsed desc | 12177 | 5.57x | -5.3% | 0.880 | 1.008 | 1.001 |
| oracle measured time desc | 12421 | 5.68x | -3.4% | 0.884 | 1.000 | 1.003 |
