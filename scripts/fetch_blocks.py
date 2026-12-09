#!/usr/bin/env python3
"""Collect mainnet blocks into a compact JSONL dataset for the scheduler simulator.

Per block: gas limit / gas used per tx (receipts), and for "traced" blocks the
per-tx read/write key sets from debug_traceBlockByNumber + prestateTracer
(diffMode=false -> everything touched, diffMode=true -> everything changed).

Stdlib only. Resumable: blocks already in the output file are skipped.

  python3 scripts/fetch_blocks.py --history 300 --traced 300 --out data/blocks.jsonl
"""
import argparse, hashlib, json, os, sys, time, urllib.request

TX_GAS_FLOOR = 21_000


def h52(s: str) -> int:
    """52-bit id of a state key (fits a JSON number exactly)."""
    return int.from_bytes(hashlib.blake2b(s.encode(), digest_size=8).digest(), "big") >> 12


def rpc(url, method, params, tries=7):
    body = json.dumps({"jsonrpc": "2.0", "id": 1, "method": method, "params": params}).encode()
    for attempt in range(tries):
        try:
            req = urllib.request.Request(url, body, {"content-type": "application/json", "user-agent": "curl/8"})
            with urllib.request.urlopen(req, timeout=120) as r:
                d = json.loads(r.read())  # truncated responses fail here and are retried
            if "result" in d and d["result"] is not None:
                return d["result"]
            err = d.get("error")
        except Exception as e:  # network error, timeout, truncated JSON
            err = repr(e)
        wait = 2 ** attempt
        print(f"  retry {method} in {wait}s: {str(err)[:120]}", file=sys.stderr)
        time.sleep(wait)
    raise RuntimeError(f"{method} failed after {tries} tries")


def hx(v, default=0):
    return int(v, 16) if isinstance(v, str) else default


def tx_sets(tx, miner, touched, diff):
    """Read/write key ids of one tx from its two prestateTracer results.

    Key model (see README "conflict model"):
      addr:<slot>  storage slot      addr:b / addr:n / addr:c  balance / nonce / code
    The block fee recipient's balance is ignored (every tx pays it a fee).
    """
    frm = tx["from"].lower()
    pre, post = diff.get("pre", {}), diff.get("post", {})
    drop = h52(f"{miner}:b")

    w = set()
    for addr in set(pre) | set(post):
        a = addr.lower()
        p0, p1 = pre.get(addr, {}), post.get(addr)
        if p1 is None:  # account removed
            w.update(h52(f"{a}:{f}") for f in "bnc")
            p1 = {}
        if "balance" in p1:
            w.add(h52(f"{a}:b"))
        if "nonce" in p1:
            w.add(h52(f"{a}:n"))
            # Traces are fetched with disableCode, so infer code writes: a brand-new
            # contract (nonce 0 -> 1, not the sender) or any nonce bump in an EIP-7702 tx.
            if tx.get("type") == "0x4" or (a != frm and hx(p0.get("nonce")) == 0):
                w.add(h52(f"{a}:c"))
        for slot in set(p0.get("storage", {})) | set(p1.get("storage", {})):
            w.add(h52(f"{a}:{slot}"))

    r = {h52(f"{frm}:b"), h52(f"{frm}:n")}  # lenient: only the sender's balance/nonce
    ra = set()  # strict extra: every touched account's balance/nonce
    for addr, acct in touched.items():
        a = addr.lower()
        r.add(h52(f"{a}:c"))
        ra.update((h52(f"{a}:b"), h52(f"{a}:n")))
        for slot in acct.get("storage", {}):
            r.add(h52(f"{a}:{slot}"))
    for s in (w, r, ra):
        s.discard(drop)
    return sorted(r - w), sorted(ra - r - w), sorted(w)


def balance_diff_gas(tx, rc, diff):
    """Gas used as a BAL-holding validator could back it out of the sender's balance change."""
    frm = tx["from"]
    pre = diff.get("pre", {}).get(frm, {})
    post = diff.get("post", {}).get(frm, {})
    price = hx(rc.get("effectiveGasPrice"))
    if "balance" not in pre or price == 0:
        return hx(tx["gas"])
    spent = hx(pre["balance"]) - hx(post.get("balance", pre["balance"])) - hx(tx.get("value"))
    spent -= hx(rc.get("blobGasUsed")) * hx(rc.get("blobGasPrice"))
    est = spent // price
    # Sender also received ETH during the tx (e.g. a swap paying out ETH): the diff says
    # nothing about gas, so fall back to the only safe upper bound.
    return hx(tx["gas"]) if est < TX_GAS_FLOOR else min(hx(tx["gas"]), est)


def fetch_block(url, n, traced, pause):
    tag = hex(n)
    blk = rpc(url, "eth_getBlockByNumber", [tag, True])
    time.sleep(pause)
    rcs = rpc(url, "eth_getBlockReceipts", [tag])
    txs = blk["transactions"]
    assert len(txs) == len(rcs), f"block {n}: {len(txs)} txs vs {len(rcs)} receipts"
    miner = blk["miner"].lower()
    out = []
    if traced:
        cfg = lambda diff: [tag, {"tracer": "prestateTracer", "tracerConfig": {"diffMode": diff, "disableCode": True}}]
        time.sleep(pause)
        t_all = rpc(url, "debug_traceBlockByNumber", cfg(False))
        time.sleep(pause)
        t_diff = rpc(url, "debug_traceBlockByNumber", cfg(True))
        assert len(t_all) == len(t_diff) == len(txs), f"block {n}: trace length mismatch"
    for i, (tx, rc) in enumerate(zip(txs, rcs)):
        to, inp = tx.get("to"), tx.get("input", "0x")
        row = {
            "gl": hx(tx["gas"]),
            "gu": hx(rc["gasUsed"]),
            # predictor key: (callee, 4-byte selector); None for contract creation
            "k": h52(f"{to.lower()}:{inp[:10]}") if to else None,
        }
        if traced:
            touched, diff = t_all[i].get("result") or {}, t_diff[i].get("result") or {}
            row["r"], row["ra"], row["w"] = tx_sets(tx, miner, touched, diff)
            row["be"] = balance_diff_gas(tx, rc, diff)
        out.append(row)
    return {"n": n, "limit": hx(blk["gasLimit"]), "used": hx(blk["gasUsed"]), "traced": traced, "txs": out}


def main():
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("--rpc", default="https://eth.drpc.org")
    ap.add_argument("--end", type=int, help="last block (default: head - 16; ignored when resuming)")
    ap.add_argument("--history", type=int, default=300, help="untraced warm-up blocks for the gas predictor")
    ap.add_argument("--traced", type=int, default=300, help="traced blocks to evaluate on")
    ap.add_argument("--out", default="data/blocks.jsonl")
    ap.add_argument("--pause", type=float, default=0.25, help="seconds between RPC calls")
    a = ap.parse_args()

    os.makedirs(os.path.dirname(a.out) or ".", exist_ok=True)
    done = set()
    if os.path.exists(a.out):
        with open(a.out) as f:
            done = {json.loads(line)["n"] for line in f}
    # Resuming keeps the original range: blocks are written in ascending order from `start`.
    start = min(done) if done else (a.end or hx(rpc(a.rpc, "eth_blockNumber", [])) - 16) - a.history - a.traced + 1
    end = start + a.history + a.traced - 1
    print(f"blocks {start}..{end} ({a.history} history + {a.traced} traced), {len(done)} already saved")
    with open(a.out, "a") as f:
        for n in range(start, end + 1):
            traced = n > end - a.traced
            if n in done:
                continue
            b = fetch_block(a.rpc, n, traced, a.pause)
            f.write(json.dumps(b, separators=(",", ":")) + "\n")
            f.flush()
            print(f"{n} txs={len(b['txs'])} used={b['used'] / 1e6:.1f}M traced={traced}")
            time.sleep(a.pause)


if __name__ == "__main__":
    main()
