"""Try the reverted-tx fix for the balance-difference gas estimate on one traced window.

Fix A (naive): the tx carries value but its recipient has no balance change at the tx's index (what a
BAL shows when the call reverted, EIP-7928 "Unchanged balance in transaction") -> don't subtract the
value. Misfires when a router forwards the whole value on (its net balance change is zero).
Fix B: no account but the sender and the fee recipient has a balance change at that index -> the value
went nowhere, don't subtract it. Skipped when the tx pays the fee recipient directly. Misfires when a
contract pays the value on to the fee recipient (builder tips).
C: no sender special case at all. ETH is conserved within a tx, so the net balance decrease over every
account changed at the index is what was burned: gasUsed × baseFee + blob fee.
Re-fetches each block's receipts and prestate diff, recomputes the estimate with and without the fix
and reports Σ|estimate − gasUsed| / Σ gasUsed per variant, plus how often each fires on reverted (status 0) txs.

Usage: python3 scripts/try_revert_fix.py data/26588874.jsonl results/revert-fix-26588874.txt
"""
import argparse, collections, json, os, sys, time

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from fetch_blocks import rpc, hx, balance_diff_gas  # noqa: E402


def balance_changed(diff, addr):
    pre, post = diff.get("pre", {}).get(addr, {}), diff.get("post", {}).get(addr, {})
    return "balance" in post and hx(post["balance"]) != hx(pre.get("balance"))


def nobody_else_gained(diff, frm, miner):
    """No account but the sender and the fee recipient changed balance: the value went nowhere."""
    accts = set(diff.get("pre", {})) | set(diff.get("post", {}))
    return not any(balance_changed(diff, x) for x in accts - {frm, miner})


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("src")
    ap.add_argument("out")
    ap.add_argument("--rpc", default="https://eth.drpc.org")
    ap.add_argument("--pause", type=float, default=0.1)
    a = ap.parse_args()
    err = collections.Counter()  # Σ|est − gu| and exact count per variant, Σ gu
    fired = collections.Counter()  # (fix fired, receipt status) over value-carrying txs
    misfires = []  # fix B fired on a successful tx
    c_misses = []
    changed = collections.Counter()  # how each estimate the fix changed moved
    for line in open(a.src):
        b = json.loads(line)
        if not b["traced"]:
            continue
        tag = hex(b["n"])
        blk = rpc(a.rpc, "eth_getBlockByNumber", [tag, True])
        time.sleep(a.pause)
        rcs = rpc(a.rpc, "eth_getBlockReceipts", [tag])
        time.sleep(a.pause)
        cfg = {"tracer": "prestateTracer", "tracerConfig": {"diffMode": True, "disableCode": True}}
        diffs = rpc(a.rpc, "debug_traceBlockByNumber", [tag, cfg])
        time.sleep(a.pause)
        miner = blk["miner"].lower()
        base_fee = hx(blk["baseFeePerGas"])
        assert len(blk["transactions"]) == len(rcs) == len(diffs) == len(b["txs"]), b["n"]
        for tx, rc, d, row in zip(blk["transactions"], rcs, diffs, b["txs"]):
            d = d.get("result") or {}
            gu = hx(rc["gasUsed"])
            old = balance_diff_gas(tx, rc, d)
            assert old == row["be"], (b["n"], tx["hash"], old, row["be"])  # same estimate as the dataset
            to, frm = (tx.get("to") or "").lower(), tx["from"].lower()
            carries = hx(tx.get("value")) > 0 and to and to != frm
            no_value = balance_diff_gas(dict(tx, value="0x0"), rc, d)
            fires = {"old": False,
                     "A": bool(carries) and not balance_changed(d, to),
                     "B": bool(carries) and to != miner and nobody_else_gained(d, frm, miner)}
            for v, fire in fires.items():
                est = no_value if fire else old
                if carries:
                    fired[(v, fire, hx(rc["status"]))] += 1
                    if v == "B" and fire and hx(rc["status"]) == 1:
                        misfires.append(tx["hash"])
                if est != old:
                    changed[(v, ("exact" if old == gu else "miss") + " -> " + ("exact" if est == gu else "miss"))] += 1
                err[v] += abs(est - gu)
                err[v + "_exact"] += est == gu
            # C: ETH is conserved, so what all balances lost together is what got burned: gasUsed × baseFee
            # (+ blob fee). Every balance change at the index is in the BAL.
            accts = set(d.get("pre", {})) | set(d.get("post", {}))
            # an account in pre but not in post was deleted (selfdestruct): its balance went to 0
            post_bal = lambda x: hx(d["post"][x].get("balance")) if x in d.get("post", {}) else 0
            burned = -sum(post_bal(x) - hx(d.get("pre", {}).get(x, {}).get("balance"))
                          for x in accts if balance_changed(d, x) or x not in d.get("post", {}))
            burned -= hx(rc.get("blobGasUsed")) * hx(rc.get("blobGasPrice"))
            est = burned // base_fee
            est = hx(tx["gas"]) if est < 21_000 else min(hx(tx["gas"]), est)
            err["C"] += abs(est - gu)
            err["C_exact"] += est == gu
            if est != gu:
                c_misses.append(f"{tx['hash']} gu={gu} est={est}")
            err["gu"] += gu
            err["txs"] += 1
        print(b["n"], file=sys.stderr)
    n = err["txs"]
    lines = [
        f"window {a.src}: {n} txs",
        *[f"{v}: error Σ|est−gu|/Σgu {err[v] / err['gu']:.2%}, exact {err[v + '_exact']} ({err[v + '_exact'] / n:.2%})"
          for v in ("old", "A", "B", "C")],
        "value-carrying txs to another account, (variant, fix fired, receipt status): count",
        *[f"  {k}: {v}" for k, v in sorted(fired.items())],
        "estimates the fix changed:",
        *[f"  {k}: {v}" for k, v in sorted(changed.items())],
        "fix B fired on successful txs:", *misfires,
        "C missed:", *c_misses,
    ]
    open(a.out, "w").write("\n".join(lines) + "\n")
    print("\n".join(lines))


if __name__ == "__main__":
    main()
