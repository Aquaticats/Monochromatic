#!/usr/bin/env python3
"""Compare the proposal's figures and source quotes with the raw logs and source files.

Usage: python3 verify-figures.py <proposal.md> [logs-dir] [uniffi-rs-dir]
"""

from __future__ import annotations

import re
import statistics
import sys
from pathlib import Path


def parse_log(path: Path) -> dict:
    data: dict = {"arrays": {}, "images": {}}
    for line in path.read_text().splitlines():
        parts = line.split("\t")
        tag = parts[0]
        if tag == "COLD":
            kv = dict(item.split("=") for item in parts[1:])
            key = "whole" if "whole_search_k_ms" in kv else "parts"
            data[f"cold_{key}_k_ms"] = float(kv[f"{key}_search_k_ms"])
        elif tag == "COPY":
            kv = dict(item.split("=") for item in parts[1:])
            for key, value in kv.items():
                try:
                    data[f"copy_{key}"] = float(value)
                except ValueError:
                    pass
        elif tag == "COLD2":
            kv = dict(item.split("=") for item in parts[1:])
            for key, value in kv.items():
                try:
                    data["cold2_" + key] = float(value)
                except ValueError:
                    pass
        elif tag == "MERGE":
            kv = dict(item.split("=") for item in parts[1:])
            label = kv["label"]
            for key, value in kv.items():
                if key == "label":
                    continue
                data["merge_" + label + "_" + key] = int(value)
        elif tag == "INFO":
            for item in parts[1:]:
                if "=" not in item:
                    continue
                key, value = item.split("=", 1)
                try:
                    data.setdefault("info_" + key, []).append(float(value))
                except ValueError:
                    pass
        elif tag == "SUMMARY":
            data.setdefault("summary_" + parts[1], []).append(dict(it.split("=") for it in parts[2:]))
        elif tag in ("RATIO", "DIFF"):
            data["arrays"][tag + ":" + parts[1]] = [float(x) for x in parts[2].split(",")]
        elif len(parts) >= 2:
            try:
                data["arrays"][tag] = [float(x) for x in parts[1].split(",")]
            except ValueError:
                pass
    return data


def median(values: list[float]) -> float:
    return statistics.median(values)


def fmt(value: float) -> str:
    if float(value).is_integer() and abs(value) >= 1000:
        return str(int(round(value)))
    return f"{value:.3f}"


def pool(parsed: list[dict], tag: str) -> list[float]:
    values: list[float] = []
    for run in parsed:
        values.extend(run["arrays"].get(tag, []))
    return values


def old_metrics(parsed: list[dict]) -> dict[str, str]:
    m: dict[str, str] = {}
    for key, tag in [
        ("push_batch_65536", "PUSH_BATCH_65536_MS"),
        ("push_batch_remainder", "PUSH_BATCH_REMAINDER_MS"),
        ("warm_step", "WARM_STEP_MS"),
        ("whole_search_k_warm", "WHOLE_SEARCH_K_WARM_MS"),
        ("whole_search_ka", "WHOLE_SEARCH_KA_MS"),
        ("whole_search_kal", "WHOLE_SEARCH_KAL_MS"),
        ("whole_search_eight", "WHOLE_SEARCH_EIGHT_MS"),
        ("whole_search_no_match", "WHOLE_SEARCH_NO_MATCH_MS"),
        ("parts_search_k_warm", "PARTS_SEARCH_K_WARM_MS"),
        ("parts_search_ka", "PARTS_SEARCH_KA_MS"),
        ("parts_search_kal", "PARTS_SEARCH_KAL_MS"),
        ("parts_search_eight", "PARTS_SEARCH_EIGHT_MS"),
        ("parts_search_no_match", "PARTS_SEARCH_NO_MATCH_MS"),
        ("today_overlap_read_wait", "TODAY_OVERLAP_READ_WAIT_MS"),
        ("today_overlap_search_total", "TODAY_OVERLAP_SEARCH_TOTAL_MS"),
        ("today_overlap_write_hold", "TODAY_OVERLAP_WRITE_HOLD_MS"),
        ("today_scan_read_wait", "TODAY_SCAN_READ_WAIT_MS"),
        ("today_scan_search_total", "TODAY_SCAN_SEARCH_TOTAL_MS"),
        ("today_scan_search_compute", "TODAY_SCAN_SEARCH_COMPUTE_MS"),
        ("today_scan_write_wait", "TODAY_SCAN_WRITE_WAIT_MS"),
        ("today_scan_write_hold", "TODAY_SCAN_WRITE_HOLD_MS"),
    ]:
        values = pool(parsed, tag)
        m[f"{key}_min_ms"] = fmt(min(values))
        m[f"{key}_median_ms"] = fmt(median(values))
        m[f"{key}_max_ms"] = fmt(max(values))

    whole_cold = [run["cold_whole_k_ms"] for run in parsed]
    parts_cold = [run["cold_parts_k_ms"] for run in parsed]
    m["whole_search_k_cold_median_ms"] = fmt(median(whole_cold))
    m["parts_search_k_cold_median_ms"] = fmt(median(parts_cold))

    copy_total = [run["copy_whole_index_rebuild_append_total_ms"] for run in parsed]
    copy_push = [run["copy_push_after_copy_ms"] for run in parsed]
    copy_plus = [run["copy_copy_plus_push_ms"] for run in parsed]
    m["copy_whole_index_min_ms"] = fmt(min(copy_total))
    m["copy_whole_index_median_ms"] = fmt(median(copy_total))
    m["copy_whole_index_max_ms"] = fmt(max(copy_total))
    m["copy_push_after_copy_median_ms"] = fmt(median(copy_push))
    m["copy_plus_push_median_ms"] = fmt(median(copy_plus))

    heap_values = [run["copy_heap_bytes"] for run in parsed]
    assert len(set(heap_values)) == 1
    m["index_heap_bytes"] = str(int(heap_values[0]))

    baseline = pool(parsed, "BASELINE_WHOLE_SEARCH_KA_MS")
    m["baseline_pooled_min_ms"] = fmt(min(baseline))
    m["baseline_pooled_median_ms"] = fmt(median(baseline))
    m["baseline_pooled_max_ms"] = fmt(max(baseline))
    for index, run in enumerate(parsed, start=1):
        m[f"baseline_run{index}_median_ms"] = fmt(median(run["arrays"]["BASELINE_WHOLE_SEARCH_KA_MS"]))
    return m


def resumed_metrics(parsed: list[dict]) -> dict[str, str]:
    m: dict[str, str] = {}
    for index, run in enumerate(parsed, start=1):
        summary = run["summary_resume_baseline_whole_ka"][0]
        m[f"resume_baseline_run{index}_median_ms"] = fmt(float(summary["median"]))
    baseline = pool(parsed, "RESUME_BASELINE_WHOLE_KA_MS")
    m["resume_baseline_pooled_min_ms"] = fmt(min(baseline))
    m["resume_baseline_pooled_median_ms"] = fmt(median(baseline))
    m["resume_baseline_pooled_max_ms"] = fmt(max(baseline))

    for arm, label in [("PARTS16", "parts16"), ("PARTS100", "parts100")]:
        for q, ql in [("K", "k"), ("KA", "ka"), ("KAL", "kal"), ("EIGHT", "eight"), ("NO_MATCH", "no_match")]:
            control = pool(parsed, f"{arm}_CONTROL_{q}_MS")
            test = pool(parsed, f"{arm}_{q}_MS")
            ratios = pool(parsed, f"RATIO:{arm}_{q}_MS_over_{arm}_CONTROL_{q}_MS")
            diffs = pool(parsed, f"DIFF:{arm}_{q}_MS_minus_{arm}_CONTROL_{q}_MS")
            m[f"{label}_{ql}_control_median_ms"] = fmt(median(control))
            m[f"{label}_{ql}_median_ms"] = fmt(median(test))
            m[f"{label}_{ql}_ratio_median"] = fmt(median(ratios))
            m[f"{label}_{ql}_ratio_min"] = fmt(min(ratios))
            m[f"{label}_{ql}_ratio_max"] = fmt(max(ratios))
            m[f"{label}_{ql}_diff_median_ms"] = fmt(median(diffs))

    for old_key, new_key in [
        ("whole_for_parts16_k_ms", "whole_for_parts16_cold_k_median_ms"),
        ("parts16_k_ms", "parts16_cold_k_median_ms"),
        ("merged16_k_ms", "merged16_cold_k_median_ms"),
        ("whole_for_parts100_k_ms", "whole_for_parts100_cold_k_median_ms"),
        ("parts100_k_ms", "parts100_cold_k_median_ms"),
        ("merged100_k_ms", "merged100_cold_k_median_ms"),
        ("owner_direct_k_ms", "owner_direct_cold_k_median_ms"),
        ("owner_remote_k_ms", "owner_remote_cold_k_median_ms"),
        ("owner_remote_compute_k_ms", "owner_remote_compute_cold_k_median_ms"),
    ]:
        values = [run["cold2_" + old_key] for run in parsed]
        m[new_key] = fmt(median(values))

    for tag, label in [("MERGE16_TIME_MS", "merge16"), ("MERGE100_TIME_MS", "merge100")]:
        values = pool(parsed, tag)
        m[f"{label}_time_min_ms"] = fmt(min(values))
        m[f"{label}_time_median_ms"] = fmt(median(values))
        m[f"{label}_time_max_ms"] = fmt(max(values))
    for label in ["merge16", "merge100"]:
        for key in ["parts_count", "parts_heap_bytes", "merged_heap_bytes", "both_heap_bytes"]:
            m[f"{label}_{key}"] = str(parsed[0]["merge_" + label + "_" + key])

    for arm, label in [("MERGED16", "merged16"), ("MERGED100", "merged100")]:
        for q, ql in [("K", "k"), ("KA", "ka"), ("KAL", "kal"), ("EIGHT", "eight"), ("NO_MATCH", "no_match")]:
            control = pool(parsed, f"{arm}_CONTROL_{q}_MS")
            test = pool(parsed, f"{arm}_{q}_MS")
            ratios = pool(parsed, f"RATIO:{arm}_{q}_MS_over_{arm}_CONTROL_{q}_MS")
            m[f"{label}_{ql}_control_median_ms"] = fmt(median(control))
            m[f"{label}_{ql}_median_ms"] = fmt(median(test))
            m[f"{label}_{ql}_ratio_median"] = fmt(median(ratios))

    for q, ql in [("K", "k"), ("KA", "ka"), ("KAL", "kal"), ("EIGHT", "eight"), ("NO_MATCH", "no_match")]:
        direct = pool(parsed, f"OWNER_DIRECT_BEFORE_{q}_MS")
        roundtrip = pool(parsed, f"OWNER_REMOTE_ROUNDTRIP_{q}_MS")
        compute = pool(parsed, f"OWNER_OWNER_COMPUTE_{q}_MS")
        overhead = pool(parsed, f"OWNER_OVERHEAD_{q}_MS")
        m[f"owner_direct_before_{ql}_median_ms"] = fmt(median(direct))
        m[f"owner_remote_{ql}_roundtrip_median_ms"] = fmt(median(roundtrip))
        m[f"owner_{ql}_compute_median_ms"] = fmt(median(compute))
        m[f"owner_{ql}_overhead_median_ms"] = fmt(median(overhead))
        m[f"owner_{ql}_overhead_min_ms"] = fmt(min(overhead))
        m[f"owner_{ql}_overhead_max_ms"] = fmt(max(overhead))
    all_overheads: list[float] = []
    for q in ["K", "KA", "KAL", "EIGHT", "NO_MATCH"]:
        all_overheads.extend(pool(parsed, f"OWNER_OVERHEAD_{q}_MS"))
    m["owner_overhead_min_ms"] = fmt(min(all_overheads))
    m["owner_overhead_median_ms"] = fmt(median(all_overheads))
    m["owner_overhead_max_ms"] = fmt(max(all_overheads))
    return m


def real_library_metrics(proposal: Path) -> dict[str, str]:
    source = proposal.parent / "music-player-shared-search-on-uniffis-jni-backend" / "triple-buckets-on-the-real-library-2026-12-20.md"
    text = source.read_text()
    paths_match = re.search(r"This run used ([0-9,]+) paths\.", text)
    append_match = re.search(
        r"Append,\s+one call,\s+pairs arm:\s+median ([0-9.]+) ms,\s+range ([0-9.]+) to ([0-9.]+) ms",
        text,
    )
    size_match = re.search(r"Index size,\s+pairs arm:\s+([0-9,]+) bytes\.", text)
    query_match = re.search(r"all real-library query times lie between ([0-9.]+) and ([0-9.]+) ms", text)
    if not all([paths_match, append_match, size_match, query_match]):
        raise SystemExit("could not read real-library values from triple-buckets record")
    return {
        "real_library_paths": paths_match.group(1).replace(",", ""),
        "real_library_append_min_ms": append_match.group(2),
        "real_library_append_median_ms": append_match.group(1),
        "real_library_append_max_ms": append_match.group(3),
        "real_library_index_bytes": size_match.group(1).replace(",", ""),
        "real_library_query_min_ms": query_match.group(1),
        "real_library_query_max_ms": query_match.group(2),
    }


def check_metric_lines(doc: str, metrics: dict[str, str]) -> list[str]:
    errors: list[str] = []
    pattern = re.compile(r"^- `([a-z0-9_]+)` = ([0-9][0-9.,]*)(?: (?:ms|bytes))?$")
    found: dict[str, str] = {}
    for line in doc.splitlines():
        match = pattern.match(line)
        if not match:
            continue
        key = match.group(1)
        value = match.group(2).replace(",", "")
        if key in found and found[key] != value:
            errors.append(f"doc metric key appears twice with different values: {key}")
        found[key] = value
    for key, value in found.items():
        if key not in metrics:
            errors.append(f"doc metric key not in sources: {key} = {value}")
        elif metrics[key] != value:
            errors.append(f"doc {key} = {value}, sources give {metrics[key]}")
    return errors


def check_prose_units(doc: str, allowed: set[str]) -> list[str]:
    errors: list[str] = []
    in_fence = False
    number = re.compile(r"(?<![A-Za-z0-9_.])(\d{1,3}(?:,\d{3})+|\d+)(?:\.(\d+))?")
    for line_no, line in enumerate(doc.splitlines(), start=1):
        if line.startswith("```"):
            in_fence = not in_fence
            continue
        if in_fence:
            continue
        cleaned = line.replace("0.33.0", "")
        for match in number.finditer(cleaned):
            rest = cleaned[match.end():]
            token = match.group(0)
            if re.match(r"^\s*(ms|bytes)\b", rest):
                normalized = token.replace(",", "")
                if normalized not in allowed:
                    errors.append(f"line {line_no}: {token} with unit not in sources: {line.strip()}")
    return errors


def check_quotes(doc: str, uniffi_dir: Path) -> list[str]:
    errors: list[str] = []
    lines = doc.splitlines()
    index = 0
    while index < len(lines):
        line = lines[index]
        if not line.startswith("```"):
            index += 1
            continue
        fence_start = index
        index += 1
        block: list[str] = []
        while index < len(lines) and not lines[index].startswith("```"):
            block.append(lines[index])
            index += 1
        index += 1
        if not block:
            continue
        header = block[0]
        match = re.match(r"^// mozilla/uniffi-rs v0\.33\.0 ([^:]+):(\d+)(?:-(\d+))?$", header)
        if not match:
            continue
        rel, start_s, end_s = match.group(1), match.group(2), match.group(3)
        start = int(start_s)
        end = int(end_s) if end_s else start
        quoted = block[1:]
        source_path = uniffi_dir / rel
        if not source_path.exists():
            errors.append(f"fence at line {fence_start + 1}: missing source {source_path}")
            continue
        source_lines = source_path.read_text().splitlines()
        expected = source_lines[start - 1:end]
        if len(quoted) != len(expected):
            errors.append(
                f"fence at line {fence_start + 1}: {rel}:{start}-{end} has {len(expected)} lines, quoted {len(quoted)}"
            )
            continue
        for offset, (want, got) in enumerate(zip(expected, quoted)):
            if want != got:
                errors.append(
                    f"fence at line {fence_start + 1}: {rel}:{start + offset} differs:\n"
                    f"  source: {want!r}\n  quoted: {got!r}"
                )
    return errors


def main() -> int:
    doc_path = Path(sys.argv[1])
    logs_dir = Path(sys.argv[2]) if len(sys.argv) > 2 else Path(__file__).resolve().parent
    uniffi_dir = Path(sys.argv[3]) if len(sys.argv) > 3 else (logs_dir.parent / "uniffi-rs")
    old_logs = sorted(logs_dir.glob("run-*.log"))
    new_logs = sorted(logs_dir.glob("resume3-run-*.log"))
    if not old_logs or not new_logs:
        print(f"missing logs: old={len(old_logs)} new={len(new_logs)}", file=sys.stderr)
        return 2
    old_parsed = [parse_log(path) for path in old_logs]
    new_parsed = [parse_log(path) for path in new_logs]
    metrics = {}
    metrics.update(old_metrics(old_parsed))
    metrics.update(resumed_metrics(new_parsed))
    metrics.update(real_library_metrics(doc_path))
    doc = doc_path.read_text()

    errors: list[str] = []
    errors.extend(check_metric_lines(doc, metrics))

    allowed = {value.replace(",", "") for value in metrics.values()}
    for run in old_parsed:
        scan_waits = run["arrays"]["TODAY_SCAN_READ_WAIT_MS"]
        allowed.add(fmt(max(scan_waits)))
        allowed.add(fmt(median(scan_waits)))
        allowed.add(str(len(scan_waits)))
        allowed.add(str(sum(1 for w in scan_waits if w > 0)))
        for tag in [
            "TODAY_SCAN_SEARCH_TOTAL_MS",
            "TODAY_SCAN_SEARCH_COMPUTE_MS",
            "TODAY_SCAN_WRITE_WAIT_MS",
            "TODAY_SCAN_WRITE_HOLD_MS",
        ]:
            allowed.add(fmt(median(run["arrays"][tag])))
            allowed.add(fmt(max(run["arrays"][tag])))
        allowed.add(fmt(median(run["arrays"]["BASELINE_WHOLE_SEARCH_KA_MS"])))
    errors.extend(check_prose_units(doc, allowed))
    errors.extend(check_quotes(doc, uniffi_dir))

    if errors:
        for error in errors:
            print("FAIL:", error)
        return 1
    print(f"OK: {len(metrics)} metrics checked against {len(old_logs)} old and {len(new_logs)} resumed logs and the triple-buckets record; quotes match source")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
