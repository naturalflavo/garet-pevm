"""Why the balance-difference gas estimate misses: classify every traced tx whose estimate differs
from gas used. Re-fetches the block (tx type, sender, recipient, value), the tx's call trace (ETH
the sender received inside the tx) and the sender's code before the block (an EIP-7702 delegation).

Usage: python3 scripts/classify_balance_misses.py data/26588874.jsonl results/balance-misses/26588874.jsonl
Then:  python3 scripts/classify_balance_misses.py --summary results/balance-misses/26588874.jsonl
"""
import argparse, collections, json, os, sys, time

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from fetch_blocks import rpc, hx  # noqa: E402


def received(call, sender, top=True):
    """ETH sent to the sender by calls inside the tx (the top-level call is the sender's own)."""
    v = 0 if top else (hx(call.get("value")) if (call.get("to") or "").lower() == sender else 0)
    return v + sum(received(c, sender, False) for c in call.get("calls", []))


# ERC-4337 EntryPoints (v0.6, v0.7, and 0x4337...ff108, listed as v0.8 or v0.9 depending on the source)
ENTRYPOINTS = {"0x5ff137d4b0fdcd49dca30c7cf57e578a026d2789", "0x0000000071727de22e5e9d8baf0edac6f37da032",
               "0x4337084d9e255ff0702461cf8895ce9e3b5ff108"}


def classify(r):
    if r["to"] in ENTRYPOINTS:
        return "ERC-4337 bundle (bundler repaid by EntryPoint)"
    if r["to"] == r["from"]:
        return "call to self (mostly 7702-delegated EOAs)"
    if r["type"] == 4:
        return "EIP-7702 set-code tx"
    if r["recv"] == 0 and r["value"] > 0:
        # all 124 in window 26588874 confirmed reverted from the call trace's error field
        return "value sent, nothing back: tx reverted"
    if r["recv"] > 0 and r["value"] > 0 and r["recv"] <= r["value"]:
        return "part of the sent value refunded"
    if r["recv"] > 0:
        return "ETH paid out to sender (swap, withdraw, ...)"
    return "other"


def summary(path):
    rows = [json.loads(l) for l in open(path)]
    meta = [r for r in rows if "meta" in r]
    rows = [r for r in rows if "meta" not in r]
    total = sum(m["meta"]["txs"] for m in meta)
    t4 = sum(m["meta"]["type4"] for m in meta)
    t4_exact = sum(m["meta"]["type4_exact"] for m in meta)
    print(f"traced txs {total}, misses {len(rows)} ({len(rows) / total:.2%}); type-4 txs {t4}, exact {t4_exact}")
    for kind in ("fallback to gasLimit", "underestimate", "overestimate"):
        sub = [r for r in rows if r["kind"] == kind]
        if not sub:
            continue
        pct = lambda n: f"{n:5d}  {n / total:6.2%} of all  {n / len(sub):6.1%} of these"
        print(f"\n{kind}: {len(sub)} txs ({len(sub) / total:.2%} of all)")
        print(f"  {pct(sum(r['recv'] > 0 for r in sub))}  sender received ETH inside the tx")
        print(f"  {pct(sum(r['to'] == r['from'] for r in sub))}  flag: to = sender")
        print(f"  {pct(sum(r['type'] == 4 for r in sub))}  flag: EIP-7702 set-code tx")
        print(f"  {pct(sum(r['delegated'] for r in sub))}  flag: sender has a 7702 delegation")
        print("  first matching class:")
        for k, v in collections.Counter(classify(r) for r in sub).most_common():
            print(f"    {pct(v)}  {k}")
        print("  top recipients (to):")
        for k, v in collections.Counter(r["to"] for r in sub).most_common(6):
            print(f"    {pct(v)}  {k}")


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("src")
    ap.add_argument("out", nargs="?")
    ap.add_argument("--summary", action="store_true")
    ap.add_argument("--rpc", default="https://eth.drpc.org")
    ap.add_argument("--pause", type=float, default=0.05)
    a = ap.parse_args()
    if a.summary:
        return summary(a.src)
    done = set()
    if os.path.exists(a.out):
        done = {json.loads(l).get("block") for l in open(a.out) if '"meta"' in l}
        done = {d for d in done if d is not None}
    with open(a.out, "a") as out:
        for line in open(a.src):
            b = json.loads(line)
            if not b["traced"] or b["n"] in done:
                continue
            blk = rpc(a.rpc, "eth_getBlockByNumber", [hex(b["n"]), True])
            txs = blk["transactions"]
            assert len(txs) == len(b["txs"]), (b["n"], len(txs), len(b["txs"]))
            t4 = t4_exact = 0
            for row, tx in zip(b["txs"], txs):
                typ = hx(tx.get("type"))
                t4 += typ == 4
                if row["be"] == row["gu"]:
                    t4_exact += typ == 4
                    continue
                sender = tx["from"].lower()
                time.sleep(a.pause)
                trace = rpc(a.rpc, "debug_traceTransaction", [tx["hash"], {"tracer": "callTracer"}])
                time.sleep(a.pause)
                code = rpc(a.rpc, "eth_getCode", [sender, hex(b["n"] - 1)])
                kind = ("fallback to gasLimit" if row["be"] == row["gl"] else
                        "underestimate" if row["be"] < row["gu"] else "overestimate")
                out.write(json.dumps({
                    "block": b["n"], "hash": tx["hash"], "type": typ, "from": sender,
                    "to": (tx.get("to") or "").lower(), "value": hx(tx.get("value")),
                    "gl": row["gl"], "gu": row["gu"], "be": row["be"], "kind": kind,
                    "recv": received(trace, sender), "delegated": code.lower().startswith("0xef0100"),
                }) + "\n")
            out.write(json.dumps({"meta": {"txs": len(txs), "type4": t4, "type4_exact": t4_exact}, "block": b["n"]}) + "\n")
            out.flush()
            print(b["n"], file=sys.stderr)


if __name__ == "__main__":
    main()
