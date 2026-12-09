## Wall-clock check (revm, in memory, 12 threads available)

- input: data/exec-26588874.jsonl; evaluated blocks: 300 (1 mainnet block(s) merged into each), 69213 txs
- re-execution matches the receipt: gas used 99.99% of txs, success flag 100.00%
- one thread, each tx alone (median of 5): 2320 Mgas/s; whole block in order: 2163 Mgas/s
- gas as a time proxy, Σ|time − gas·T/G| / T per block: 59.1%
- slower than their gas says (callee:selector, Σ excess share of block time, ns/gas vs window):
  - `0x0000000071727De22E5E9d8BAf0edAc6f37da032:765e827f`: 4.12 blocks' worth, 1.7× the average ns/gas
  - `0xE37A2663Cc9c119BA41572C40fAb0bbb23a5402f:5de4c42e`: 3.40 blocks' worth, 9.8× the average ns/gas
  - `0x66a9893cC07D91D95644AEDD05D03f95e1dBA8Af:3593564c`: 2.81 blocks' worth, 1.3× the average ns/gas
  - `0x3B4D794a66304F130a4Db8F2551B0070dfCf5ca7:23ff50e1`: 2.44 blocks' worth, 13.1× the average ns/gas
  - `0x169332Ae7D143E4B5c6baEdb2FEF77BFBdDB4011:8cae1374`: 2.40 blocks' worth, 1.2× the average ns/gas

### 2 threads

Lower bound from the measured single-tx times: 1.96x over one thread. M = (T − A) / (T − L) per block, averaged: T one thread, A this run, L the longest tx alone.

| order | Mgas/s | speedup vs 1 thread | vs block order | M | model on measured times: makespan/bound | model on gas: makespan/bound |
|---|---:|---:|---:|---:|---:|---:|
| block order — OLS (Reth, Geth, Besu) | 4046 | 1.87x | +0.0% | 0.590 | 1.037 | 1.019 |
| shuffled (control: block order without its locality) | 3992 | 1.85x | -1.4% | 0.581 | 1.046 | 1.025 |
| gasLimit > 4M first (Besu PR #11916) | 4132 | 1.91x | +2.1% | 0.604 | 1.020 | 1.009 |
| gasLimit desc (Ethrex, Nethermind) | 4137 | 1.91x | +2.2% | 0.607 | 1.001 | 1.000 |
| balance-diff desc | 4113 | 1.90x | +1.7% | 0.605 | 1.001 | 1.000 |
| GARET prediction desc | 4095 | 1.89x | +1.2% | 0.602 | 1.003 | 1.001 |
| oracle gasUsed desc | 4129 | 1.91x | +2.0% | 0.605 | 1.001 | 1.000 |
| oracle measured time desc | 4108 | 1.90x | +1.5% | 0.603 | 1.000 | 1.000 |

### 4 threads

Lower bound from the measured single-tx times: 3.41x over one thread. M = (T − A) / (T − L) per block, averaged: T one thread, A this run, L the longest tx alone.

| order | Mgas/s | speedup vs 1 thread | vs block order | M | model on measured times: makespan/bound | model on gas: makespan/bound |
|---|---:|---:|---:|---:|---:|---:|
| block order — OLS (Reth, Geth, Besu) | 6459 | 2.99x | +0.0% | 0.836 | 1.132 | 1.107 |
| shuffled (control: block order without its locality) | 6276 | 2.90x | -2.8% | 0.824 | 1.161 | 1.129 |
| gasLimit > 4M first (Besu PR #11916) | 6772 | 3.13x | +4.8% | 0.857 | 1.080 | 1.043 |
| gasLimit desc (Ethrex, Nethermind) | 6941 | 3.21x | +7.5% | 0.870 | 1.027 | 1.001 |
| balance-diff desc | 7007 | 3.24x | +8.5% | 0.873 | 1.020 | 1.001 |
| GARET prediction desc | 6970 | 3.22x | +7.9% | 0.871 | 1.026 | 1.010 |
| oracle gasUsed desc | 6995 | 3.23x | +8.3% | 0.873 | 1.017 | 1.001 |
| oracle measured time desc | 7034 | 3.25x | +8.9% | 0.875 | 1.000 | 1.015 |

### 6 threads

Lower bound from the measured single-tx times: 4.13x over one thread. M = (T − A) / (T − L) per block, averaged: T one thread, A this run, L the longest tx alone.

| order | Mgas/s | speedup vs 1 thread | vs block order | M | model on measured times: makespan/bound | model on gas: makespan/bound |
|---|---:|---:|---:|---:|---:|---:|
| block order — OLS (Reth, Geth, Besu) | 7632 | 3.53x | +0.0% | 0.897 | 1.181 | 1.171 |
| shuffled (control: block order without its locality) | 7429 | 3.44x | -2.7% | 0.890 | 1.208 | 1.203 |
| gasLimit > 4M first (Besu PR #11916) | 8077 | 3.74x | +5.8% | 0.917 | 1.121 | 1.074 |
| gasLimit desc (Ethrex, Nethermind) | 8331 | 3.85x | +9.2% | 0.930 | 1.045 | 1.002 |
| balance-diff desc | 8368 | 3.87x | +9.6% | 0.931 | 1.039 | 1.003 |
| GARET prediction desc | 8368 | 3.87x | +9.6% | 0.932 | 1.047 | 1.017 |
| oracle gasUsed desc | 8307 | 3.84x | +8.8% | 0.931 | 1.033 | 1.002 |
| oracle measured time desc | 8481 | 3.92x | +11.1% | 0.936 | 1.001 | 1.027 |

### 8 threads

Lower bound from the measured single-tx times: 4.39x over one thread. M = (T − A) / (T − L) per block, averaged: T one thread, A this run, L the longest tx alone.

| order | Mgas/s | speedup vs 1 thread | vs block order | M | model on measured times: makespan/bound | model on gas: makespan/bound |
|---|---:|---:|---:|---:|---:|---:|
| block order — OLS (Reth, Geth, Besu) | 7867 | 3.64x | +0.0% | 0.911 | 1.185 | 1.198 |
| shuffled (control: block order without its locality) | 7753 | 3.59x | -1.4% | 0.907 | 1.204 | 1.222 |
| gasLimit > 4M first (Besu PR #11916) | 8341 | 3.86x | +6.0% | 0.930 | 1.130 | 1.094 |
| gasLimit desc (Ethrex, Nethermind) | 8514 | 3.94x | +8.2% | 0.940 | 1.046 | 1.002 |
| balance-diff desc | 8594 | 3.97x | +9.3% | 0.944 | 1.041 | 1.002 |
| GARET prediction desc | 8434 | 3.90x | +7.2% | 0.939 | 1.051 | 1.016 |
| oracle gasUsed desc | 8592 | 3.97x | +9.2% | 0.945 | 1.036 | 1.002 |
| oracle measured time desc | 8655 | 4.00x | +10.0% | 0.947 | 1.000 | 1.026 |

### 12 threads

Lower bound from the measured single-tx times: 4.53x over one thread. M = (T − A) / (T − L) per block, averaged: T one thread, A this run, L the longest tx alone.

| order | Mgas/s | speedup vs 1 thread | vs block order | M | model on measured times: makespan/bound | model on gas: makespan/bound |
|---|---:|---:|---:|---:|---:|---:|
| block order — OLS (Reth, Geth, Besu) | 8355 | 3.86x | +0.0% | 0.929 | 1.148 | 1.201 |
| shuffled (control: block order without its locality) | 8197 | 3.79x | -1.9% | 0.924 | 1.161 | 1.216 |
| gasLimit > 4M first (Besu PR #11916) | 8658 | 4.00x | +3.6% | 0.944 | 1.107 | 1.120 |
| gasLimit desc (Ethrex, Nethermind) | 8818 | 4.08x | +5.5% | 0.950 | 1.036 | 1.002 |
| balance-diff desc | 8996 | 4.16x | +7.7% | 0.957 | 1.030 | 1.003 |
| GARET prediction desc | 8860 | 4.10x | +6.0% | 0.949 | 1.040 | 1.015 |
| oracle gasUsed desc | 8868 | 4.10x | +6.1% | 0.952 | 1.027 | 1.002 |
| oracle measured time desc | 9035 | 4.18x | +8.1% | 0.956 | 1.000 | 1.031 |
