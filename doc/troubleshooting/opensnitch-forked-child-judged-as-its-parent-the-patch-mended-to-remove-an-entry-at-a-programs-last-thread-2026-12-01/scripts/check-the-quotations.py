#!/usr/bin/env python3
"""check-the-quotations: every quotation of another project's file, checked.

usage: check-the-quotations.py [--fetched <folder>]

The README quotes lines of three projects this repository does not own: the
Linux kernel's `kernel/exit.c` and `include/trace/events/sched.h`, and
OpenSnitch's `ebpf_prog/opensnitch-procs.c`.  Each quotation names the file, the
ref and the line numbers it was copied from.  This script fetches each file at
that ref with `gh api`, reads the lines the README names, and compares them with
the words the README quotes, so a reader can tell a copied line from a
remembered one.

The files are fetched once into a folder given by --fetched (the default is the
run's scratch folder), so a second run makes no network request.  The SHA-256 of
each fetched file is printed, and it is the file the checks were made against.

Exit status 0 when every quotation matches, 1 when one does not, 2 when a file
could not be fetched or a quotation could not be located in the README.
"""
import base64
import hashlib
import json
import os
import re
import subprocess
import sys

SOURCES = {
    "kernel-exit-v7.0": ("torvalds/linux", "kernel/exit.c", "v7.0"),
    "kernel-sched-v7.0": ("torvalds/linux", "include/trace/events/sched.h", "v7.0"),
    "kernel-exit-v6.16": ("torvalds/linux", "kernel/exit.c", "v6.16"),
    "kernel-sched-v6.16": ("torvalds/linux", "include/trace/events/sched.h", "v6.16"),
    "kernel-sched-v6.15": ("torvalds/linux", "include/trace/events/sched.h", "v6.15"),
    "kernel-exit-v6.0": ("torvalds/linux", "kernel/exit.c", "v6.0"),
    "kernel-sched-v6.0": ("torvalds/linux", "include/trace/events/sched.h", "v6.0"),
    "opensnitch-procs-master": (
        "evilsocket/opensnitch",
        "ebpf_prog/opensnitch-procs.c",
        "a1353848ba1b660320e90cefea782c3fba272c00",
    ),
    "opensnitch-procs-v1.8.0": (
        "evilsocket/opensnitch",
        "ebpf_prog/opensnitch-procs.c",
        "b404c4c6316760fa7bc415509d3f8d747f7dc9cc",
    ),
}

# What: the quotations of other projects, each as the README writes it.
# Why: a quotation is checked where the README names it, so a line number that
# drifts with a refetch fails the check instead of passing on a near match.
QUOTATIONS = [
    ("kernel-exit-v7.0", 923, "group_dead = atomic_dec_and_test(&tsk->signal->live);"),
    ("kernel-exit-v7.0", 947, "trace_sched_process_exit(tsk, group_dead);"),
    ("kernel-sched-v7.0", 335, "TRACE_EVENT(sched_process_exit,"),
    ("kernel-sched-v7.0", 337, "TP_PROTO(struct task_struct *p, bool group_dead),"),
    ("kernel-sched-v7.0", 339, "TP_ARGS(p, group_dead),"),
    ("kernel-exit-v6.16", 917, "group_dead = atomic_dec_and_test(&tsk->signal->live);"),
    ("kernel-exit-v6.16", 941, "trace_sched_process_exit(tsk, group_dead);"),
    ("kernel-sched-v6.16", 335, "TRACE_EVENT(sched_process_exit,"),
    ("kernel-sched-v6.16", 337, "TP_PROTO(struct task_struct *p, bool group_dead),"),
    ("kernel-sched-v6.15", 331, "DEFINE_EVENT(sched_process_template, sched_process_exit,"),
    ("kernel-sched-v6.15", 332, "TP_PROTO(struct task_struct *p),"),
    ("kernel-exit-v6.0", 757, "group_dead = atomic_dec_and_test(&tsk->signal->live);"),
    ("kernel-exit-v6.0", 786, "trace_sched_process_exit(tsk);"),
    ("kernel-sched-v6.0", 333, "DEFINE_EVENT(sched_process_template, sched_process_exit,"),
    ("kernel-sched-v6.0", 334, "TP_PROTO(struct task_struct *p),"),
]

# What: the lines this folder's own patches are quoted by.
# Why: the condition and both of its forms are this folder's own text, and a
# reader should be able to find each quoted line in the patch it was cut from.
PATCH_QUOTATIONS = [
    "    u64 pid_tgid = exec_key();",
    "    if (!ends_thread_group(ctx)) { return 0; }",
    "#if LINUX_VERSION_CODE >= KERNEL_VERSION(6, 16, 0)",
    "    return ((struct trace_sched_process_exit *)ctx)->group_dead;",
    "    bpf_probe_read(&live, sizeof(live), &signal->live);",
    "    return live == 0;",
]


def check_patch(folder, path, wanted):
    """Every quoted line of a patch, found in that patch with its markers off."""
    full = os.path.join(folder, path)
    if not os.path.exists(full):
        print("  MISSING PATCH %s" % path)
        return 1
    with open(full, errors="replace") as handle:
        lines = handle.read().splitlines()
    contents = set()
    for line in lines:
        if line[:1] in ("+", "-", " "):
            contents.add(line[1:].rstrip())
        else:
            contents.add(line.rstrip())
    failures = 0
    for quote in wanted:
        if quote.rstrip() in contents:
            print("  holds    %s: %s" % (path, quote.strip()[:60]))
        else:
            print("  NOT IN %s: %s" % (path, quote.strip()[:60]))
            failures += 1
    return failures


def fetch(folder, key, repo, path, ref):
    """One file at one ref, from the folder if it is there, else with gh api."""
    local = os.path.join(folder, key)
    if os.path.exists(local):
        with open(local, "rb") as handle:
            return handle.read()
    result = subprocess.run(
        ["gh", "api", "repos/%s/contents/%s?ref=%s" % (repo, path, ref), "--jq", ".content"],
        capture_output=True,
        text=True,
    )
    if result.returncode != 0:
        raise SystemExit("gh api failed for %s: %s" % (key, result.stderr.strip()))
    raw = base64.b64decode(result.stdout)
    os.makedirs(folder, exist_ok=True)
    with open(local, "wb") as handle:
        handle.write(raw)
    return raw


def main() -> int:
    here = os.path.dirname(os.path.abspath(__file__))
    readme = os.path.join(here, "..", "README.md")
    folder = os.path.expanduser("~/temp/agent/troubleshooting-opensnitch-the-program-table-patch-removes-an-entry-only-when-a-programs-last-thread-ends-measured-on-a-rented-machine-scratch/fetched-upstream-files")
    arguments = sys.argv[1:]
    while arguments:
        if arguments[0] == "--fetched" and len(arguments) > 1:
            folder = arguments[1]
            arguments = arguments[2:]
        else:
            print("usage: check-the-quotations.py [--fetched <folder>]", file=sys.stderr)
            return 2

    with open(readme, errors="replace") as handle:
        readme_text = handle.read()

    files = {}
    print("--- the files every quotation is checked against")
    for key, (repo, path, ref) in SOURCES.items():
        raw = fetch(folder, key, repo, path, ref)
        files[key] = raw.decode("utf-8", "replace").splitlines()
        print(
            "  %-28s %s at %s: %d lines, sha256 %s"
            % (key, path, ref, len(files[key]), hashlib.sha256(raw).hexdigest())
        )

    failures = 0
    print("--- the quotations")
    for key, line_number, words in QUOTATIONS:
        lines = files[key]
        if line_number - 1 >= len(lines):
            print("  MISSING  %s:%d is past the end of the file" % (key, line_number))
            failures += 1
            continue
        actual = lines[line_number - 1].strip()
        if actual != words:
            print("  FAIL     %s:%d" % (key, line_number))
            print("           the README quotes: %s" % words)
            print("           the file holds:    %s" % actual)
            failures += 1
            continue
        if words not in readme_text:
            print("  FAIL     %s:%d holds, but the README does not quote it" % (key, line_number))
            failures += 1
            continue
        print("  holds    %s:%d %s" % (key, line_number, words[:60]))

    print("--- the two patches")
    folder = os.path.dirname(os.path.abspath(readme))
    for patch in ("patches/on-master-a1353848.patch", "patches/on-v1.8.0.patch"):
        failures += check_patch(folder, patch, PATCH_QUOTATIONS)

    print("--- what it comes to")
    print(
        "  %d quotations of another project's files and %d lines of the two patches checked, %d failed"
        % (len(QUOTATIONS), 2 * len(PATCH_QUOTATIONS), failures)
    )
    return 0 if failures == 0 else 1


if __name__ == "__main__":
    sys.exit(main())
