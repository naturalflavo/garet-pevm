#!/usr/bin/env python3
"""Draw the two figures of docs/results.md from the Markdown tables in results/.

  python3 scripts/plot.py            # writes docs/img/*.svg

Stdlib only. Colors and mark sizes follow a validated categorical palette
(blue / orange / aqua pass colorblind and normal-vision separation in light and dark).
"""
import os
import re

CORES = [4, 8, 16]
STYLE = """
.bg{fill:#ffffff}.t1{fill:#191919}.t2{fill:#666666}.grid{stroke:#e7e7e7}.axis{stroke:#c2c2c2}
.l1{stroke:#257de0}.l2{stroke:#f47230}.l3{stroke:#00b894}.d1{fill:#257de0}.d2{fill:#f47230}.d3{fill:#00b894}
.halo{fill:#ffffff}
@media (prefers-color-scheme: dark){
.bg{fill:#191919}.t1{fill:#efefef}.t2{fill:#9c9c9c}.grid{stroke:#303030}.axis{stroke:#474747}
.l1{stroke:#338ced}.l2{stroke:#e76624}.l3{stroke:#00a888}.d1{fill:#338ced}.d2{fill:#e76624}.d3{fill:#00a888}
.halo{fill:#191919}}
text{font-family:system-ui,-apple-system,"Segoe UI",sans-serif;font-variant-numeric:tabular-nums}
"""


def cell(path, setting, cores, row, col):
    """Column `col` of the row starting with `row` in the table for `setting` at `cores`."""
    text = open(path).read()
    m = re.search(rf"### Setting {setting}:[^\n]* — {cores} cores\n\n(.*?)(?:\n\n|\Z)", text, re.S)
    for line in m.group(1).splitlines():
        cells = [c.strip() for c in line.strip("|").split("|")]
        if cells[0].startswith(row):
            return float(cells[col].rstrip("x"))
    raise KeyError(f"{path}: {row}")


def line_chart(out, title, subtitle, ylabel, series, ymin, ymax, ystep, fmt):
    """series: [(label, [y at 4, 8, 16 cores])], at most three (palette cap)."""
    W, H, L, R, T, B = 680, 380, 64, 180, 96, 52
    pw, ph = W - L - R, H - T - B
    x = lambda i: L + pw * i / (len(CORES) - 1)
    y = lambda v: T + ph * (ymax - v) / (ymax - ymin)
    o = [f'<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 {W} {H}" width="{W}" height="{H}" role="img" aria-label="{title}">',
         f"<style>{STYLE}</style>", f'<rect class="bg" width="{W}" height="{H}"/>',
         f'<text class="t1" x="16" y="28" font-size="16" font-weight="600">{title}</text>',
         f'<text class="t2" x="16" y="48" font-size="12">{subtitle}</text>']
    lx = 16  # legend row
    for k, (label, _) in enumerate(series, 1):
        o.append(f'<line class="l{k}" x1="{lx}" y1="68" x2="{lx + 16}" y2="68" stroke-width="2" stroke-linecap="round"/>')
        o.append(f'<text class="t2" x="{lx + 22}" y="72" font-size="12">{label}</text>')
        lx += 40 + 7.2 * len(label)
    v = ymin
    while v <= ymax + 1e-9:
        cls = "axis" if abs(v - ymin) < 1e-9 else "grid"
        o.append(f'<line class="{cls}" x1="{L}" y1="{y(v):.1f}" x2="{L + pw}" y2="{y(v):.1f}" stroke-width="1"/>')
        o.append(f'<text class="t2" x="{L - 8}" y="{y(v) + 4:.1f}" font-size="11" text-anchor="end">{fmt(v)}</text>')
        v += ystep
    for i, c in enumerate(CORES):
        o.append(f'<text class="t2" x="{x(i):.1f}" y="{T + ph + 20}" font-size="11" text-anchor="middle">{c}</text>')
    o.append(f'<text class="t2" x="{L + pw / 2}" y="{H - 10}" font-size="11" text-anchor="middle">cores</text>')
    o.append(f'<text class="t2" x="14" y="{T + ph / 2}" font-size="11" text-anchor="middle" transform="rotate(-90 14 {T + ph / 2})">{ylabel}</text>')
    # End labels: keep them at least 16px apart; a moved label gets a leader line.
    ends = sorted(((y(vals[-1]), k, label, vals[-1]) for k, (label, vals) in enumerate(series, 1)))
    placed = []
    for yy, k, label, val in ends:
        ly = max(yy, placed[-1][0] + 16) if placed else yy
        placed.append((ly, k, label, val, yy))
    for k, (label, vals) in enumerate(series, 1):
        pts = " ".join(f"{x(i):.1f},{y(v):.1f}" for i, v in enumerate(vals))
        o.append(f'<polyline class="l{k}" points="{pts}" fill="none" stroke-width="2" stroke-linejoin="round" stroke-linecap="round"/>')
        for i, v in enumerate(vals):  # 8px marker inside a 2px surface ring
            o.append(f'<circle class="halo" cx="{x(i):.1f}" cy="{y(v):.1f}" r="6"/>')
            o.append(f'<circle class="d{k}" cx="{x(i):.1f}" cy="{y(v):.1f}" r="4"/>')
    for ly, k, label, val, yy in placed:
        ex = x(len(CORES) - 1)
        if abs(ly - yy) > 1:
            o.append(f'<line class="axis" x1="{ex + 7}" y1="{yy:.1f}" x2="{ex + 14}" y2="{ly:.1f}" stroke-width="1"/>')
        o.append(f'<text class="t1" x="{ex + 18}" y="{ly + 4:.1f}" font-size="12">{fmt(val)} {label}</text>')
    o.append("</svg>")
    os.makedirs(os.path.dirname(out), exist_ok=True)
    open(out, "w").write("\n".join(o) + "\n")
    print(out)


def main():
    ols = "queue, block order"
    line_chart(
        "docs/img/v-block-order-gap.svg",
        "Block-order queue vs. the optimum (validator with BAL)",
        "makespan ÷ lower bound, mean over blocks; heavy-first orders stay ≤ 1.001 in every cell",
        "makespan ÷ lower bound",
        [(lbl, [cell(f"results/{f}.md", "V", c, ols, 3) for c in CORES])
         for lbl, f in [("~30M gas", "all"), ("~120M gas", "all-merge4"), ("~240M gas", "all-merge8")]],
        1.0, 1.4, 0.1, lambda v: f"{v:.2f}",
    )
    rows = [("whole components", "components, GARET prediction"),
            ("capacity split", "GARET + capacity split (prediction)"),
            ("dynamic, critical path", "dynamic DAG, longest GARET-predicted path first")]
    line_chart(
        "docs/img/b-speedup.svg",
        "Without a BAL: static placement plateaus",
        "speedup over sequential, ~30M-gas mainnet blocks, conflicts serialize",
        "speedup",
        [(lbl, [cell("results/all.md", "B", c, row, 1) for c in CORES]) for lbl, row in rows],
        0.0, 4.0, 1.0, lambda v: f"{v:.1f}x" if v % 1 else f"{v:.0f}x",
    )


if __name__ == "__main__":
    main()
