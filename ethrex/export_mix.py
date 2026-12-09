# Export (gasLimit, gasUsed) per tx for the evaluation blocks of one window, merged like the
# revm harness (--merge 1/8/32), so the Ethrex bench builds blocks with the same gas mix.
import json, sys
src, out = sys.argv[1], sys.argv[2]
blocks = [json.loads(l) for l in open(src)]
ev = [b for b in blocks if b["n"] >= blocks[-1]["n"] - 299]  # last 300 = evaluation blocks
assert len(ev) == 300 and ev[0]["n"] == 26588575, (len(ev), ev[0]["n"])
with open(out, "w") as f:
    for m, k in [(1, 8), (8, 3), (32, 3)]:  # merge size, groups kept
        for g in range(k):
            grp = ev[g * m:(g + 1) * m]
            txs = [[t["gl"], t["gu"]] for b in grp for t in b["txs"]]
            f.write(json.dumps({"merge": m, "first": grp[0]["n"], "txs": txs}) + "\n")
            print(m, grp[0]["n"], len(txs), sum(t[1] for t in txs))
