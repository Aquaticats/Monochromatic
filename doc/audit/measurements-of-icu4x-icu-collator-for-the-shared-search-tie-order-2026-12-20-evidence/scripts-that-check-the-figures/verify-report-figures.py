from pathlib import Path
import json
import re
import statistics
import sys

KEEP = Path("/home/user/temp/agent/measure-icu4x-collator-for-the-shared-search-tie-order-scratch/keep")
REPORT = Path("/home/user/Monochromatic/.claude/worktrees/pi-measure-icu4x-collator-for-the-shared-search-tie-order/doc/audit/measurements-of-icu4x-icu-collator-for-the-shared-search-tie-order-2026-12-20.md")

log_text = (KEEP / "measurements-1.log").read_text(encoding="utf-8")
log_lines = log_text.splitlines()

# Parse measurements log.
sizes = {}
sha_lines = {}
timing = {}
order_lines = {}
pairs = {}
hard_pairs = {}
hard_rows = {}
names_count = hard_count = None
names_sha = hard_sha = None
concurrency = None
in_table = False
stat_index = 0
for line in log_lines:
    if line.startswith("/opt/artifacts/"):
        parts = line.split()
        sizes[parts[0].split("/")[-1]] = int(parts[1])
    elif re.match(r"^[0-9a-f]{64}  /opt/artifacts/", line):
        digest, path = line.split()
        sha_lines[path.split("/")[-1]] = digest
    elif re.match(r"^[0-9a-f]{64}  /opt/icu4j/", line):
        digest, path = line.split()
        sha_lines[path.split("/")[-1]] = digest
    elif re.match(r"^[0-9a-f]{64}  /opt/provenance/", line):
        digest, path = line.split()
        sha_lines[path.split("/")[-1]] = digest
    elif line.startswith("TIMING "):
        fields = {k: v for k, _, v in (p.partition("=") for p in line.split()[1:])}
        timing[(fields["arm"], fields["task"], int(fields["names"]), int(fields["round"]))] = int(fields["elapsed_ns"])
    elif line.startswith("ORDER "):
        fields = {k: v for k, _, v in (p.partition("=") for p in line.split()[1:])}
        order_lines[fields["arm"]] = int(fields["value"])
    elif line.startswith("NAMES_COUNT "):
        names_count = int(line.split()[1])
    elif line.startswith("PAIR "):
        _, key, value = line.split()
        pairs[key] = int(value)
    elif line.startswith("HARD_CASES_COUNT "):
        hard_count = int(line.split()[1])
    elif line.startswith("HARD_PAIR "):
        _, key, value = line.split()
        hard_pairs[key] = int(value)
    elif line.startswith("CONCURRENCY "):
        concurrency = line
    elif line.startswith("GENERATED "):
        pass
    elif line.startswith("HARD_CASES_EXTRACTED "):
        pass
    elif line.startswith("HARD_CASE_TABLE_BEGIN"):
        in_table = True
    elif line.startswith("HARD_CASE_TABLE_END"):
        in_table = False
    elif in_table:
        if line.startswith("label\t"):
            continue
        label, pos_icu, pos_desktop, pos_icu4j, diff_pairs, escaped = line.split("\t")
        hard_rows[label] = (int(pos_icu), int(pos_desktop), int(pos_icu4j), diff_pairs, escaped)
    elif line.startswith("sha256 "):
        pass

# lines after sha256sum in log
for index, line in enumerate(log_lines):
    if line == "f41127a1a6fcff358d61a06c62efd52df00d489cbf8a0e09d47566965c3e6036  /tmp/names.txt":
        names_sha = line.split()[0]
    if line == "cca0384c72b70cd9d32e2453eeda1990e6441515fd88932eeea90b75a08cae17  /tmp/hard.txt":
        hard_sha = line.split()[0]

expected = []
host_with = sizes["search_tie_key_with-x86_64-unknown-linux-gnu.so"]
host_without = sizes["search_tie_key_without-x86_64-unknown-linux-gnu.so"]
android_with = sizes["search_tie_key_with-aarch64-linux-android.so"]
android_without = sizes["search_tie_key_without-aarch64-linux-android.so"]
expected.append(f"size x86_64-unknown-linux-gnu with={host_with} without={host_without} difference={host_with - host_without}")
expected.append(f"size aarch64-linux-android with={android_with} without={android_without} difference={android_with - android_without}")
expected.append(f"names count={names_count} sha256={names_sha}")
expected.append(f"hard_cases count={hard_count} sha256={hard_sha}")
expected.append(f"order generated candidate_vs_desktop={pairs['candidate_vs_desktop']} candidate_vs_icu4j={pairs['candidate_vs_icu4j']} desktop_vs_icu4j={pairs['desktop_vs_icu4j']}")
expected.append(f"order hard_cases candidate_vs_desktop={hard_pairs['candidate_vs_desktop']} candidate_vs_icu4j={hard_pairs['candidate_vs_icu4j']} desktop_vs_icu4j={hard_pairs['desktop_vs_icu4j']}")
for task, names in [("keygen", 1000000), ("sort", 500), ("sort", 100000)]:
    for arm in ["desktop", "icu", "icu4j"]:
        vals = [timing[(arm, task, names, r)] for r in range(1, 6)]
        lo, hi, med = min(vals), max(vals), statistics.median(vals)
        expected.append(
            f"timing {task} {names} {arm} min_ns={lo} max_ns={hi} median_ns={med:.0f} "
            f"spread_max_over_min={hi/lo:.4f} spread_percent={(hi/lo-1)*100:.2f}"
        )
    for arm in ["icu", "icu4j"]:
        ratios = [timing[(arm, task, names, r)] / timing[("desktop", task, names, r)] for r in range(1, 6)]
        expected.append(
            f"ratio {task} {names} {arm}_vs_desktop min={min(ratios):.4f} max={max(ratios):.4f} median={statistics.median(ratios):.4f}"
        )
expected.append(
    f"concurrency send_sync=yes lock_used=no threads=4 rounds_per_thread=20 sample_names=5000 checksum=3885257882509312212"
)
expected.append(f"sha256 icu4j_jar={sha_lines['icu4j-79.1.jar']}")
expected.append(f"sha256 icu_collator_2.4.0_crate={sha_lines['icu_collator-2.4.0.crate']}")
expected.append(f"sha256 icu_collator_2.4.1_crate={sha_lines['icu_collator-2.4.1.crate']}")

# Provenance and versions from other logs.
provenance_text = "\n".join(log_lines)
assert '"status": "diverged"' in provenance_text
assert '"ahead_by": 3' in provenance_text
assert '"behind_by": 148' in provenance_text
assert '"status": "behind"' in provenance_text
assert '"behind_by": 5' in provenance_text
assert "registry-src-matches-archive=yes" in provenance_text
cldr_text = (KEEP / "icu4j-cldr.log").read_text(encoding="utf-8")
assert "ICU4J_VERSION 79.1.0.0" in cldr_text
assert "ICU4J_CLDR 49.0.0.0" in cldr_text
assert "ICU4J_UNICODE 18.0.0.0" in log_text
expected.append("versions icu4j=79.1.0.0 cldr=49.0.0.0 unicode=18.0.0.0")
expected.append("provenance named_commit=3d5634b4091910082a0ef19ac96e47a65cb10a85 on_main=no on_release_2_4=yes commits_from_tag=7")

image_text = (KEEP / "image-inspect.json").read_text(encoding="utf-8")
image_data = json.loads(image_text[image_text.index("["):])
by_tag = {}
for entry in image_data:
    for tag in entry.get("RepoTags") or []:
        by_tag[tag] = entry
final_image = by_tag["localhost/icu-collator-measure-20261220:latest"]
base_image = by_tag["docker.io/cachyos/cachyos-v4:latest"]
expected.append(
    f"image final_digest={final_image['Digest']} base_digest={base_image['Digest']} final_id={final_image['Id']}"
)

if "--print-block" in sys.argv:
    for line in expected:
        print(line)
    sys.exit(0)

report = REPORT.read_text(encoding="utf-8")

def normal(text):
    return re.sub(r"\s+", " ", text).strip()

report_normal = normal(report)

block_match = re.search(r"```text\n.*?# figures:begin\n(.*?)\n# figures:end\n```", report, re.S)
if not block_match:
    print("FAIL: figures block not found in report")
    sys.exit(1)
report_block_lines = block_match.group(1).splitlines()
if report_block_lines != expected:
    print("FAIL: figures block differs from raw log")
    for line in expected:
        if line not in report_block_lines:
            print("missing:", line)
    for line in report_block_lines:
        if line not in expected:
            print("extra:", line)
    sys.exit(1)

# Check prose references for the main figures.
prose_checks = [
    f"with candidate {host_with} bytes, without candidate {host_without} bytes, difference {host_with - host_without} bytes",
    f"with candidate {android_with} bytes, without candidate {android_without} bytes, difference {android_with - android_without} bytes",
    f"candidate vs desktop differing positions: {pairs['candidate_vs_desktop']}; candidate vs ICU4J: {pairs['candidate_vs_icu4j']}; desktop vs ICU4J: {pairs['desktop_vs_icu4j']}",
    f"candidate vs desktop differing positions: {hard_pairs['candidate_vs_desktop']}; candidate vs ICU4J: {hard_pairs['candidate_vs_icu4j']}; desktop vs ICU4J: {hard_pairs['desktop_vs_icu4j']}",
]
for phrase in prose_checks:
    if normal(phrase) not in report_normal:
        print("FAIL: prose phrase not found:", phrase)
        sys.exit(1)

# Check hard case bullets.
differ_count = 0
same_count = 0
for label, (pos_icu, pos_desktop, pos_icu4j, diff_pairs, escaped) in sorted(hard_rows.items()):
    bullet = f"- `{label}` (`{escaped}`): candidate {pos_icu}, desktop {pos_desktop}, ICU4J {pos_icu4j}"
    if normal(bullet) not in report_normal:
        print("FAIL: hard case bullet not found:", bullet)
        sys.exit(1)
    if diff_pairs == "none":
        same_count += 1
    else:
        differ_count += 1
if differ_count != hard_pairs["candidate_vs_desktop"] or same_count + differ_count != hard_count:
    print("FAIL: hard case counts disagree")
    sys.exit(1)

# Check quoted failure lines against the failure logs.
failure_quotes = [
    ("image-build-2.log", "fatal: could not create leading directories of '/src/icu4x': Permission denied"),
    ("image-build-3.log", "fatal: could not create work tree dir '/opt/icu4x-repo': Permission denied"),
    ("image-build-4.log", "fatal: could not create work tree dir '/var/lib/icu4x-repo': Permission denied"),
]
for log_name, quote in failure_quotes:
    if quote not in (KEEP / log_name).read_text(encoding="utf-8"):
        print("FAIL: quote not in source log:", log_name, quote)
        sys.exit(1)
    if quote not in report:
        print("FAIL: quote not in report:", quote)
        sys.exit(1)

print(f"PASS: report figures match raw output; sizes checked; timings checked; order counts checked; hard cases checked ({differ_count} differing, {same_count} agreeing); quotes checked")
