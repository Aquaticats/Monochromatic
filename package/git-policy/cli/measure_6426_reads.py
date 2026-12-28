#!/usr/bin/env python3
# Temporary measurement for issue 6426: how many bounded-work reads one git
# status and one git commit make through the built program, and what each
# command costs before (no ceiling) and after (thread + ceiling).
import os, subprocess, sys, time, statistics
from pathlib import Path

REAL_GIT = "/usr/bin/git"
BEFORE = sys.argv[1]
AFTER = sys.argv[2]
ROOT = Path(sys.argv[3]).resolve()
PRELOAD = sys.argv[4]
ROUNDS = int(sys.argv[5]) if len(sys.argv) > 5 else 10

def run(cmd, cwd, env):
    return subprocess.run(cmd, cwd=str(cwd), env=env, text=True,
                          stdout=subprocess.PIPE, stderr=subprocess.PIPE)

def git(cwd, args):
    r = run([REAL_GIT, "-C", str(cwd)] + args, cwd, os.environ.copy())
    if r.returncode != 0:
        raise RuntimeError(f"git {args} failed: {r.stderr}")
    return r.stdout.strip()

def fixture(base: Path, with_remote: bool):
    origin = base / "origin.git"
    repo = base / "repo"
    base.mkdir(parents=True, exist_ok=True)
    run([REAL_GIT, "init", "--quiet", "--bare", "--initial-branch=main", str(origin)], base, os.environ.copy())
    run([REAL_GIT, "init", "--quiet", "--initial-branch=main", str(repo)], base, os.environ.copy())
    git(repo, ["remote", "add", "origin", str(origin)])
    git(repo, ["config", "user.name", "Fixture"])
    git(repo, ["config", "user.email", "fixture@example.invalid"])
    (repo / "a.txt").write_text("one\n")
    git(repo, ["add", "a.txt"])
    git(repo, ["commit", "--quiet", "-m", "base"])
    git(repo, ["push", "--quiet", "--set-upstream", "origin", "main"])
    return repo

def env_for(base: Path, wrapper: str, count_file: Path):
    bin_dir = base / "bin"
    home = base / "home"
    runtime = base / "run"
    for d in (bin_dir, home, runtime):
        d.mkdir(parents=True, exist_ok=True)
    os.chmod(home, 0o700)
    os.chmod(runtime, 0o700)
    link = bin_dir / "git"
    if link.exists() or link.is_symlink():
        link.unlink()
    link.symlink_to(wrapper)
    if count_file.exists():
        count_file.unlink()
    env = {
        "HOME": str(home),
        "XDG_RUNTIME_DIR": str(runtime),
        "XDG_CONFIG_HOME": str(home / ".config"),
        "XDG_CACHE_HOME": str(home / ".cache"),
        "XDG_STATE_HOME": str(home / ".local/state"),
        "GIT_CONFIG_NOSYSTEM": "1",
        "GIT_CONFIG_GLOBAL": os.devnull,
        "GIT_AUTHOR_NAME": "Fixture",
        "GIT_AUTHOR_EMAIL": "fixture@example.invalid",
        "GIT_COMMITTER_NAME": "Fixture",
        "GIT_COMMITTER_EMAIL": "fixture@example.invalid",
        "PATH": f"{bin_dir}:/usr/bin:/bin",
        "TMPDIR": str(base / "tmp"),
        "LD_PRELOAD": PRELOAD,
        "READ_COUNT_FILE": str(count_file),
    }
    (base / "tmp").mkdir(exist_ok=True)
    return env

def one(which: str, label: str, wrapper: str, index: int):
    base = ROOT / f"{label}-{which}-{index}"
    repo = fixture(base, label == "status")
    count_file = base / "reads.txt"
    env = env_for(base, wrapper, count_file)
    if label == "commit":
        (repo / "a.txt").write_text(f"change {index}\n")
    cmd = ["git", "status", "--short"] if label == "status" else ["git", "commit", "--quiet", "-m", f"change {index}", "--", "a.txt"]
    began = time.perf_counter()
    r = run(cmd, repo, env)
    took = (time.perf_counter() - began) * 1000.0
    reads = len(count_file.read_text().splitlines()) if count_file.exists() else 0
    if r.returncode != 0:
        print(f"FAIL {label} {which} {index}: {r.returncode} {r.stderr[:400]}")
    return reads, took

for label in ("status", "commit"):
    arms = {"before": [], "after": []}
    reads = {"before": [], "after": []}
    for i in range(ROUNDS):
        order = [("before", BEFORE), ("after", AFTER)]
        if i % 2 == 1:
            order.reverse()
        for which, wrapper in order:
            r, t = one(which, label, wrapper, i)
            reads[which].append(r)
            arms[which].append(t)
    for which in ("before", "after"):
        ts = arms[which]
        rs = reads[which]
        print(f"{label} {which}: reads={sorted(set(rs))} median_ms={statistics.median(ts):.2f} min_ms={min(ts):.2f} max_ms={max(ts):.2f} spread_ms={max(ts)-min(ts):.2f}")
    print(f"{label} ratio_after_over_before_medians={statistics.median(arms['after'])/statistics.median(arms['before']):.3f}")
