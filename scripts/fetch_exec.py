#!/usr/bin/env python3
"""Collect what the wall-clock harness (src/bin/wallclock.rs) needs to re-execute mainnet txs in memory.

Per block: header fields for the EVM block env, full txs, receipts, and each tx's pre-state
(debug_traceBlockByNumber + prestateTracer, diffMode=false, with code). A tx's pre-state is
the state just before it, i.e. what a validator holding a block access list sees, so every
tx can be run on its own. Contract code goes to a separate table, once per distinct code.
The 256 blocks before --start get a hash-only line (for BLOCKHASH).

Stdlib only. Resumable. Free public RPC, no node.

  python3 scripts/fetch_exec.py --start 26588575 --end 26588874 --out data/exec-26588874.jsonl
"""
import argparse, hashlib, json, os, sys, time

sys.path.insert(0, os.path.dirname(__file__))
from fetch_blocks import rpc  # noqa: E402

TX_KEYS = ("type", "from", "to", "value", "input", "gas", "gasPrice", "maxFeePerGas", "maxPriorityFeePerGas",
           "nonce", "chainId", "accessList", "authorizationList", "blobVersionedHashes", "maxFeePerBlobGas")


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--rpc", default="https://eth.drpc.org")
    ap.add_argument("--start", type=int, required=True)
    ap.add_argument("--end", type=int, required=True)
    ap.add_argument("--out", required=True)
    ap.add_argument("--pause", type=float, default=0.25)
    a = ap.parse_args()

    code_path = os.path.join(os.path.dirname(a.out), "code.jsonl")
    codes = set()
    if os.path.exists(code_path):
        codes = {json.loads(l)["id"] for l in open(code_path)}
    done = set()
    if os.path.exists(a.out):
        done = {json.loads(l)["n"] for l in open(a.out)}

    with open(a.out, "a") as out, open(code_path, "a") as code_out:
        for n in range(a.start - 256, a.end + 1):
            if n in done:
                continue
            full = n >= a.start
            b = rpc(a.rpc, "eth_getBlockByNumber", [hex(n), full])
            row = {"n": n, "hash": b["hash"]}
            if full:
                rc = rpc(a.rpc, "eth_getBlockReceipts", [hex(n)])
                tr = rpc(a.rpc, "debug_traceBlockByNumber",
                         [hex(n), {"tracer": "prestateTracer", "tracerConfig": {"diffMode": False}}])
                assert len(rc) == len(tr) == len(b["transactions"]), n
                row.update({k: b.get(k) for k in ("timestamp", "miner", "baseFeePerGas", "gasLimit", "mixHash",
                                                  "excessBlobGas", "gasUsed")})
                txs = []
                for tx, r, t in zip(b["transactions"], rc, tr):
                    pre = t["result"]
                    for acc in pre.values():
                        code = acc.pop("code", None)
                        if code and code != "0x":
                            cid = hashlib.blake2b(code.encode(), digest_size=16).hexdigest()
                            if cid not in codes:
                                codes.add(cid)
                                code_out.write(json.dumps({"id": cid, "code": code}) + "\n")
                            acc["code"] = cid
                    t2 = {k: tx[k] for k in TX_KEYS if k in tx}
                    t2.update(gu=int(r["gasUsed"], 16), status=r.get("status"),
                              blobGasPrice=r.get("blobGasPrice"), pre=pre)
                    txs.append(t2)
                row["txs"] = txs
                print(n, "txs", len(txs), flush=True)
            out.write(json.dumps(row) + "\n")
            out.flush()
            code_out.flush()
            time.sleep(a.pause)


if __name__ == "__main__":
    main()
