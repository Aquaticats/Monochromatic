#!/usr/bin/env python3
"""What: what a plain `git status` opens after a wrapped commit, in both arms of this round.

Why: the page measured that the installed Git hashes the landed files either way, because the landing installs the
index with the live index's older times, so the entry is as new as the file. This probe asks the same question of this
round's two builds: after one landing of 4,096 changed paths, how many of the landed files does the next `git status`
open. A count that moved would be a claim to make; a count that did not would be a gain to claim nothing of.

How: `python3 status-opens-probe.py --binary <carried> --other <base> --root <dir> --runtime <dir>`

Unapproved and non-final: the owner declares completion.
"""

import argparse
import os
import re
import subprocess
import sys
import time

sys.path.insert(0, "/mnt/shared")
import importlib.util

spec = importlib.util.spec_from_file_location("measure", "/mnt/shared/carried-stat-measure.py")
measure = importlib.util.module_from_spec(spec)
spec.loader.exec_module(measure)


def opens_of_landed_files(trace):
    """The distinct landed files the trace opened, whether by an absolute path or below a directory's descriptor.

    Why: Git opens a worktree file through the descriptor of its directory as often as by an absolute path
    (`openat(6, "many/f1.txt")`), so a count that read only absolute openat calls would see none of Git's reads.
    """
    found = set()
    pattern = re.compile(r'openat\((?:AT_FDCWD|-?\d+), "([^"]+)"')
    landed = re.compile(r"^(f[0-9]+\.txt|a\.txt)$")
    for line in trace.split("\n"):
        match = pattern.search(line)
        if match is None:
            continue
        opened = match.group(1)
        if "/.git/" in opened or opened.endswith("/.git"):
            continue
        name = opened.rsplit("/", 1)[-1]
        if landed.match(name) is None:
            continue
        found.add(opened)
    return found


def main():
    """One landing per arm, then one traced `git status` each."""
    parser = argparse.ArgumentParser()
    parser.add_argument("--binary", required=True)
    parser.add_argument("--other", required=True)
    parser.add_argument("--root", required=True)
    parser.add_argument("--runtime", required=True)
    options = parser.parse_args()
    root = options.root
    runtime = options.runtime
    for name in ("home", "cache", "state", "config"):
        os.makedirs(os.path.join(root, name), exist_ok=True)
    os.makedirs(runtime, exist_ok=True)
    os.makedirs(os.path.join(runtime, measure.SOCKET_DIRECTORY), exist_ok=True)
    arms = {"carried": os.path.realpath(options.binary), "proved": os.path.realpath(options.other)}
    for arm, build in arms.items():
        os.makedirs(os.path.join(root, "bin-" + arm), exist_ok=True)
        link = os.path.join(root, "bin-" + arm, "git")
        if os.path.lexists(link):
            os.unlink(link)
        os.symlink(build, link)
    fixture = os.path.join(root, "fixture")
    if not os.path.isdir(os.path.join(fixture, ".git")):
        measure.plain_fixture(fixture, root, runtime, "carried")
    for arm in ("carried", "proved"):
        directory = os.path.join(root, "repo-" + arm)
        measure.copy_tree(fixture, directory)
        service_log = os.path.join(root, "service-" + arm + ".log")
        stop = measure.start_service("a", arm, directory, service_log, arms[arm], root, runtime)
        try:
            measure.prepare(directory, 0, "a", root, runtime, arm)
            began = time.monotonic()
            status, _out, err = measure.git("wrapped", directory, measure.command_for("wrapped", 0, "a"), root, runtime, arm)
            elapsed = (time.monotonic() - began) * 1000.0
            if status != 0:
                raise SystemExit("the wrapped commit of {} failed: {}".format(arm, err))
            landing = measure.answered(service_log, 0)
            trace = subprocess.run(
                ["strace", "-f", "-e", "trace=openat", "-o", os.path.join(root, "status-" + arm + ".trace"), measure.REAL_GIT, "status", "--porcelain"],
                cwd=directory,
                env=measure.environment("direct", root, runtime, arm),
                capture_output=True,
            )
            if trace.returncode != 0:
                raise SystemExit("git status of {} failed: {}".format(arm, trace.stderr.decode("utf-8", "replace")))
            with open(os.path.join(root, "status-" + arm + ".trace"), encoding="utf-8", errors="replace") as handle:
                opened = opens_of_landed_files(handle.read())
            # The positive control: one landed file written again, whose bytes the same count must see read.
            edited = os.path.join(directory, "many", "f1.txt")
            with open(edited, "w", encoding="utf-8") as handle:
                handle.write("edited after the landing\n")
            again = subprocess.run(
                ["strace", "-f", "-e", "trace=openat", "-o", os.path.join(root, "status-edited-" + arm + ".trace"), measure.REAL_GIT, "status", "--porcelain"],
                cwd=directory,
                env=measure.environment("direct", root, runtime, arm),
                capture_output=True,
            )
            with open(os.path.join(root, "status-edited-" + arm + ".trace"), encoding="utf-8", errors="replace") as handle:
                after_edit = opens_of_landed_files(handle.read())
            print(
                "probe arm={} wrapped_ms={:.1f} lock_hold_ms={} landed_files_opened_by_status={} after_one_edit={} status_lines={!r} edited_lines={!r}".format(
                    arm,
                    elapsed,
                    (landing or {}).get("lock_hold_ms"),
                    len(opened),
                    len(after_edit),
                    trace.stdout.decode("utf-8", "replace"),
                    again.stdout.decode("utf-8", "replace"),
                ),
                flush=True,
            )
        finally:
            stop()


if __name__ == "__main__":
    main()
