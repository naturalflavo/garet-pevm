# GARET → 노드 내부 병렬 트랜잭션 실행: 1단계 조사

- 조사 기준일: 2026-12-09
- 표기: **[확인]** = 원문/스펙/코드/직접 실행으로 확인한 사실(출처 링크 있음), **[해석]** = 확인된 사실로부터의 내 추론, **[미확인]** = 찾지 못했거나 2차 출처뿐인 것

---

## 0. GARET 알고리즘 정리 (원문 기준)

출처: Woo, Song, Kim, Kim, Park, "GARET: improving throughput using gas consumption-aware relocation in Ethereum sharding environments", Cluster Computing 23:2235–2247 (2020). [DOI](https://doi.org/10.1007/s10586-020-03087-1) · [PDF](https://discos.sogang.ac.kr/file/2020/intl_jour/Cluster_Computing_2020_SWoo.pdf)

### 0.1 시스템 모델 [확인]

- 샤드 수 `N_sh` 고정. 주소 공간을 `N_ag`개의 **계정 그룹**(account group)으로 나누고, 재배치 단위는 계정이 아니라 계정 그룹.
- 각 샤드는 collation(샤드 블록)을 주기 `C^T`마다 만들고, collation에는 `Gas^limit`가 있다.
- 비교 대상: **S-ACC**(주소 prefix 기반 정적 배치), **D-TX**(트랜잭션 "개수"가 균등해지도록 재배치).

### 0.2 문제 정의 (§3, 식 1–4) [확인]

```
Gas^used_{S_i} = Σ Gas^used_{A_j}   (A_j ∈ S_i)          (1)
U_{S_i}        = Gas^used_{S_i} / Gas^limit              (2)
maximize   Σ_i U_{S_i}                                   (3)
subject to Gas^used_{S_i} ≤ Gas^limit,  i = 1..N_sh      (4)
```

논문은 이를 "multi-dimensional knapsack problem (MKP)"이라 부르고 NP-complete이므로 휴리스틱을 쓴다고 한다.
**[해석]** 식의 구조(용량이 하나씩인 여러 개의 통)는 통상 용어로는 *multiple* knapsack에 해당한다. 그리고 아래 휴리스틱은 사실상 makespan 최소화(P||Cmax) 문제의 LPT 규칙이다.

### 0.3 트랜잭션 부하 예측 (§4.2, 식 5–7) [확인]

- 재배치 주기 `P^T = N_col × C^T` (한 샤드에서 collation `N_col`개가 만들어질 때마다 실행).
- 계정 그룹 `A_i`의 예측 부하:

```
Gas^pred_{A_i} = Σ_{j=1..N_col} Gas^used_{i,j} × W_j     (6)
W_j            = j / Σ_{k=1..N_col} k = 2j / (N_col (N_col+1))   (7)
```

  즉 **선형 가중 이동평균**(최근 collation일수록 가중치 큼; `N_col=5`면 1/15, 2/15, …, 5/15). 지수 decay는 아니다.
- 직전 주기가 아니라 **"직전의 한 주기 전"** 데이터를 쓴다(직전 주기의 collation은 아직 검증/확정이 안 됐을 수 있어서).
- 부하 지표로 트랜잭션 개수가 아닌 **gas**를 쓰는 것이 핵심 주장.

### 0.4 계정 재배치 (§4.3 Algorithm 1 = GARET-FS, full shuffling) [확인]

```
Q_A ← 모든 계정 그룹을 Gas^pred 기준 max-heap에 삽입
모든 샤드 S_1..S_Nsh ← ∅
while Q_A not empty:
    A_k ← Q_A.pop()                       # 예측 gas가 가장 큰 그룹
    S_j ← argmin_j Σ_{A∈S_j} Gas^pred_A   # 현재 예측 부하가 가장 작은 샤드 (min-heap)
    S_j.push(A_k)
```

**[해석]** 이것은 Graham(1969)의 **LPT(Longest Processing Time first) 리스트 스케줄링**과 동일한 규칙이다(P||Cmax에 대해 근사비 4/3 − 1/(3m)). Algorithm 1 자체에는 식 (4)의 `Gas^limit` 제약 검사가 없다. 복잡도는 O(N_ag log N_ag + N_ag log N_sh).

### 0.5 GARET-PS (§5.3.1 Algorithm 2, partial shuffling) [확인]

예측 부하가 `Gas^limit`를 **초과한 샤드의 계정 그룹만** 큐에 넣고, 같은 greedy(최소 부하 샤드로)로 재배치. 재배치 횟수를 줄이기 위한 변형.

### 0.6 실험과 결과 [확인]

- OMNeT++ 5.4.1 시뮬레이션. 샤드 20, 계정 그룹 100, `Gas^limit` 8,000,000, `C^T` = 12, collation 50 주기, 총 150,000 tx, 3회 반복 평균.
- 워크로드는 Etherscan의 실제 tx 약 1,400개를 분석해 합성: gas 13,678 ~ 2,315,546, 하위 30%/중위 40%/상위 30% 평균 gas = 20,742 / 51,857 / 105,153, 상위 20% 계정이 tx의 약 80%를 발생.
- 처리량: 재배치 주기 실험에서 평균 약 9%, 최대 12% 향상(가스 분포 실험에서는 평균 8%, 최대 12.3%).
- makespan: 평균 약 55%, 최대 74% 감소.
- GARET-PS는 재배치 횟수를 최대 87% 줄이지만, 부하 60% 조건에서 GARET-FS가 처리량이 평균 13%(최대 20%) 더 높다 → "재배치 비용보다 균형의 이득이 크다"가 결론.

### 0.7 가설의 대응 관계를 원문에 비춰 보면 [해석]

| 가설의 대응 | 원문 근거 | 평가 |
|---|---|---|
| 샤드 → CPU 코어 | 샤드 = 동일 용량의 병렬 처리 단위 | 자연스러움 |
| 계정 그룹 → 스케줄 단위(tx 또는 충돌 없는 tx 묶음) | 재배치 단위가 계정 그룹 | 자연스러움 |
| 가스 예측 → tx 실행 비용 예측 | §4.2 가중 이동평균 | **가장 잘 옮겨지는 부분** (아래 1.3 참고: 스케줄 시점에 gasUsed를 모름) |
| 재배치 휴리스틱 → 코어 배치 | Algorithm 1 = LPT | 옮겨지지만 LPT 자체는 고전 기법 |
| 크로스 샤드 tx → 상태 접근 충돌 | **원문에 크로스 샤드 비용 항이 없음** | GARET에서 온 것이 아니라 새로 추가하는 요소 |
| 재배치 주기(수십 초~분) → 블록당 스케줄링 | `P^T = N_col × C^T` | 시간 척도가 10^4배 이상 다름 → 스케줄링 오버헤드가 중요해짐 |

---

## 1. Block-Level Access Lists (EIP-7928)

### 1.1 상태와 일정 [확인]

- EIP-7928 "Block-Level Access Lists": Standards Track/Core, **Status: Last Call (deadline 2026-11-01)**, created 2025-03-31. 저자 Toni Wahrstätter 외. ([EIP 원문](https://eips.ethereum.org/EIPS/eip-7928), [raw](https://github.com/ethereum/EIPs/blob/master/EIPS/eip-7928.md))
- Glamsterdam 메타 EIP-7773의 **"Scheduled for Inclusion" 목록에 EIP-7928 포함**(ePBS EIP-7732와 함께 헤드라이너). EIP-7773 자체는 Last Call (deadline 2026-12-31). ([EIP-7773](https://eips.ethereum.org/EIPS/eip-7773))
- 활성화 일정:
  - Sepolia: epoch 353024, **2026-10-06 13:53:36 UTC 활성화 완료** ([EIP-7773 Activation 표](https://eips.ethereum.org/EIPS/eip-7773), [EF 블로그 테스트넷 공지](https://blog.ethereum.org/2026/09/17/glamsterdam-testnet-announcement))
  - Hoodi: **2026-12-15 19:12 UTC 예정**(epoch 143,616), 같은 시점에 Hoodi 가스 한도 200M으로 상향 ([ethereum.org Glamsterdam 로드맵](https://ethereum.org/roadmap/glamsterdam/), 2026-12-02 갱신)
  - Mainnet: **공식적으로는 미정**. 2026-12-03 ACDE 콜에서 **2027-01-26(epoch 505600)을 잠정 목표**로 잡았고 Hoodi가 문제없이 지나가면 확정한다는 보도 ([Bankless, 2026-12-03](https://www.bankless.com/read/news/ethereum-devs-pencil-in-jan-26th-for-glamsterdam-mainnet)). ethereum.org는 "Mainnet activation is not yet scheduled"로 표기. → 메인넷 날짜는 **2차 출처 기반의 잠정치**로 취급할 것.
- 관련 네트워킹 EIP: EIP-8159 (eth/71 Block Access List Exchange), EIP-8189 (snap/2 BAL-Based State Healing) ([EIP-7773](https://eips.ethereum.org/EIPS/eip-7773)).

### 1.2 스펙 요약 [확인] ([EIP-7928](https://eips.ethereum.org/EIPS/eip-7928))

- 헤더에 `block_access_list_hash = keccak256(rlp(block_access_list))` 추가. BAL 본문은 블록 body가 아니라 Engine API의 `ExecutionPayload` 필드(`blockAccessList`)로 전달.
- 구조: `BlockAccessList = List[AccountChanges]`, `AccountChanges = [address, storage_changes, storage_reads, balance_changes, nonce_changes, code_changes]`.
  - 쓰기류(`storage_changes`, `balance_changes`, `nonce_changes`, `code_changes`)는 **`block_access_index`별 post 값**을 가진다. index 0 = 블록 전 시스템 콜, 1..n = 트랜잭션, n+1 = 블록 후 시스템 콜.
  - **`storage_reads`는 슬롯 키 목록일 뿐 index가 없다** (블록 단위 읽기 집합).
- 블록에서 접근된 모든 주소/슬롯(변경 없는 접근 포함)을 포함해야 하며, 실행 결과로 만든 BAL과 다르면 블록 무효.
- 크기 제약: `bal_items(storage_keys + addresses) <= block_gas_limit // 2000`.
- 동기(Motivation): 병렬 디스크 읽기, 병렬 트랜잭션 실행, 병렬 state root 계산, 실행 없는 상태 재구성, "실행 시간을 `parallel IO + parallel EVM`으로".
- Rationale: "60–80%의 트랜잭션은 서로 다른 스토리지 슬롯에 접근하며, 나머지 20–40%는 post-transaction state diff 덕분에 병렬화할 수 있다". 평균 BAL 크기 약 92 KiB(압축, 2026-10 메인넷 1000블록, 60M 가스 한도 기준).

### 1.3 이 스펙이 스케줄링 문제에 주는 함의 [해석 — 스펙에서 직접 도출]

1. **검증자(BAL 보유) 입장에서는 충돌이 사라진다.** tx `i`의 pre-state = (블록 pre-state) + (BAL에서 index < i 인 모든 쓰기)로 실행 전에 구성 가능 → 모든 tx를 서로 독립적으로, 임의 순서로 실행할 수 있다. 따라서 "충돌 그래프 기반 배치"는 BAL 검증 경로에서는 필요 없고, 남는 문제는 **크기가 다른 독립 작업을 N개 코어에 나누는 makespan 문제(P||Cmax)** + IO 선읽기다.
2. **BAL에는 gas 정보가 없고, tx별 read set도 없다.** 스케줄 시점에 아는 것은 tx의 `gasLimit`뿐이고 `gasUsed`는 실행해 봐야 안다. → 가스를 가중치로 쓰려면 **예측**이 필요하고, 이것이 GARET의 예측 컴포넌트가 들어갈 자리.
3. **makespan 하한** = `max( max_i g_i , Σ g_i / N )`. EIP-7825가 tx당 가스를 2^24 = 16,777,216으로 제한([EIP-7825](https://eips.ethereum.org/EIPS/eip-7825), Final)하므로, 60M 블록에서는 최악의 경우 한 tx가 블록의 약 28%를 차지해 코어를 4개 이상 써도 이득이 없고, 200M 블록에서는 약 8.4% → 약 12코어까지 의미가 있다. 즉 가스 한도가 오를수록 "큰 tx를 언제 시작하느냐"가 중요해진다.
4. **충돌 인지 스케줄링이 여전히 의미 있는 곳**: (a) 블록 빌더(빌드 중에는 BAL이 없음), (b) Amsterdam 이전 블록의 재실행/히스토리 동기화, (c) BAL이 없는 다른 EVM 체인/L2, (d) BAL 이전의 낙관적 병렬 실행·prewarming 경로.

---

## 2. 클라이언트별 병렬 실행 / BAL 구현과 스케줄링 방식

기준: 각 저장소 기본 브랜치, 2026-12-09. 스케줄러 파일은 내가 raw 소스를 받아 해당 줄을 직접 확인했다(아래 "직접 확인" 표시). PR 번호·릴리스·벤치마크 수치는 해당 페이지에서 옮긴 것(줄 단위로 다시 대조하지는 않음).

### 2.1 한눈에 보기

| 클라이언트 | BAL 병렬 실행 | BAL 경로 스케줄러 | 가스로 순서/균형을 잡는가 |
|---|---|---|---|
| **Reth** | `main`, 기본 on | rayon 워커 N개가 **공유 채널 하나**에서 `(idx, tx)`를 꺼냄(대략 블록 순서) | **없음** |
| **Geth** | `master` (2026-07-28 머지) | `GOMAXPROCS`개 goroutine이 **공유 atomic cursor**로 다음 index를 가져감(엄격한 블록 순서) | BAL 경로에는 **없음**. 단 BAL 이전 prefetcher는 gasLimit ≥ 1M tx를 앞으로 올림 |
| **Nethermind** | `master`, 기본 on | 미리 계산한 순서 배열 + 공유 atomic counter | **있음**: 앞쪽 `max(8, 2×CPU)`개는 블록 순서, 나머지는 **gasLimit 내림차순 정렬** |
| **Besu** | `main`, 기본 on | tx당 `CompletableFuture`를 블록 순서로 고정 크기 풀(NCPU)에 제출(FIFO) | **없음** |
| **Erigon** | `main` (3.8.x) | Block-STM 풀, (blockNum, txIndex) min-heap, 커밋 frontier 기준 dispatch window. BAL로 version map 사전 채움 | **없음** |
| Ethrex | `main` | **gasLimit 내림차순 정렬("LPT") 후** rayon `into_par_iter` | **있음** |

공통점 [확인]: 다섯 클라이언트 모두 BAL 경로에서는 의존 그래프 없이 각 tx를 "부모 상태 + index < i 인 BAL post 값" 위에서 독립 실행한다(Erigon만 낙관적 검증 장치를 밑에 유지). → 1.3절의 해석(검증자에게는 충돌이 없다)이 구현으로 확인됨.

### 2.2 Reth (paradigmxyz/reth)

- 상태: BAL 병렬 실행 [PR #23924](https://github.com/paradigmxyz/reth/pull/23924)(2026-05-08 머지), 기본 활성. 끄는 플래그 `--engine.disable-bal-parallel-execution` 등.
- 스케줄링 (직접 확인):
  - [`crates/engine/tree/src/tree/payload_processor/bal/execute.rs`](https://github.com/paradigmxyz/reth/blob/main/crates/engine/tree/src/tree/payload_processor/bal/execute.rs) L78: `worker_count = worker_pool.current_num_threads().max(1).min(transaction_count)`, `in_place_scope`로 워커 생성, 결과는 `ordered_worker_outputs`로 블록 순서 커밋.
  - [`bal/worker.rs`](https://github.com/paradigmxyz/reth/blob/main/crates/engine/tree/src/tree/payload_processor/bal/worker.rs) L99–123: 워커는 `select_biased!`로 공유 `tx_rx`에서 수신 → `set_block_access_index(BlockAccessIndex::from_tx_index(..))` → 실행. `gas_limit`은 블록 가스 수용 검사와 오류 보고에만 사용.
  - [`payload_processor/mod.rs`](https://github.com/paradigmxyz/reth/blob/main/crates/engine/tree/src/tree/payload_processor/mod.rs) L309–320 `spawn_tx_iterator`: 주석 "With BALs, we don't care about the order of transactions in execution and prewarming", `into_par_iter().enumerate().by_exponential_blocks()`로 변환되는 대로 전송 → **순서를 바꿀 수 있는 지점이 코드에 이미 열려 있다.**
- 그 외: BAL 배치 IO(`bal_prewarm_pool.rs`, 기본 128 blocking 스레드), BAL 기반 state root 스트리밍.
- 스케줄링 관련 열린 이슈는 찾지 못함.

### 2.3 Geth (ethereum/go-ethereum)

- 상태: [PR #35264](https://github.com/ethereum/go-ethereum/pull/35264) "core: implement parallel block execution with BAL"(2026-07-28 머지).
- 스케줄링 (직접 확인): [`core/state_processor_parallel.go`](https://github.com/ethereum/go-ethereum/blob/master/core/state_processor_parallel.go) L420–460: `workers := runtime.GOMAXPROCS(0)`, `cursor atomic.Int64`, `i := int(cursor.Add(1)) - 1` → 엄격한 블록 순서. 가스는 유효성 검사에만 등장.
- BAL 이전 prefetcher는 가스 순서를 쓴다 (직접 확인): [`core/state_prefetcher.go`](https://github.com/ethereum/go-ethereum/blob/master/core/state_prefetcher.go) L143–165: `prefetchPromoteGas = 1_000_000`, `prefetchOrder`가 gasLimit ≥ 1M인 tx를 무거운 순으로 앞에 배치("Heavy transactions go first, giving them a head start"). 도입 [PR #35404](https://github.com/ethereum/go-ethereum/pull/35404): 메인넷 payload 2천 개에서 224.3 → 228.2 MGas/s(+1.7%), p95 newPayload −4.5%.
- **[해석]** 같은 저장소가 prefetcher에는 가스 기준 승격을 받아들였는데 BAL 경로에는 없다 → 선례가 있는 기여 후보.

### 2.4 Nethermind (NethermindEth/nethermind)

- 상태: [PR #9182](https://github.com/NethermindEth/nethermind/pull/9182)(2026-04-27 머지), `Blocks.ParallelExecution` 기본 true.
- 스케줄링 (직접 확인): [`BlockProcessor.ParallelBlockValidationTransactionsExecutor.cs`](https://github.com/NethermindEth/nethermind/blob/master/src/Nethermind/Nethermind.Consensus/Processing/BlockProcessor.ParallelBlockValidationTransactionsExecutor.cs)
  - L391–392 주석: "larger blocks reorder the tail to surface the heaviest gas-limit txs first, which reduces tail-latency stragglers in ParallelUnbalancedWork.For".
  - L393 `GetCanonicalExecutionLead`, L405–429 `BuildTxExecutionOrder` + `Array.Sort`, L497–506 정렬 키: gasLimit 내림차순(이후 데이터 길이 등 tie-break).
  - **gasUsed가 아니라 gasLimit**, 가중 bin packing이 아니라 **정적 정렬 + 공유 카운터**.
- 재정렬 도입 [PR #11436](https://github.com/NethermindEth/nethermind/pull/11436)(2026-05-08). 재정렬만 분리한 벤치마크는 찾지 못함 [미확인].

### 2.5 Besu (besu-eth/besu — hyperledger/besu에서 이전)

- 상태: [PR #9536](https://github.com/besu-eth/besu/pull/9536) "BAL-based perfect parallelization"(2025-12-19), [PR #10741](https://github.com/besu-eth/besu/pull/10741)(2026-07-09). `--Xbal-perfect-parallelization-enabled` 기본 true, Bonsai 전용.
- 스케줄링 (직접 확인): [`ParallelBlockTransactionProcessor.java`](https://github.com/besu-eth/besu/blob/main/ethereum/core/src/main/java/org/hyperledger/besu/ethereum/mainnet/parallelization/ParallelBlockTransactionProcessor.java) L71: `CompletableFuture.supplyAsync(...)`를 블록 순서로 제출. 파일 내 gas 관련은 `blobGasPrice`뿐.
- BAL 이전: 낙관적 병렬 실행(`OptimisticConcurrentTransactionProcessor`, 충돌 시 재실행). 열린 이슈 [#11712](https://github.com/besu-eth/besu/issues/11712) "Reduce optimistic parallel processing conflicts in pre-Amsterdam blocks".

### 2.6 Erigon (erigontech/erigon)

- 상태: Block-STM 병렬 실행이 기본. BAL 통합 [PR #22190](https://github.com/erigontech/erigon/pull/22190) "achieve 0 re-execs/aborts for BAL-driven parallel exec"(2026-08-06).
- 스케줄링 (직접 확인): [`execution/stagedsync/exec3_pool.go`](https://github.com/erigontech/erigon/blob/main/execution/stagedsync/exec3_pool.go) L57–61: `taskHeap.Less`가 `(blockNum, tv.Index)` 오름차순 → 가장 낮은 tx index 우선.
- `exec3_parallel.go`: `dispatchLimit = frontier + min(128, max(32, 8×workers))` — 커밋 frontier에서 먼 tx는 일찍 시작할 수 없음 → **[해석]** 블록 뒤쪽의 무거운 tx가 꼬리에 남는 경우에 취약.
- 열린 이슈: [#22520](https://github.com/erigontech/erigon/issues/22520) "drop the parallel-exec scheduler queue", [#22886](https://github.com/erigontech/erigon/issues/22886) 성능 회귀.

### 2.7 Ethrex (lambdaclass/ethrex) — 참고

- (직접 확인) [`crates/vm/backends/levm/mod.rs`](https://github.com/lambdaclass/ethrex/blob/main/crates/vm/backends/levm/mod.rs) L11260–11264: 주석 "LPT (longest-processing-time-first) scheduling: dispatch higher gas-limit txs first so heavy txs never straggle at the tail", `tx_order.sort_unstable_by(...)`.

### 2.8 공개된 벤치마크

| 출처 | 조건 | 수치 |
|---|---|---|
| [ethPandaOps bal-devnet-2 (2026-03-24)](https://notes.ethereum.org/@ethpandaops/compute-benchmarks-bal) | 순차 vs BAL 최적화 전체, 4코어 | Reth 521 → 579 MGas/s(+11%), Besu 217 → 466(+115%), Geth 375 → 623(+66%). 최악 패턴 "greedy fill" −62% |
| [Po & Qi Zhou (2025-12)](https://ethresear.ch/t/achieving-10gigagas-s-evm-execution-with-bal-and-parallel-execution/23632) (직접) | Reth/revm 순수 실행, 16코어 | 일반 블록 약 4배, 메가블록 약 10배. heavy-first +10% / 약 0% |
| [Po & Qi Zhou (2026-01)](https://ethresear.ch/t/reducing-bal-size-with-10-gigagas-s-evm-throughput-in-the-presence-of-i-o/23920) | IO 포함 | 단일 블록 16스레드 약 3,220 MGas/s, 가장 긴 tx들이 시간의 약 75% |
| [Erigon PR #22336](https://github.com/erigontech/erigon/pull/22336) | 300M 가스 `ether_transfers`, 6코어 | dispatch 수정으로 58.8 → 253 MGas/s |
| [daniellehrner/besu#24 (2026-10)](https://github.com/daniellehrner/besu/issues/24) | devnet-8 compute suite, 3코어 | Besu 739 / Geth 974 / Reth 1,433 / Nethermind 2,042 MGas/s |

---

## 3. 병렬 EVM 프로젝트와 연구의 스케줄링 전략

출처 표기: (직접) = 내가 원문을 열어 확인, 그 외는 해당 URL의 내용을 옮긴 것(줄 단위로 다시 대조하지는 않음). "초록만"/"미확인"은 그대로 표시.

### 3.1 BAL 병렬 실행에서 가스 기준 스케줄링 — 가장 직접적인 선행 작업 (직접 확인)

**(1) Toni Wahrstätter, "Modeling the Worst-Case Parallel Execution under EIP-7928" (ethresear.ch, 2025-11-10)** — [링크](https://ethresear.ch/t/modeling-the-worst-case-parallel-execution-under-eip-7928/23418)

- BAL이 있으면 모든 tx가 독립 실행 가능하므로 남는 것은 **스케줄링**이라는 문제 설정. 두 스케줄러 비교:
  - **OLS**(Ordered List Scheduling): 블록 순서 유지, 다음 tx를 먼저 비는 코어에 배정. Graham 리스트 스케줄링 상한 `C_OLS ≤ G/n + (1 − 1/n)·g_max`.
  - **Greedy with Reordering**: gas를 알고 큰 것부터 배치. 하한 `C* ≥ max(G/n, g_max)`.
- 최악의 경우 OLS는 16코어 이하에서 greedy보다 per-core 부하가 약 20–90% 나쁠 수 있다(G=300M/268M, tx cap 16.78M 예시).
- 재정렬을 하려면 `gas_used`가 필요 → BAL에 `gas_used` 목록을 넣는 스펙 PR 제안: [execution-specs PR #1723](https://github.com/ethereum/execution-specs/pull/1723) — **2026-01-08 머지 없이 closed** (GitHub API로 직접 확인).
- 본문에서 대안 휴리스틱을 언급: "gasLimit으로 근사할 수 있지만 쉽게 속일 수 있다. tx별 BAL 항목 수나 sender의 balance diff 같은 휴리스틱이 더 나을 수 있으나 복잡도가 늘어난다."
- 결론: 검증자 하드웨어가 이질적이고 코어 수가 불확실하므로 **OLS가 더 예측 가능한 기준선**.
- 스레드에 열린 질문: "gas_used가 실행 시간의 좋은 proxy인가?"(thegaram33), "어떤 휴리스틱이 더 좋을지 더 탐구해 볼 만하다"(bhartnett, 2025-11-14) — 답이 달리지 않음.

**(2) Po, Qi Zhou, "Achieving 10 GigaGas/s EVM execution with BAL and parallel execution" (ethresear.ch, 2025-12-11)** — [링크](https://ethresear.ch/t/achieving-10gigagas-s-evm-execution-with-bal-and-parallel-execution/23632)

- Reth+revm을 고쳐 만든 순수 실행 환경, 16코어, 메인넷 블록.
- 일반 블록(16스레드): OLS 5,084 / gasLimit 정렬 5,531 / gasUsed 정렬 5,643 Mgas/s → **무거운 tx 우선이 약 +9~11%**, gasLimit과 gasUsed는 거의 같음. 2/4/8스레드에서도 같은 경향(+11~17%).
- 1,053M 가스 "메가 블록"(50블록 병합): OLS 14,001 vs gasLimit 정렬 14,181 Mgas/s → **차이 없음**, 스레드 수에 거의 선형.
- 일반 블록에서는 가장 긴 tx가 16스레드 실행 시간의 약 70%를 차지(임계 경로) → 속도 향상이 약 5배에서 막힘. "스케줄링이 주 병목이 아니라 메인넷 tx 분포 자체가 임계 경로를 만든다."
- 댓글: 가스가 큰 precompile(`point_evaluation`, 이후 `ecPairing`, `BLS12_PAIRING_CHECK` 예상)이 시간 기준 임계 경로가 된다 → **gas ≠ 시간**의 직접 사례. Toni: "tx별 BAL 크기나 balance diff/gas price로 gasUsed를 추정하면 더 잘할 수 있다. 다만 모든 클라이언트가 같은 전략을 쓰면 (집단적) 최악의 경우를 유발하기 쉽다."

### 3.2 프로젝트별 스케줄링 전략

| 프로젝트 | 방식 | 작업 순서/배정 | 가스·비용 인지 | 출처 |
|---|---|---|---|---|
| Block-STM v1 (Aptos, PPoPP'23) | 낙관적, 접근 집합 선언 없음, 다중 버전 메모리 | 협력형 스케줄러, 낮은 tx index 우선, 실패 시 재실행 | 없음 | [arXiv 2203.06871](https://arxiv.org/abs/2203.06871) |
| Block-STM v2 (aptos-core) | 낙관적, push 기반 무효화, stall 전파 | ready 집합에서 최소 index pop | 없음 | [scheduler_v2.rs](https://raw.githubusercontent.com/aptos-labs/aptos-core/main/aptos-move/block-executor/src/scheduler_v2.rs) |
| Monad | 낙관적 실행 + 블록 순서로 순차 병합, stale read면 재실행, io_uring 비동기 IO | index 순 | 찾지 못함 | [docs](https://docs.monad.xyz/monad-arch/execution/parallel-execution) |
| Sei v2 / Giga | Block-STM형, 라운드 단위 실행·검증, 10회 후 순차 fallback | index 순 | 없음 | [scheduler.go](https://raw.githubusercontent.com/sei-protocol/sei-cosmos/main/tasks/scheduler.go), [Giga spec](https://docs.sei.io/learn/sei-giga-specs) |
| MegaETH | "병렬 EVM은 풀린 문제지만 워크로드 병렬성이 한계"(블록 20,000,000–20,010,000 중앙값 병렬도 2 미만) | 상세 비공개 | — | [research](https://megaeth.com/research) |
| pevm (RISE) | revm용 Block-STM + lazy update(beneficiary, ETH 전송) | 협력형 스케줄러 | 없음 | [repo](https://github.com/risechain/pevm) |
| **Grevm 1.0 (Gravity, reth/revm)** | 사전 시뮬레이션 힌트 → 의존 그래프 → **약연결 요소를 `2×cores+1`개 파티션에 greedy 배치, tx 가중치 = 추정 gas, 총 가중치 균등화** → 파티션별 순차 실행 → 검증(최대 3라운드) | 정적 파티셔닝 | **있음 (가스 가중 bin packing)** | [docs](https://docs.gravity.xyz/research/grevm) |
| Grevm 2.0/2.1 | 파티셔닝을 **버리고** 동적 의존 DAG + task group으로 전환. hot 비율 30%에서 1.0 대비 약 5.4배 | 의존성 해소된 최소 index | 없음 | [docs](https://docs.gravity.xyz/research/grevm2) |
| Polygon PoS (Bor) | Block-STM + 빌더가 의존성 메타데이터를 헤더에 기록(PIP-16) → 2026 Austin HF에서 DoS 벡터라 **제거** | 의존성 충족 시 큐잉 | 없음 | [PIP-16](https://forum.polygon.technology/t/pip-16-transaction-dependency-data/12705), [Austin HF](https://forum.polygon.technology/t/security-releases-review-bor-v2-10-0-austin-hf-and-heimdall-v0-11-0-kyoto-hf/22138) |
| BNB Chain | 슬롯 디스패처 → 힌트 기반(충돌 예상 tx를 같은 슬롯) → TxDAG(BEP-396) | 슬롯/레이어 | 문서상 없음 | [blog](https://www.bnbchain.org/en/blog/road-to-high-performance-parallel-evm-for-bnb-chain) |
| Solana (Agave central scheduler) | 비관적(계정 lock 선언), prio-graph | 스레드별 채널, 충돌 작업은 lock 보유 스레드로 | **있음**: 우선순위에 요청 CU 반영, 워커별 CU 예산 | [anza](https://www.anza.xyz/blog/introducing-the-central-scheduler-an-optional-feature-of-agave-v1-18) |
| FAFO (LayerZero) | 시뮬레이션으로 접근 집합 추정 → Bloom filter로 충돌 없는 frame 구성 | 블록 형성 전 재정렬 | 없음 | [arXiv 2507.10757](https://arxiv.org/html/2507.10757v1) |

요약 [확인]: 운영 중인 엔진은 거의 전부 **낙관적·동적·index 순**이고 가스를 쓰지 않는다. 가스(또는 비용) 가중을 쓴 것은 **Grevm 1.0(이후 폐기)** 과 **Solana(CU)** 뿐.

### 3.3 논문 (2022–2026) — 가스를 실행 시간 가중치로 쓰거나 tx→스레드 배정을 명시적으로 다룬 것

| 논문 | 연도/학회 | 가스 사용 | 정적/동적 | 결과 |
|---|---|---|---|---|
| Garamvölgyi et al., "Utilizing Parallelism in Smart Contracts on Decentralized Blockchains: Taming Application-Inherent Conflicts" | ICSE 2022 | 의존 그래프 정점을 gas로 가중, 사전 추정치로 gasLimit 제안 | 정적·오프라인(완전한 trace), 남은 경로가 가장 무거운 ready tx 선택 | 이더리움 상한 약 4배(2–32 스레드) — [arXiv](https://arxiv.org/abs/2201.03749) |
| Heimbach et al., "DeFi and NFTs Hinder Blockchain Scalability" | FC 2023 | gas를 시간 proxy로, 요소/클리크를 gas로 가중 | 정적·오프라인 리스트 스케줄링 | 5배 초과는 "현재 비현실적", 가장 무거운 tx가 평균 블록의 1/9 — [arXiv](https://arxiv.org/abs/2302.06708) |
| Karmegam, Kiffer, Fernández Anta, "Exploiting Multi-Core Parallelism in Blockchain Validation and Construction" | arXiv 2026-02, SEA 2026 | 시간 ∝ gasUsed | 정적: 정확한 MILP + 임계 경로 길이 기반 greedy | 블록 순서 고정 시 2–8코어에서 1.65–2.29배, 병렬성 인지 블록 구성 시 8코어 7.9배 — [arXiv](https://arxiv.org/abs/2602.03444) |
| Neiheiser & Kokoris-Kogias, "Anthemius" | FC 2025 | 자원별 gas 가중 최장 경로를 (블록 gas / 코어 수)로 제한 | 블록 조립 시 정적 | Chiron과 결합 시 기준 대비 최대 240% — [arXiv](https://arxiv.org/abs/2502.10074) |
| Acilan et al., "Transaction Fee Market Design for Parallel Execution" | AFT 2025 | 병렬 스케줄 하의 gas 과금 설계 | 수수료 메커니즘 | (초록만) — [arXiv](https://arxiv.org/abs/2502.11964) |
| Hay & Friedman, "Batch-Schedule-Execute" | SRDS 2024 | tx 지속시간 이질성 모델링(가스 명시 여부는 초록만으로 불명) | 정적 충돌 그래프 스케줄링, NP-hard | (초록만) — [arXiv](https://arxiv.org/abs/2402.05535) |

그 외 엔진류(가스 가중 없음, 동적/낙관적): ParallelEVM(EuroSys'25, 연산 단위 재실행, [preprint](https://arxiv.org/abs/2211.07911)), DMVCC(ICDCS'23), Seer(VLDB'25), Forerunner(SOSP'21), BlockPilot(ICPP'23), PaVM(TPDS'24), Reddio(2025), Chiron(2024), NEMO(2025), RegionFence(2026), Weaver(2026) 등.

### 3.4 가용 병렬성 실측 연구

- Saraph & Herlihy 2019: 낙관적 병렬 속도 향상이 2016년 약 8배 → 2017년 말 약 2배로 하락 — [arXiv](https://arxiv.org/abs/1901.01376)
- Garamvölgyi 2022: 상한 약 4배, 대부분의 블록이 단일 의존 체인에 묶임 — [arXiv](https://arxiv.org/abs/2201.03749)
- Heimbach 2023: 블록당 약 200 tx·4,000 의존 관계, 5배 초과 비현실적 — [arXiv](https://arxiv.org/abs/2302.06708)
- Anjana, Ravi, Herlihy 2025: 절반 이상의 블록에서 tx의 50% 초과가 독립(초록만) — [arXiv](https://arxiv.org/abs/2505.05358)
- Biton, Friedman, Hay, ICBC 2025: 200만 블록, 충돌 그래프는 대부분 star 형태 — [arXiv](https://arxiv.org/abs/2507.20196)
- Heimbach, Babel, Milionis 2026 "EVM Workloads in the Wild": 인접 상태 간 gas 추정이 이더리움 tx의 13.9%에서 달라짐 → 예측 기반 접근의 한계 — [arXiv](https://arxiv.org/abs/2606.19869)

---

## 4. "가스 기반 부하 예측 + 정적 배치"는 이미 있는가 — 선행연구와 차별점

### 4.1 결론부터 [확인]

**있다. 여러 형태로 이미 존재한다.** 가설을 문자 그대로 구현하면(가스로 가중치를 주고 LPT/MKP식으로 코어에 정적 배치) 기존 작업의 재유도가 된다.

| 가설의 구성 요소 | 이미 한 곳 | 결과 |
|---|---|---|
| BAL 검증에서 gas 큰 tx 우선 배치(= GARET Algorithm 1의 LPT) | Wahrstätter 모델(2025-11), Po & Qi Zhou의 Reth 실험(2025-12) | 메인넷 평균 약 +10%, 메가블록 약 +1%, 최악의 경우 모델상 +20~90% |
| 스케줄러가 쓸 gas 정보를 프로토콜에 넣기 | [execution-specs PR #1723](https://github.com/ethereum/execution-specs/pull/1723) | 2026-01-08 머지 없이 종료. [Breakout #6(2025-11-05)](https://ethereum-magicians.org/t/eip-7928-breakout-6-nov-5-2025/26007)에서 "복잡도 대비 이득이 작다"는 반론 |
| 충돌 없는 묶음(연결 요소)을 gas 가중으로 스레드에 정적 배치 (요청의 스케줄러 d) | **Grevm 1.0** (2024) — [docs](https://docs.gravity.xyz/research/grevm) | 구현 후 **폐기**. 한 파티션에 긴 꼬리가 몰리는 skew 때문에 2.0에서 동적 DAG로 전환 |
| gas 추정 + 실행 피드백으로 보정 + makespan 최소화 + "가장 덜 찬 코어"에 greedy | **Conthereum** (Zareh Chahoki, Herlihy, Roveri, 2025) — [arXiv 2504.07280](https://arxiv.org/abs/2504.07280) | flexible job-shop 변형으로 정식화. gas는 실행 전 "본질적으로 불확실"하다고 명시 |
| 검증 = 선행 제약 있는 makespan 최소화, 블록 구성 = multiple knapsack의 일반화 | **Karmegam et al.** (2026) — [arXiv 2602.03444](https://arxiv.org/abs/2602.03444) | gasUsed를 시간 proxy로, MILP + 임계 경로 greedy, 8코어 이하. BAL은 다루지 않음 |
| gas를 시간 proxy로 한 임계 경로/속도 향상 분석 | Saraph & Herlihy 2019, Garamvölgyi 2022, Heimbach 2023 | 표준 방법론 |
| 워커별 비용 예산으로 부하 균형 | Solana Agave `select_thread`(배치+진행 중 CU가 가장 적은 스레드) — [소스](https://raw.githubusercontent.com/anza-xyz/agave/master/core/src/banking_stage/transaction_scheduler/scheduler_common.rs) | 운영 중 |

GARET 인용 논문(Semantic Scholar 기준 19편)은 전부 샤딩/서베이 계열(LB-Chain, ALB-Chain 등)이고, 노드 내부 병렬 실행으로 옮긴 것은 없다 — [citations API](https://api.semanticscholar.org/graph/v1/paper/DOI:10.1007/s10586-020-03087-1/citations?fields=title,year,venue,externalIds&limit=100). 즉 "GARET 계보"로서는 처음이지만, 아이디어 자체는 다른 경로(Grevm 1.0 등)로 이미 코어에 도달해 있다.

### 4.2 이론적으로도 단순한 공유 큐가 이미 최적에 가깝다 [확인 + 해석]

- OLS(블록 순서, 먼저 비는 코어)의 상한은 `G/n + (1−1/n)·g_max`, 어떤 스케줄러도 `max(G/n, g_max)` 아래로는 못 내려간다([Wahrstätter](https://ethresear.ch/t/modeling-the-worst-case-parallel-execution-under-eip-7928/23418)).
- 하한이 종종 **쪼갤 수 없는 tx 하나**(`g_max`)로 결정되므로 스케줄러가 개선할 여지가 구조적으로 작다.
- **[해석]** 부정확한 가중치로 만든 정적 계획은 실제 실행 시간에 적응하는 동적 큐보다 나빠질 수 있다(Grevm 1.0이 겪은 문제와 같은 종류).

### 4.3 "gas ≈ 실행 시간" 가정의 한계 — 근거 [확인]

- Perez & Livshits, "Broken Metre" (NDSS 2020): gas와 자원 사용의 상관이 약함, 생성한 컨트랙트로 gas당 약 100배 느린 실행 — [arXiv](https://arxiv.org/abs/1909.07220)
- Yang & Murray 2019: opcode별 시간/gas 비율의 분산이 크고 하드웨어 의존 — [arXiv](https://arxiv.org/abs/1905.00553)
- Glamsterdam shadow-fork 계획(2026-09): 같은 cold account-access 테스트에서 Erigon 8.6 / Geth 49.6 / Nethermind 59.5 / Reth 63.5 Mgas/s → **같은 gas에 대해 클라이언트 간 7배 차이**. "최악의 수치는 캐시되지 않은 cold 상태 접근에서 나온다" — [gas-lighting-tracker #80](https://github.com/ethpandaops/gas-lighting-tracker/issues/80)
- EIP-7904 (Compute Gas Cost Analysis): 6개 클라이언트에서 연산별 실측, 측정 비용이 현재 가격과 크게 다름(예: ECRECOVER 3000 vs 실측 841) — [EIP-7904](https://eips.ethereum.org/EIPS/eip-7904)
- EIP-8038(상태 접근 재가격): 가장 느린 클라이언트 기준으로 가격 책정 — [EIP-8038](https://eips.ethereum.org/EIPS/eip-8038)
- Nethermind gas-benchmarks(2025-11): ModExp 실행 시간이 gas 예측보다 빠르게 증가 — [blog](https://www.nethermind.io/blog/measuring-ethereums-execution-limits-the-gas-benchmarking-framework)
- Reth BAL 실험 댓글: `point_evaluation` precompile이 시간 기준 임계 경로 — [ethresear.ch](https://ethresear.ch/t/achieving-10gigagas-s-evm-execution-with-bal-and-parallel-execution/23632)
- Heimbach, Babel, Milionis 2026: 인접 상태 간 gas 추정이 이더리움 tx의 13.9%에서 달라짐 — [arXiv](https://arxiv.org/abs/2606.19869)
- 참고: gas에는 병렬 실행 시간과 무관한 비용(calldata/대역폭, 상태 증가)도 섞여 있다(Wahrstätter 본인 답글).

### 4.4 그래서 남은 빈자리 (GARET 변형이 차별화될 수 있는 곳) [해석]

1. **"gas보다 나은 예측치"를 실제 시간으로 검증** — 가장 유망.
   BAL에 `gas_used`가 없으므로 순서를 정하려면 추정이 필요하고, "어떤 휴리스틱이 좋은가"는 스레드에서 답 없이 남은 질문이다(bhartnett). 후보: gasLimit / sender balance diff로 역산한 gasUsed / tx별 BAL 항목 수 / **GARET식 이력 가중 평균(callee·selector별 과거 gasUsed 또는 ns/gas)**. 발표된 비교 평가를 찾지 못했다 [미확인: 없다는 증명은 아님].
   GARET의 식 (6)–(7)이 그대로 들어가는 자리이고, "노드 로컬 이력"이라 gasLimit처럼 tx 작성자가 속이기 어렵다는 점이 차별점.
2. **최악/적대적 블록에서의 견고성 (200–300M 가스)** — 가스 한도는 평균이 아니라 최악의 경우가 결정한다. 모델상 OLS 오버헤드가 +50~87%인 영역. 클라이언트 로컬 LPT는 프로토콜 변경이 필요 없지만 gasLimit은 "쉽게 속는다" → 조작에 강한 가중치가 기여가 될 수 있다. ethPandaOps BAL 벤치마크(2026-03-24, 4코어)에서 최악 패턴이 "greedy fill"(최대 gas tx 몇 개, −62%)이었고 Reth 스케줄러는 "work partitioning 개선이 필요할 수 있다"고 적혀 있다 — [notes](https://notes.ethereum.org/@ethpandaops/compute-benchmarks-bal).
3. **빌더 쪽** — BAL이 없고, 충돌이 실제로 있고, gas를 모른다 → "예측 후 배치"의 자연스러운 자리. 기존 연구는 oracle gasUsed와 8코어 이하를 가정, Flashbots rbuilder의 병렬 빌더는 conflict group + 공유 큐이고 gas 가중이 없다 — [Flashbots](https://writings.flashbots.net/parallel-builder). 단, 목적 함수가 makespan이 아니라 "마감 내 입찰 가치".
4. **(추정) 이질 코어(P/E 코어, Q||Cmax), IO 선읽기와 실행의 결합 스케줄링** — 관련 자료를 찾지 못함.

### 4.5 솔직한 평가

- "검증자용 가스 예측 정적 MKP/makespan 배치"를 그대로 내면 **이미 수행되고 기각된 작업의 재유도**라 논문으로 서기 어렵다.
- GARET에서 실제로 옮겨 올 가치가 있는 것은 **휴리스틱(LPT)이 아니라 예측기(이력 가중 평균)** 이고, 평가는 gas 단위 makespan(순환 논리가 되기 쉬움)이 아니라 **실제 실행 시간**으로 해야 설득력이 있다.
- 기대 이득의 크기: 평균 블록에서 한 자릿수~10%대, 메가블록에서는 0에 가까움, 최악 블록에서 수십 %. 이 범위를 넘는 결과가 나오면 측정 오류부터 의심해야 한다.

---

## 5. 2단계용 데이터 수집 방법 (직접 검증)

### 5.1 선택지

| 방법 | 얻는 것 | 비용 | 상태 |
|---|---|---|---|
| **A. 공개 RPC + `debug_traceBlockByNumber` + `prestateTracer`** (diffMode=false → 접근한 모든 상태 = read∪write, diffMode=true → pre/post = write) + `eth_getBlockReceipts`(gasUsed) | 메인넷 실제 블록의 tx별 read/write 집합, gasUsed | **무료** | **[확인] 직접 호출 성공** (아래) |
| B. Sepolia의 실제 BAL (`eth_getBlockAccessList`) | 진짜 EIP-7928 BAL | 무료 공개 엔드포인트에서는 **[확인] 미지원**(publicnode, dRPC 둘 다 method not available). Alchemy/Chainstack 문서에는 있음([Alchemy](https://www.alchemy.com/docs/chains/ethereum/ethereum-api-endpoints/eth-get-block-access-list-by-block-hash), [Chainstack](https://docs.chainstack.com/reference/ethereum-getblockaccesslist.md)) → API 키 필요 | 테스트넷이라 워크로드가 메인넷과 다름 |
| C. 로컬 reth/geth 아카이브 노드 | 무제한 trace | 디스크 2TB+ 와 동기화 시간 | 프로토타입에는 과함 |
| D. 유료 RPC(Alchemy/QuickNode 등) | 높은 rate limit | 유료 또는 무료 티어 CU 한도 | 수천 블록 이상 필요할 때만 |

### 5.2 직접 확인한 결과 [확인] (2026-12-09 실행)

- 키 없는 공개 메인넷 엔드포인트 16곳에 `debug_traceBlockByNumber`(prestateTracer, diffMode)를 호출 → **`https://eth.drpc.org`만 성공**. 나머지는 method 미지원/rate limit/API 키 요구.
- dRPC에서 `latest`(블록 26,587,392), −2,000, −300,000, **−2,500,000 블록(약 1년 전)** 모두 diffMode true/false 양쪽 성공 → **아카이브 상태까지 무료로 조회 가능**(자체 아카이브 노드 불필요).
- 응답 크기: 블록당 diff 모드 1–10 MB, prestate 모드 1.6–25 MB. 블록 200개면 원본 3–5 GB 수준 → 받자마자 (주소, 슬롯) 키 집합만 남기도록 축약 저장하면 블록당 수백 KB.
- 한계: prestateTracer는 **tx 단위** read/write 집합을 준다(BAL보다 정밀). 반대로 BAL 포맷 그대로는 아니므로 "BAL만 가진 검증자가 아는 정보"를 모사하려면 tx별 read 집합을 버리고 쓰기 index만 남기면 된다.

### 5.3 제안

**방법 A(무료 dRPC)로 최근 메인넷 블록 약 200–300개**를 수집(요청 간 sleep으로 rate limit 준수, 유료 비용 0). BAL 실물이 필요해지면 그때 Sepolia + API 키(B)를 추가.

---

## 6. 종합: 가설의 수정과 2단계 제안

### 6.1 가설 판정

| 원래 가설 | 판정 | 근거 |
|---|---|---|
| 크로스 샤드 tx → 상태 접근 충돌 | **BAL 검증 경로에는 해당 없음** | BAL post 값으로 모든 tx 독립 실행(1.3, 2.1). 충돌은 빌더/BAL 이전 블록에서만 남음 |
| 가스 기반 재배치 → 코어 스케줄링(LPT/MKP) | **이미 존재** | Nethermind·Ethrex가 gasLimit 내림차순을 운영 코드에 탑재, Grevm 1.0은 요소 단위 가스 가중 배치를 만들었다 폐기(4.1) |
| 가스 예측이 makespan을 줄인다 | **부분적으로 열려 있음** | BAL에 gas_used가 없어 추정이 필요, 어떤 추정치가 좋은지 비교 평가가 없음. 단 기대 이득은 평균 약 10%, 최악 블록에서 수십 %(3.1) |

### 6.2 수정 가설 (제안)

> BAL 검증에서 tx 실행 순서를 정할 때, **GARET식 이력 가중 평균 예측기**(callee·selector별 과거 gasUsed)가 gasLimit 정렬(Nethermind/Ethrex 방식)보다 oracle(gasUsed 정렬)에 더 가깝고, gasLimit을 부풀린 적대적 블록에서도 무너지지 않는다.

### 6.3 2단계 시뮬레이터 구성 제안

- **언어: Rust.** (1) 이 머신에 cargo가 설치돼 있고 kotlinc/gradle은 없음, (2) 기여 후보인 Reth·Ethrex·revm이 Rust라 스케줄러 코드와 벤치 하네스를 그대로 옮길 수 있음, (3) rayon 공유 큐 동작을 실제와 같은 도구로 모사 가능.
- **데이터**: 5절의 방법 A(무료 dRPC)로 메인넷 최근 블록 200–300개. 비용 0.
- **두 가지 실행 환경으로 나눠 비교** (원래 요청한 a–d를 모두 포함):
  - *환경 V (BAL 보유 검증자, 충돌 없음)*: a) 순차, b) 라운드로빈(개수 균등), OLS(블록 순서 공유 큐 = Reth/Geth/Besu), LPT × 가중치 {gasLimit(= Nethermind/Ethrex), balance diff 역산, BAL 쓰기 항목 수, **GARET 예측**, oracle gasUsed}, 그리고 하한 `max(G/n, g_max)`.
  - *환경 B (BAL 없음: 빌더·BAL 이전 블록)*: a) 순차, b) 라운드로빈 + 충돌 시 직렬화, c) 연결 요소 단위 배치, d) **GARET 변형**(요소를 예측 가스로 가중해 LPT 배치 = Grevm 1.0 유사), 비교용으로 임계 경로 기반 동적 DAG.
- **블록 크기**: 실제 블록(약 60M 한도) + 연속 블록을 합친 200M/300M급 메가블록(Hoodi가 200M으로 가므로) + gasLimit을 부풀린 적대적 블록.
- **지표**: makespan(가스 단위)과 하한 대비 비율, 코어 활용률, 직렬화 비율(환경 B), 스케줄링 오버헤드(실측 ns), 예측 오차.
- **한계(문서에 명시)**: 시뮬레이터는 가스 단위라 4.3절의 "gas ≠ 시간" 문제를 검증하지 못한다. 실제 시간 검증은 3단계에서 Reth 벤치로 해야 한다.

### 6.4 오픈소스 기여 후보 (현실성 순)

1. **ethresear.ch에 예측기 비교 결과를 글로 게시** — "어떤 휴리스틱이 좋은가"라는 열린 질문([스레드](https://ethresear.ch/t/modeling-the-worst-case-parallel-execution-under-eip-7928/23418))에 데이터로 답하는 것. 진입 장벽이 가장 낮고, 이후 클라이언트 PR의 근거가 된다.
2. **Reth: BAL 경로에 heavy-first 순서 적용** — 현재 가스 순서 없음(2.2), 순서를 바꿀 지점이 열려 있고, Reth 프로토타입에서 +10%가 보고됨. 이슈를 먼저 열고 벤치마크를 붙이는 순서가 적절.
3. **Geth: BAL 경로에 prefetcher와 같은 gas 승격 적용** — 선례(PR #35404)가 있음(2.3). 결과를 블록 순서로 수거하는 구조라 효과를 실측해야 함.
4. **Nethermind/Ethrex: gasLimit보다 나은 가중치 제안** — 이미 정렬 구조가 있으므로 가중치만 바꾸는 작은 변경. 1번의 결과가 근거.
5. Besu(FIFO 제출 순서), Erigon(dispatch window) — 가능하지만 구조 이해 비용이 큼.

주의: 2–4번은 "평균 블록에서 수 %~10%" 수준의 개선이라, 유지보수자가 복잡도 대비 이득을 문제 삼을 수 있다(Breakout #6에서 실제로 나온 반론). 최악 블록에서의 이득을 수치로 보여 주는 것이 관건.
