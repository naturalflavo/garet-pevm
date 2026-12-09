## Wall-clock check (revm, in memory, 12 threads available)

- input: data/exec-26588874.jsonl; evaluated blocks: 37 (8 mainnet block(s) merged into each), 68328 txs; contract code copied for every tx (--private-code)
- re-execution matches the receipt: gas used 99.99% of txs, success flag 100.00%
- one thread, each tx alone (median of 5): 2435 Mgas/s; whole block in order: 2238 Mgas/s
- gas as a time proxy, Σ|time − gas·T/G| / T per block: 58.0%
- small txs (gasUsed ≤ 60000): 4% of the single-tx time; whole blocks on one thread take 1.28× (small) and 1.08× (rest) their single-tx time
- slower than their gas says (callee:selector, Σ excess share of block time, ns/gas vs window):
  - `0xBa08ef4193a12BE61A768fd96e625b541702828F:656a7675`: 0.74 blocks' worth, 12.3× the average ns/gas
  - `0xE37A2663Cc9c119BA41572C40fAb0bbb23a5402f:5de4c42e`: 0.54 blocks' worth, 9.9× the average ns/gas
  - `0x0000000071727De22E5E9d8BAf0edAc6f37da032:765e827f`: 0.48 blocks' worth, 1.7× the average ns/gas
  - `0x169332Ae7D143E4B5c6baEdb2FEF77BFBdDB4011:8cae1374`: 0.36 blocks' worth, 1.2× the average ns/gas
  - `0x3B4D794a66304F130a4Db8F2551B0070dfCf5ca7:23ff50e1`: 0.35 blocks' worth, 13.0× the average ns/gas

### 8 threads

Lower bound from the measured single-tx times: 7.23x over one thread. M = (T − A) / (T − L) per block, averaged: T one thread, A this run, L the longest tx alone. Exec time: time spent executing txs, summed over threads, over their single-tx time. Idle: share of thread time not executing a tx (queue, barrier, and the uneven finish).

| order | Mgas/s | speedup vs 1 thread | vs block order | M | exec time: small txs | exec time: rest | idle | model on measured times: makespan/bound | model on gas: makespan/bound |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| block order — OLS (Reth, Geth, Besu) | 12281 | 5.49x | +0.0% | 0.872 | 2.40× | 1.35× | 12.0% | 1.105 | 1.076 |
| shuffled (control: block order without its locality) | 11792 | 5.27x | -4.0% | 0.865 | 2.20× | 1.34× | 16.5% | 1.171 | 1.096 |
| gasLimit > 4M first (Besu PR #11916) | 12591 | 5.63x | +2.5% | 0.877 | 2.44× | 1.36× | 9.3% | 1.046 | 1.019 |
| gasLimit desc (Ethrex, Nethermind) | 12335 | 5.51x | +0.4% | 0.873 | 4.32× | 1.37× | 5.5% | 1.001 | 1.000 |
| gasLimit desc, same contract kept apart | 12321 | 5.51x | +0.3% | 0.873 | 4.27× | 1.37× | 5.7% | 1.001 | 1.000 |
| balance-diff desc | 12309 | 5.50x | +0.2% | 0.873 | 4.51× | 1.37× | 5.2% | 1.000 | 1.000 |
| GARET prediction desc | 12324 | 5.51x | +0.4% | 0.873 | 4.37× | 1.37× | 5.4% | 1.006 | 1.001 |
| oracle gasUsed desc | 12241 | 5.47x | -0.3% | 0.872 | 4.55× | 1.37× | 5.6% | 1.000 | 1.000 |
| oracle measured time desc | 12264 | 5.48x | -0.1% | 0.872 | 4.59× | 1.38× | 4.4% | 1.000 | 1.000 |
