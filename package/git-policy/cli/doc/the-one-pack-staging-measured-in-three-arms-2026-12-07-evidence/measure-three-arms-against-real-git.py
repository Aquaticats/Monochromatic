#!/usr/bin/env python3
"""What:
  Measures every commit shape issue 6358 names, on THREE arms in one paired round, as interleaved rounds: a run-to-run
  spread with one binary in both arms first, then real Git, the wrapper built from this branch, and the wrapper built
  from the tree before issue 6358's three merges, each from a fresh copy of the same prepared state, with each shape's
  time split by the steps the commit's own record logs.

Why:
  The owner's rule (`package/git-policy/cli/SPEC.md:29097`, "at most the larger of `5,000 ms` and twice native Git's own
  time for it") bounds the time one commit adds over real Git's, and it holds for every commit, not for a percentile. A
  figure per arm with no pair beside it says nothing, and a spread measured on repeated input is what says whether a
  difference is a difference (`AGENTS.md` rules `TVC`, `QNB` and `QPC`). The judge's arithmetic is `commitDeltaBound` in
  `bin/native-perf-judge.ts:48`, and every round below is held to it.

  The shapes are the issue's own list (a commit of 20,000 changed files, of 20,000 new files, and a pass that corrects
  10,000 files missing their final newline) plus `git commit -a` over 4,096 changed files, which the issue quotes from
  the round that merged as `d9d3599ea8`. A fifth shape is measured when `--shape` names it, so the same harness can be
  shown able to report a shape outside the rule.

How:
  `python3 measure-three-arms-against-real-git.py --binary <this branch> --binary-before <main's tip>
   --root <dir> --runtime <short dir> [--shape edits-20000,new-files-20000,corrections-10000,commit-a-4096]
   [--spread-rounds 4] [--paired-rounds 6]`

  A paired round measures three arms of one change set: real Git's own commit, the same commit through the wrapper of
  main's tip, and the same commit through the wrapper of the tree before issue 6358's three merges. The three take the
  same four fixtures' worth of state in turn, and which arm goes first rotates from round to round, so no arm's rounds
  all come after another's on a machine whose disks warm up as a shape is measured.

  The old harness this one is copied from measured one wrapper and always ran real Git first; its page said the two
  sides alternated, and its code ran one fixed order. This copy rotates the three arms of a paired round and leaves the
  spread's two control arms in one fixed order, so a reader comparing the two visits knows which order moved.

  Every Git process carries its own `HOME`, its own `XDG_*` directories and no session bus address, so nothing reaches
  the account's own commit service, settings or session bus. Nothing is written outside `--root` and `--runtime`. A
  wrapper's commit service is started by this script, one per wrapped fixture, in `--runtime` (a socket path holds only
  about a hundred bytes, so the runtime directory must be short), and every one of them is ended before the script
  returns.

  One shape gets four fixtures of its own, each a fresh copy of the prepared repository: the two arms of the paired
  rounds, and the two arms of the spread. Every arm is restored to the base commit before its own commit, so the two
  sides of a round start from the same tree and the same index, and each phase's two arms take the same number of
  commits in turn.

  Python and not the package's own `native:perf`: a rented machine's preparation installs no Node
  (`bin/native-rented-machine-prepare.ts:47`, "Node is still left out"), and the rule this page reads is the same
  comparison `native:perf` makes.

 In TS you'd write (pseudocode):
 ```ts
 for (const shape of shapes) {
   const fixtures = fourFreshCopies(shape);
   spread(fixtures["control-a"], fixtures["control-b"], spreadRounds);   // one binary in both arms
   for (const round of pairedRounds()) {
     for (const arm of rotate(["direct", "wrapped", "before"], round)) report(timed(arm, prepare(shape, round)));
   }
 }
 print(JSON.stringify(samples));
 ```

Unapproved and non-final: the owner declares completion.
"""

# `argparse` reads the words this script is given into named options, the way a TypeScript `parseArgs` call does.
import argparse
# `json` writes the raw samples as one document a later reader parses, the way `JSON.stringify` does.
import json
# `os` gives this script paths, process numbers and the sizes of the records it reads, the way node's `fs` and `path` do.
import os
# `random` makes each round's edited bytes differ, the way `Math.random()` does in `native-perf-shape.ts`.
import random
# `shutil` removes and copies fixture trees, the way `fs.rm` and `cp --archive` do.
import shutil
# `socket` asks a Unix socket whether a service listens, the way node's `net.connect` does.
import socket
# `subprocess` starts one Git process and reads its two streams, the way `child_process.spawnSync` does.
import subprocess
# `sys` carries the exit status this script ends with.
import sys
# `time` gives the monotonic readings a timing needs, the way `process.hrtime.bigint()` does.
import time

# The one Git this script runs directly, by absolute path so that a wrapper on a PATH cannot answer for it.
REAL_GIT = "/usr/bin/git"

# The directory under the runtime directory a service's socket lives in, as the wrapper names it.
SOCKET_DIRECTORY = "monochromatic-git-policy-cli"

# The longest socket path a `sun_path` holds, in bytes, with its terminator.
SOCKET_PATH_LIMIT = 107

# How long a service start may take before this run calls it a failure, in seconds.
START_DEADLINE_SECONDS = 30.0

# How long one commit answer's own line may take to reach the service log after the commit returned, in seconds.
ANSWER_DEADLINE_SECONDS = 10.0

# The pauses between two tries while this script waits, in seconds.
POLL_SECONDS = 0.02

# The service's words that select its own mode, as the wrapper's fixtures spell them.
SERVICE_MODE_WORDS = ["monochromatic-git-policy-cli", "service", "run"]

# The 128-bit FNV-1a offset basis of a worktree's instance name, as the wrapper's launch fixture holds it.
FNV_OFFSET = 0x6C62272E07BB014262B821756295C58D

# The 128-bit FNV-1a prime of that hash.
FNV_PRIME = 0x0000000001000000000000000000013B

# The 128-bit mask that hash's result is kept under.
FNV_MASK = (1 << 128) - 1

# How many hexadecimal digits an instance name holds.
INSTANCE_NAME_DIGITS = 32

# The file a wrapped commit appends its own timing record to, inside the repository's common directory.
COMMIT_TIMING_LOG = "monochromatic-git-policy-cli-commit-timing.jsonl"

# The name the same record had in an earlier release, which a fixture copied from an older repository may still hold.
COMMIT_TIMING_LOG_EARLIER = "cli-git-commit-timing.jsonl"

# How long the wrapper may wait for a Git step that shows no sign of work, in seconds; a hang guard, never this run's bound.
CHILD_WAIT_SECONDS = 3600

# The larger-of rule's floor, in milliseconds, as `COMMIT_DELTA_BOUND_MILLISECONDS` holds it in `bin/native-perf-judge.ts`.
BOUND_FLOOR_MILLISECONDS = 5000.0

# How many times real Git's own time may be added to it, as `COMMIT_DELTA_NATIVE_FACTOR` holds it.
BOUND_NATIVE_FACTOR = 2.0

# How many tracked files the prepared fixture holds, which is the largest count any measured shape names.
TRACKED_FILES = 20000

# How many directories those tracked files are spread over, so a commit's tree walk meets a real directory tree.
TRACKED_DIRECTORIES = 200

# Why each measured shape has the size it has, printed beside its figures so a reader needs no other page.
SHAPE_REASONS = {
    "edits-20000": "the issue's 20,000 changed files, named in the commit (the issue's own shape)",
    "new-files-20000": "the issue's 20,000 new files, staged before the timer and named in the commit",
    "corrections-10000": "the issue's 10,000 final-newline corrections, named in the commit",
    "commit-a-4096": "the `git commit -a` over 4,096 changed files that `d9d3599ea8` measured inside the rule",
    "corrections-20000": "the corrections shape at twice the issue's size, a shape the issue measured outside the rule",
    "edits-40000": "the changed-files shape at twice the issue's size, a shape the issue measured outside the rule",
}

# Each shape's edit: how many tracked files it changes, how many files it adds, whether the edited files keep a final
# newline, and which of the wrapper's commit routes its commit takes.
SHAPES = {
    "edits-20000": {"tracked": 20000, "added": 0, "newline": True, "route": "named"},
    "edits-40000": {"tracked": 40000, "added": 0, "newline": True, "route": "named"},
    "new-files-20000": {"tracked": 0, "added": 20000, "newline": True, "route": "named"},
    "corrections-10000": {"tracked": 10000, "added": 0, "newline": False, "route": "named"},
    "corrections-20000": {"tracked": 20000, "added": 0, "newline": False, "route": "named"},
    "commit-a-4096": {"tracked": 4096, "added": 0, "newline": True, "route": "all"},
}

# How long one commit of this measurement may take before this script ends it and ends the run, in seconds: nothing
# waits forever, and a shape the wrapper hangs on must be named rather than hold the round open.
COMMIT_DEADLINE_SECONDS = 600

# Milliseconds this script adds to a wrapped arm's timed commit when `--plant-milliseconds` names one, and zero in every
# measured run: a planted delay is the harness's own positive control, and it is never a figure for a shape.
PLANT_MILLISECONDS = 0.0

# What: the role name of the arm that runs the wrapper built from the branch under measurement.
# Why:  the judgement the rule asks for is this arm's, so its name says which binary it runs.
#
# In TS you'd write (pseudocode):
# ```ts
# const ROLE_MAIN = 'wrapped';
# ```
ROLE_MAIN = "wrapped"

# What: the role name of the arm that runs the wrapper built from the tree before issue 6358's three merges.
# Why:  the ratio of main's arm to this one is what the three merges bought together.
#
# In TS you'd write (pseudocode):
# ```ts
# const ROLE_BEFORE = 'before';
# ```
ROLE_BEFORE = "before"

# What: the four fixtures of one shape that run a wrapper: the two paired arms and the spread's two arms.
# Why:  each fixture holds its own copy of the prepared repository and its own commit service.
#
# In TS you'd write (pseudocode):
# ```ts
# const ROLES_WRAPPED = ['wrapped', 'before', 'control-a', 'control-b'];
# ```
ROLES_WRAPPED = (ROLE_MAIN, ROLE_BEFORE, "control-a", "control-b")

# What: the role name of the arm that runs the system's own Git, never a wrapper.
# Why:  every paired round's bound is twice this arm's own time, so this arm is the rule's other half.
#
# In TS you'd write (pseudocode):
# ```ts
# const ROLE_DIRECT = 'direct';
# ```
ROLE_DIRECT = "direct"

# What: the three arms of one paired round, in the order the rotation starts from.
# Why:  a round takes exactly these three, and the rotation moves which of them goes first.
#
# In TS you'd write (pseudocode):
# ```ts
# const PAIRED_ARMS = ['direct', 'wrapped', 'before'];
# ```
PAIRED_ARMS = (ROLE_DIRECT, ROLE_MAIN, ROLE_BEFORE)


def instance_of(git_dir):
    """The instance name the service of one Git directory binds its socket under, as the wrapper's launch fixture computes it."""
    # `realpath` resolves the fixture copy's own path, which is what the wrapper hashes.
    real = os.path.realpath(git_dir) if os.path.isdir(git_dir) else git_dir
    value = FNV_OFFSET
    # Every byte of the path is folded into the 128-bit hash, one XOR-and-multiply each.
    for byte in real.encode():
        value = ((value ^ byte) * FNV_PRIME) & FNV_MASK
    return format(value, "0{}x".format(INSTANCE_NAME_DIGITS))


def environment(side, root, runtime, role):
    """The environment of every Git process of this run: identical for both arms apart from the PATH and the runtime directory."""
    # A dictionary literal of the variables every sample carries, with nothing inherited from this machine's account.
    base = {
        "HOME": os.path.join(root, "home"),
        "XDG_CACHE_HOME": os.path.join(root, "cache"),
        "XDG_STATE_HOME": os.path.join(root, "state"),
        "XDG_CONFIG_HOME": os.path.join(root, "config"),
        "GIT_CONFIG_NOSYSTEM": "1",
        "GIT_CONFIG_GLOBAL": "/nonexistent-global-config",
        "GIT_LITERAL_PATHSPECS": "1",
        "GIT_AUTHOR_NAME": "Measure",
        "GIT_AUTHOR_EMAIL": "measure@example.invalid",
        "GIT_COMMITTER_NAME": "Measure",
        "GIT_COMMITTER_EMAIL": "measure@example.invalid",
        "GIT_EDITOR": "true",
        "GIT_PAGER": "cat",
        "CLI_GIT_CHILD_WAIT_SECONDS": str(CHILD_WAIT_SECONDS),
    }
    if side == "wrapped":
        # The role's own directory leads the PATH, so `git` there is the measured build.
        base["PATH"] = os.path.join(root, "bin-" + role) + ":/usr/bin:/bin"
        # A short runtime directory of this run's own, where the role's service listens; never this account's.
        base["XDG_RUNTIME_DIR"] = runtime
    else:
        # Real Git runs from the system's own directories, and its runtime directory holds no service to find.
        base["PATH"] = "/usr/bin:/bin"
        base["XDG_RUNTIME_DIR"] = os.path.join(root, "no-runtime")
    return base


def git(side, directory, arguments, root, runtime, role):
    """One Git process of this run, and its status with its two streams."""
    # The wrapped side runs the role's own `git` symlink; the direct side runs the one real Git this script knows.
    program = os.path.join(root, "bin-" + role, "git") if side == "wrapped" else REAL_GIT
    # `subprocess.run` waits for the process and captures its two streams, the way `spawnSync` does; its own deadline is
    # this script's hang guard, and a commit it ended ends the run rather than leaving a landing behind a later round.
    try:
        run = subprocess.run(
            [program] + list(arguments),
            cwd=directory,
            env=environment(side, root, runtime, role),
            capture_output=True,
            timeout=COMMIT_DEADLINE_SECONDS,
        )
    except subprocess.TimeoutExpired:
        # A commit past this script's deadline is named and ends the run: a landing still in flight would be timed into
        # the next round, so no figure after it could be trusted.
        raise SystemExit(
            "{} {} in {} did not end within {} seconds; this run stops so no later round is timed beside a landing "
            "that is still running".format(side, " ".join(arguments), directory, COMMIT_DEADLINE_SECONDS)
        )
    # The three figures every caller reads: an exit status, and the two streams decoded for the log.
    return run.returncode, run.stdout.decode("utf-8", "replace"), run.stderr.decode("utf-8", "replace")


def setup(directory, arguments, root, runtime, role):
    """One real Git process whose failure ends the run, so no fixture is ever silently half-made."""
    status, _out, err = git("direct", directory, arguments, root, runtime, role)
    if status != 0:
        # `SystemExit` ends the script with this message, the way `throw` ends a TypeScript program with its error.
        raise SystemExit("git {} failed in {}: {}".format(" ".join(arguments), directory, err))


def tracked_path(number):
    """The repository-relative path of tracked file `number`, spread over a directory tree so no tree walk sees one flat folder."""
    return "d{:03}/f{:05}.txt".format(number % TRACKED_DIRECTORIES, number)


def tracked_paths(count):
    """The first `count` tracked paths, in index order."""
    paths = []
    # One path per index, so a commit names exactly the files this round edited.
    for number in range(count):
        paths.append(tracked_path(number))
    return paths


def base_fixture(directory, root, runtime, tracked_files):
    """One committed fixture the arms are copies of: `tracked_files` text files, one commit, and a `base` tag to restore."""
    os.makedirs(directory, exist_ok=True)
    setup(directory, ["init", "--quiet", "--initial-branch=main"], root, runtime, "base")
    # Every tracked file is written once, each in its own directory, and the directories are made as they are met.
    for number in range(tracked_files):
        path = os.path.join(directory, tracked_path(number))
        os.makedirs(os.path.dirname(path), exist_ok=True)
        with open(path, "w", encoding="utf-8") as handle:
            handle.write("file {}\n".format(number))
    # Automatic repacking and maintenance are off, so a commit's own object work is the commit's and no background job
    # moves the repository while a round is timed.
    for key, value in (
        ("gc.auto", "0"),
        ("maintenance.auto", "false"),
        ("maintenance.autoDetach", "false"),
        ("gc.autoDetach", "false"),
    ):
        setup(directory, ["config", key, value], root, runtime, "base")
    setup(directory, ["add", "--", "."], root, runtime, "base")
    setup(directory, ["commit", "--quiet", "--message=base"], root, runtime, "base")
    setup(directory, ["tag", "base"], root, runtime, "base")


def copy_tree(source, target):
    """A copy of the fixture under the role's own directory, tried again after a source that moved under the copy."""
    for _attempt in range(3):
        shutil.rmtree(target, ignore_errors=True)
        os.makedirs(target, exist_ok=True)
        # `cp --recursive --preserve=all` keeps modes and times, so the copy commits the same file kinds the fixture holds.
        copied = subprocess.run(
            ["cp", "--recursive", "--preserve=all", os.path.join(source, "."), target],
            capture_output=True,
        )
        if copied.returncode == 0:
            return
    raise SystemExit("cp {} {} failed three times: {}".format(source, target, copied.stderr.decode("utf-8", "replace")))


def listening(socket_path):
    """Whether a service is listening on a socket path."""
    # A Unix-stream socket is what the wrapper's service binds, the way node's `net.connect` reaches it.
    attempt = socket.socket(socket.AF_UNIX, socket.SOCK_STREAM)
    attempt.settimeout(0.2)
    try:
        attempt.connect(socket_path)
        return True
    except OSError:
        return False
    finally:
        # The probe's own descriptor is closed whatever the answer was.
        attempt.close()


def start_service(fixture, binary, root, runtime):
    """One wrapped fixture's commit service, started here as the package's binary tests and `native:perf` start one."""
    role = fixture["role"]
    repository = fixture["directory"]
    git_dir = os.path.join(repository, ".git")
    instance = instance_of(git_dir)
    socket_path = os.path.join(runtime, SOCKET_DIRECTORY, instance + ".sock")
    if len(socket_path.encode()) > SOCKET_PATH_LIMIT:
        raise SystemExit("the socket path is {} bytes: {}".format(len(socket_path.encode()), socket_path))
    # A socket file a killed run left behind is removed, but one a live service answers on is kept.
    if os.path.exists(socket_path) and not listening(socket_path):
        os.unlink(socket_path)
    log = open(fixture["log"], "a", encoding="utf-8")
    # `Popen` starts the service and leaves it running, the way node's `spawn` does; this script ends it below.
    service = subprocess.Popen(
        [binary] + SERVICE_MODE_WORDS + ["--journal", os.path.join(root, "journal"), "--path", socket_path, "--instance", instance],
        stdin=subprocess.DEVNULL,
        stdout=subprocess.DEVNULL,
        stderr=log,
        env={
            "PATH": "/usr/bin:/bin",
            "HOME": os.path.join(root, "home"),
            "XDG_CACHE_HOME": os.path.join(root, "cache"),
            "XDG_STATE_HOME": os.path.join(root, "state"),
            "GIT_CONFIG_NOSYSTEM": "1",
            "GIT_CONFIG_GLOBAL": "/nonexistent-global-config",
            "CLI_GIT_CHILD_WAIT_SECONDS": str(CHILD_WAIT_SECONDS),
        },
    )
    log.close()

    def stop():
        """Stops the service and waits for it, so a run leaves no program behind."""
        if service.poll() is not None:
            return
        # `terminate` sends the signal a service manager sends at shutdown, the way node's `kill('SIGTERM')` does.
        service.terminate()
        deadline = time.time() + 10.0
        while service.poll() is None and time.time() < deadline:
            time.sleep(POLL_SECONDS)
        if service.poll() is None:
            service.kill()

    fixture["stop"] = stop
    deadline = time.time() + START_DEADLINE_SECONDS
    while not listening(socket_path):
        if service.poll() is not None:
            stop()
            raise SystemExit(
                "the service of {} ended before it listened at {}: {}".format(
                    git_dir, socket_path, open(fixture["log"], encoding="utf-8").read()
                )
            )
        if time.time() > deadline:
            stop()
            raise SystemExit("the service of {} never listened at {}".format(git_dir, socket_path))
        time.sleep(POLL_SECONDS)
    # The wrapper's own status command is the proof the fixture's commit will reach this service, not another one.
    status, out, err = git("wrapped", repository, ["monochromatic-git-policy-cli", "service", "status"], root, runtime, role)
    if status != 0:
        stop()
        raise SystemExit("the wrapped repository cannot reach its service: {}{}".format(out, err))
    return fixture


def prepare(fixture, shape_name, round_number, word, root, runtime):
    """One round's state in one fixture, made before the timer starts, so no preparation counts as the commit's time.

    Both sides of a round are given the same change set: the same paths, the same bytes, and for the corrections shape
    the same landed bytes, because the wrapper's policy corrects a file that lacks its final newline and real Git can
    only commit a file that has it.
    """
    shape = SHAPES[shape_name]
    directory = fixture["directory"]
    role = fixture["role"]
    side = "wrapped" if role != ROLE_DIRECT else "direct"
    # The fixture is restored to the base commit first, and anything a previous round left untracked is removed, so every
    # round of a shape starts from the same tree and the same index.
    setup(directory, ["clean", "-ffdxq"], root, runtime, role)
    setup(directory, ["reset", "--hard", "--quiet", "base"], root, runtime, role)
    if shape["tracked"] > 0:
        for path in tracked_paths(shape["tracked"]):
            # The bytes every arm of a round is given, before the wrapper's policy touches them.
            content = "edit {} {} {}".format(round_number, path, word)
            # A file without its final newline is the corrections shape's own state, and only the wrapped arm meets it:
            # the wrapper corrects the file inside the commit it makes, and real Git is given the corrected bytes, so
            # both arms commit the same change and the difference between them is the correction the wrapper adds.
            with open(os.path.join(directory, path), "w", encoding="utf-8") as handle:
                if shape["newline"] or side == "direct":
                    handle.write(content + "\n")
                else:
                    handle.write(content)
    if shape["added"] > 0:
        added = []
        for number in range(shape["added"]):
            path = "new{:05}.txt".format(number)
            added.append(path)
            with open(os.path.join(directory, path), "w", encoding="utf-8") as handle:
                handle.write("new {} {} {}\n".format(round_number, path, word))
        # The new files are staged by real Git before the timer, as `native-perf` stages them, so the measured commit is
        # the commit and not the `git add` of 20,000 paths.
        setup(directory, ["add", "--"] + added, root, runtime, role)


def command_for(side, shape_name, round_number):
    """The commit words of one round: the same change through the wrapper, and real Git's own commit of it."""
    shape = SHAPES[shape_name]
    message = "--message=shape {} round {}".format(shape_name, round_number)
    if shape["route"] == "all":
        # The wrapper refuses `-a` unless the invocation opts out (`rule_commit_only_message.rs`: `ALL_FLAG_MESSAGE`),
        # so its arm carries the opt-out and real Git, which has no such word, carries none.
        if side == "wrapped":
            return ["commit", "--quiet", "--no-enforce-only", message, "--all"]
        return ["commit", "--quiet", message, "--all"]
    if shape["added"] > 0:
        added = ["new{:05}.txt".format(number) for number in range(shape["added"])]
        return ["commit", "--quiet", message, "--"] + added
    return ["commit", "--quiet", message, "--"] + tracked_paths(shape["tracked"])


def timed(side, directory, arguments, root, runtime, role):
    """One timed commit: its elapsed milliseconds, its exit status, and both streams, whose lines are the round's evidence."""
    # `monotonic` is the reading a duration is taken from, the way `performance.now()` is in TypeScript.
    began = time.monotonic()
    if side == "wrapped" and PLANT_MILLISECONDS > 0:
        # The planted part of the harness's positive control is inside the timer, so the round is timed as a slow commit.
        time.sleep(PLANT_MILLISECONDS / 1000.0)
    status, out, err = git(side, directory, arguments, root, runtime, role)
    elapsed = (time.monotonic() - began) * 1000.0
    return elapsed, status, out, err


def head_tree(directory, root, runtime, role):
    """The tree the commit of this round landed, which proves both arms of a round committed the same change."""
    status, out, _err = git("direct", directory, ["rev-parse", "HEAD^{tree}"], root, runtime, role)
    if status != 0:
        return None
    return out.strip()


def appended_lines(path, offset):
    """The whole lines a file gained since an offset, or nothing when the file is not there."""
    if not os.path.exists(path):
        return []
    with open(path, encoding="utf-8", errors="replace") as handle:
        handle.seek(offset)
        fresh = handle.read()
    # Only lines that ended are read, because a line still being written is not a record yet.
    lines = fresh.split("\n")
    return [line for line in lines[:-1] if line.strip() != ""]


def timing_records(directory, offset):
    """The commit's own timing records for one round, which split its time into the phases it names."""
    records = []
    for name in (COMMIT_TIMING_LOG, COMMIT_TIMING_LOG_EARLIER):
        path = os.path.join(directory, ".git", name)
        for line in appended_lines(path, offset):
            try:
                records.append(json.loads(line))
            except ValueError:
                # A torn line is not a record; the others stay evidence.
                continue
    return records


def service_answers(service_log, offset):
    """The service's own `answered` lines gained since an offset: its landing's lock wait, reads, objects and index work."""
    answers = []
    for line in appended_lines(service_log, offset):
        if "answered request=" in line:
            answers.append(line)
    return answers


def answer_fields(line):
    """One `answered` line's figures, read out of its ` name=value` words, as the package's own reader reads them."""
    fields = {}
    for word in line.split(" "):
        if "=" in word:
            name, value = word.split("=", 1)
            fields[name] = value.strip('"')
    return fields


def fix_summaries(err):
    """The correction pass a commit's own standard error reports: how many paths its pass changed, and the line's head.

    A pass over 10,000 paths writes one summary line naming every one of them, so the count and the line's first part
    are kept rather than a quarter of a megabyte per round in the samples.
    """
    summaries = []
    for line in err.split("\n"):
        if '"type":"fix-summary"' not in line:
            continue
        try:
            summary = json.loads(line.strip())
        except ValueError:
            # A line this script cannot read is named as one it could not read, and the round goes on.
            summaries.append({"unread": line.strip()[:120]})
            continue
        changed = summary.get("changedPaths", [])
        summaries.append({
            "trigger": summary.get("trigger"),
            "passes": summary.get("passes"),
            "changed_paths": len(changed) if isinstance(changed, list) else None,
        })
    return summaries


def offset_of(path):
    """The size of a file in bytes, or zero when it is not there, which is the point a round's own lines start at."""
    if not os.path.exists(path):
        return 0
    return os.path.getsize(path)


def paired_order(round_number):
    """The three arms of one paired round, in the order this round takes them: each round starts one arm later."""
    # What: how far the rotation has moved the first arm by this round.
    # Why:  a cyclic shift puts each of the three arms first in one round of every three.
    #
    # In TS you'd write (pseudocode):
    # ```ts
    # const shift = roundNumber % PAIRED_ARMS.length;
    # ```
    shift = round_number % len(PAIRED_ARMS)
    # What: the rotated order, the tail of the arms followed by its head.
    # Why:  the round takes exactly the three arms once each, and only which one goes first moves.
    #
    # In TS you'd write (pseudocode):
    # ```ts
    # return [...PAIRED_ARMS.slice(shift), ...PAIRED_ARMS.slice(0, shift)];
    # ```
    return list(PAIRED_ARMS[shift:]) + list(PAIRED_ARMS[:shift])


def run_round(shape_name, fixtures, order, round_number, root, runtime, phase):
    """One round: every arm prepared outside the timer from the same change set, then its commit timed, in this round's order."""
    rows = []
    # The one word this round's bytes carry, made once so both arms commit the same change and not merely the same size.
    word = "{:016x}".format(random.getrandbits(64))
    print("MEASURE shape={} phase={} round={} order={}".format(shape_name, phase, round_number, ",".join(order)), flush=True)
    for role in order:
        fixture = fixtures[role]
        directory = fixture["directory"]
        side = "wrapped" if role != ROLE_DIRECT else "direct"
        prepare(fixture, shape_name, round_number, word, root, runtime)
        record_offset = offset_of(os.path.join(directory, ".git", COMMIT_TIMING_LOG))
        service_offset = offset_of(fixture["log"]) if fixture["log"] is not None else 0
        elapsed, status, _out, err = timed(side, directory, command_for(side, shape_name, round_number), root, runtime, role)
        # The commit's own records and its service's lines are read after the commit returned, inside no timer.
        records = []
        answers = []
        if side == "wrapped":
            records = timing_records(directory, record_offset)
            # A commit the service answered writes a landing; one that took the native path has none, and its arm waits
            # only a moment for a line that will never come.
            landing = records[-1].get("landing") if len(records) > 0 else None
            deadline = time.time() + (ANSWER_DEADLINE_SECONDS if landing is not None else 1.0)
            while True:
                answers = service_answers(fixture["log"], service_offset)
                if len(answers) > 0:
                    break
                if time.time() > deadline:
                    break
                time.sleep(POLL_SECONDS)
        row = {
            "shape": shape_name,
            "phase": phase,
            "round": round_number,
            "arm": role,
            "wrapped": side == "wrapped",
            "ms": round(elapsed, 1),
            "status": status,
            "tree": head_tree(directory, root, runtime, role),
            "stderr_tail": err.strip().split("\n")[-1] if err.strip() != "" else "",
            "timing": records[-1] if len(records) > 0 else None,
            "answer": answer_fields(answers[-1]) if len(answers) > 0 else None,
            "fix_summaries": fix_summaries(err),
        }
        rows.append(row)
        print(
            "MEASURE shape={} phase={} round={} arm={} ms={:.1f} status={} tree={} timing_totalMs={} prepareMs={} buildMs={} submitMs={} gateMs={} handoffMs={} landing={}".format(
                shape_name,
                phase,
                round_number,
                role,
                elapsed,
                status,
                row["tree"],
                row["timing"].get("totalMs") if row["timing"] else None,
                row["timing"].get("prepareMs") if row["timing"] else None,
                row["timing"].get("buildMs") if row["timing"] else None,
                row["timing"].get("submitMs") if row["timing"] else None,
                row["timing"].get("gateMs") if row["timing"] else None,
                row["timing"].get("handoffMs") if row["timing"] else None,
                row["answer"].get("landing_ms") if row["answer"] else None,
            ),
            flush=True,
        )
        if status != 0:
            print("MEASURE shape={} phase={} round={} arm={} FAILED status={} last_stderr={}".format(shape_name, phase, round_number, role, status, row["stderr_tail"]), flush=True)
        for summary in row["fix_summaries"]:
            print("MEASURE shape={} phase={} round={} arm={} fix-summary {}".format(shape_name, phase, round_number, role, json.dumps(summary)), flush=True)
    return rows


def median(values):
    """The middle value of a sorted list, or the mean of the two middle values of an even one."""
    ordered = sorted(values)
    count = len(ordered)
    if count == 0:
        return None
    middle = count // 2
    if count % 2 == 1:
        return ordered[middle]
    return (ordered[middle - 1] + ordered[middle]) / 2.0


def spread_of(values):
    """How far a set of readings of one arm spreads: the range, and the range as a fraction of the middle reading."""
    if len(values) < 2:
        return None
    low = min(values)
    high = max(values)
    middle = median(values)
    if middle == 0:
        return None
    return {
        "min_ms": round(low, 1),
        "max_ms": round(high, 1),
        "range_ms": round(high - low, 1),
        "range_of_median": round((high - low) / middle, 4),
    }


def rows_of(rows, round_number, role):
    """The one successful row of one round and one arm, or none."""
    found = [row for row in rows if row["round"] == round_number and row["arm"] == role and row["status"] == 0]
    return found[0] if len(found) == 1 else None


def summary_of_shape(shape_name, spread_rows, paired_rows):
    """What one shape's rounds add up to: the spread, every paired round with its own bound, and whether both arms landed one tree."""
    result = {"shape": shape_name, "reason": SHAPE_REASONS.get(shape_name, "")}
    # The spread: one binary in both arms on the same repeated workload, so any spread is the harness's and the machine's.
    spread_by_arm = {}
    for role in ("control-a", "control-b"):
        values = [row["ms"] for row in spread_rows if row["arm"] == role and row["status"] == 0]
        if len(values) > 0:
            spread_by_arm[role] = {
                "ms": values,
                "spread": spread_of(values),
                "median_ms": round(median(values), 1) if median(values) is not None else None,
            }
    pairs = []
    for number in range(0, max((row["round"] for row in spread_rows), default=-1) + 1):
        left = rows_of(spread_rows, number, "control-a")
        right = rows_of(spread_rows, number, "control-b")
        if left is not None and right is not None:
            pairs.append({
                "round": number,
                "ratio": round(left["ms"] / right["ms"], 4),
                "delta_ms": round(left["ms"] - right["ms"], 1),
            })
    result["spread"] = spread_by_arm
    result["spread_pairs"] = pairs
    result["spread_ratios"] = [pair["ratio"] for pair in pairs]
    # The paired rounds: each round's own delta, bound and verdict, because the rule holds for every commit.
    rounds = []
    failed = []
    for number in range(0, max((row["round"] for row in paired_rows), default=-1) + 1):
        direct = rows_of(paired_rows, number, ROLE_DIRECT)
        main_arm = rows_of(paired_rows, number, ROLE_MAIN)
        before = rows_of(paired_rows, number, ROLE_BEFORE)
        if direct is None or main_arm is None or before is None:
            failed.append({
                "round": number,
                "direct": [row["status"] for row in paired_rows if row["round"] == number and row["arm"] == ROLE_DIRECT],
                "main": [row["status"] for row in paired_rows if row["round"] == number and row["arm"] == ROLE_MAIN],
                "before": [row["status"] for row in paired_rows if row["round"] == number and row["arm"] == ROLE_BEFORE],
            })
            continue
        native_ms = direct["ms"]
        main_ms = main_arm["ms"]
        before_ms = before["ms"]
        # What: the added time the rule judges, and the bound it must stay under.
        # Why:  each round is judged alone, because the bound holds for each commit and not for a percentile.
        #
        # In TS you'd write (pseudocode):
        # ```ts
        # const delta = mainMs - nativeMs; const limit = Math.max(5_000, 2 * nativeMs);
        # ```
        delta = main_ms - native_ms
        # The judge's own arithmetic, `commitDeltaBound` in `bin/native-perf-judge.ts`.
        limit = max(BOUND_FLOOR_MILLISECONDS, BOUND_NATIVE_FACTOR * native_ms)
        rounds.append({
            "round": number,
            "native_ms": native_ms,
            "main_ms": main_ms,
            "before_ms": before_ms,
            "delta_ms": round(delta, 1),
            "limit_ms": round(limit, 1),
            "ratio": round(main_ms / native_ms, 4),
            "inside": delta < limit,
            "delta_before_ms": round(before_ms - native_ms, 1),
            "inside_before": (before_ms - native_ms) < max(BOUND_FLOOR_MILLISECONDS, BOUND_NATIVE_FACTOR * native_ms),
            "ratio_before_over_native": round(before_ms / native_ms, 4),
            "ratio_main_over_before": round(main_ms / before_ms, 4),
            "same_tree": direct["tree"] is not None and direct["tree"] == main_arm["tree"] and direct["tree"] == before["tree"],
            "corrected": any(summary.get("changed_paths") for summary in main_arm["fix_summaries"]),
            "corrected_paths": [summary.get("changed_paths") for summary in main_arm["fix_summaries"]],
            "timing": main_arm["timing"],
            "timing_before": before["timing"],
            "answer": main_arm["answer"],
            "fix_summaries": main_arm["fix_summaries"],
        })
    result["rounds"] = rounds
    result["failed_rounds"] = failed
    if len(rounds) > 0:
        deltas = [item["delta_ms"] for item in rounds]
        ratios = [item["ratio"] for item in rounds]
        bought = [item["ratio_main_over_before"] for item in rounds]
        before_ratios = [item["ratio_before_over_native"] for item in rounds]
        result["delta_ms"] = deltas
        result["median_delta_ms"] = round(median(deltas), 1)
        result["delta_range_ms"] = [min(deltas), max(deltas)]
        result["ratios"] = ratios
        result["median_ratio"] = round(median(ratios), 4)
        result["ratio_range"] = [min(ratios), max(ratios)]
        # What: the ratio of main's wrapper to the tree before the three merges, per round, with its range.
        # Why:  this is what the three merges bought together, and a median alone hides a round that moved.
        #
        # In TS you'd write (pseudocode):
        # ```ts
        # const bought = rounds.map((r) => r.mainMs / r.beforeMs);
        # ```
        result["ratios_main_over_before"] = bought
        result["median_ratio_main_over_before"] = round(median(bought), 4)
        result["ratio_main_over_before_range"] = [min(bought), max(bought)]
        result["ratios_before_over_native"] = before_ratios
        result["median_ratio_before_over_native"] = round(median(before_ratios), 4)
        result["ratio_before_over_native_range"] = [min(before_ratios), max(before_ratios)]
        result["rounds_inside"] = len([item for item in rounds if item["inside"]])
        result["rounds_inside_before"] = len([item for item in rounds if item["inside_before"]])
        result["rounds_total"] = len(rounds)
        result["rounds_with_one_tree"] = len([item for item in rounds if item["same_tree"]])
    return result


def main():
    """The whole measurement: for each shape, four fresh fixtures, the spread first, then the interleaved paired rounds."""
    parser = argparse.ArgumentParser()
    parser.add_argument("--binary", required=True)
    parser.add_argument("--binary-before", required=True)
    parser.add_argument("--root", required=True)
    parser.add_argument("--runtime", required=True)
    parser.add_argument("--shape", default="edits-20000,new-files-20000,corrections-10000,commit-a-4096")
    parser.add_argument("--spread-rounds", type=int, default=4)
    parser.add_argument("--paired-rounds", type=int, default=6)
    parser.add_argument("--tracked", type=int, default=TRACKED_FILES)
    # A divisor of every shape's own count, so the harness itself can be run against a small fixture before a round
    # pays for 20,000 files; a round that reports a ratio runs it at the default, 1.
    parser.add_argument("--scale", type=float, default=1.0)
    # Milliseconds planted inside a wrapped arm's timed commit, zero in every measured run: the harness's own control.
    parser.add_argument("--plant-milliseconds", type=float, default=0.0)
    parser.add_argument("--output")
    options = parser.parse_args()
    global PLANT_MILLISECONDS
    PLANT_MILLISECONDS = options.plant_milliseconds
    if options.scale != 1.0:
        # Every shape's count is scaled, and the reason line says so, so a scaled run cannot be read as a measured one.
        for shape_name in list(SHAPES):
            shape = SHAPES[shape_name]
            shape["tracked"] = max(1, int(shape["tracked"] * options.scale)) if shape["tracked"] > 0 else 0
            shape["added"] = max(0, int(shape["added"] * options.scale))
            SHAPE_REASONS[shape_name] = "scaled by {}: {}".format(options.scale, SHAPE_REASONS[shape_name])
    binary = os.path.realpath(options.binary)
    # What: the older build every paired round's `before` arm runs.
    # Why:  the ratio of main's arm to this one is what issue 6358's three merges bought together.
    #
    # In TS you'd write (pseudocode):
    # ```ts
    # const binaryBefore = realpath(options.binaryBefore);
    # ```
    binary_before = os.path.realpath(options.binary_before)
    root = options.root
    runtime = options.runtime
    shapes = [word.strip() for word in options.shape.split(",")]
    for name in ("home", "cache", "state", "config", "no-runtime", "journal"):
        os.makedirs(os.path.join(root, name), exist_ok=True)
    os.makedirs(runtime, exist_ok=True)
    os.makedirs(os.path.join(runtime, SOCKET_DIRECTORY), exist_ok=True)
    # Every wrapped role's directory holds one `git`: the build that role measures, so the two paired wrapper arms and
    # the spread's two control arms each run one binary and differ in nothing but which rounds they take.
    for role in ROLES_WRAPPED:
        os.makedirs(os.path.join(root, "bin-" + role), exist_ok=True)
        link = os.path.join(root, "bin-" + role, "git")
        if os.path.lexists(link):
            os.unlink(link)
        # What: the build this role's `git` is a link to.
        # Why:  the arm named `before` must run the older build, and every other wrapper arm runs this branch.
        #
        # In TS you'd write (pseudocode):
        # ```ts
        # const binaryOfRole = role === 'before' ? binaryBefore : binary;
        # ```
        binary_of_role = binary_before if role == ROLE_BEFORE else binary
        os.symlink(binary_of_role, link)
    # One prepared fixture, copied fresh for every role of every shape: no phase inherits another phase's objects.
    base = os.path.join(root, "base")
    if not os.path.isdir(os.path.join(base, ".git")):
        base_fixture(base, root, runtime, options.tracked)
    print("MEASURE binary={} binary_before={} shapes={} spread_rounds={} paired_rounds={}".format(binary, binary_before, ",".join(shapes), options.spread_rounds, options.paired_rounds), flush=True)
    document = {"binary": binary, "binary_before": binary_before, "shapes": [], "spread_rounds": options.spread_rounds, "paired_rounds": options.paired_rounds, "plant_milliseconds": PLANT_MILLISECONDS}
    try:
        for shape_name in shapes:
            if shape_name not in SHAPES:
                raise SystemExit("no shape named {}".format(shape_name))
            fixtures = {}
            for role in (ROLE_DIRECT,) + ROLES_WRAPPED:
                directory = os.path.join(root, "shape-" + shape_name + "-" + role)
                copy_tree(base, directory)
                fixtures[role] = {
                    "role": role,
                    "directory": directory,
                    "log": None if role == ROLE_DIRECT else os.path.join(root, "service-" + shape_name + "-" + role + ".log"),
                    "stop": None,
                    # The build this fixture's arms run; real Git's arm runs the system's own Git instead.
                    "binary": None if role == ROLE_DIRECT else (binary_before if role == ROLE_BEFORE else binary),
                }
            try:
                for role in ROLES_WRAPPED:
                    start_service(fixtures[role], fixtures[role]["binary"], root, runtime)
                spread_rows = []
                # The spread is measured first, with one binary in both arms on the same repeated workload.
                for number in range(options.spread_rounds):
                    spread_rows.extend(run_round(shape_name, fixtures, ["control-a", "control-b"], number, root, runtime, "spread"))
                paired_rows = []
                # Each paired round takes the three arms in an order that rotates from round to round.
                for number in range(options.paired_rounds):
                    paired_rows.extend(run_round(shape_name, fixtures, paired_order(number), number, root, runtime, "paired"))
            finally:
                for role in ROLES_WRAPPED:
                    if fixtures[role]["stop"] is not None:
                        fixtures[role]["stop"]()
            summary = summary_of_shape(shape_name, spread_rows, paired_rows)
            summary["spread_rows"] = spread_rows
            summary["paired_rows"] = paired_rows
            document["shapes"].append(summary)
            # The samples are written after every shape, so a run that ends later still leaves the shapes it finished:
            # on 2026-12-03 a run's stream and its samples both died with an ssh connection, and nothing of it survived.
            if options.output is not None:
                with open(options.output, "w", encoding="utf-8") as handle:
                    handle.write(json.dumps(document, indent=2) + "\n")
            print("SUMMARY " + json.dumps({key: summary[key] for key in ("shape", "spread", "spread_ratios", "median_ratio", "ratio_range", "median_delta_ms", "delta_range_ms", "median_ratio_main_over_before", "ratio_main_over_before_range", "median_ratio_before_over_native", "ratio_before_over_native_range", "rounds_inside", "rounds_inside_before", "rounds_total", "rounds_with_one_tree") if key in summary}), flush=True)
            for name in list(fixtures):
                shutil.rmtree(fixtures[name]["directory"], ignore_errors=True)
    finally:
        pass
    if options.output is not None:
        with open(options.output, "w", encoding="utf-8") as handle:
            handle.write(json.dumps(document, indent=2) + "\n")
        print("MEASURE wrote {}".format(options.output), flush=True)
    # The printed document leaves out the per-round timing ledgers, which the written file keeps: a run's log is read by a
    # person, and the figures a person needs are the rounds' own times, bounds and verdicts.
    compact = {"binary": document["binary"], "binary_before": document["binary_before"], "spread_rounds": document["spread_rounds"], "paired_rounds": document["paired_rounds"], "plant_milliseconds": document["plant_milliseconds"], "shapes": []}
    for shape in document["shapes"]:
        trimmed = {"shape": shape["shape"], "reason": shape["reason"], "spread": shape["spread"], "spread_ratios": shape["spread_ratios"], "failed_rounds": shape["failed_rounds"]}
        for key in ("median_ratio", "ratio_range", "median_delta_ms", "delta_range_ms", "median_ratio_main_over_before", "ratio_main_over_before_range", "median_ratio_before_over_native", "ratio_before_over_native_range", "rounds_inside", "rounds_inside_before", "rounds_total", "rounds_with_one_tree"):
            if key in shape:
                trimmed[key] = shape[key]
        trimmed["rounds"] = []
        for item in shape["rounds"]:
            trimmed["rounds"].append({
                "round": item["round"],
                "native_ms": item["native_ms"],
                "main_ms": item["main_ms"],
                "before_ms": item["before_ms"],
                "delta_ms": item["delta_ms"],
                "limit_ms": item["limit_ms"],
                "ratio": item["ratio"],
                "inside": item["inside"],
                "inside_before": item["inside_before"],
                "ratio_main_over_before": item["ratio_main_over_before"],
                "ratio_before_over_native": item["ratio_before_over_native"],
                "same_tree": item["same_tree"],
                "corrected": item["corrected"],
                "answered_by_the_service": item["answer"] is not None,
                "steps": item["timing"].get("steps") if item["timing"] else None,
                "steps_before": item["timing_before"].get("steps") if item["timing_before"] else None,
            })
        compact["shapes"].append(trimmed)
    print("JSON " + json.dumps(compact), flush=True)
    # A shape with one round outside the rule is the answer this run was asked for, not a failure of the run itself.
    return 0


if __name__ == "__main__":
    sys.exit(main())
