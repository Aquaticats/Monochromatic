from pathlib import Path
import statistics

log = Path("/home/user/temp/agent/measure-icu4x-collator-for-the-shared-search-tie-order-scratch/keep/measurements-1.log").read_text(encoding="utf-8")
lines = log.splitlines()

# hard case rows
rows = []
in_table = False
for line in lines:
    if line == "HARD_CASE_TABLE_BEGIN":
        in_table = True
        continue
    if line == "HARD_CASE_TABLE_END":
        in_table = False
        continue
    if in_table:
        if line.startswith("label\t"):
            continue
        label, pos_icu, pos_desktop, pos_icu4j, pairs, escaped = line.split("\t")
        rows.append({
            "label": label,
            "pos_icu": int(pos_icu),
            "pos_desktop": int(pos_desktop),
            "pos_icu4j": int(pos_icu4j),
            "pairs": pairs,
            "escaped": escaped,
        })

differ = [r for r in rows if r["pairs"] != "none"]
same = [r for r in rows if r["pairs"] == "none"]
print(f"HARD_ROWS {len(rows)} DIFFER {len(differ)} SAME {len(same)}")
print("SAME:")
for r in same:
    print(f"- `{r['label']}` (`{r['escaped']}`): candidate {r['pos_icu']}, desktop {r['pos_desktop']}, ICU4J {r['pos_icu4j']}")
print("DIFFER:")
for r in differ:
    print(f"- `{r['label']}` (`{r['escaped']}`): candidate {r['pos_icu']}, desktop {r['pos_desktop']}, ICU4J {r['pos_icu4j']}")

# timing rows
timing = {}
for line in lines:
    if not line.startswith("TIMING "):
        continue
    fields = {}
    for part in line.split()[1:]:
        k, _, v = part.partition("=")
        fields[k] = v
    timing[(fields["arm"], fields["task"], int(fields["names"]), int(fields["round"]))] = int(fields["elapsed_ns"])

print("TIMING_FIGURES")
for task, names in [("keygen", 1000000), ("sort", 500), ("sort", 100000)]:
    for arm in ["desktop", "icu", "icu4j"]:
        vals = [timing[(arm, task, names, r)] for r in range(1, 6)]
        lo, hi, med = min(vals), max(vals), statistics.median(vals)
        print(f"{arm} {task} {names}: min_ns={lo} max_ns={hi} median_ns={med:.0f} spread_max_over_min={hi/lo:.4f} spread_percent={(hi/lo-1)*100:.2f}")
    for arm in ["icu", "icu4j"]:
        ratios = [timing[(arm, task, names, r)] / timing[("desktop", task, names, r)] for r in range(1, 6)]
        print(f"{arm}_vs_desktop {task} {names}: min={min(ratios):.4f} max={max(ratios):.4f} median={statistics.median(ratios):.4f}")
