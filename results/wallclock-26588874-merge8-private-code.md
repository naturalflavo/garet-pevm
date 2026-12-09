## Wall-clock check (revm, in memory, 12 threads available)

- input: data/exec-26588874.jsonl; evaluated blocks: 37 (8 mainnet block(s) merged into each), 68328 txs; contract code copied for every tx (--private-code)
- re-execution matches the receipt: gas used 99.99% of txs, success flag 100.00%
- one thread, each tx alone (median of 5): 2414 Mgas/s; whole block in order: 2218 Mgas/s
- gas as a time proxy, Σ|time − gas·T/G| / T per block: 57.8%
- small txs (gasUsed ≤ 60000): 4% of the single-tx time; whole blocks on one thread take 1.27× (small) and 1.08× (rest) their single-tx time
- slower than their gas says (callee:selector, Σ excess share of block time, ns/gas vs window):
  - `0xBa08ef4193a12BE61A768fd96e625b541702828F:656a7675`: 0.74 blocks' worth, 12.2× the average ns/gas
  - `0xE37A2663Cc9c119BA41572C40fAb0bbb23a5402f:5de4c42e`: 0.53 blocks' worth, 9.8× the average ns/gas
  - `0x0000000071727De22E5E9d8BAf0edAc6f37da032:765e827f`: 0.47 blocks' worth, 1.7× the average ns/gas
  - `0x169332Ae7D143E4B5c6baEdb2FEF77BFBdDB4011:8cae1374`: 0.41 blocks' worth, 1.3× the average ns/gas
  - `0x3B4D794a66304F130a4Db8F2551B0070dfCf5ca7:23ff50e1`: 0.35 blocks' worth, 12.9× the average ns/gas

### 8 threads

Lower bound from the measured single-tx times: 7.24x over one thread. M = (T − A) / (T − L) per block, averaged: T one thread, A this run, L the longest tx alone. Exec time: time spent executing txs, summed over threads, over their single-tx time. Idle: share of thread time not executing a tx (queue, barrier, and the uneven finish).

| order | Mgas/s | speedup vs 1 thread | vs block order | M | exec time: small txs | exec time: rest | idle | model on measured times: makespan/bound | model on gas: makespan/bound |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| block order — OLS (Reth, Geth, Besu) | 12232 | 5.52x | +0.0% | 0.874 | 2.20× | 1.35× | 12.4% | 1.101 | 1.076 |
| shuffled (control: block order without its locality) | 11782 | 5.31x | -3.7% | 0.867 | 2.12× | 1.34× | 16.3% | 1.171 | 1.096 |
| gasLimit > 4M first (Besu PR #11916) | 12637 | 5.70x | +3.3% | 0.880 | 2.26× | 1.36× | 8.8% | 1.045 | 1.019 |
| gasLimit desc (Ethrex, Nethermind) | 12405 | 5.59x | +1.4% | 0.876 | 3.86× | 1.37× | 5.3% | 1.001 | 1.000 |
| gasLimit desc, same contract kept apart | 12409 | 5.60x | +1.5% | 0.876 | 3.80× | 1.36× | 6.2% | 1.001 | 1.000 |
| gasLimit desc, heavy and light alternated | 12911 | 5.82x | +5.6% | 0.884 | 2.54× | 1.36× | 5.9% | 1.003 | 1.001 |
| balance-diff desc | 12334 | 5.56x | +0.8% | 0.875 | 4.00× | 1.36× | 6.2% | 1.000 | 1.000 |
| GARET prediction desc | 12505 | 5.64x | +2.2% | 0.877 | 3.87× | 1.36× | 5.3% | 1.007 | 1.001 |
| oracle gasUsed desc | 12468 | 5.62x | +1.9% | 0.877 | 4.03× | 1.36× | 4.9% | 1.000 | 1.000 |
| oracle measured time desc | 12319 | 5.55x | +0.7% | 0.875 | 4.12× | 1.36× | 5.6% | 1.000 | 1.000 |
