//! Trace-driven simulator for scheduling transactions of one block onto N cores.
//!
//! Time model: executing a transaction takes `gas_used` time units on one core
//! ("gas ≈ time"; see README for why that is only a first approximation).
//!
//! Two settings are simulated on the same mainnet blocks:
//!   V — validator holding an EIP-7928 block access list: transactions are independent,
//!       so the only question is how to spread unequal jobs over cores.
//!   B — no access list (block builder, pre-Amsterdam blocks): a transaction must wait
//!       for the earlier transactions whose writes it reads.

use garet_pevm::{list_schedule, sorted_desc, Block, Predictor, Tx, TX_GAS_CAP};
use std::cmp::Reverse;
use std::collections::{BinaryHeap, HashMap};
use std::time::Instant;


/// Hedge against one misleading weight: take the next unseen job from each order in turn,
/// so a job ranked r-th by any one of k orders is among the first k·r taken.
fn interleave(orders: &[Vec<usize>]) -> Vec<usize> {
    let m = orders[0].len();
    let mut seen = vec![false; m];
    let mut out = Vec::with_capacity(m);
    for pos in 0..m {
        for o in orders {
            if !std::mem::replace(&mut seen[o[pos]], true) {
                out.push(o[pos]);
            }
        }
    }
    out
}

/// GARET Algorithm 1 (account relocation; the same rule as LPT): take the heaviest
/// predicted item, put it in the bin with the least predicted load. Returns bin per item.
fn garet_assign(weight: &[u64], n: usize) -> Vec<usize> {
    let mut load: BinaryHeap<Reverse<(u64, usize)>> = (0..n).map(|c| Reverse((0, c))).collect();
    let mut bin = vec![0; weight.len()];
    for i in sorted_desc(weight) {
        let Reverse((l, c)) = load.pop().unwrap();
        bin[i] = c;
        load.push(Reverse((l + weight[i], c)));
    }
    bin
}

fn max_load(core: &[usize], cost: &[u64], n: usize) -> u64 {
    let mut load = vec![0u64; n];
    for (i, &c) in core.iter().enumerate() {
        load[c] += cost[i];
    }
    load.into_iter().max().unwrap_or(0)
}

// ---------------------------------------------------------------- conflicts (setting B)

/// deps[j] = earlier transactions whose writes tx j reads or overwrites.
/// Only the last writer of each key is kept; earlier writers are implied transitively.
fn dependencies(txs: &[Tx], strict: bool) -> Vec<Vec<usize>> {
    let mut last: HashMap<u64, usize> = HashMap::new();
    let mut deps = Vec::with_capacity(txs.len());
    for (j, tx) in txs.iter().enumerate() {
        let extra: &[u64] = if strict { &tx.ra } else { &[] };
        let mut d: Vec<usize> =
            tx.r.iter().chain(&tx.w).chain(extra).filter_map(|k| last.get(k).copied()).collect();
        d.sort_unstable();
        d.dedup();
        deps.push(d);
        for &k in &tx.w {
            last.insert(k, j);
        }
    }
    deps
}

/// Connected components of the conflict graph: component id (a tx index) per tx.
fn components(deps: &[Vec<usize>]) -> Vec<usize> {
    fn find(p: &mut [usize], mut x: usize) -> usize {
        while p[x] != x {
            p[x] = p[p[x]];
            x = p[x];
        }
        x
    }
    let mut p: Vec<usize> = (0..deps.len()).collect();
    for (j, d) in deps.iter().enumerate() {
        for &i in d {
            let (a, b) = (find(&mut p, i), find(&mut p, j));
            p[b] = a;
        }
    }
    (0..deps.len()).map(|j| find(&mut p, j)).collect()
}

/// Heaviest dependency chain, in gas.
fn critical_path(deps: &[Vec<usize>], cost: &[u64]) -> u64 {
    let mut cp = vec![0u64; cost.len()];
    for j in 0..cost.len() {
        cp[j] = cost[j] + deps[j].iter().map(|&d| cp[d]).max().unwrap_or(0);
    }
    cp.into_iter().max().unwrap_or(0)
}

/// Place whole components with GARET Algorithm 1, each weighing the sum of its members.
fn assign_components(comp: &[usize], weight: &[u64], n: usize) -> Vec<usize> {
    let mut cw = vec![0u64; comp.len()];
    for (j, &c) in comp.iter().enumerate() {
        cw[c] += weight[j];
    }
    let bin = garet_assign(&cw, n);
    comp.iter().map(|&c| bin[c]).collect()
}

/// GARET with the per-bin capacity of eq. (4) and a conflict cost. Components that fit
/// under the capacity are placed whole (no cross-core dependency). A component that
/// exceeds it — the case that sinks pure component placement — is split tx by tx: each
/// tx goes next to its heaviest dependencies while that core has room, else to the
/// least loaded core (which creates a cross-core dependency, the analogue of a
/// cross-shard transaction).
fn garet_split(comp: &[usize], deps: &[Vec<usize>], pred: &[u64], n: usize) -> Vec<usize> {
    let m = pred.len();
    let cap = (pred.iter().sum::<u64>() / n as u64).max(pred.iter().copied().max().unwrap_or(0));
    let mut cw = vec![0u64; m];
    let mut members = vec![Vec::new(); m];
    for j in 0..m {
        cw[comp[j]] += pred[j];
        members[comp[j]].push(j);
    }
    let mut load = vec![0u64; n];
    let mut core = vec![0usize; m];
    let least = |load: &[u64]| (0..n).min_by_key(|&c| load[c]).unwrap();
    for c in sorted_desc(&cw) {
        if members[c].is_empty() {
            continue;
        }
        if cw[c] <= cap {
            let b = least(&load);
            load[b] += cw[c];
            members[c].iter().for_each(|&j| core[j] = b);
            continue;
        }
        for &j in &members[c] {
            let mut affinity = vec![0u64; n];
            deps[j].iter().for_each(|&d| affinity[core[d]] += pred[d]);
            let near = (0..n).max_by_key(|&b| affinity[b]).filter(|&b| affinity[b] > 0);
            let b = match near {
                Some(b) if load[b] + pred[j] <= cap => b,
                _ => least(&load),
            };
            core[j] = b;
            load[b] += pred[j];
        }
    }
    core
}

struct Run {
    makespan: u64,
    cross: u64, // txs with a dependency on another core
    wait: u64,  // core time spent idle waiting for another core
}

/// Execute a static plan: every core runs its txs in block order, and a tx cannot
/// start before the dependencies it has on other cores have finished.
fn run_static(core: &[usize], deps: &[Vec<usize>], cost: &[u64], n: usize) -> Run {
    let mut free = vec![0u64; n];
    let mut fin = vec![0u64; cost.len()];
    let mut run = Run { makespan: 0, cross: 0, wait: 0 };
    for j in 0..cost.len() {
        let c = core[j];
        let ready = deps[j].iter().map(|&d| fin[d]).max().unwrap_or(0);
        run.cross += deps[j].iter().any(|&d| core[d] != c) as u64;
        run.wait += ready.saturating_sub(free[c]);
        fin[j] = ready.max(free[c]) + cost[j];
        free[c] = fin[j];
        run.makespan = run.makespan.max(fin[j]);
    }
    run
}

/// Longest path from each tx to the end of its dependency chain, in units of `weight`
/// (the "bottom level" used by critical-path list scheduling).
fn bottom_level(deps: &[Vec<usize>], weight: &[u64]) -> Vec<u64> {
    let mut bl = vec![0u64; weight.len()];
    for j in (0..weight.len()).rev() {
        bl[j] += weight[j];
        for &p in &deps[j] {
            bl[p] = bl[p].max(bl[j]);
        }
    }
    bl
}

/// Setting B with an ideal dynamic engine that knows the dependencies: whenever a core
/// is free it takes the ready tx with the highest priority (ties: lowest index).
fn run_dag(deps: &[Vec<usize>], cost: &[u64], n: usize, prio: &[u64]) -> u64 {
    let m = cost.len();
    let mut children = vec![Vec::new(); m];
    let mut missing: Vec<usize> = deps.iter().map(Vec::len).collect();
    for (j, d) in deps.iter().enumerate() {
        d.iter().for_each(|&p| children[p].push(j));
    }
    let mut ready: BinaryHeap<(u64, Reverse<usize>)> =
        (0..m).filter(|&j| missing[j] == 0).map(|j| (prio[j], Reverse(j))).collect();
    let mut running: BinaryHeap<Reverse<(u64, usize)>> = BinaryHeap::new();
    let mut now = 0;
    loop {
        while running.len() < n {
            let Some((_, Reverse(j))) = ready.pop() else { break };
            running.push(Reverse((now + cost[j], j)));
        }
        let Some(Reverse((t, j))) = running.pop() else { return now };
        now = t;
        for &c in &children[j] {
            missing[c] -= 1;
            if missing[c] == 0 {
                ready.push((prio[c], Reverse(c)));
            }
        }
    }
}

// ---------------------------------------------------------------- reporting

#[derive(Default)]
struct Row {
    makespan: u64,
    ratios: Vec<f64>, // per block: makespan / lower bound
    cross: u64,
    wait: u64,
    nanos: u128,
}

#[derive(Default)]
struct Table {
    rows: Vec<(&'static str, Row)>,
    gas: u64,
    bound: u64,
    txs: u64,
    blocks: u64,
}

impl Table {
    fn block(&mut self, gas: u64, bound: u64, txs: usize) {
        self.gas += gas;
        self.bound += bound;
        self.txs += txs as u64;
        self.blocks += 1;
    }

    fn add(&mut self, name: &'static str, run: Run, bound: u64, nanos: u128) {
        let i = self.rows.iter().position(|(n, _)| *n == name).unwrap_or_else(|| {
            self.rows.push((name, Row::default()));
            self.rows.len() - 1
        });
        let row = &mut self.rows[i].1;
        row.makespan += run.makespan;
        row.ratios.push(run.makespan as f64 / bound as f64);
        row.cross += run.cross;
        row.wait += run.wait;
        row.nanos += nanos;
    }

    fn print(&self, title: &str, n: usize, conflicts: bool) {
        println!("\n### {title} — {n} cores\n");
        let extra = if conflicts { " cross-core dep txs | dep-wait |" } else { "" };
        println!("| scheduler | speedup | core util | makespan / bound | p95 / bound |{extra} plan µs/block |");
        println!("|---|---:|---:|---:|---:|{}---:|", if conflicts { "---:|---:|" } else { "" });
        for (name, r) in &self.rows {
            let speedup = self.gas as f64 / r.makespan as f64;
            let mut ratios = r.ratios.clone();
            ratios.sort_by(f64::total_cmp);
            let p95 = ratios[(ratios.len() * 95).div_ceil(100) - 1];
            let extra = if conflicts {
                format!(
                    " {:.1}% | {:.1}% |",
                    100.0 * r.cross as f64 / self.txs as f64,
                    100.0 * r.wait as f64 / (n as f64 * r.makespan as f64)
                )
            } else {
                String::new()
            };
            println!(
                "| {name} | {speedup:.2}x | {:.0}% | {:.3} | {p95:.3} |{extra} {:.1} |",
                100.0 * speedup / n as f64,
                r.makespan as f64 / self.bound as f64,
                r.nanos as f64 / self.blocks as f64 / 1e3,
            );
        }
        println!("| *lower bound* | {:.2}x | | 1.000 | | |", self.gas as f64 / self.bound as f64);
    }
}

fn timed<T>(f: impl FnOnce() -> T) -> (T, u128) {
    let t = Instant::now();
    let v = f();
    (v, t.elapsed().as_nanos())
}

fn plain(makespan: u64) -> Run {
    Run { makespan, cross: 0, wait: 0 }
}

// ---------------------------------------------------------------- experiment

struct Config {
    cores: Vec<usize>,
    merge: usize,
    strict: bool,
    adversarial: Option<String>,
}

#[derive(Default)]
struct Stats {
    blocks: u64,
    txs: u64,
    gas: u64,
    max_tx_share: f64,
    seen: u64,                // txs whose predictor key had history
    err: [u64; 4],            // Σ|estimate − gas used| for gasLimit, balance diff, GARET, write count
    dependent: u64,           // txs with at least one dependency
    largest_component: f64,   // Σ per-block gas share of the largest component
    critical_path: f64,       // Σ per-block gas share of the heaviest dependency chain
}

struct Report {
    v: Vec<Table>,
    b: Vec<Table>,
    stats: Stats,
}

fn evaluate(txs: &[Tx], predictor: &Predictor, cfg: &Config, rep: &mut Report) {
    let m = txs.len();
    if m == 0 {
        return;
    }
    let mut order_v: Vec<usize> = (0..m).collect(); // block order as seen in setting V
    let cost: Vec<u64> = txs.iter().map(|t| t.gu).collect();
    let mut gl: Vec<u64> = txs.iter().map(|t| t.gl).collect();
    let mut be: Vec<u64> = txs.iter().map(|t| t.be).collect();
    let nw: Vec<u64> = txs.iter().map(|t| t.w.len() as u64).collect();
    let mut pred: Vec<u64> = txs.iter().map(|t| predictor.predict(t)).collect();
    let total: u64 = cost.iter().sum();
    let gmax = *cost.iter().max().unwrap();

    let s = &mut rep.stats;
    s.blocks += 1;
    s.txs += m as u64;
    s.gas += total;
    s.max_tx_share += gmax as f64 / total as f64;
    s.seen += txs.iter().filter(|t| t.k.is_some_and(|k| predictor.hist.contains_key(&k))).count() as u64;
    // Write counts are not in gas units: rescale so they sum to the block's gas.
    let nw_scale = total as f64 / nw.iter().sum::<u64>().max(1) as f64;
    for i in 0..m {
        let est = [gl[i], be[i], pred[i], (nw[i] as f64 * nw_scale) as u64];
        for (e, x) in s.err.iter_mut().zip(est) {
            *e += x.abs_diff(cost[i]);
        }
    }

    // Adversarial blocks (setting V only). The builder also picks the order, so in every
    // variant the heaviest transactions come last: ties in any weight resolve against us.
    if let Some(a) = cfg.adversarial.as_deref() {
        order_v.sort_by_key(|&i| cost[i]); // by itself: the worst case for block-order queues
        let (limits, history, balance) = match a {
            "tail" => (false, false, false),
            "limits" => (true, false, false),
            "history" => (false, true, false),
            "balance" => (false, false, true),
            "all" => (true, true, true),
            _ => panic!("unknown --adversarial {a} (tail | limits | history | balance | all)"),
        };
        let heavy = &sorted_desc(&cost)[..m.min(8)];
        if limits {
            // Every tx declares the per-tx gas cap: gas-limit weights carry no information.
            for i in 0..m {
                gl[i] = TX_GAS_CAP;
                pred[i] = predictor.predict(&Tx { gl: TX_GAS_CAP, ..txs[i].clone() });
            }
        }
        if history {
            // The heaviest txs call something that has always been cheap.
            heavy.iter().for_each(|&i| pred[i] = 21_000);
        }
        if balance {
            // The heaviest txs pay their sender back, hiding the fee in the balance change.
            heavy.iter().for_each(|&i| be[i] = 21_000);
        }
    }
    let by = |w: &[u64]| -> Vec<usize> {
        let mut o = order_v.clone();
        o.sort_by_key(|&i| Reverse(w[i]));
        o
    };

    for (ci, &n) in cfg.cores.iter().enumerate() {
        let bound = total.div_ceil(n as u64).max(gmax);
        let t = &mut rep.v[ci];
        t.block(total, bound, m);
        t.add("sequential", plain(total), bound, 0);
        let mut rr = vec![0; m];
        order_v.iter().enumerate().for_each(|(pos, &i)| rr[i] = pos % n);
        t.add("round-robin by tx count (static)", plain(max_load(&rr, &cost, n)), bound, 0);
        t.add("queue, block order — OLS (Reth, Geth, Besu)", plain(list_schedule(&order_v, &cost, n)), bound, 0);
        let (order, ns) = timed(|| {
            let lead = m.min((2 * n).max(8));
            let mut o = order_v.clone();
            o[lead..].sort_by_key(|&i| Reverse(gl[i]));
            o
        });
        t.add("queue, gasLimit desc after a lead (Nethermind)", plain(list_schedule(&order, &cost, n)), bound, ns);
        // Open Besu PR #11916: gas limit above 4M to the front, block order inside each group.
        let (order, ns) = timed(|| {
            let mut o = order_v.clone();
            o.sort_by_key(|&i| gl[i] <= 4_000_000); // stable: false (heavy) first
            o
        });
        t.add("queue, gasLimit > 4M first (Besu PR #11916)", plain(list_schedule(&order, &cost, n)), bound, ns);
        for (name, w) in [
            ("queue, gasLimit desc (Ethrex)", &gl),
            ("queue, BAL write count desc", &nw),
            ("queue, balance-diff gas desc", &be),
            ("queue, GARET prediction desc", &pred),
            ("queue, oracle gasUsed desc", &cost),
        ] {
            let (order, ns) = timed(|| by(w));
            t.add(name, plain(list_schedule(&order, &cost, n)), bound, ns);
        }
        let (order, ns) = timed(|| interleave(&[by(&gl), by(&pred), by(&be)]));
        t.add("queue, hedged: gasLimit / GARET / balance-diff interleaved", plain(list_schedule(&order, &cost, n)), bound, ns);
        for (name, w) in [
            ("static bins by gasLimit", &gl),
            ("static bins by GARET prediction (Algorithm 1)", &pred),
            ("static bins by balance-diff gas", &be),
            ("static bins by oracle gasUsed", &cost),
        ] {
            let (core, ns) = timed(|| garet_assign(w, n));
            t.add(name, plain(max_load(&core, &cost, n)), bound, ns);
        }
    }
    if cfg.adversarial.is_some() {
        return;
    }

    let (deps, graph_ns) = timed(|| dependencies(txs, cfg.strict));
    let (comp, comp_ns) = timed(|| components(&deps));
    let cp = critical_path(&deps, &cost);
    let mut comp_gas = vec![0u64; m];
    comp.iter().zip(&cost).for_each(|(&c, &g)| comp_gas[c] += g);
    let s = &mut rep.stats;
    s.dependent += deps.iter().filter(|d| !d.is_empty()).count() as u64;
    s.largest_component += *comp_gas.iter().max().unwrap() as f64 / total as f64;
    s.critical_path += cp as f64 / total as f64;
    let ones = vec![1u64; m];

    for (ci, &n) in cfg.cores.iter().enumerate() {
        let bound = total.div_ceil(n as u64).max(cp);
        let t = &mut rep.b[ci];
        t.block(total, bound, m);
        t.add("sequential", plain(total), bound, 0);
        let rr: Vec<usize> = (0..m).map(|i| i % n).collect();
        t.add("round-robin by tx count", run_static(&rr, &deps, &cost, n), bound, graph_ns);
        for (name, w) in [
            ("components, balanced by tx count", &ones),
            ("components, balanced by gasLimit", &gl),
            ("components, GARET prediction (Algorithm 1)", &pred),
            ("components, oracle gasUsed", &cost),
        ] {
            let (core, ns) = timed(|| assign_components(&comp, w, n));
            t.add(name, run_static(&core, &deps, &cost, n), bound, graph_ns + comp_ns + ns);
        }
        let (core, ns) = timed(|| garet_split(&comp, &deps, &pred, n));
        t.add("GARET + capacity split (prediction)", run_static(&core, &deps, &cost, n), bound, graph_ns + comp_ns + ns);
        let (core, ns) = timed(|| garet_split(&comp, &deps, &cost, n));
        t.add("GARET + capacity split (oracle gasUsed)", run_static(&core, &deps, &cost, n), bound, graph_ns + comp_ns + ns);
        t.add("dynamic DAG, lowest index first", plain(run_dag(&deps, &cost, n, &vec![0; m])), bound, graph_ns);
        for (name, w) in [
            ("dynamic DAG, longest gasLimit path first", &gl),
            ("dynamic DAG, longest GARET-predicted path first", &pred),
            ("dynamic DAG, longest oracle path first", &cost),
        ] {
            let (prio, ns) = timed(|| bottom_level(&deps, w));
            t.add(name, plain(run_dag(&deps, &cost, n, &prio)), bound, graph_ns + ns);
        }
    }
}

fn main() {
    let mut cfg = Config { cores: vec![4, 8, 16], merge: 1, strict: false, adversarial: None };
    let mut paths = Vec::new();
    let mut args = std::env::args().skip(1);
    while let Some(a) = args.next() {
        let mut value = || args.next().unwrap_or_else(|| panic!("{a} needs a value"));
        match a.as_str() {
            "--cores" => cfg.cores = value().split(',').map(|c| c.parse().expect("--cores 4,8,16")).collect(),
            "--merge" => cfg.merge = value().parse().expect("--merge K"),
            "--adversarial" => cfg.adversarial = Some(value()),
            "--strict" => cfg.strict = true,
            _ => paths.push(a),
        }
    }
    if paths.is_empty() {
        eprintln!("usage: garet-pevm <blocks.jsonl>... [--cores 4,8,16] [--merge K] [--strict] [--adversarial tail|limits|history|balance|all]");
        std::process::exit(2);
    }

    let mut rep = Report {
        v: cfg.cores.iter().map(|_| Table::default()).collect(),
        b: cfg.cores.iter().map(|_| Table::default()).collect(),
        stats: Stats::default(),
    };
    // Each file is its own window of consecutive blocks: the predictor starts empty in each.
    for path in &paths {
        let mut predictor = Predictor::default();
        let mut window: Vec<Tx> = Vec::new();
        let mut merged = 0;
        let data = std::fs::read_to_string(path).unwrap_or_else(|e| panic!("{path}: {e}"));
        for line in data.lines() {
            let block: Block = serde_json::from_str(line).expect("malformed block line");
            if !block.traced {
                block.txs.iter().for_each(|t| predictor.observe(t)); // warm-up history only
                continue;
            }
            window.extend(block.txs);
            merged += 1;
            if merged == cfg.merge {
                // The schedule is made before execution: the predictor only knows earlier blocks.
                evaluate(&window, &predictor, &cfg, &mut rep);
                window.iter().for_each(|t| predictor.observe(t));
                window.clear();
                merged = 0;
            }
        }
    }

    let s = &rep.stats;
    let (blocks, gas) = (s.blocks as f64, s.gas as f64);
    println!("## Dataset\n");
    println!("- input: {}", paths.join(", "));
    println!("- evaluated blocks: {} ({} mainnet block(s) merged into each), {} txs", s.blocks, cfg.merge, s.txs);
    println!("- mean gas per evaluated block: {:.1}M; heaviest tx is on average {:.1}% of its block", gas / blocks / 1e6, 100.0 * s.max_tx_share / blocks);
    println!("- gas estimate error, Σ|estimate − gasUsed| / Σ gasUsed: gasLimit {:.1}%, balance diff {:.1}%, GARET prediction {:.1}%, BAL write count (rescaled) {:.1}%",
        100.0 * s.err[0] as f64 / gas, 100.0 * s.err[1] as f64 / gas, 100.0 * s.err[2] as f64 / gas, 100.0 * s.err[3] as f64 / gas);
    println!("- txs whose (callee, selector) had history: {:.1}%", 100.0 * s.seen as f64 / s.txs as f64);
    if let Some(a) = &cfg.adversarial {
        println!("- adversarial variant: {a}");
    } else {
        println!("- conflict model: {} account reads", if cfg.strict { "strict" } else { "lenient" });
        println!("- txs depending on an earlier tx: {:.1}%; largest conflict component: {:.1}% of block gas; heaviest dependency chain: {:.1}% of block gas",
            100.0 * s.dependent as f64 / s.txs as f64, 100.0 * s.largest_component / blocks, 100.0 * s.critical_path / blocks);
    }
    for (i, &n) in cfg.cores.iter().enumerate() {
        rep.v[i].print("Setting V: validator with a block access list (no conflicts)", n, false);
        if cfg.adversarial.is_none() {
            rep.b[i].print("Setting B: no access list (conflicts serialize)", n, true);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tx(r: &[u64], w: &[u64]) -> Tx {
        Tx { gl: 100, gu: 2, k: None, r: r.to_vec(), ra: vec![], w: w.to_vec(), be: 0 }
    }

    #[test]
    fn predictor_weights_recent_observations_most() {
        let mut p = Predictor::default();
        let t = |gu| Tx { gl: 1_000_000, gu, k: Some(7), r: vec![], ra: vec![], w: vec![], be: 0 };
        p.observe(&t(15));
        assert_eq!(p.predict(&t(0)), 15); // one observation: weight 1
        for gu in [0, 0, 0, 0, 15] {
            p.observe(&t(gu));
        }
        assert_eq!(p.predict(&t(0)), 5); // N_col = 5: weights 1/15 .. 5/15
        assert_eq!(p.predict(&Tx { gl: 3, ..t(0) }), 3); // capped by the gas limit
    }

    #[test]
    fn heavy_job_last_hurts_a_block_order_queue() {
        assert_eq!(list_schedule(&[0, 1, 2, 3], &[3, 1, 1, 1], 2), 3);
        assert_eq!(list_schedule(&[0, 1, 2, 3], &[1, 1, 1, 3], 2), 4);
        assert_eq!(list_schedule(&sorted_desc(&[1, 1, 1, 3]), &[1, 1, 1, 3], 2), 3);
    }

    #[test]
    fn hedged_order_takes_the_head_of_every_order() {
        assert_eq!(interleave(&[vec![0, 1, 2, 3], vec![3, 2, 1, 0]]), vec![0, 3, 1, 2]);
    }

    #[test]
    fn algorithm_1_is_lpt() {
        let w = [5, 4, 3, 3, 3];
        let bins = garet_assign(&w, 2);
        assert_eq!(max_load(&bins, &w, 2), 10); // LPT's textbook 10 (optimum is 9)
    }

    #[test]
    fn dependencies_serialize_across_cores() {
        let txs = [tx(&[], &[1]), tx(&[1], &[]), tx(&[9], &[])];
        let deps = dependencies(&txs, false);
        assert_eq!(deps, vec![vec![], vec![0], vec![]]);
        assert_eq!(components(&deps), vec![0, 0, 2]);
        let cost = [2, 2, 2];
        assert_eq!(critical_path(&deps, &cost), 4);

        let split = run_static(&[0, 1, 0], &deps, &cost, 2); // tx1 waits for tx0 on another core
        assert_eq!((split.makespan, split.cross, split.wait), (4, 1, 2));
        let together = run_static(&assign_components(&components(&deps), &cost, 2), &deps, &cost, 2);
        assert_eq!((together.makespan, together.cross, together.wait), (4, 0, 0));
        assert_eq!(bottom_level(&deps, &cost), vec![4, 2, 2]);
        assert_eq!(run_dag(&deps, &cost, 2, &[0; 3]), 4);
        assert_eq!(run_dag(&deps, &cost, 1, &[0; 3]), 6);
        // Chain 0 -> 1 (cost 1 + 5) and two independent txs of cost 3, on two cores:
        // index order starts tx 1 late; critical-path order starts the chain first.
        let deps = vec![vec![], vec![0], vec![], vec![]];
        let cost = [1, 5, 3, 3];
        assert_eq!(run_dag(&deps, &cost, 2, &[0, 0, 9, 9]), 9);
        assert_eq!(run_dag(&deps, &cost, 2, &bottom_level(&deps, &cost)), 6);
    }

    #[test]
    fn oversized_component_is_split_under_the_capacity() {
        // One chain of four equal txs on two cores: capacity is half the block.
        let txs = [tx(&[], &[1]), tx(&[1], &[1]), tx(&[1], &[1]), tx(&[1], &[1])];
        let deps = dependencies(&txs, false);
        let core = garet_split(&components(&deps), &deps, &[2, 2, 2, 2], 2);
        assert_eq!(core, vec![0, 0, 1, 1]);
    }
}
