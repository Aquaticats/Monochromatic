#!/usr/bin/env python3
import os, subprocess, sys, shutil, json
from pathlib import Path

REAL_GIT = "/usr/bin/git"
WRAPPER = sys.argv[1] if len(sys.argv) > 1 else "/home/user/.cache/chromapm-bin/monochromatic-git-policy-cli"
ROOT = Path(sys.argv[2] if len(sys.argv) > 2 else "/home/user/temp/agent/trial-6426/run").resolve()

def run(cmd, cwd, env):
    return subprocess.run(cmd, cwd=str(cwd), env=env, text=True,
                          stdout=subprocess.PIPE, stderr=subprocess.PIPE)

def git(cwd, args):
    r = subprocess.run([REAL_GIT, "-C", str(cwd)] + args, text=True,
                       stdout=subprocess.PIPE, stderr=subprocess.PIPE)
    if r.returncode != 0:
        raise RuntimeError(f"git {args} failed: {r.stderr}")
    return r.stdout.strip()

def setup_case(case: str, base: Path):
    origin = base / "origin.git"
    repo = base / "repo"
    rival = base / "rival"
    base.mkdir(parents=True, exist_ok=True)
    subprocess.run([REAL_GIT, "init", "--quiet", "--bare", "--initial-branch=main", str(origin)], check=True)
    subprocess.run([REAL_GIT, "init", "--quiet", "--initial-branch=main", str(repo)], check=True)
    git(repo, ["remote", "add", "origin", str(origin)])
    git(repo, ["config", "user.name", "Fixture"])
    git(repo, ["config", "user.email", "fixture@example.invalid"])
    (repo / "base.txt").write_text("base\n")
    git(repo, ["add", "base.txt"])
    git(repo, ["commit", "--quiet", "-m", "base"])
    git(repo, ["push", "--quiet", "--set-upstream", "origin", "main"])
    git(repo, ["switch", "--quiet", "-c", "feat/topic"])
    (repo / "feature.txt").write_text("feature\n")
    git(repo, ["add", "feature.txt"])
    git(repo, ["commit", "--quiet", "-m", "feature"])
    git(repo, ["push", "--quiet", "--set-upstream", "origin", "feat/topic"])
    subprocess.run([REAL_GIT, "clone", "--quiet", str(origin), str(rival)], check=True)
    git(rival, ["config", "user.name", "Fixture"])
    git(rival, ["config", "user.email", "fixture@example.invalid"])
    git(rival, ["switch", "--quiet", "feat/topic"])
    if "conflict" in case:
        (rival / "feature.txt").write_text("rival change\n")
        git(rival, ["add", "feature.txt"])
        git(rival, ["commit", "--quiet", "-m", "rival conflict"])
    else:
        (rival / "rival.txt").write_text("rival\n")
        git(rival, ["add", "rival.txt"])
        git(rival, ["commit", "--quiet", "-m", "rival"])
    git(rival, ["push", "--quiet", "origin", "feat/topic"])
    linked = None
    if "linked" in case:
        git(repo, ["switch", "--quiet", "main"])
        linked = base / "linked"
        git(repo, ["worktree", "add", "--quiet", str(linked), "feat/topic"])
        if "conflict" in case:
            (linked / "feature.txt").write_text("local change\n")
            git(linked, ["add", "feature.txt"])
            git(linked, ["commit", "--quiet", "-m", "local conflict"])
        else:
            (linked / "local.txt").write_text("local\n")
            git(linked, ["add", "local.txt"])
            git(linked, ["commit", "--quiet", "-m", "local"])
    else:
        if "conflict" in case:
            (repo / "feature.txt").write_text("local change\n")
            git(repo, ["add", "feature.txt"])
            git(repo, ["commit", "--quiet", "-m", "local conflict"])
        else:
            (repo / "local.txt").write_text("local\n")
            git(repo, ["add", "local.txt"])
            git(repo, ["commit", "--quiet", "-m", "local"])
        git(repo, ["switch", "--quiet", "main"])
    # environment
    bin_dir = base / "bin"
    home = base / "home"
    runtime = base / "run"
    for d in (bin_dir, home, runtime):
        d.mkdir(parents=True, exist_ok=True)
    os.chmod(home, 0o700)
    os.chmod(runtime, 0o700)
    link = bin_dir / "git"
    if not link.exists():
        link.symlink_to(WRAPPER)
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
    }
    (base / "tmp").mkdir(exist_ok=True)
    return repo, origin, linked, env

def state_of(repo, origin, linked):
    out = {
        "local_feat": git(repo, ["rev-parse", "refs/heads/feat/topic"]),
        "local_main": git(repo, ["rev-parse", "refs/heads/main"]),
        "head": git(repo, ["rev-parse", "HEAD"]),
        "remote_feat": git(origin, ["rev-parse", "refs/heads/feat/topic"]),
        "head_symbolic": git(repo, ["symbolic-ref", "--quiet", "HEAD"]),
        "status": git(repo, ["status", "--porcelain=v1"]),
    }
    if linked is not None:
        out["linked_head"] = git(linked, ["rev-parse", "HEAD"])
        out["linked_symbolic"] = git(linked, ["symbolic-ref", "--quiet", "HEAD"])
        out["linked_status"] = git(linked, ["status", "--porcelain=v1"])
        out["linked_feature"] = (linked / "feature.txt").read_text().strip()
        out["linked_feature_exists"] = (linked / "feature.txt").exists()
        out["linked_local_exists"] = (linked / "local.txt").exists()
    return out

def remote_message(origin):
    return subprocess.run([REAL_GIT, "-C", str(origin), "log", "-1", "--format=%B", "refs/heads/feat/topic"],
                          text=True, stdout=subprocess.PIPE, stderr=subprocess.PIPE).stdout.strip()

CASES = ["nowhere-clean", "linked-clean", "nowhere-conflict", "linked-conflict"]
if ROOT.exists():
    shutil.rmtree(ROOT)
ROOT.mkdir(parents=True)

for case in CASES:
    base = ROOT / case
    repo, origin, linked, env = setup_case(case, base)
    before = state_of(repo, origin, linked)
    cmd = ["git", "push", "origin", "feat/topic"]
    r = run(cmd, repo, env)
    after = state_of(repo, origin, linked)
    msg = remote_message(origin)
    print("=" * 60)
    print("CASE", case)
    print("COMMAND", " ".join(cmd), "cwd", repo)
    print("EXIT", r.returncode)
    print("STDOUT", json.dumps(r.stdout))
    print("STDERR", json.dumps(r.stderr))
    print("BEFORE", json.dumps(before, sort_keys=True))
    print("AFTER", json.dumps(after, sort_keys=True))
    print("REMOTE_MESSAGE", json.dumps(msg))
    print("LOCAL_FEAT_ADVANCED", before["local_feat"] != after["local_feat"])
    print("LINKED_HEAD_ADVANCED", before.get("linked_head") != after.get("linked_head"))
print("=" * 60)
