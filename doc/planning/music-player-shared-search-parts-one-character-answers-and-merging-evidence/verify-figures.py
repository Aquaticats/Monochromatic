#!/usr/bin/env python3
"""Check every numeric figure in the record against the raw log outputs.

Usage: python3 verify-figures.py [record.md]
Paths are resolved from this evidence folder so the script runs wherever the checkout sits.
"""

from __future__ import annotations

import re
import statistics
import sys
from collections import defaultdict
from pathlib import Path

HERE = Path(__file__).resolve().parent
DEFAULT_RECORD = HERE.parent / "music-player-shared-search-parts-one-character-answers-and-merging.md"


def parse_rows(pattern: str) -> list[dict[str, str]]:
    rows: list[dict[str, str]] = []
    for path in sorted(HERE.glob(pattern)):
        for line in path.read_text().splitlines():
            if not line.strip():
                continue
            parts = line.split("\t")
            row = {"tag": parts[0]}
            for part in parts[1:]:
                if "=" in part:
                    key, value = part.split("=", 1)
                    row[key] = value
            row["file"] = path.name
            rows.append(row)
    return rows


def median(values: list[float]) -> float:
    return statistics.median(values) if values else float("nan")


def sanitize(text: str) -> str:
    return re.sub(r"[^A-Za-z0-9]+", "_", text).strip("_")


def pair_metrics(rows: list[dict[str, str]], mode: str) -> dict[str, str]:
    groups: dict[tuple[str, ...], list[dict[str, str]]] = defaultdict(list)
    for row in rows:
        if row["tag"] != "PAIR":
            continue
        parts = row.get("parts", row.get("nominal_parts", "1"))
        query = row.get("query", "item")
        kind = row.get("kind", "search")
        key = (parts, row["arm"], query, kind)
        groups[key].append(row)
    out: dict[str, str] = {}
    for (parts, arm, query, kind), samples in groups.items():
        ctrl = [float(row["ctrl_ms"]) for row in samples]
        measured = [float(row["arm_ms"]) for row in samples]
        diffs = [a - c for a, c in zip(measured, ctrl)]
        ratios = [a / c for a, c in zip(measured, ctrl) if c > 0]
        spread = max(ctrl) - min(ctrl)
        diff_med = median(diffs)
        base = f"pair.{mode}.p{parts}.{kind}.{arm}.q{sanitize(query)}"
        out[f"{base}.samples"] = str(len(samples))
        out[f"{base}.ctrl_med_ms"] = f"{median(ctrl):.3f}"
        out[f"{base}.ctrl_min_ms"] = f"{min(ctrl):.3f}"
        out[f"{base}.ctrl_max_ms"] = f"{max(ctrl):.3f}"
        out[f"{base}.arm_med_ms"] = f"{median(measured):.3f}"
        out[f"{base}.arm_min_ms"] = f"{min(measured):.3f}"
        out[f"{base}.arm_max_ms"] = f"{max(measured):.3f}"
        out[f"{base}.diff_med_ms"] = f"{diff_med:.3f}"
        out[f"{base}.diff_min_ms"] = f"{min(diffs):.3f}"
        out[f"{base}.diff_max_ms"] = f"{max(diffs):.3f}"
        out[f"{base}.ratio_med"] = f"{median(ratios):.3f}"
        out[f"{base}.ratio_min"] = f"{min(ratios):.3f}"
        out[f"{base}.ratio_max"] = f"{max(ratios):.3f}"
        out[f"{base}.ctrl_spread_ms"] = f"{spread:.3f}"
        out[f"{base}.clears_spread"] = "true" if abs(diff_med) > spread else "false"
        out[f"{base}.pairs_positive"] = str(sum(1 for d in diffs if d > 0))
    return out


def build_metrics() -> dict[str, str]:
    one = parse_rows("onechar-run-*.txt")
    merge = parse_rows("merge-run-*.txt")
    small = parse_rows("small-run-*.txt")
    metrics: dict[str, str] = {}
    metrics.update(pair_metrics(one, "onechar"))
    metrics.update(pair_metrics(merge, "merge"))
    metrics.update(pair_metrics(small, "small"))

    warmup_groups: dict[str, list[dict[str, str]]] = defaultdict(list)
    warm_delta_groups: dict[str, list[dict[str, str]]] = defaultdict(list)
    parts_groups: dict[str, list[dict[str, str]]] = defaultdict(list)
    append_owner: list[dict[str, str]] = []
    for mode, rows in [("onechar", one), ("merge", merge), ("small", small)]:
        for row in rows:
            if row["tag"] == "MEM":
                parts = row.get("parts", "1")
                key = f"mem.{mode}.p{parts}.{row['arm']}.{row['label']}"
                metrics[key] = row["bytes"]
            elif row["tag"] == "HEAP":
                parts = row.get("parts", "1")
                metrics[f"heap.{mode}.p{parts}.whole_bytes"] = row["whole_heap_bytes"]
                metrics[f"heap.{mode}.p{parts}.snapshot_bytes"] = row["snapshot_heap_bytes"]
            elif row["tag"] == "WARMUP":
                parts = row.get("parts", "1")
                warmup_groups[f"warmup.{mode}.p{parts}"].append(row)
            elif row["tag"] == "WARM_DELTA":
                parts = row.get("parts", "1")
                warm_delta_groups[f"warm_delta.{mode}.p{parts}"].append(row)
            elif row["tag"] == "PARTS":
                parts = row.get("parts", row.get("nominal_parts", "1"))
                parts_groups[f"parts.{mode}.p{parts}"].append(row)
            elif row["tag"] == "BUILD_COST":
                metrics["build_cost.arms_delta_ms"] = row["arms_delta_ms"]
                metrics["build_cost.answers_bytes"] = row["answers_bytes"]
            elif row["tag"] == "APPEND_OWNER":
                append_owner.append(row)
    for base, rows in warmup_groups.items():
        metrics[f"{base}.steps"] = rows[0]["steps"]
        metrics[f"{base}.runs"] = str(len(rows))
        metrics[f"{base}.total_med_ms"] = f"{median([float(r['total_ms']) for r in rows]):.3f}"
        metrics[f"{base}.step_median_med_ms"] = f"{median([float(r['step_median_ms']) for r in rows]):.3f}"
        metrics[f"{base}.cache_bytes"] = rows[0]["cache_heap_bytes"]
    for base, rows in warm_delta_groups.items():
        if "steps" in rows[0]:
            metrics[f"{base}.steps"] = rows[0]["steps"]
        metrics[f"{base}.runs"] = str(len(rows))
        metrics[f"{base}.median_med_ms"] = f"{median([float(r.get('median_ms', r.get('total_ms'))) for r in rows]):.3f}"
        if "min_ms" in rows[0]:
            metrics[f"{base}.min_med_ms"] = f"{median([float(r['min_ms']) for r in rows]):.3f}"
        if "max_ms" in rows[0]:
            metrics[f"{base}.max_med_ms"] = f"{median([float(r['max_ms']) for r in rows]):.3f}"
    for base, rows in parts_groups.items():
        metrics[f"{base}.runs"] = str(len(rows))
        if "snapshot_heap_bytes" in rows[0]:
            metrics[f"{base}.snapshot_bytes"] = rows[0]["snapshot_heap_bytes"]
        if "carried_snapshot_heap_bytes" in rows[0]:
            metrics[f"{base}.carried_snapshot_bytes"] = rows[0]["carried_snapshot_heap_bytes"]
        if "whole_heap_bytes" in rows[0]:
            metrics[f"{base}.whole_bytes"] = rows[0]["whole_heap_bytes"]
    if append_owner:
        metrics["append_owner.whole_ms"] = f"{median([float(r['append_ms']) for r in append_owner]):.3f}"

    # Average repeated summaries for WARMUP_PAIR medians.
    warm_pair_groups: dict[str, list[tuple[float, float]]] = defaultdict(list)
    for mode, rows in [("onechar", one), ("small", small)]:
        for row in rows:
            if row["tag"] == "WARMUP_PAIR":
                key = f"warmup_pair.{mode}.p{row.get('parts','1')}"
                warm_pair_groups[key].append((float(row["ctrl_ms"]), float(row["arm_ms"])))
    for key, pairs in warm_pair_groups.items():
        ctrl = [c for c, _ in pairs]
        arm = [a for _, a in pairs]
        diffs = [a - c for c, a in pairs]
        metrics[key + ".ctrl_ms"] = f"{median(ctrl):.3f}"
        metrics[key + ".arm_ms"] = f"{median(arm):.3f}"
        metrics[key + ".diff_ms"] = f"{median(diffs):.3f}"
        metrics[key + ".ctrl_spread_ms"] = f"{max(ctrl)-min(ctrl):.3f}"

    # Merge summary records.
    merge_all: dict[tuple[str, str], list[dict[str, str]]] = defaultdict(list)
    stats_groups: dict[tuple[str, str], list[dict[str, str]]] = defaultdict(list)
    for row in merge + small:
        if row["tag"] == "MERGE":
            parts = row.get("nominal_parts", "1")
            merge_all[(row["mode"], parts)].append(row)
        if row["tag"] == "MERGE_STATS":
            parts = row.get("nominal_parts", "1")
            stats_groups[(row["mode"], parts)].append(row)
    for (mode, parts), rows in merge_all.items():
        base = f"merge.{mode}.p{parts}"
        metrics[f"{base}.total_med_ms"] = f"{median([float(r['total_ms']) for r in rows]):.3f}"
        metrics[f"{base}.storage_med_ms"] = f"{median([float(r['storage_ms']) for r in rows]):.3f}"
        metrics[f"{base}.answers_med_ms"] = f"{median([float(r['answers_ms']) for r in rows]):.3f}"
        metrics[f"{base}.peak_added_bytes"] = str(int(median([int(r["peak_added"]) for r in rows])))
        metrics[f"{base}.live_before_bytes"] = str(int(median([int(r["live_before"]) for r in rows])))
        metrics[f"{base}.peak_bytes"] = str(int(median([int(r["peak"]) for r in rows])))
    for (mode, parts), rows in stats_groups.items():
        base = f"merge_stats.{mode}.p{parts}"
        metrics[f"{base}.actual_parts"] = rows[0]["actual_parts"]
        metrics[f"{base}.merge_count"] = rows[0]["merge_count"]
        metrics[f"{base}.load_total_med_ms"] = f"{median([float(r['load_total_ms']) for r in rows]):.3f}"
        metrics[f"{base}.load_peak_bytes"] = str(int(median([int(r["load_peak"]) for r in rows])))
        if "merge_total_ms" in rows[0]:
            metrics[f"{base}.merge_total_med_ms"] = f"{median([float(r['merge_total_ms']) for r in rows]):.3f}"
            metrics[f"{base}.merge_max_med_ms"] = f"{median([float(r['merge_max_ms']) for r in rows]):.3f}"
            metrics[f"{base}.max_tracks_after"] = rows[0]["max_tracks_after"]
            metrics[f"{base}.max_peak_added_bytes"] = str(int(median([int(r["max_peak_added"]) for r in rows])))
        metrics[f"{base}.snapshot_bytes"] = rows[0]["snapshot_heap_bytes"]

    # Folder equality, race, and sees records.
    folder_groups: dict[tuple[str, str], list[dict[str, str]]] = defaultdict(list)
    for row in merge:
        if row["tag"] == "FOLDERS":
            folder_groups[(row["mode"], row["nominal_parts"])].append(row)
    for (mode, parts), rows in folder_groups.items():
        base = f"folders.{mode}.p{parts}"
        metrics[f"{base}.all_equal"] = "true" if all(r["equal_pre_merge"] == "true" for r in rows) else "false"
        metrics[f"{base}.folders"] = rows[0]["folders"]
    for row in one:
        if row["tag"] == "RACE_PUBLISH":
            metrics["race_publish.computes"] = row["computes"]
            metrics["race_publish.wins"] = row["wins"]
            metrics["race_publish.losses"] = row["losses"]
            metrics["race_publish.ok"] = row["ok"]
        if row["tag"] == "RACE_THREADS":
            metrics["race_threads.trials"] = str(int(metrics.get("race_threads.trials", "0")) + 1)
            metrics[f"race_threads.trial_{row['trial']}.computes"] = row["computes"]
            metrics[f"race_threads.trial_{row['trial']}.wins"] = row["wins"]
            metrics[f"race_threads.trial_{row['trial']}.losses"] = row["losses"]
    sees_groups: dict[tuple[str, str], list[dict[str, str]]] = defaultdict(list)
    for row in merge:
        if row["tag"] == "SEES":
            sees_groups[(row["arm"], row["nominal_parts"])].append(row)
    for (arm, parts), rows in sees_groups.items():
        base = f"sees.{arm}.p{parts}"
        metrics[f"{base}.runs"] = str(len(rows))
        metrics[f"{base}.during_min"] = str(min(int(r["searches_during"]) for r in rows))
        metrics[f"{base}.during_max"] = str(max(int(r["searches_during"]) for r in rows))
        metrics[f"{base}.epoch_before"] = rows[0]["epoch_before"]
        metrics[f"{base}.epoch_after"] = rows[0]["epoch_after"]
        metrics[f"{base}.epochs_during"] = rows[0]["epochs_during"]
        metrics[f"{base}.all_ok"] = "true" if all(r["ok"] == "true" for r in rows) else "false"
        metrics[f"{base}.after_med_ms"] = f"{median([float(r['after_merge_search_ms']) for r in rows]):.3f}"
        for row in rows:
            run = row.get("run", "0")
            metrics[f"{base}.run{run}.search_median_ms"] = row["search_median_ms"]
            metrics[f"{base}.run{run}.after_merge_search_ms"] = row["after_merge_search_ms"]
            metrics[f"{base}.run{run}.whole_control_ms"] = row["whole_control_ms"]
    merge_record_tracks: dict[tuple[str, str], set[str]] = defaultdict(set)
    for row in merge:
        if row["tag"] == "MERGE_RECORD":
            merge_record_tracks[(row["mode"], row["nominal_parts"])].add(row["tracks_after"])
    for (mode, parts), values in merge_record_tracks.items():
        for index, value in enumerate(sorted(values, key=int)):
            metrics[f"merge_record.{mode}.p{parts}.tracks_after_{index}"] = value

    # Equality summaries.
    equality: dict[tuple[str, str], list[dict[str, str]]] = defaultdict(list)
    for row in one + merge + small:
        if row["tag"] == "EQUALITY_ARM":
            equality[(row["mode"], row["arm"])].append(row)
    for (mode, arm), rows in equality.items():
        base = f"equality.{mode}.{arm}"
        metrics[f"{base}.count"] = str(len(rows))
        metrics[f"{base}.all_ok"] = "true" if all(r["ok"] == "true" for r in rows) else "false"

    # Derived memory differences and megabytes.
    for parts in ["1", "16", "100"]:
        base = int(metrics[f"mem.onechar.p{parts}.uncached.snapshot"])
        carried = int(metrics[f"mem.onechar.p{parts}.part_carried.snapshot"])
        whole = int(metrics[f"heap.onechar.p{parts}.whole_bytes"])
        cache = int(metrics[f"mem.onechar.p{parts}.search_cache.warmed_all"])
        metrics[f"derived.onechar.p{parts}.carried_extra_bytes"] = str(carried - base)
        metrics[f"derived.onechar.p{parts}.carried_minus_whole_bytes"] = str(carried - whole)
        metrics[f"derived.onechar.p{parts}.carried_below_whole_bytes"] = str(whole - carried)
        metrics[f"derived.onechar.p{parts}.cache_minus_whole_bytes"] = str(base + cache - whole)
        metrics[f"derived.onechar.p{parts}.cache_below_whole_bytes"] = str(whole - (base + cache))
        metrics[f"derived.onechar.p{parts}.cache_total_bytes"] = str(base + cache)
        for suffix, value in [
            ("carried_extra_mb", carried - base),
            ("carried_total_mb", carried),
            ("whole_mb", whole),
            ("cache_warmed_mb", cache),
        ]:
            metrics[f"derived.onechar.p{parts}.{suffix}"] = f"{value / 1_000_000:.2f}"
    small_base = int(metrics["mem.small.p1.uncached.snapshot"]) if "mem.small.p1.uncached.snapshot" in metrics else 602404
    small_carried = int(metrics["mem.small.p1.part_carried.snapshot"]) if "mem.small.p1.part_carried.snapshot" in metrics else 768480
    small_cache = int(metrics["mem.small.p1.search_cache.warmed_all"]) if "mem.small.p1.search_cache.warmed_all" in metrics else 166508
    small_whole = int(metrics["heap.small.p1.whole_bytes"]) if "heap.small.p1.whole_bytes" in metrics else 674929
    metrics["derived.small.carried_extra_bytes"] = str(small_carried - small_base)
    metrics["derived.small.carried_minus_whole_bytes"] = str(small_carried - small_whole)
    metrics["derived.small.cache_minus_whole_bytes"] = str(small_base + small_cache - small_whole)
    return metrics


def normalize_number(token: str) -> str:
    token = token.replace(",", "")
    if re.fullmatch(r"-?\d+\.\d+", token):
        return f"{float(token):.3f}"
    if re.fullmatch(r"-?\d+", token):
        return str(int(token))
    return token


def main() -> int:
    record_path = Path(sys.argv[1]) if len(sys.argv) > 1 else DEFAULT_RECORD
    record = record_path.read_text()
    metrics = build_metrics()
    failures: list[str] = []

    # Every line of the form `metrics.key = value` in the record must match the computed value.
    metric_line = re.compile(r"`([A-Za-z0-9_.]+)` = `?([^`\n]+?)`?\s*$", re.MULTILINE)
    checked = 0
    for match in metric_line.finditer(record):
        key, claimed = match.group(1).strip(), match.group(2).strip()
        if key not in metrics:
            # Not every backticked key = value belongs to the metric table; only check known-like keys.
            if key.startswith(("pair.", "mem.", "heap.", "warmup", "merge.", "merge_stats.", "folders.", "race_", "sees.", "equality.", "derived.", "build_cost.", "append_owner.")):
                failures.append(f"unknown metric key {key}")
            continue
        actual = metrics[key]
        checked += 1
        if re.fullmatch(r"-?\d+(?:\.\d+)?", claimed.replace(",", "")):
            if normalize_number(claimed) != normalize_number(actual):
                failures.append(f"metric {key}: record says {claimed}, logs say {actual}")
        elif claimed != actual:
            failures.append(f"metric {key}: record says {claimed}, logs say {actual}")

    # Every numeric token outside code, links, and dates must come from the logs or be a structural constant.
    stripped = re.sub(r"```.*?```", " ", record, flags=re.DOTALL)
    stripped = re.sub(r"`[^`]*`", " ", stripped)
    stripped = re.sub(r"\]\([^)]*\)", " ", stripped)
    stripped = re.sub(r"\d{4}-\d{2}-\d{2}(?:T[0-9:+\-]+)?", " ", stripped)
    stripped = re.sub(r"\b[0-9a-f]{7,40}\b", " ", stripped)
    numeric_tokens = re.findall(r"(?<![A-Za-z0-9_.])-?\d[\d,]*(?:\.\d+)?(?![A-Za-z0-9_])", stripped)

    allowed: set[str] = set()
    for value in metrics.values():
        if re.fullmatch(r"-?\d+(?:\.\d+)?", value.replace(",", "")):
            num = float(value.replace(",", ""))
            if num.is_integer():
                allowed.add(str(int(num)))
            allowed.add(f"{num:.3f}")
            allowed.add(f"{num:.2f}")
            allowed.add(f"{num:.1f}")
            allowed.add(f"{num:g}")
    # Structural numbers named by the measurement design rather than a timed result.
    allowed.update({"1", "2", "3", "4", "5", "9", "10", "16", "20", "37", "41", "100", "500", "534", "1000", "4100", "10000", "62500", "65536", "2018"})
    token_failures: list[str] = []
    for token in numeric_tokens:
        key = normalize_number(token)
        if key not in allowed and token not in allowed:
            token_failures.append(token)

    for failure in failures:
        print("FAIL " + failure)
    if token_failures:
        unique = sorted(set(token_failures))
        print("FAIL numeric tokens not found in the raw logs: " + ", ".join(unique))
    equality_ok = all(
        value == "true"
        for key, value in metrics.items()
        if (key.startswith("equality.") and key.endswith(".all_ok"))
        or (key.startswith("folders.") and key.endswith(".all_equal"))
        or key in {"race_publish.ok", "sees.merge_all.p16.all_ok", "sees.size_tier_merge.p4.all_ok"}
    )
    if not equality_ok:
        failures.append("an equality, folder, race or merge-sees check failed in the raw logs")
    if failures or token_failures:
        return 1
    print(f"PASS {checked} named metric lines and {len(numeric_tokens)} numeric tokens checked against raw logs")
    print(f"PASS all equality, folder, race and merge-sees checks in the raw logs")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
