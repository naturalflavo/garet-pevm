## Wall-clock check (revm, in memory, 12 threads available)

- input: data/exec-26588874.jsonl; evaluated blocks: 9 (32 mainnet block(s) merged into each), 66329 txs
- re-execution matches the receipt: gas used 99.99% of txs, success flag 100.00%
- one thread, each tx alone (median of 5): 2439 Mgas/s; whole block in order: 2247 Mgas/s
- gas as a time proxy, Σ|time − gas·T/G| / T per block: 57.5%
- slower than their gas says (callee:selector, Σ excess share of block time, ns/gas vs window):
  - `0xBa08ef4193a12BE61A768fd96e625b541702828F:656a7675`: 0.16 blocks' worth, 12.2× the average ns/gas
  - `0xE37A2663Cc9c119BA41572C40fAb0bbb23a5402f:5de4c42e`: 0.16 blocks' worth, 9.9× the average ns/gas
  - `0x0000000071727De22E5E9d8BAf0edAc6f37da032:765e827f`: 0.12 blocks' worth, 1.7× the average ns/gas
  - `0x3B4D794a66304F130a4Db8F2551B0070dfCf5ca7:23ff50e1`: 0.08 blocks' worth, 13.4× the average ns/gas
  - `0x169332Ae7D143E4B5c6baEdb2FEF77BFBdDB4011:8cae1374`: 0.07 blocks' worth, 1.2× the average ns/gas

### 2 threads

Lower bound from the measured single-tx times: 2.00x over one thread.

| order | Mgas/s | speedup vs 1 thread | vs block order | model on measured times: makespan/bound | model on gas: makespan/bound |
|---|---:|---:|---:|---:|---:|
| block order — OLS (Reth, Geth, Besu) | 4393 | 1.95x | +0.0% | 1.001 | 1.000 |
| gasLimit > 4M first (Besu PR #11916) | 4392 | 1.95x | -0.0% | 1.001 | 1.000 |
| gasLimit desc (Ethrex, Nethermind) | 4355 | 1.94x | -0.9% | 1.000 | 1.000 |
| balance-diff desc | 4340 | 1.93x | -1.2% | 1.000 | 1.000 |
| GARET prediction desc | 4329 | 1.93x | -1.4% | 1.000 | 1.000 |
| oracle gasUsed desc | 4360 | 1.94x | -0.8% | 1.000 | 1.000 |
| oracle measured time desc | 4345 | 1.93x | -1.1% | 1.000 | 1.000 |

### 4 threads

Lower bound from the measured single-tx times: 4.00x over one thread.

| order | Mgas/s | speedup vs 1 thread | vs block order | model on measured times: makespan/bound | model on gas: makespan/bound |
|---|---:|---:|---:|---:|---:|
| block order — OLS (Reth, Geth, Besu) | 8456 | 3.76x | +0.0% | 1.007 | 1.004 |
| gasLimit > 4M first (Besu PR #11916) | 8405 | 3.74x | -0.6% | 1.008 | 1.001 |
| gasLimit desc (Ethrex, Nethermind) | 8298 | 3.69x | -1.9% | 1.000 | 1.000 |
| balance-diff desc | 8265 | 3.68x | -2.3% | 1.000 | 1.000 |
| GARET prediction desc | 8290 | 3.69x | -2.0% | 1.000 | 1.000 |
| oracle gasUsed desc | 8292 | 3.69x | -1.9% | 1.000 | 1.000 |
| oracle measured time desc | 8295 | 3.69x | -1.9% | 1.000 | 1.000 |

### 6 threads

Lower bound from the measured single-tx times: 6.00x over one thread.

| order | Mgas/s | speedup vs 1 thread | vs block order | model on measured times: makespan/bound | model on gas: makespan/bound |
|---|---:|---:|---:|---:|---:|
| block order — OLS (Reth, Geth, Besu) | 11557 | 5.14x | +0.0% | 1.026 | 1.009 |
| gasLimit > 4M first (Besu PR #11916) | 11779 | 5.24x | +1.9% | 1.020 | 1.003 |
| gasLimit desc (Ethrex, Nethermind) | 11587 | 5.16x | +0.3% | 1.000 | 1.000 |
| balance-diff desc | 11136 | 4.95x | -3.6% | 1.000 | 1.000 |
| GARET prediction desc | 11546 | 5.14x | -0.1% | 1.000 | 1.000 |
| oracle gasUsed desc | 10867 | 4.84x | -6.0% | 1.000 | 1.000 |
| oracle measured time desc | 11504 | 5.12x | -0.5% | 1.000 | 1.000 |

### 8 threads

Lower bound from the measured single-tx times: 8.00x over one thread.

| order | Mgas/s | speedup vs 1 thread | vs block order | model on measured times: makespan/bound | model on gas: makespan/bound |
|---|---:|---:|---:|---:|---:|
| block order — OLS (Reth, Geth, Besu) | 13555 | 6.03x | +0.0% | 1.051 | 1.019 |
| gasLimit > 4M first (Besu PR #11916) | 13469 | 5.99x | -0.6% | 1.034 | 1.006 |
| gasLimit desc (Ethrex, Nethermind) | 13093 | 5.83x | -3.4% | 1.000 | 1.000 |
| balance-diff desc | 13099 | 5.83x | -3.4% | 1.000 | 1.000 |
| GARET prediction desc | 13062 | 5.81x | -3.6% | 1.000 | 1.000 |
| oracle gasUsed desc | 12996 | 5.78x | -4.1% | 1.000 | 1.000 |
| oracle measured time desc | 12970 | 5.77x | -4.3% | 1.000 | 1.000 |

### 12 threads

Lower bound from the measured single-tx times: 12.00x over one thread.

| order | Mgas/s | speedup vs 1 thread | vs block order | model on measured times: makespan/bound | model on gas: makespan/bound |
|---|---:|---:|---:|---:|---:|
| block order — OLS (Reth, Geth, Besu) | 16076 | 7.15x | +0.0% | 1.106 | 1.039 |
| gasLimit > 4M first (Besu PR #11916) | 15526 | 6.91x | -3.4% | 1.062 | 1.012 |
| gasLimit desc (Ethrex, Nethermind) | 15336 | 6.82x | -4.6% | 1.000 | 1.000 |
| balance-diff desc | 15572 | 6.93x | -3.1% | 1.000 | 1.000 |
| GARET prediction desc | 15690 | 6.98x | -2.4% | 1.006 | 1.000 |
| oracle gasUsed desc | 15289 | 6.80x | -4.9% | 1.000 | 1.000 |
| oracle measured time desc | 15402 | 6.85x | -4.2% | 1.000 | 1.000 |
