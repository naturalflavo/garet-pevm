## Wall-clock check (revm, in memory, 12 threads available)

- input: data/exec-26588874.jsonl; evaluated blocks: 300 (1 mainnet block(s) merged into each), 69213 txs
- re-execution matches the receipt: gas used 99.99% of txs, success flag 100.00%
- one thread, each tx alone (median of 5): 2361 Mgas/s; whole block in order: 2183 Mgas/s
- gas as a time proxy, Σ|time − gas·T/G| / T per block: 59.0%
- slower than their gas says (callee:selector, Σ excess share of block time, ns/gas vs window):
  - `0x0000000071727De22E5E9d8BAf0edAc6f37da032:765e827f`: 4.14 blocks' worth, 1.7× the average ns/gas
  - `0xE37A2663Cc9c119BA41572C40fAb0bbb23a5402f:5de4c42e`: 3.45 blocks' worth, 10.0× the average ns/gas
  - `0x66a9893cC07D91D95644AEDD05D03f95e1dBA8Af:3593564c`: 3.04 blocks' worth, 1.3× the average ns/gas
  - `0x3B4D794a66304F130a4Db8F2551B0070dfCf5ca7:23ff50e1`: 2.49 blocks' worth, 13.3× the average ns/gas
  - `0x169332Ae7D143E4B5c6baEdb2FEF77BFBdDB4011:8cae1374`: 2.30 blocks' worth, 1.2× the average ns/gas

### 2 threads

Lower bound from the measured single-tx times: 1.96x over one thread.

| order | Mgas/s | speedup vs 1 thread | vs block order | model on measured times: makespan/bound | model on gas: makespan/bound |
|---|---:|---:|---:|---:|---:|
| block order — OLS (Reth, Geth, Besu) | 4096 | 1.88x | +0.0% | 1.036 | 1.019 |
| gasLimit > 4M first (Besu PR #11916) | 4170 | 1.91x | +1.8% | 1.020 | 1.009 |
| gasLimit desc (Ethrex, Nethermind) | 4184 | 1.92x | +2.2% | 1.001 | 1.000 |
| balance-diff desc | 4175 | 1.91x | +1.9% | 1.001 | 1.000 |
| GARET prediction desc | 4182 | 1.92x | +2.1% | 1.003 | 1.001 |
| oracle gasUsed desc | 4175 | 1.91x | +1.9% | 1.001 | 1.000 |
| oracle measured time desc | 4171 | 1.91x | +1.8% | 1.000 | 1.000 |

### 4 threads

Lower bound from the measured single-tx times: 3.42x over one thread.

| order | Mgas/s | speedup vs 1 thread | vs block order | model on measured times: makespan/bound | model on gas: makespan/bound |
|---|---:|---:|---:|---:|---:|
| block order — OLS (Reth, Geth, Besu) | 6549 | 3.00x | +0.0% | 1.131 | 1.107 |
| gasLimit > 4M first (Besu PR #11916) | 6847 | 3.14x | +4.6% | 1.082 | 1.043 |
| gasLimit desc (Ethrex, Nethermind) | 7037 | 3.22x | +7.5% | 1.028 | 1.001 |
| balance-diff desc | 7055 | 3.23x | +7.7% | 1.020 | 1.001 |
| GARET prediction desc | 7038 | 3.22x | +7.5% | 1.027 | 1.010 |
| oracle gasUsed desc | 7110 | 3.26x | +8.6% | 1.017 | 1.001 |
| oracle measured time desc | 7106 | 3.26x | +8.5% | 1.000 | 1.015 |

### 6 threads

Lower bound from the measured single-tx times: 4.16x over one thread.

| order | Mgas/s | speedup vs 1 thread | vs block order | model on measured times: makespan/bound | model on gas: makespan/bound |
|---|---:|---:|---:|---:|---:|
| block order — OLS (Reth, Geth, Besu) | 7708 | 3.53x | +0.0% | 1.185 | 1.171 |
| gasLimit > 4M first (Besu PR #11916) | 8154 | 3.74x | +5.8% | 1.125 | 1.074 |
| gasLimit desc (Ethrex, Nethermind) | 8429 | 3.86x | +9.4% | 1.047 | 1.002 |
| balance-diff desc | 8485 | 3.89x | +10.1% | 1.041 | 1.003 |
| GARET prediction desc | 8420 | 3.86x | +9.2% | 1.050 | 1.017 |
| oracle gasUsed desc | 8462 | 3.88x | +9.8% | 1.035 | 1.002 |
| oracle measured time desc | 8559 | 3.92x | +11.1% | 1.001 | 1.027 |

### 8 threads

Lower bound from the measured single-tx times: 4.45x over one thread.

| order | Mgas/s | speedup vs 1 thread | vs block order | model on measured times: makespan/bound | model on gas: makespan/bound |
|---|---:|---:|---:|---:|---:|
| block order — OLS (Reth, Geth, Besu) | 7952 | 3.64x | +0.0% | 1.187 | 1.198 |
| gasLimit > 4M first (Besu PR #11916) | 8387 | 3.84x | +5.5% | 1.131 | 1.094 |
| gasLimit desc (Ethrex, Nethermind) | 8610 | 3.94x | +8.3% | 1.047 | 1.002 |
| balance-diff desc | 8691 | 3.98x | +9.3% | 1.042 | 1.002 |
| GARET prediction desc | 8673 | 3.97x | +9.1% | 1.053 | 1.016 |
| oracle gasUsed desc | 8736 | 4.00x | +9.8% | 1.037 | 1.002 |
| oracle measured time desc | 8850 | 4.05x | +11.3% | 1.000 | 1.026 |

### 12 threads

Lower bound from the measured single-tx times: 4.59x over one thread.

| order | Mgas/s | speedup vs 1 thread | vs block order | model on measured times: makespan/bound | model on gas: makespan/bound |
|---|---:|---:|---:|---:|---:|
| block order — OLS (Reth, Geth, Besu) | 8395 | 3.85x | +0.0% | 1.147 | 1.201 |
| gasLimit > 4M first (Besu PR #11916) | 8749 | 4.01x | +4.2% | 1.105 | 1.120 |
| gasLimit desc (Ethrex, Nethermind) | 8882 | 4.07x | +5.8% | 1.036 | 1.002 |
| balance-diff desc | 8989 | 4.12x | +7.1% | 1.030 | 1.003 |
| GARET prediction desc | 8999 | 4.12x | +7.2% | 1.042 | 1.015 |
| oracle gasUsed desc | 9011 | 4.13x | +7.3% | 1.027 | 1.002 |
| oracle measured time desc | 9223 | 4.23x | +9.9% | 1.000 | 1.031 |
