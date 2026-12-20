from pathlib import Path
import statistics
import json

log_path = Path("/home/user/temp/agent/measure-icu4x-collator-for-the-shared-search-tie-order-scratch/keep/measurements-1.log")
out_path = Path("/home/user/temp/agent/measure-icu4x-collator-for-the-shared-search-tie-order-scratch/keep/timing-summary.txt")

rows = {}
for line in log_path.read_text(encoding="utf-8").splitlines():
    if not line.startswith("TIMING "):
        continue
    fields = {}
    for part in line.split()[1:]:
        key, _, value = part.partition("=")
        fields[key] = value
    arm = fields["arm"]
    task = fields["task"]
    names = int(fields["names"])
    round_number = int(fields["round"])
    elapsed = int(fields["elapsed_ns"])
    rows[(arm, task, names, round_number)] = elapsed

arms = ["icu", "desktop", "icu4j"]
tasks = [("keygen", 1000000), ("sort", 500), ("sort", 100000)]

lines = []
summary = {}
for task, names in tasks:
    key_label = f"{task}_{names}"
    summary[key_label] = {}
    lines.append(f"== {task} names={names} ==")
    for arm in arms:
        values = [rows[(arm, task, names, r)] for r in range(1, 6)]
        lo = min(values)
        hi = max(values)
        med = statistics.median(values)
        spread_ratio = hi / lo
        spread_percent = (hi / lo - 1) * 100
        lines.append(
            f"ARM {arm} {key_label}: runs_ns={values} min_ns={lo} max_ns={hi} median_ns={med:.0f} "
            f"spread_max_over_min={spread_ratio:.4f} spread_percent={spread_percent:.2f}"
        )
        summary[key_label][arm] = {
            "runs_ns": values,
            "min_ns": lo,
            "max_ns": hi,
            "median_ns": med,
            "spread_max_over_min": spread_ratio,
            "spread_percent": spread_percent,
        }
    for arm in ["icu", "icu4j"]:
        ratios = []
        for r in range(1, 6):
            ratios.append(rows[(arm, task, names, r)] / rows[("desktop", task, names, r)])
        summary[key_label][f"{arm}_vs_desktop"] = {
            "ratios": ratios,
            "min": min(ratios),
            "max": max(ratios),
            "median": statistics.median(ratios),
        }
        lines.append(
            f"RATIO {arm}_vs_desktop {key_label}: ratios={[round(x, 4) for x in ratios]} "
            f"min={min(ratios):.4f} max={max(ratios):.4f} median={statistics.median(ratios):.4f}"
        )
    lines.append("")

out_path.write_text("\n".join(lines) + "\n", encoding="utf-8")
json_path = out_path.with_suffix(".json")
json_path.write_text(json.dumps(summary, indent=2) + "\n", encoding="utf-8")
print("\n".join(lines))
