"""Statistics of one variant against another, with block/rayon as reference. Variants are order/claim,
e.g. desc/rayon (ethrex main), desc/cursor (lambdaclass/ethrex#7874), block/cursor, 4m/cursor, alt/cursor,
used/cursor (gas used recovered from the BAL). File names may carry an attack prefix (none-, limits-).
Usage: python3 -I ethrex/stats.py <run dir> [<base> <variant>]   (default: desc/rayon desc/cursor)"""
import json, re, statistics as st, sys, pathlib
from scipy.stats import mannwhitneyu

base, var = sys.argv[2:4] if len(sys.argv) > 3 else ('desc/rayon', 'desc/cursor')
rows = []
for f in sorted(pathlib.Path(sys.argv[1]).glob('*m*-g*-t*.txt')):
    txt = f.read_text()
    gas = float(re.search(r'built block: \d+ txs, ([\d.]+)M gas', txt).group(1)) * 1e6
    raw = json.loads(re.search(r'^raw (\{.*\})$', txt, re.M).group(1))
    a, m, g, t = re.fullmatch(r'(?:(\w+)-)?m(\d+)-g(\d+)-t(\d+)', f.stem).groups()
    up, pr, bl = raw[base], raw[var], raw['block/rayon']
    cv = lambda x: st.stdev(x) / st.mean(x) * 100
    mg = lambda x: gas / st.median(x) * 1e3  # Mgas/s
    p = mannwhitneyu(pr, up, alternative='two-sided').pvalue
    rows.append((a or '-', int(m), int(g), int(t), len(up), mg(bl), mg(up), mg(pr),
                 (st.median(up) / st.median(pr) - 1) * 100, cv(up), cv(pr), p))

print(f'| attack | blocks merged | group | threads | reps | block/rayon | {base} | {var} | {var} vs {base} | CV {base} | CV {var} | p (Mann-Whitney) |')
print('|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|')
for r in sorted(rows, key=lambda r: (r[0], -r[1], r[2], r[3])):
    print('| %s | %d | %d | %d | %d | %.0f | %.0f | %.0f | %+.1f%% | %.1f%% | %.1f%% | %.1e |' % r)
