#!/usr/bin/env python3
"""Verify the measurement record's figures and quotations against the raw outputs."""

import json
import re
import statistics
import sys
from pathlib import Path

EVIDENCE = Path(__file__).resolve().parent.parent
RECORD = EVIDENCE.parent / "measurements-of-icu4x-icu-collator-against-what-ships-2026-12-20.md"


def normalized(text):
    text = re.sub(r"\s+", " ", text).strip()
    text = re.sub(r"\s+([.,;:()])", r"\1", text)
    text = re.sub(r"([(])\s+", r"\1", text)
    return text


log_path = EVIDENCE / "measurements-3.txt"
log_lines = log_path.read_text(encoding="utf-8").splitlines()

sizes = {}
timing = {}
shortcut = None
root_data = None
root_macros = None
names_info = {}
narrow_order = {}
narrow_keyhash = {}
pairs = {}
current_pair_list = None
versions = {}
image_icu4j = None
for line in log_lines:
    if line.startswith("/opt/artifacts/"):
        parts = line.split()
        sizes[parts[0].split("/")[-1]] = int(parts[1])
    elif line.startswith("SHORTCUT "):
        fields = {k: v for k, _, v in (p.partition("=") for p in line.split()[1:])}
        shortcut = fields
    elif line.startswith("ROOT_DATA "):
        fields = {k: v for k, _, v in (p.partition("=") for p in line.split()[1:])}
        root_data = (int(fields["files"]), int(fields["bytes"]))
    elif line.startswith("ROOT_DATA_MACROS "):
        fields = {k: v for k, _, v in (p.partition("=") for p in line.split()[1:])}
        root_macros = int(fields["count"])
    elif line.startswith("TIMING "):
        fields = {k: v for k, _, v in (p.partition("=") for p in line.split()[1:])}
        timing[(fields["arm"], fields["task"], int(fields["names"]), int(fields["round"]))] = int(
            fields["elapsed_ns"]
        )
    elif line.startswith("KEY_HASH "):
        fields = {k: v for k, _, v in (p.partition("=") for p in line.split()[1:])}
        narrow_keyhash[(fields["tag"], int(fields["names"]))] = int(fields["value"])
    elif line.startswith("ORDER_EQUAL "):
        fields = {k: v for k, _, v in (p.partition("=") for p in line.split()[1:])}
        narrow_order[int(fields["names"])] = (fields["equal"] == "true", fields["a"], fields["b"])
    elif line.startswith("PAIR_COUNTS ") or line.startswith("PAIR_COUNTS_ICU4J "):
        fields = {k: v for k, _, v in (p.partition("=") for p in line.split()[1:])}
        current_pair_list = fields["list"]
    elif line.startswith("INVERSIONS "):
        fields = {k: v for k, _, v in (p.partition("=") for p in line.split()[1:])}
        pairs[(current_pair_list, fields["a"], fields["b"])] = (
            int(fields["names"]),
            int(fields["total_pairs"]),
            int(fields["different_pairs"]),
        )
    elif line.startswith("ICU4J_FIELD ICU_VERSION "):
        versions["icu4j"] = line.split()[-1]
    elif line.startswith("ICU4J_UNICODE "):
        versions["unicode"] = line.split()[-1]
    elif re.match(r"^[0-9a-f]{64}  /tmp/(titles|hard)", line):
        digest, path = line.split()
        name = path.rsplit("/", 1)[-1].replace(".txt", "")
        names_info.setdefault(name, {})["sha256"] = digest
    elif re.match(r"^\d+ /tmp/(titles|hard)", line):
        count, path = line.split()
        name = path.rsplit("/", 1)[-1].replace(".txt", "")
        names_info.setdefault(name, {})["count"] = int(count)

summary = {}
pair_diff_seen = {}
for line in log_lines:
    if line.startswith("LIST_DIFF "):
        fields = {k: v for k, _, v in (p.partition("=") for p in line.split()[1:])}
        pair_diff_seen[(fields["list"], fields["a"], fields["b"])] = (
            int(fields["names"]),
            int(fields["total_pairs"]),
            int(fields["different_pairs"]),
        )

image_text = (EVIDENCE / "image-inspect.txt").read_text(encoding="utf-8")
image_data = json.loads(image_text[image_text.index("["):])
by_tag = {}
for entry in image_data:
    for tag in entry.get("RepoTags") or []:
        by_tag[tag] = entry
final_image = by_tag["localhost/icu-collator-against-ships-20261220:latest"]
base_image = by_tag["docker.io/cachyos/cachyos-v4:latest"]

expected = []
expected.append(
    f"shortcut usable={shortcut['usable']} ascii_non_ignored={shortcut['ascii_non_ignored']} "
    f"ascii_count={shortcut['ascii_count']}"
)
expected.append(f"root_data files={root_data[0]} bytes={root_data[1]}")

for target, suffix in [
    ("x86_64-unknown-linux-gnu", "x86_64-unknown-linux-gnu"),
    ("aarch64-linux-android", "aarch64-linux-android"),
]:
    full_with = sizes[f"search_tie_key_with-{suffix}.so"]
    full_without = sizes[f"search_tie_key_without-{suffix}.so"]
    root_with = sizes[f"search_tie_key_with_root-{suffix}.so"]
    root_without = sizes[f"search_tie_key_without-{suffix}.so"]
    expected.append(
        f"size {target} full_with={full_with} full_without={full_without} "
        f"full_difference={full_with - full_without} root_with={root_with} "
        f"root_without={root_without} root_difference={root_with - root_without}"
    )
    expected.append(
        f"size_reduction {target} full_difference_minus_root_difference="
        f"{(full_with - full_without) - (root_with - root_without)}"
    )

for name in ["titles", "titles-500", "titles-100k", "hard101", "hard331"]:
    expected.append(
        f"names {name} count={names_info[name]['count']} sha256={names_info[name]['sha256']}"
    )

arms = ["desktop", "icu", "android"]
tasks = [("keygen", 1000000), ("sort", 500), ("sort", 100000)]
for task, count in tasks:
    for arm in arms:
        values = [timing[(arm, task, count, r)] for r in range(1, 6)]
        lo, hi, med = min(values), max(values), statistics.median(values)
        expected.append(
            f"timing {task} {count} {arm} min_ns={lo} max_ns={hi} median_ns={med:.0f} "
            f"spread_max_over_min={hi/lo:.4f} spread_percent={(hi/lo-1)*100:.2f}"
        )
    for left, right, label in [
        ("icu", "desktop", "icu_vs_desktop"),
        ("android", "desktop", "android_vs_desktop"),
        ("icu", "android", "icu_vs_android"),
    ]:
        ratios = [
            timing[(left, task, count, r)] / timing[(right, task, count, r)]
            for r in range(1, 6)
        ]
        expected.append(
            f"ratio {task} {count} {label} min={min(ratios):.4f} max={max(ratios):.4f} "
            f"median={statistics.median(ratios):.4f}"
        )

for name, count in [("titles", 1000000), ("hard101", 101), ("hard331", 331)]:
    full_value = narrow_keyhash[("full", count)]
    root_value = narrow_keyhash[("root", count)]
    equal_key = full_value == root_value
    equal_order, tag_a, tag_b = narrow_order[count]
    expected.append(
        f"narrowing {name} keyhash_full={full_value} keyhash_root={root_value} "
        f"keyhash_equal={str(equal_key).lower()} order_equal={str(equal_order).lower()}"
    )

pair_lists = ["titles", "titles-500", "titles-100k", "hard101", "hard331"]
pair_pairs = [
    ("icu", "desktop", "icu_desktop"),
    ("icu", "android", "icu_android"),
    ("desktop", "android", "desktop_android"),
]
for name in pair_lists:
    for left, right, label in pair_pairs:
        n, total, different = pairs[(name, left, right)]
        expected.append(
            f"pairs {name} {label} total={total} different={different}"
        )
for name in ["hard101", "hard331"]:
    for left, right, label in [
        ("icu", "icu4j", "icu_icu4j"),
        ("android", "icu4j", "android_icu4j"),
    ]:
        n, total, different = pairs[(name, left, right)]
        expected.append(f"pairs {name} {label} total={total} different={different}")

expected.append(f"versions icu4j={versions['icu4j']} unicode={versions['unicode']}")
expected.append(
    f"image final_digest={final_image['Digest']} base_digest={base_image['Digest']} "
    f"final_id={final_image['Id']}"
)

for key, seen in pair_diff_seen.items():
    if key in pairs and pairs[key] != seen:
        print(f"FAIL: LIST_DIFF differs from INVERSIONS for {key}: {seen} vs {pairs[key]}")
        sys.exit(1)

if "--print" in sys.argv:
    for line in expected:
        print(line)
    sys.exit(0)

record = RECORD.read_text(encoding="utf-8")
block_match = re.search(
    r"```text\n.*?# figures:begin\n(.*?)\n# figures:end\n```", record, re.S
)
if not block_match:
    print("FAIL: figures block not found in record")
    sys.exit(1)
record_block_lines = block_match.group(1).splitlines()
if record_block_lines != expected:
    print("FAIL: figures block differs from raw output")
    for line in expected:
        if line not in record_block_lines:
            print("missing:", line)
    for line in record_block_lines:
        if line not in expected:
            print("extra:", line)
    sys.exit(1)

quotes_match = re.search(
    r"```text\n.*?# quotes:begin\n(.*?)\n# quotes:end\n```", record, re.S
)
if not quotes_match:
    print("FAIL: quotes block not found in record")
    sys.exit(1)
record_normal = normalized(record)
for line in quotes_match.group(1).splitlines():
    source_name, tab, literal = line.partition("\t")
    if not tab:
        print(f"FAIL: quote line lacks a tab: {line!r}")
        sys.exit(1)
    source_text = normalized((EVIDENCE / source_name).read_text(encoding="utf-8"))
    literal_normal = normalized(literal)
    if literal_normal not in source_text:
        print(f"FAIL: quote not in {source_name}: {literal!r}")
        sys.exit(1)
    if literal_normal not in record_normal:
        print(f"FAIL: quote not in record: {literal!r}")
        sys.exit(1)

print("PASS: figures block matches raw output")
print("PASS: pair counts and Python analysis agree")
print("PASS: quotations match their evidence files")
for line in expected:
    print(line)
