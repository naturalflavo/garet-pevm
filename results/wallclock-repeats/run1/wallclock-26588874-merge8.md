## Wall-clock check (revm, in memory, 12 threads available)

- input: data/exec-26588874.jsonl; evaluated blocks: 37 (8 mainnet block(s) merged into each), 68328 txs
- re-execution matches the receipt: gas used 99.99% of txs, success flag 100.00%
- one thread, each tx alone (median of 5): 2304 Mgas/s; whole block in order: 2161 Mgas/s
- gas as a time proxy, Σ|time − gas·T/G| / T per block: 59.1%
- slower than their gas says (callee:selector, Σ excess share of block time, ns/gas vs window):
  - `0xBa08ef4193a12BE61A768fd96e625b541702828F:656a7675`: 0.73 blocks' worth, 11.8× the average ns/gas
  - `0xE37A2663Cc9c119BA41572C40fAb0bbb23a5402f:5de4c42e`: 0.55 blocks' worth, 9.9× the average ns/gas
  - `0x0000000071727De22E5E9d8BAf0edAc6f37da032:765e827f`: 0.48 blocks' worth, 1.7× the average ns/gas
  - `0x169332Ae7D143E4B5c6baEdb2FEF77BFBdDB4011:8cae1374`: 0.35 blocks' worth, 1.2× the average ns/gas
  - `0x3B4D794a66304F130a4Db8F2551B0070dfCf5ca7:23ff50e1`: 0.35 blocks' worth, 13.0× the average ns/gas

### 2 threads

Lower bound from the measured single-tx times: 2.00x over one thread.

| order | Mgas/s | speedup vs 1 thread | vs block order | model on measured times: makespan/bound | model on gas: makespan/bound |
|---|---:|---:|---:|---:|---:|
| block order — OLS (Reth, Geth, Besu) | 4198 | 1.94x | +0.0% | 1.004 | 1.002 |
| gasLimit > 4M first (Besu PR #11916) | 4193 | 1.94x | -0.1% | 1.001 | 1.000 |
| gasLimit desc (Ethrex, Nethermind) | 4165 | 1.93x | -0.8% | 1.000 | 1.000 |
| balance-diff desc | 4189 | 1.94x | -0.2% | 1.000 | 1.000 |
| GARET prediction desc | 4157 | 1.92x | -1.0% | 1.000 | 1.000 |
| oracle gasUsed desc | 4144 | 1.92x | -1.3% | 1.000 | 1.000 |
| oracle measured time desc | 4124 | 1.91x | -1.7% | 1.000 | 1.000 |

### 4 threads

Lower bound from the measured single-tx times: 3.95x over one thread.

| order | Mgas/s | speedup vs 1 thread | vs block order | model on measured times: makespan/bound | model on gas: makespan/bound |
|---|---:|---:|---:|---:|---:|
| block order — OLS (Reth, Geth, Besu) | 7849 | 3.63x | +0.0% | 1.023 | 1.019 |
| gasLimit > 4M first (Besu PR #11916) | 7879 | 3.65x | +0.4% | 1.015 | 1.004 |
| gasLimit desc (Ethrex, Nethermind) | 7772 | 3.60x | -1.0% | 1.000 | 1.000 |
| balance-diff desc | 7701 | 3.56x | -1.9% | 1.000 | 1.000 |
| GARET prediction desc | 7667 | 3.55x | -2.3% | 1.002 | 1.000 |
| oracle gasUsed desc | 7758 | 3.59x | -1.2% | 1.000 | 1.000 |
| oracle measured time desc | 7743 | 3.58x | -1.3% | 1.000 | 1.000 |

### 6 threads

Lower bound from the measured single-tx times: 5.72x over one thread.

| order | Mgas/s | speedup vs 1 thread | vs block order | model on measured times: makespan/bound | model on gas: makespan/bound |
|---|---:|---:|---:|---:|---:|
| block order — OLS (Reth, Geth, Besu) | 10006 | 4.63x | +0.0% | 1.066 | 1.043 |
| gasLimit > 4M first (Besu PR #11916) | 10125 | 4.69x | +1.2% | 1.036 | 1.011 |
| gasLimit desc (Ethrex, Nethermind) | 10110 | 4.68x | +1.0% | 1.003 | 1.000 |
| balance-diff desc | 10087 | 4.67x | +0.8% | 1.000 | 1.000 |
| GARET prediction desc | 10201 | 4.72x | +2.0% | 1.004 | 1.000 |
| oracle gasUsed desc | 10143 | 4.69x | +1.4% | 1.000 | 1.000 |
| oracle measured time desc | 9998 | 4.63x | -0.1% | 1.000 | 1.000 |

### 8 threads

Lower bound from the measured single-tx times: 7.27x over one thread.

| order | Mgas/s | speedup vs 1 thread | vs block order | model on measured times: makespan/bound | model on gas: makespan/bound |
|---|---:|---:|---:|---:|---:|
| block order — OLS (Reth, Geth, Besu) | 11104 | 5.14x | +0.0% | 1.108 | 1.076 |
| gasLimit > 4M first (Besu PR #11916) | 11503 | 5.32x | +3.6% | 1.055 | 1.019 |
| gasLimit desc (Ethrex, Nethermind) | 11306 | 5.23x | +1.8% | 1.007 | 1.000 |
| balance-diff desc | 11188 | 5.18x | +0.8% | 1.002 | 1.000 |
| GARET prediction desc | 11231 | 5.20x | +1.1% | 1.008 | 1.001 |
| oracle gasUsed desc | 11078 | 5.13x | -0.2% | 1.001 | 1.000 |
| oracle measured time desc | 11265 | 5.21x | +1.4% | 1.000 | 1.000 |

### 12 threads

Lower bound from the measured single-tx times: 9.84x over one thread.

| order | Mgas/s | speedup vs 1 thread | vs block order | model on measured times: makespan/bound | model on gas: makespan/bound |
|---|---:|---:|---:|---:|---:|
| block order — OLS (Reth, Geth, Besu) | 12302 | 5.69x | +0.0% | 1.187 | 1.153 |
| gasLimit > 4M first (Besu PR #11916) | 12628 | 5.84x | +2.6% | 1.114 | 1.038 |
| gasLimit desc (Ethrex, Nethermind) | 12164 | 5.63x | -1.1% | 1.026 | 1.000 |
| balance-diff desc | 12293 | 5.69x | -0.1% | 1.015 | 1.001 |
| GARET prediction desc | 12096 | 5.60x | -1.7% | 1.022 | 1.012 |
| oracle gasUsed desc | 12345 | 5.71x | +0.3% | 1.014 | 1.001 |
| oracle measured time desc | 12639 | 5.85x | +2.7% | 1.000 | 1.002 |
