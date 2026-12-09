//! Pieces shared by the simulator (`src/main.rs`) and the wall-clock harness (`src/bin/wallclock.rs`).

use serde::Deserialize;
use std::cmp::Reverse;
use std::collections::{BinaryHeap, HashMap, VecDeque};

/// GARET's history window (`N_col`, paper §4.2 uses 5 in its worked example).
pub const N_COL: usize = 5;
/// EIP-7825 per-transaction gas cap.
pub const TX_GAS_CAP: u64 = 1 << 24;

#[derive(Deserialize, Clone)]
pub struct Tx {
    pub gl: u64,        // gas limit (known before execution)
    pub gu: u64,        // gas used (known only after execution)
    pub k: Option<u64>, // predictor key: hash of (callee, selector); None = contract creation
    #[serde(default)]
    pub r: Vec<u64>, // state keys read
    #[serde(default)]
    pub ra: Vec<u64>, // extra reads under the strict account model
    #[serde(default)]
    pub w: Vec<u64>, // state keys written
    #[serde(default)]
    pub be: u64, // gas used backed out of the sender's balance change
}

#[derive(Deserialize)]
pub struct Block {
    #[serde(default)]
    pub n: u64,
    pub traced: bool,
    pub txs: Vec<Tx>,
}

// ---------------------------------------------------------------- GARET load prediction

/// GARET eq. (6)-(7): predicted load = Σ_j used_j · W_j with W_j = 2j / (n(n+1)),
/// i.e. a linearly weighted average where the most recent observation weighs most.
/// The "account group" of the paper becomes a (callee, selector) pair.
#[derive(Default)]
pub struct Predictor {
    pub hist: HashMap<u64, VecDeque<u64>>,
    used: u64,
    limit: u64,
}

impl Predictor {
    pub fn predict(&self, tx: &Tx) -> u64 {
        let p = match tx.k.and_then(|k| self.hist.get(&k)) {
            Some(h) => {
                let n = h.len() as u64;
                h.iter().zip(1..).map(|(g, j)| g * j).sum::<u64>() * 2 / (n * (n + 1))
            }
            // Never seen: scale the gas limit by the global used/limit ratio so far.
            None if self.limit > 0 => (tx.gl as u128 * self.used as u128 / self.limit as u128) as u64,
            None => tx.gl,
        };
        p.clamp(1, tx.gl.max(1)) // gas used can never exceed the gas limit
    }

    pub fn observe(&mut self, tx: &Tx) {
        self.used += tx.gu;
        self.limit += tx.gl;
        if let Some(k) = tx.k {
            let h = self.hist.entry(k).or_default();
            if h.len() == N_COL {
                h.pop_front();
            }
            h.push_back(tx.gu);
        }
    }
}

// ---------------------------------------------------------------- scheduling primitives

/// Dynamic shared queue: jobs are taken in `order`, each by the first core to become free.
pub fn list_schedule(order: &[usize], cost: &[u64], n: usize) -> u64 {
    let mut free: BinaryHeap<Reverse<u64>> = (0..n).map(|_| Reverse(0)).collect();
    let mut makespan = 0;
    for &i in order {
        let Reverse(t) = free.pop().unwrap();
        makespan = makespan.max(t + cost[i]);
        free.push(Reverse(t + cost[i]));
    }
    makespan
}

/// Indices sorted by weight, heaviest first (ties keep block order).
pub fn sorted_desc(weight: &[u64]) -> Vec<usize> {
    let mut order: Vec<usize> = (0..weight.len()).collect();
    order.sort_by_key(|&i| Reverse(weight[i]));
    order
}
