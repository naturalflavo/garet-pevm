## Wall-clock check (revm, in memory, 12 threads available)

- input: data/exec-26588874.jsonl; evaluated blocks: 9 (32 mainnet block(s) merged into each), 66329 txs; contract code copied for every tx (--private-code)
- re-execution matches the receipt: gas used 99.99% of txs, success flag 100.00%
- one thread, each tx alone (median of 5): 2469 Mgas/s; whole block in order: 2248 Mgas/s
- gas as a time proxy, Σ|time − gas·T/G| / T per block: 57.0%
- small txs (gasUsed ≤ 60000): 4% of the single-tx time; whole blocks on one thread take 1.30× (small) and 1.09× (rest) their single-tx time
- slower than their gas says (callee:selector, Σ excess share of block time, ns/gas vs window):
  - `0xE37A2663Cc9c119BA41572C40fAb0bbb23a5402f:5de4c42e`: 0.16 blocks' worth, 10.1× the average ns/gas
  - `0xBa08ef4193a12BE61A768fd96e625b541702828F:656a7675`: 0.16 blocks' worth, 12.1× the average ns/gas
  - `0x0000000071727De22E5E9d8BAf0edAc6f37da032:765e827f`: 0.11 blocks' worth, 1.7× the average ns/gas
  - `0x169332Ae7D143E4B5c6baEdb2FEF77BFBdDB4011:8cae1374`: 0.11 blocks' worth, 1.3× the average ns/gas
  - `0x3B4D794a66304F130a4Db8F2551B0070dfCf5ca7:23ff50e1`: 0.08 blocks' worth, 13.3× the average ns/gas

### 8 threads

Lower bound from the measured single-tx times: 8.00x over one thread. M = (T − A) / (T − L) per block, averaged: T one thread, A this run, L the longest tx alone. Exec time: time spent executing txs, summed over threads, over their single-tx time. Idle: share of thread time not executing a tx (queue, barrier, and the uneven finish).

| order | Mgas/s | speedup vs 1 thread | vs block order | M | exec time: small txs | exec time: rest | idle | model on measured times: makespan/bound | model on gas: makespan/bound |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| block order — OLS (Reth, Geth, Besu) | 13607 | 6.05x | +0.0% | 0.858 | 2.37× | 1.37× | 3.0% | 1.052 | 1.019 |
| shuffled (control: block order without its locality) | 13075 | 5.82x | -3.9% | 0.851 | 2.21× | 1.36× | 7.5% | 1.116 | 1.024 |
| gasLimit > 4M first (Besu PR #11916) | 13636 | 6.07x | +0.2% | 0.858 | 2.51× | 1.38× | 1.5% | 1.032 | 1.006 |
| gasLimit desc (Ethrex, Nethermind) | 13032 | 5.80x | -4.2% | 0.850 | 4.39× | 1.39× | 0.0% | 1.000 | 1.000 |
| gasLimit desc, same contract kept apart | 13225 | 5.88x | -2.8% | 0.853 | 4.32× | 1.37× | -0.4% | 1.000 | 1.000 |
| gasLimit desc, heavy and light alternated | 13744 | 6.11x | +1.0% | 0.859 | 2.98× | 1.37× | -0.2% | 1.000 | 1.000 |
| balance-diff desc | 13125 | 5.84x | -3.5% | 0.852 | 4.52× | 1.38× | -0.6% | 1.000 | 1.000 |
| GARET prediction desc | 13160 | 5.85x | -3.3% | 0.852 | 4.42× | 1.38× | -0.8% | 1.000 | 1.000 |
| oracle gasUsed desc | 13058 | 5.81x | -4.0% | 0.851 | 4.55× | 1.37× | 0.1% | 1.000 | 1.000 |
| oracle measured time desc | 13088 | 5.82x | -3.8% | 0.851 | 4.54× | 1.38× | -0.4% | 1.000 | 1.000 |
