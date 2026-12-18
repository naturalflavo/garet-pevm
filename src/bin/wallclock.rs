//! Wall-clock check of the simulator.
//!
//! Re-executes mainnet transactions in memory with revm. Each tx runs on its own pre-state
//! (`scripts/fetch_exec.py`), which is what a validator holding a block access list has, so
//! the txs of a block are independent. Measures:
//!   1. each tx alone on one thread (gas used must match the receipt);
//!   2. whole blocks on N threads that take txs from one shared queue in a given order.
//! No state I/O, no sender recovery, no state merge: pure execution, like ethresear.ch 23632.
//!
//!   cargo run --release --bin wallclock -- data/exec-26588874.jsonl data/26588874.jsonl [--threads 2,4,6,8,12] [--merge K] [--reps 5] [--private-code] [--reuse-evm] [--batch K] [--detail] [--qos background]
//!
//! revm's `Bytecode` is an `Arc`, so txs calling the same contract share one reference count.
//! `--private-code` gives every tx its own copy, to see what that sharing costs.
//! `--reuse-evm` builds one EVM per thread and only swaps the pre-state, block and tx, to see
//! what building an EVM for every tx (frame stack, memory buffer, journal) costs.
//! `--batch K` makes a thread claim K txs at a time from the shared counter, to see whether the
//! counter itself is contended.
//! `--detail` also traces every small tx in block order and gasLimit desc: its slowdown per thread,
//! by how many small txs ran at the same moment, and by when in the run it started.
//! `--qos background` (macOS) runs every thread, the single-thread baseline included, at background
//! QoS, which keeps them on the efficiency cores, so all threads run on one kind of core.

#[cfg(feature = "mimalloc")]
#[global_allocator]
static GLOBAL: mimalloc::MiMalloc = mimalloc::MiMalloc;

use garet_pevm::{list_schedule, sorted_desc, Block as SimBlock, Predictor};
use revm::{
    bytecode::Bytecode,
    context::{BlockEnv, CfgEnv, TxEnv},
    context_interface::{
        block::BlobExcessGasAndPrice,
        block::calc_blob_gasprice,
        transaction::{AccessList, AccessListItem, Authorization, SignedAuthorization},
    },
    database::CacheDB,
    database_interface::{DatabaseRef, WrapDatabaseRef},
    primitives::{hardfork::SpecId, Address, Bytes, TxKind, B256, U256},
    state::AccountInfo,
    handler::MainnetContext,
    Context, ExecuteEvm, MainBuilder, MainContext, MainnetEvm,
};
use serde_json::Value;
use std::collections::HashMap;
use std::convert::Infallible;
use std::io::{BufRead, BufReader};
use std::str::FromStr;
use std::sync::atomic::{AtomicU64, AtomicUsize, Ordering::Relaxed};
use std::sync::{Arc, Barrier};
use std::time::Instant;

/// Block hashes for BLOCKHASH; every other read below a tx's pre-state is empty.
#[derive(Clone)]
struct Hashes(Arc<HashMap<u64, B256>>);

impl DatabaseRef for Hashes {
    type Error = Infallible;
    fn basic_ref(&self, _: Address) -> Result<Option<AccountInfo>, Infallible> {
        Ok(None)
    }
    fn code_by_hash_ref(&self, _: B256) -> Result<Bytecode, Infallible> {
        Ok(Bytecode::default())
    }
    fn storage_ref(&self, _: Address, _: U256) -> Result<U256, Infallible> {
        Ok(U256::ZERO)
    }
    fn block_hash_ref(&self, n: u64) -> Result<B256, Infallible> {
        Ok(self.0.get(&n).copied().unwrap_or_default())
    }
}

struct Job {
    db: CacheDB<Hashes>,
    block: Arc<BlockEnv>,
    tx: TxEnv,
    gl: u64,
    gu: u64,
    ok: bool, // receipt status
    be: u64,
    pred: u64,
    pre: u64, // gas before refunds (EIP-7778 block gas)
    ams: u64, // gas used with EIP-8037 state gas (model, see `amsterdam_gas`)
    label: String, // callee:selector, for the gas-vs-time report
}

fn us(s: &str) -> U256 {
    U256::from_str_radix(s.trim_start_matches("0x"), 16).unwrap()
}
fn u(v: &Value) -> U256 {
    v.as_str().map(us).unwrap_or_default()
}
fn u64v(v: &Value) -> u64 {
    match v {
        Value::Number(n) => n.as_u64().unwrap(),
        _ => u(v).to::<u64>(),
    }
}
fn addr(v: &Value) -> Address {
    Address::from_str(v.as_str().unwrap()).unwrap()
}
fn bytes(v: &Value) -> Bytes {
    v.as_str().map(|s| Bytes::from_str(s).unwrap()).unwrap_or_default()
}

fn tx_env(t: &Value) -> TxEnv {
    let ty = u64v(&t["type"]) as u8;
    let mut tx = TxEnv {
        tx_type: ty,
        caller: addr(&t["from"]),
        gas_limit: u64v(&t["gas"]),
        // 1559-style txs: gas_price carries max fee per gas
        gas_price: u(if ty >= 2 { &t["maxFeePerGas"] } else { &t["gasPrice"] }).to::<u128>(),
        gas_priority_fee: (ty >= 2).then(|| u(&t["maxPriorityFeePerGas"]).to::<u128>()),
        kind: if t["to"].is_null() { TxKind::Create } else { TxKind::Call(addr(&t["to"])) },
        value: u(&t["value"]),
        data: bytes(&t["input"]),
        nonce: u64v(&t["nonce"]),
        chain_id: t.get("chainId").filter(|c| !c.is_null()).map(u64v),
        blob_hashes: t["blobVersionedHashes"].as_array().map_or(vec![], |a| {
            a.iter().map(|h| B256::from_str(h.as_str().unwrap()).unwrap()).collect()
        }),
        max_fee_per_blob_gas: u(&t["maxFeePerBlobGas"]).to::<u128>(),
        ..Default::default()
    };
    if let Some(al) = t["accessList"].as_array() {
        tx.access_list = AccessList(
            al.iter()
                .map(|i| AccessListItem {
                    address: addr(&i["address"]),
                    storage_keys: i["storageKeys"]
                        .as_array()
                        .unwrap()
                        .iter()
                        .map(|k| B256::from_str(k.as_str().unwrap()).unwrap())
                        .collect(),
                })
                .collect(),
        );
    }
    if let Some(auths) = t["authorizationList"].as_array() {
        tx.set_signed_authorization(
            auths
                .iter()
                .map(|a| {
                    let inner = Authorization { chain_id: u(&a["chainId"]), address: addr(&a["address"]), nonce: u64v(&a["nonce"]) };
                    SignedAuthorization::new_unchecked(inner, u64v(&a["yParity"]) as u8, u(&a["r"]), u(&a["s"]))
                })
                .collect(),
        );
    }
    tx
}

fn pre_state(pre: &Value, codes: &HashMap<String, (B256, Bytecode)>, hashes: &Hashes, private: bool) -> CacheDB<Hashes> {
    let mut db = CacheDB::new(hashes.clone());
    for (a, acc) in pre.as_object().unwrap() {
        let a = Address::from_str(a).unwrap();
        let mut info = AccountInfo { balance: u(&acc["balance"]), nonce: acc.get("nonce").map_or(0, u64v), ..Default::default() };
        if let Some(id) = acc["code"].as_str() {
            let (h, c) = &codes[id];
            let c = if private { Bytecode::new_raw(Bytes::copy_from_slice(c.original_byte_slice())) } else { c.clone() };
            info = info.with_code_and_hash(c, *h);
        }
        db.insert_account_info(a, info);
        if let Some(st) = acc["storage"].as_object() {
            for (k, v) in st {
                db.insert_account_storage(a, us(k), u(v)).unwrap();
            }
        }
    }
    db
}

type Evm<'a> = MainnetEvm<MainnetContext<WrapDatabaseRef<&'a CacheDB<Hashes>>>>;

fn new_evm<'a>(j: &'a Job, cfg: &CfgEnv) -> Evm<'a> {
    Context::mainnet()
        .with_db(WrapDatabaseRef(&j.db))
        .with_block((*j.block).clone())
        .with_cfg(cfg.clone())
        .build_mainnet()
}

/// Execute one job, in `reused` if given (else in a new EVM); returns (gas used, success).
fn exec<'a>(reused: &mut Option<Evm<'a>>, j: &'a Job, cfg: &CfgEnv) -> (u64, bool) {
    let mut fresh;
    let evm = match reused {
        Some(e) => {
            e.ctx.journaled_state.database = WrapDatabaseRef(&j.db);
            e.ctx.block = (*j.block).clone();
            e
        }
        None => {
            fresh = new_evm(j, cfg);
            &mut fresh
        }
    };
    match evm.transact(j.tx.clone()) {
        Ok(r) => (r.result.tx_gas_used(), r.result.is_success()),
        Err(_) => (0, false),
    }
}

/// Txs using at most this much gas count as small in the busy-time split.
const SMALL: u64 = 60_000;

/// For each run in `runs` (an order of job indices) on `n` threads pulling from a shared queue:
/// [wall time, Σ time spent executing small txs, the same for the rest], ns.
/// Threads are spawned once; barriers start and stop every run.
fn time_runs(jobs: &[Job], runs: &[&[usize]], n: usize, cfg: &CfgEnv, reuse: bool, batch: usize) -> Vec<[u128; 3]> {
    let next: Vec<AtomicUsize> = runs.iter().map(|_| AtomicUsize::new(0)).collect();
    let busy: Vec<[AtomicU64; 2]> = runs.iter().map(|_| Default::default()).collect();
    let barrier = Barrier::new(n + 1);
    let mut times = vec![[0; 3]; runs.len()];
    std::thread::scope(|s| {
        for _ in 0..n {
            s.spawn(|| {
                set_qos();
                let mut ev = reuse.then(|| new_evm(&jobs[0], cfg));
                for (r, order) in runs.iter().enumerate() {
                    barrier.wait();
                    let mut b = [0u64; 2];
                    loop {
                        let i = next[r].fetch_add(batch, Relaxed);
                        if i >= order.len() {
                            break;
                        }
                        for &k in &order[i..(i + batch).min(order.len())] {
                            let j = &jobs[k];
                            let t0 = Instant::now();
                            std::hint::black_box(exec(&mut ev, j, cfg));
                            b[(j.gu > SMALL) as usize] += t0.elapsed().as_nanos() as u64;
                        }
                    }
                    busy[r][0].fetch_add(b[0], Relaxed);
                    busy[r][1].fetch_add(b[1], Relaxed);
                    barrier.wait();
                }
            });
        }
        for (r, t) in times.iter_mut().enumerate() {
            barrier.wait();
            let t0 = Instant::now();
            barrier.wait();
            *t = [t0.elapsed().as_nanos(), busy[r][0].load(Relaxed) as u128, busy[r][1].load(Relaxed) as u128];
        }
    });
    times
}

/// One run of `order` on `n` threads, like `time_runs`, recording every tx:
/// (thread, start ns from the run start, duration ns, small txs in flight when it started incl. itself).
fn trace(jobs: &[Job], order: &[usize], n: usize, cfg: &CfgEnv, reuse: bool) -> (u128, Vec<(usize, usize, u64, u64, usize)>) {
    let next = AtomicUsize::new(0);
    let in_flight = AtomicUsize::new(0);
    let barrier = Barrier::new(n + 1);
    let recs = std::sync::Mutex::new(vec![]);
    let mut wall = 0;
    std::thread::scope(|s| {
        for t in 0..n {
            let (next, in_flight, barrier, recs) = (&next, &in_flight, &barrier, &recs);
            s.spawn(move || {
                set_qos();
                let mut ev = reuse.then(|| new_evm(&jobs[0], cfg));
                let mut mine = vec![];
                barrier.wait();
                let start = Instant::now();
                loop {
                    let i = next.fetch_add(1, Relaxed);
                    if i >= order.len() {
                        break;
                    }
                    let k = order[i];
                    let small = jobs[k].gu <= SMALL;
                    let c = if small { in_flight.fetch_add(1, Relaxed) + 1 } else { in_flight.load(Relaxed) };
                    let t0 = Instant::now();
                    std::hint::black_box(exec(&mut ev, &jobs[k], cfg));
                    let d = t0.elapsed().as_nanos() as u64;
                    if small {
                        in_flight.fetch_sub(1, Relaxed);
                    }
                    mine.push((t, k, (t0 - start).as_nanos() as u64, d, c));
                }
                recs.lock().unwrap().extend(mine);
                barrier.wait();
            });
        }
        barrier.wait();
        let t0 = Instant::now();
        barrier.wait();
        wall = t0.elapsed().as_nanos();
    });
    (wall, recs.into_inner().unwrap())
}

/// `--detail` sums for one thread count and order; each pair is [Σ traced ns, Σ single-tx ns] of small txs.
#[derive(Default, Clone)]
struct Detail {
    threads: Vec<f64>,         // per-thread slowdown, sorted within a run, summed over runs
    runs: usize,
    conc: Vec<[u128; 2]>,      // by small txs in flight (1..=n)
    decile: [[u128; 2]; 10],   // by start time, tenth of the run
    small_share: [u128; 10],   // Σ small-tx ns started in each tenth, to see where small txs run
}

/// macOS QoS class for the calling thread (0 = leave as is). Background keeps a thread on the
/// efficiency cores on Apple silicon.
static QOS: AtomicUsize = AtomicUsize::new(0);
fn set_qos() {
    #[cfg(target_os = "macos")]
    {
        extern "C" {
            fn pthread_set_qos_class_self_np(qos: u32, rel: i32) -> i32;
        }
        let q = QOS.load(Relaxed) as u32;
        if q != 0 {
            assert_eq!(unsafe { pthread_set_qos_class_self_np(q, 0) }, 0, "pthread_set_qos_class_self_np");
        }
    }
}

/// Gas before refunds, and a model of the gas used under EIP-8037: today's gas used plus the
/// extra state gas for the slots, accounts and code the tx leaves behind (CPSB 1530: 64 B a slot,
/// 120 B an account, 1 B a code byte), less what today's schedule already charges for them.
/// Returns (pre-refund gas, modeled gas, extra state gas).
// ponytail: counted from the final diff; 7702 authorizations, EIP-8038 and the refund cap on state gas are ignored.
fn amsterdam_gas(j: &Job, cfg: &CfgEnv) -> (u64, u64, u64) {
    let mut evm = new_evm(j, cfg);
    let Ok(r) = evm.transact(j.tx.clone()) else { return (j.gu, j.gu, 0) };
    let (mut slots, mut accts, mut code) = (0u64, 0u64, 0u64);
    for (a, acc) in &r.state {
        if acc.is_selfdestructed() || *a == j.block.beneficiary {
            continue;
        }
        slots += acc.storage.values().filter(|v| v.original_value().is_zero() && !v.present_value().is_zero()).count() as u64;
        accts += (acc.is_loaded_as_not_existing() && !acc.is_empty()) as u64;
        if acc.is_created() {
            code += acc.info.code.as_ref().map_or(0, |c| c.original_byte_slice().len()) as u64;
        }
    }
    let extra = slots * (64 * 1530 - 20_000) + accts * (120 * 1530 - 25_000) + code * (1530 - 200);
    (r.result.gas().total_gas_spent(), r.result.tx_gas_used() + extra, extra)
}

#[test]
fn amsterdam_prices() {
    // EIP-8037 table: a new slot 97,920, a new account 183,600
    assert_eq!(64 * 1530, 97_920);
    assert_eq!(120 * 1530, 183_600);
}

fn median(mut v: Vec<u128>) -> u128 {
    v.sort_unstable();
    v[v.len() / 2]
}

const ORDERS: [&str; 12] = [
    "block order — OLS (Reth, Geth, Besu)",
    "shuffled (control: block order without its locality)",
    "gasLimit > 4M first (Besu PR #11916)",
    "gasLimit desc (Ethrex, Nethermind)",
    "gasLimit desc, same contract kept apart",
    "gasLimit desc, heavy and light alternated",
    "balance-diff desc",
    "GARET prediction desc",
    "oracle gasUsed desc (= C, gas used from the BAL)",
    "oracle measured time desc",
    "pre-refund gas desc (EIP-7778 block gas)",
    "gas used with EIP-8037 state gas desc (model)",
];

/// `order`, except that a tx moves behind others when one of the n − 1 txs before it calls
/// the same contract; it moves at most 64 places, so long runs of one contract stay together.
// ponytail: 64-tx lookahead and O(len) removals; fine for the ~7k txs of a 1G-gas block.
fn apart(order: &[usize], callee: &[&str], n: usize) -> Vec<usize> {
    let mut left = order.to_vec();
    let mut out: Vec<usize> = Vec::with_capacity(order.len());
    while !left.is_empty() {
        let recent = &out[out.len().saturating_sub(n - 1)..];
        let k = (0..left.len().min(64)).find(|&k| recent.iter().all(|&r| callee[r] != callee[left[k]])).unwrap_or(0);
        out.push(left.remove(k));
    }
    out
}

/// Heaviest, lightest, second heaviest, second lightest, …: the light txs spread over the whole
/// run instead of all running together at its end.
fn alternate(desc: &[usize]) -> Vec<usize> {
    let n = desc.len();
    (0..n).map(|k| if k % 2 == 0 { desc[k / 2] } else { desc[n - 1 - k / 2] }).collect()
}

#[test]
fn apart_spreads_one_contract() {
    // a a a b c d, 3 threads: no two a's within 3 places while others remain
    let c = ["a", "a", "a", "b", "c", "d"];
    assert_eq!(apart(&[0, 1, 2, 3, 4, 5], &c, 3), vec![0, 3, 4, 1, 5, 2]);
    assert_eq!(alternate(&[0, 1, 2, 3, 4]), vec![0, 4, 1, 3, 2]);
}

fn orders(jobs: &[Job], time: &[u64], n: usize) -> Vec<Vec<usize>> {
    let w = |f: fn(&Job) -> u64| jobs.iter().map(f).collect::<Vec<u64>>();
    let mut besu: Vec<usize> = (0..jobs.len()).collect();
    besu.sort_by_key(|&i| jobs[i].gl <= 4_000_000);
    // Fisher–Yates with a fixed xorshift seed, so every run shuffles the same way.
    let mut shuffled: Vec<usize> = (0..jobs.len()).collect();
    let mut x = 0x9E37_79B9_7F4A_7C15u64;
    for i in (1..shuffled.len()).rev() {
        x ^= x << 13; x ^= x >> 7; x ^= x << 17;
        shuffled.swap(i, (x % (i as u64 + 1)) as usize);
    }
    let gl = sorted_desc(&w(|j| j.gl));
    let callee: Vec<&str> = jobs.iter().map(|j| j.label.split(':').next().unwrap()).collect();
    let gl_apart = apart(&gl, &callee, n);
    let gl_alt = alternate(&gl);
    vec![
        (0..jobs.len()).collect(),
        shuffled,
        besu,
        gl,
        gl_apart,
        gl_alt,
        sorted_desc(&w(|j| j.be)),
        sorted_desc(&w(|j| j.pred)),
        sorted_desc(&w(|j| j.gu)),
        sorted_desc(time),
        sorted_desc(&w(|j| j.pre)),
        sorted_desc(&w(|j| j.ams)),
    ]
}

#[derive(Default, Clone)]
struct Acc {
    real: u128,  // Σ median wall time, ns
    bound: u128, // Σ max(Σt/N, max t) on measured single-tx times, ns
    model: f64,  // Σ (list schedule on measured times) / bound
    gas_model: f64, // Σ (list schedule on gas) / bound
    m: f64,      // Σ (T − A) / (T − L) per block (bhartnett, ethresear.ch/t/23418/4)
    busy: [u128; 2], // Σ mean time spent executing small txs / the rest, ns
}

fn main() {
    let mut threads = vec![2, 4, 6, 8, 12];
    let (mut merge, mut reps, mut private, mut reuse, mut batch, mut detail) = (1usize, 5usize, false, false, 1usize, false);
    let mut paths = vec![];
    let mut args = std::env::args().skip(1);
    while let Some(a) = args.next() {
        let mut val = || args.next().expect("value");
        match a.as_str() {
            "--threads" => threads = val().split(',').map(|x| x.parse().unwrap()).collect(),
            "--merge" => merge = val().parse().unwrap(),
            "--reps" => reps = val().parse().unwrap(),
            "--private-code" => private = true,
            "--reuse-evm" => reuse = true,
            "--batch" => batch = val().parse::<usize>().unwrap().max(1),
            "--detail" => detail = true,
            "--qos" => QOS.store(match val().as_str() { "background" => 0x09, "utility" => 0x11, "default" => 0x15, q => panic!("--qos {q}?") }, Relaxed),
            _ => paths.push(a),
        }
    }
    let [exec_path, sim_path] = &paths[..] else {
        eprintln!("usage: wallclock <exec-END.jsonl> <END.jsonl> [--threads 2,4,6,8,12] [--merge K] [--reps 5] [--private-code] [--reuse-evm] [--batch K] [--detail] [--qos background]");
        std::process::exit(2);
    };

    // Contract code table (written next to the exec file by fetch_exec.py).
    let code_path = std::path::Path::new(exec_path).with_file_name("code.jsonl");
    let mut codes = HashMap::new();
    for l in BufReader::new(std::fs::File::open(code_path).unwrap()).lines() {
        let v: Value = serde_json::from_str(&l.unwrap()).unwrap();
        let c = Bytecode::new_raw(bytes(&v["code"]));
        codes.insert(v["id"].as_str().unwrap().to_string(), (c.hash_slow(), c));
    }

    // Weights known before execution, from the simulator's dataset of the same window.
    let mut weights: HashMap<u64, Vec<(u64, u64, u64)>> = HashMap::new(); // n -> (gl, be, GARET pred)
    let mut predictor = Predictor::default();
    for l in BufReader::new(std::fs::File::open(sim_path).unwrap()).lines() {
        let b: SimBlock = serde_json::from_str(&l.unwrap()).unwrap();
        if b.traced {
            weights.insert(b.n, b.txs.iter().map(|t| (t.gl, t.be, predictor.predict(t))).collect());
        }
        b.txs.iter().for_each(|t| predictor.observe(t));
    }

    set_qos(); // the single-thread baseline runs here
    let mut cfg = CfgEnv::new_with_spec(SpecId::OSAKA);
    cfg.chain_id = 1;

    let mut hash_map = HashMap::new();
    let mut blob_fraction = 0u64;
    let (mut cur, mut cur_blocks): (Vec<Job>, usize) = (vec![], 0);
    let (mut n_tx, mut gas_ok, mut status_ok) = (0usize, 0usize, 0usize);
    let mut seq_time = vec![]; // per evaluated (merged) block: (Σ gas, Σ per-tx ns)
    let mut acc: Vec<Vec<Acc>> = vec![vec![Acc::default(); ORDERS.len()]; threads.len()];
    let mut seq_real = 0u128;
    let mut alone = [0u128; 2]; // Σ single-tx times: small txs, the rest
    let mut seq_busy = [0u128; 2]; // the same, executed as whole blocks on one thread
    let mut proxy_err = (0f64, 0usize); // Σ_block Σ|t − g·T/G| / T
    let mut cold = [[0u128; 2]; 2]; // [small, rest]: [Σ first execution ns, Σ median ns]
    let mut det: Vec<[Detail; 2]> = threads.iter().map(|&n| std::array::from_fn(|_| Detail { conc: vec![[0; 2]; n + 1], ..Default::default() })).collect();
    let mut by_label: HashMap<String, (f64, u64, u64)> = HashMap::new(); // label -> (Σ excess time share, Σ ns, Σ gas)
    let mut blocks_done = 0;
    // Σ gas used, Σ refund, txs with a refund, Σ extra EIP-8037 state gas, txs with any, txs (all loaded)
    let mut gap = [0u64; 6];

    let mut flush = |jobs: Vec<Job>| {
        // 1. each tx alone: correctness and its own time (median of reps)
        let mut time = Vec::with_capacity(jobs.len());
        let mut ev = reuse.then(|| new_evm(&jobs[0], &cfg));
        let mut first = Vec::with_capacity(jobs.len());
        for j in &jobs {
            let t0 = Instant::now();
            let (g, ok) = exec(&mut ev, j, &cfg);
            first.push(t0.elapsed().as_nanos());
            n_tx += 1;
            gas_ok += (g == j.gu) as usize;
            if g != j.gu {
                eprintln!("gas mismatch {}: receipt {} revm {}", j.label, j.gu, g);
            }
            status_ok += (ok == j.ok) as usize;
            time.push(median((0..reps).map(|_| {
                let t0 = Instant::now();
                std::hint::black_box(exec(&mut ev, j, &cfg));
                t0.elapsed().as_nanos()
            }).collect()) as u64);
        }
        let total_t: u64 = time.iter().sum();
        let total_g: u64 = jobs.iter().map(|j| j.gu).sum();
        seq_time.push((total_g, total_t));
        let mut err = 0.0;
        for (j, &t) in jobs.iter().zip(&time) {
            let expect = j.gu as f64 * total_t as f64 / total_g as f64;
            err += (t as f64 - expect).abs();
            let e = by_label.entry(j.label.clone()).or_default();
            e.0 += (t as f64 - expect) / total_t as f64;
            e.1 += t;
            e.2 += j.gu;
        }
        proxy_err.0 += err / total_t as f64;
        proxy_err.1 += 1;
        for ((j, &t), &f) in jobs.iter().zip(&time).zip(&first) {
            alone[(j.gu > SMALL) as usize] += t as u128;
            cold[(j.gu > SMALL) as usize][0] += f;
            cold[(j.gu > SMALL) as usize][1] += t as u128;
        }
        let mean_busy = |runs: &[[u128; 3]], c: usize| runs.iter().map(|r| r[c + 1]).sum::<u128>() / runs.len() as u128;

        // 2. whole block: sequential, then each order on N threads, runs interleaved
        let block_order: Vec<usize> = (0..jobs.len()).collect();
        let seq_runs: Vec<&[usize]> = (0..reps).map(|_| &block_order[..]).collect();
        let s = time_runs(&jobs, &seq_runs, 1, &cfg, reuse, 1);
        let seq = median(s.iter().map(|r| r[0]).collect());
        seq_real += seq;
        for c in 0..2 {
            seq_busy[c] += mean_busy(&s, c);
        }
        let longest = *time.iter().max().unwrap();
        let gas: Vec<u64> = jobs.iter().map(|j| j.gu).collect();
        for (ti, &n) in threads.iter().enumerate() {
            let ords = orders(&jobs, &time, n);
            let runs: Vec<&[usize]> = (0..reps).flat_map(|_| ords.iter().map(|o| &o[..])).collect();
            let t = time_runs(&jobs, &runs, n, &cfg, reuse, batch);
            let bound_t = (total_t / n as u64).max(longest);
            let bound_g = (total_g / n as u64).max(*gas.iter().max().unwrap());
            for (oi, o) in ords.iter().enumerate() {
                let a = &mut acc[ti][oi];
                let mine: Vec<[u128; 3]> = (0..reps).map(|r| t[r * ords.len() + oi]).collect();
                let real = median(mine.iter().map(|r| r[0]).collect());
                for c in 0..2 {
                    a.busy[c] += mean_busy(&mine, c);
                }
                a.real += real;
                a.m += (seq as f64 - real as f64) / (seq as f64 - longest as f64);
                a.bound += bound_t as u128;
                a.model += list_schedule(o, &time, n) as f64 / bound_t as f64;
                a.gas_model += list_schedule(o, &gas, n) as f64 / bound_g as f64;
            }
        }
        if detail {
            for (ti, &n) in threads.iter().enumerate() {
                let ords = orders(&jobs, &time, n);
                for _ in 0..reps {
                    for (d, oi) in det[ti].iter_mut().zip([0usize, 3]) {
                        let (wall, recs) = trace(&jobs, &ords[oi], n, &cfg, reuse);
                        let mut per = vec![[0u128; 2]; n];
                        for &(t, k, st, dur, c) in &recs {
                            if jobs[k].gu > SMALL {
                                continue;
                            }
                            let a = time[k] as u128;
                            let tenth = ((st as u128 * 10 / wall.max(1)) as usize).min(9);
                            for v in [&mut per[t], &mut d.conc[c.min(n)], &mut d.decile[tenth]] {
                                v[0] += dur as u128;
                                v[1] += a;
                            }
                            d.small_share[tenth] += dur as u128;
                        }
                        let mut r: Vec<f64> = per.iter().filter(|p| p[1] > 0).map(|p| p[0] as f64 / p[1] as f64).collect();
                        r.sort_by(|a, b| a.partial_cmp(b).unwrap());
                        if r.len() == n {
                            if d.threads.is_empty() {
                                d.threads = vec![0.0; n];
                            }
                            d.threads.iter_mut().zip(&r).for_each(|(s, x)| *s += x);
                            d.runs += 1;
                        }
                    }
                }
            }
        }
        blocks_done += 1;
        eprintln!("evaluated {blocks_done} ({} txs)", jobs.len());
    };

    for l in BufReader::new(std::fs::File::open(exec_path).unwrap()).lines() {
        let b: Value = serde_json::from_str(&l.unwrap()).unwrap();
        let n = b["n"].as_u64().unwrap();
        hash_map.insert(n, B256::from_str(b["hash"].as_str().unwrap()).unwrap());
        let Some(txs) = b["txs"].as_array() else { continue };
        let hashes = Hashes(Arc::new(hash_map.clone()));
        let excess = u64v(&b["excessBlobGas"]);
        // Blob gas price: from a blob tx's receipt when the block has one; otherwise from the
        // update fraction recovered from an earlier block.
        // ponytail: one global fraction; a blob-parameter fork inside the window would break this.
        let price = txs.iter().find_map(|t| t["blobGasPrice"].as_str()).map(|p| u(&Value::String(p.into())).to::<u128>());
        if let (Some(p), 0) = (price, blob_fraction) {
            // the price falls as the fraction grows: smallest fraction giving price ≤ p
            let (mut lo, mut hi) = (1u64, 1u64 << 40);
            while lo < hi {
                let mid = (lo + hi) / 2;
                if calc_blob_gasprice(excess, mid) > p { lo = mid + 1 } else { hi = mid }
            }
            blob_fraction = lo;
        }
        let blob_gasprice = price.unwrap_or_else(|| calc_blob_gasprice(excess, blob_fraction.max(1)));
        let block = Arc::new(BlockEnv {
            number: U256::from(n),
            beneficiary: addr(&b["miner"]),
            timestamp: u(&b["timestamp"]),
            gas_limit: u64v(&b["gasLimit"]),
            basefee: u64v(&b["baseFeePerGas"]),
            difficulty: U256::ZERO,
            prevrandao: Some(B256::from_str(b["mixHash"].as_str().unwrap()).unwrap()),
            blob_excess_gas_and_price: Some(BlobExcessGasAndPrice { excess_blob_gas: excess, blob_gasprice }),
            ..Default::default()
        });
        let w = &weights[&n];
        assert_eq!(w.len(), txs.len(), "block {n}: datasets disagree");
        for (t, &(gl, be, pred)) in txs.iter().zip(w) {
            let tx = tx_env(t);
            assert_eq!(tx.gas_limit, gl, "block {n}: datasets disagree");
            let sel = tx.data.get(..4).map_or("-".into(), |s| s.iter().map(|b| format!("{b:02x}")).collect::<String>());
            let label = match tx.kind {
                TxKind::Call(a) => format!("{a}:{sel}"),
                TxKind::Create => "create".into(),
            };
            let mut job = Job {
                db: pre_state(&t["pre"], &codes, &hashes, private),
                block: block.clone(),
                tx,
                gl,
                gu: t["gu"].as_u64().unwrap(),
                ok: t["status"].as_str() == Some("0x1"),
                be,
                pred,
                pre: 0,
                ams: 0,
                label,
            };
            let (pre, ams, extra) = amsterdam_gas(&job, &cfg);
            (job.pre, job.ams) = (pre, ams);
            let refund = pre.saturating_sub(job.gu);
            for (k, v) in [(0, job.gu), (1, refund), (2, (refund > 0) as u64), (3, extra), (4, (extra > 0) as u64), (5, 1)] {
                gap[k] += v;
            }
            cur.push(job);
        }
        cur_blocks += 1;
        if cur_blocks == merge {
            flush(std::mem::take(&mut cur));
            cur_blocks = 0;
        }
    }
    drop(flush); // an incomplete last group is skipped

    // ---------------------------------------------------------------- report
    let (g, t): (u64, u64) = seq_time.iter().fold((0, 0), |a, b| (a.0 + b.0, a.1 + b.1));
    let k = seq_time.len() as f64;
    println!("## Wall-clock check (revm, in memory, {} threads available)\n", std::thread::available_parallelism().unwrap());
    println!("- input: {exec_path}; evaluated blocks: {} ({merge} mainnet block(s) merged into each), {n_tx} txs; contract code {}",
        seq_time.len(), if private { "copied for every tx (--private-code)" } else { "shared between txs, as revm and clients cache it" });
    println!("- EVM: {}", if reuse { "one per thread, reused for every tx (--reuse-evm)" } else { "built for every tx" });
    println!("- txs claimed from the shared counter: {batch} at a time");
    println!("- thread QoS: {}", match QOS.load(Relaxed) { 0 => "unchanged", 0x09 => "background (efficiency cores)", 0x11 => "utility", _ => "default" });
    println!("- re-execution matches the receipt: gas used {:.2}% of txs, success flag {:.2}%",
        100.0 * gas_ok as f64 / n_tx as f64, 100.0 * status_ok as f64 / n_tx as f64);
    println!("- one thread, each tx alone (median of {reps}): {:.0} Mgas/s; whole block in order: {:.0} Mgas/s",
        g as f64 / t as f64 * 1e3, g as f64 / seq_real as f64 * 1e3);
    println!("- refunds: {:.1}% of txs, Σ refund {:.2}% of Σ gas used; EIP-8037 model: {:.1}% of txs create state, extra state gas {:.1}% of Σ gas used",
        100.0 * gap[2] as f64 / gap[5] as f64, 100.0 * gap[1] as f64 / gap[0] as f64, 100.0 * gap[4] as f64 / gap[5] as f64, 100.0 * gap[3] as f64 / gap[0] as f64);
    println!("- gas as a time proxy, Σ|time − gas·T/G| / T per block: {:.1}%", 100.0 * proxy_err.0 / proxy_err.1 as f64);
    let ratio = |busy: [u128; 2], c: usize| busy[c] as f64 / alone[c] as f64;
    println!("- small txs (gasUsed ≤ {SMALL}): {:.0}% of the single-tx time; whole blocks on one thread take {:.2}× (small) and {:.2}× (rest) their single-tx time",
        100.0 * alone[0] as f64 / (alone[0] + alone[1]) as f64, ratio(seq_busy, 0), ratio(seq_busy, 1));
    let mut worst: Vec<_> = by_label.into_iter().filter(|(_, v)| v.0 > 0.0).collect();
    worst.sort_by(|a, b| b.1 .0.partial_cmp(&a.1 .0).unwrap());
    println!("- slower than their gas says (callee:selector, Σ excess share of block time, ns/gas vs window):");
    for (l, (e, ns, gas)) in worst.iter().take(5) {
        println!("  - `{l}`: {:.2} blocks' worth, {:.1}× the average ns/gas", e, (*ns as f64 / *gas as f64) / (t as f64 / g as f64));
    }
    println!("- first execution of each tx vs the median of the next {reps} (cold vs warm caches): small {:.2}×, rest {:.2}×",
        cold[0][0] as f64 / cold[0][1] as f64, cold[1][0] as f64 / cold[1][1] as f64);
    for (ti, &n) in threads.iter().enumerate() {
        println!("\n### {n} threads\n");
        println!("Lower bound from the measured single-tx times: {:.2}x over one thread. \
            M = (T − A) / (T − L) per block, averaged: T one thread, A this run, L the longest tx alone. \
            Exec time: time spent executing txs, summed over threads, over their single-tx time. \
            Idle: share of thread time not executing a tx (queue, barrier, and the uneven finish).\n",
            t as f64 / acc[ti][0].bound as f64);
        println!("| order | Mgas/s | speedup vs 1 thread | vs block order | M | exec time: small txs | exec time: rest | idle | model on measured times: makespan/bound | model on gas: makespan/bound |");
        println!("|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|");
        let base = acc[ti][0].real as f64;
        for (oi, name) in ORDERS.iter().enumerate() {
            let a = &acc[ti][oi];
            let idle = 1.0 - (a.busy[0] + a.busy[1]) as f64 / (n as f64 * a.real as f64);
            println!("| {name} | {:.0} | {:.2}x | {:+.1}% | {:.3} | {:.2}× | {:.2}× | {:.1}% | {:.3} | {:.3} |",
                g as f64 / a.real as f64 * 1e3, seq_real as f64 / a.real as f64, 100.0 * (base / a.real as f64 - 1.0),
                a.m / k, ratio(a.busy, 0), ratio(a.busy, 1), 100.0 * idle, a.model / k, a.gas_model / k);
        }
    }
    if detail {
        let r = |v: [u128; 2]| if v[1] == 0 { "–".to_string() } else { format!("{:.2}×", v[0] as f64 / v[1] as f64) };
        println!("\n## Small-tx slowdown in detail (--detail; block order vs gasLimit desc)\n");
        println!("Slowdown: Σ time a small tx took in the run over Σ its single-tx time.\n");
        for (ti, &n) in threads.iter().enumerate() {
            let [b, d] = &det[ti];
            let row = |x: &Detail| x.threads.iter().map(|s| format!("{:.2}", s / x.runs.max(1) as f64)).collect::<Vec<_>>().join(" ");
            println!("### {n} threads\n");
            println!("- per thread, slowest last (mean over {} runs): block order {}; gasLimit desc {}", b.runs, row(b), row(d));
            println!("\n| small txs in flight | block order | gasLimit desc | share of desc small-tx time |\n|---:|---:|---:|---:|");
            let tot: u128 = d.conc.iter().map(|v| v[0]).sum();
            for c in 1..=n {
                println!("| {c} | {} | {} | {:.0}% |", r(b.conc[c]), r(d.conc[c]), 100.0 * d.conc[c][0] as f64 / tot.max(1) as f64);
            }
            println!("\n| start, tenth of the run | block order | gasLimit desc | share of desc small-tx time |\n|---:|---:|---:|---:|");
            let tot: u128 = d.small_share.iter().sum();
            for t in 0..10 {
                println!("| {} | {} | {} | {:.0}% |", t + 1, r(b.decile[t]), r(d.decile[t]), 100.0 * d.small_share[t] as f64 / tot.max(1) as f64);
            }
            println!();
        }
    }
}
