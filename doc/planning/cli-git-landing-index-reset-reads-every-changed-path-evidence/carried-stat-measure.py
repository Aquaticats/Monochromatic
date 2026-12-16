#!/usr/bin/env python3
"""What: one round's measurement of the stat data a landing carries, on the rented machine, in the page's own shapes.

Why: the crate compiles only on a rented machine, and a change that spares a read has to be shown beside the build it
changes rather than beside a figure from another day (`AGENTS.md` rule `TVC`: a timing is a ratio to a control arm run
interleaved in the same round). One invocation runs two builds over the same fixture, pass by pass in turn, alternating
which build goes first, and reads each landing's own line about the request it answered: the time it held
`.git/index.lock`, the time its index update took, and the time the whole landing took. The build at the round's base is
the control arm and native Git's commit of the same state is the third arm, which is what the package's latency rule is
read against.

Why Python and not the page's TypeScript: the preparation of a rented machine installs no Node
(`package/git-policy/cli/bin/native-rented-machine-prepare.ts` says so, and only `pnpm` arrives, whose tarball carries a
runtime of its own and no `node`), and the image's own interpreter is present.

How: `python3 carry-measure.py --binary <carrying build> --other <the base build> --root <dir> --runtime <dir>
     --shape a,b --passes 4 [--label rented]`
Every Git process carries its own `HOME`, its own `XDG_*` directories and no session bus address, so nothing reaches
that account's commit service or settings. Nothing is written outside `--root` and `--runtime`.

Unapproved and non-final: the owner declares completion.
"""

import argparse
import json
import os
import shutil
import socket
import subprocess
import time

# The one Git this script runs directly, by absolute path so that a wrapper on a PATH cannot answer for it.
REAL_GIT = "/usr/bin/git"
# The directory under the runtime directory the service's socket lives in, as the wrapper names it.
SOCKET_DIRECTORY = "monochromatic-git-policy-cli"
# The longest socket path a `sun_path` holds.
SOCKET_PATH_LIMIT = 107
# How long a service start may take before this run calls it a failure, in seconds.
START_DEADLINE_SECONDS = 30.0
# How long one landing's answered line may take to appear after the command that asked for it, in seconds.
ANSWER_DEADLINE_SECONDS = 10.0
# The files under `many/` the plain fixture tracks: one of 33 MiB and 4,096 twelve-byte ones.
PLAIN_MANY = 4097
# The index of the big file inside `many/`, which the `a` shape never changes.
BIG_FILE_INDEX = 0
# How many bytes the big file holds.
BIG_FILE_BYTES = 34603008
# How long the wrapper waits for a Git step that shows no sign of work, in seconds.
CHILD_WAIT_SECONDS = 3600
# The service's words that select its own mode, as `src/native/service/service_main.rs` spells them.
SERVICE_MODE_WORDS = ["monochromatic-git-policy-cli", "service", "run"]
# The 128-bit FNV-1a offset basis of the instance name, as `e2e/service-launch-fixture.ts` holds it.
FNV_OFFSET = 0x6C62272E07BB014262B821756295C58D
# The 128-bit FNV-1a prime of the instance name.
FNV_PRIME = 0x0000000001000000000000000000013B
# The 128-bit mask the instance name's hash is kept under.
FNV_MASK = (1 << 128) - 1
# How many hexadecimal digits the instance name holds.
INSTANCE_NAME_DIGITS = 32


def instance_of(git_dir):
    """The instance name the service of one Git directory binds its socket under."""
    real = os.path.realpath(git_dir) if os.path.isdir(git_dir) else git_dir
    value = FNV_OFFSET
    for byte in real.encode():
        value = ((value ^ byte) * FNV_PRIME) & FNV_MASK
    return format(value, "0{}x".format(INSTANCE_NAME_DIGITS))


def environment(side, root, runtime, arm):
    """The environment of every Git process of this run: the arm's own directory first for the wrapped side."""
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
        base["PATH"] = os.path.join(root, "bin-" + arm) + ":/usr/bin:/bin"
        base["XDG_RUNTIME_DIR"] = runtime
    else:
        base["PATH"] = "/usr/bin:/bin"
        base["XDG_RUNTIME_DIR"] = os.path.join(root, "no-runtime")
    return base


def git(side, directory, arguments, root, runtime, arm):
    """One Git process of this run, and its status with its two streams."""
    program = os.path.join(root, "bin-" + arm, "git") if side == "wrapped" else REAL_GIT
    run = subprocess.run(
        [program] + list(arguments),
        cwd=directory,
        env=environment(side, root, runtime, arm),
        capture_output=True,
    )
    return run.returncode, run.stdout.decode("utf-8", "replace"), run.stderr.decode("utf-8", "replace")


def setup(directory, arguments, root, runtime, arm):
    """A native Git process whose failure ends the run."""
    status, _out, err = git("direct", directory, arguments, root, runtime, arm)
    if status != 0:
        raise SystemExit("git {} failed in {}: {}".format(" ".join(arguments), directory, err))


def plain_fixture(directory, root, runtime, arm):
    """One committed fixture: `a.txt`, and `many/` holding one 33 MiB file and 4,096 twelve-byte ones."""
    os.makedirs(directory, exist_ok=True)
    setup(directory, ["init", "--quiet", "--initial-branch=main"], root, runtime, arm)
    with open(os.path.join(directory, "a.txt"), "w", encoding="utf-8") as handle:
        handle.write("base a\n")
    os.makedirs(os.path.join(directory, "many"), exist_ok=True)
    with open(os.path.join(directory, "many", "f{}.txt".format(BIG_FILE_INDEX)), "wb") as handle:
        handle.write(b"a" * BIG_FILE_BYTES)
    for number in range(1, PLAIN_MANY):
        with open(os.path.join(directory, "many", "f{}.txt".format(number)), "w", encoding="utf-8") as handle:
            handle.write("{}\n".format(number))
    for key, value in (
        ("gc.auto", "0"),
        ("maintenance.auto", "false"),
        ("maintenance.autoDetach", "false"),
        ("gc.autoDetach", "false"),
    ):
        setup(directory, ["config", key, value], root, runtime, arm)
    setup(directory, ["add", "--", "."], root, runtime, arm)
    setup(directory, ["commit", "--quiet", "--message=base"], root, runtime, arm)
    setup(directory, ["tag", "base"], root, runtime, arm)


def prepare_plain(directory, pass_number, staged, root, runtime, arm):
    """The plain shapes' per-pass state: the worktree edited away from HEAD, and for the staged shape also staged."""
    setup(directory, ["reset", "--quiet", "--hard", "HEAD"], root, runtime, arm)
    first = BIG_FILE_INDEX if staged else BIG_FILE_INDEX + 1
    for number in range(first, PLAIN_MANY):
        with open(os.path.join(directory, "many", "f{}.txt".format(number)), "w", encoding="utf-8") as handle:
            handle.write("{} pass {}\n".format(number, pass_number))
    if staged:
        setup(directory, ["add", "--all"], root, runtime, arm)


def command_for(side, pass_number, shape):
    """The wrapper's own policy opt-outs, which native Git has no words for: the commit either way is the same one."""
    message = "--message=pass {}".format(pass_number)
    opt_outs = []
    if side == "wrapped":
        opt_outs.append("--no-enforce-only")
        if shape == "a":
            opt_outs.append("--no-enforce-bulk-add")
    if shape == "a":
        return ["commit", "--quiet"] + opt_outs + [message, "--all"]
    return ["commit", "--quiet"] + opt_outs + [message]


def prepare(directory, pass_number, shape, root, runtime, arm):
    """One pass's state in one repository."""
    prepare_plain(directory, pass_number, shape == "b", root, runtime, arm)


def copy_tree(source, target):
    """A copy of one fixture, tried again after a repack moved something under it."""
    for _attempt in range(3):
        shutil.rmtree(target, ignore_errors=True)
        copied = subprocess.run(["cp", "--recursive", "--preserve=all", os.path.join(source, "."), target], capture_output=True)
        if copied.returncode == 0:
            return
    raise SystemExit("cp {} {} failed three times: {}".format(source, target, copied.stderr.decode("utf-8", "replace")))


def listening(socket_path):
    """Whether a service is listening on a socket."""
    attempt = socket.socket(socket.AF_UNIX, socket.SOCK_STREAM)
    attempt.settimeout(0.2)
    try:
        attempt.connect(socket_path)
        return True
    except OSError:
        return False
    finally:
        attempt.close()


def start_service(shape, arm, repository, service_log, binary, root, runtime):
    """One arm's commit service, started here as the package's binary tests and `native:perf` start one."""
    git_dir = os.path.join(repository, ".git")
    instance = instance_of(git_dir)
    socket_path = os.path.join(runtime, SOCKET_DIRECTORY, instance + ".sock")
    if len(socket_path.encode()) > SOCKET_PATH_LIMIT:
        raise SystemExit("the socket path is {} bytes: {}".format(len(socket_path.encode()), socket_path))
    if os.path.exists(socket_path) and not listening(socket_path):
        os.unlink(socket_path)
    log = open(service_log, "a", encoding="utf-8")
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
        """Stops the service, and waits for it, so a run leaves no program behind."""
        if service.poll() is not None:
            return
        service.terminate()
        deadline = time.time() + 10.0
        while service.poll() is None and time.time() < deadline:
            time.sleep(0.05)
        if service.poll() is None:
            service.kill()

    deadline = time.time() + START_DEADLINE_SECONDS
    while not listening(socket_path):
        if service.poll() is not None:
            stop()
            raise SystemExit(
                "the service of {} ended before it listened at {}: {}".format(
                    git_dir, socket_path, open(service_log, encoding="utf-8").read()
                )
            )
        if time.time() > deadline:
            stop()
            raise SystemExit("the service of {} never listened at {}".format(git_dir, socket_path))
        time.sleep(0.01)
    print("measure shape={} arm={} build={} service={}".format(shape, arm, binary, service_log), flush=True)
    return stop


def field(line, name):
    """One field of a line that writes its figures as ` name=value`."""
    marker = " " + name + "="
    at = line.find(marker)
    if at < 0:
        return None
    rest = line[at + len(marker):]
    return rest.split(" ")[0].strip('"')


def answered(service_log, offset):
    """The service's own line about the request it answered."""
    if not os.path.exists(service_log):
        return None
    with open(service_log, encoding="utf-8", errors="replace") as handle:
        handle.seek(offset)
        fresh = handle.read()
    line = None
    for one in fresh.split("\n"):
        if "answered request=" in one:
            line = one
    if line is None:
        return None
    return {
        "index_update_ms": field(line, "index_update_ms"),
        "lock_hold_ms": field(line, "lock_hold_ms"),
        "lock_wait_ms": field(line, "lock_wait_ms"),
        "landing_ms": field(line, "landing_ms"),
        "reads_content_ms": field(line, "reads_content_ms"),
    }


def timed(side, directory, arguments, root, runtime, arm):
    """One timed command: its elapsed milliseconds and what it wrote on standard error."""
    began = time.monotonic()
    status, _out, err = git(side, directory, arguments, root, runtime, arm)
    elapsed = (time.monotonic() - began) * 1000.0
    if status != 0:
        raise SystemExit("{} {} failed in {}: {}".format(side, " ".join(arguments), directory, err))
    return elapsed, err


def run_pass(shape, arm, directories, service_log, pass_number, root, runtime):
    """One pass of one shape: both sides prepared outside the timer, both commits timed."""
    order = ["direct", "wrapped"] if pass_number % 2 == 0 else ["wrapped", "direct"]
    direct_ms = None
    wrapped_ms = None
    landing = None
    for side in order:
        directory = directories[side]
        prepare(directory, pass_number, shape, root, runtime, arm)
        offset = os.path.getsize(service_log) if os.path.exists(service_log) else 0
        elapsed, _err = timed(side, directory, command_for(side, pass_number, shape), root, runtime, arm)
        if side == "direct":
            direct_ms = elapsed
        else:
            wrapped_ms = elapsed
            deadline = time.time() + ANSWER_DEADLINE_SECONDS
            while True:
                landing = answered(service_log, offset)
                if landing is not None or time.time() > deadline:
                    break
                time.sleep(0.02)
        print(
            "measure shape={} arm={} pass={} side={} ms={:.1f}".format(shape, arm, pass_number, side, elapsed),
            flush=True,
        )
    if landing is not None:
        print(
            "measure shape={} arm={} pass={} landing index_update_ms={} lock_hold_ms={} landing_ms={}\n".format(
                shape,
                arm,
                pass_number,
                landing.get("index_update_ms"),
                landing.get("lock_hold_ms"),
                landing.get("landing_ms"),
            ),
            flush=True,
        )
    return {
        "pass": pass_number,
        "order": ",".join(order),
        "direct_ms": round(direct_ms, 1),
        "wrapped_ms": round(wrapped_ms, 1),
        "delta_ms": round(wrapped_ms - direct_ms, 1),
        "ratio": round(wrapped_ms / direct_ms, 3),
        "landing": landing,
    }


def number_of(value):
    """One figure of a landing's line as a number, or nothing when it is absent."""
    try:
        return float(value)
    except (TypeError, ValueError):
        return None


def summary_of(shape, arm, rows):
    """What one arm's passes add up to: the raw times, the paired differences, and each landing's own figures."""
    deltas = sorted(row["delta_ms"] for row in rows)
    ratios = [row["ratio"] for row in rows]
    holds = sorted(
        holds_of for holds_of in (number_of((row["landing"] or {}).get("lock_hold_ms")) for row in rows) if holds_of is not None
    )
    return {
        "shape": shape,
        "arm": arm,
        "passes": len(rows),
        "direct_ms": [row["direct_ms"] for row in rows],
        "wrapped_ms": [row["wrapped_ms"] for row in rows],
        "deltas_ms": [row["delta_ms"] for row in rows],
        "median_delta_ms": deltas[len(deltas) // 2] if deltas else None,
        "delta_range_ms": [min(deltas), max(deltas)] if deltas else None,
        "ratio_range": [min(ratios), max(ratios)] if ratios else None,
        "within_the_bound": [row["delta_ms"] <= max(5000.0, 2.0 * row["direct_ms"]) for row in rows],
        "lock_hold_ms": [row["landing"] and row["landing"].get("lock_hold_ms") for row in rows],
        "median_lock_hold_ms": holds[len(holds) // 2] if holds else None,
        "lock_hold_range_ms": [min(holds), max(holds)] if holds else None,
        "landing": [row["landing"] for row in rows],
    }


def paired(shape, arms, runs):
    """Each pair of the two builds' passes: the ratio of one to the other, with its range.

    Why: the decision statistic is a paired one, because the two builds ran in the same round, alternating which went
    first, so the machine's own load is carried by both sides of each pair.
    """
    if len(runs) < 2:
        return None
    by_arm = {run["arm"]: run["rows"] for run in runs}
    first, second = arms
    holds = []
    wrapped = []
    for left, right in zip(by_arm[first], by_arm[second]):
        left_hold = number_of((left["landing"] or {}).get("lock_hold_ms"))
        right_hold = number_of((right["landing"] or {}).get("lock_hold_ms"))
        if left_hold is not None and right_hold not in (None, 0.0):
            holds.append(left_hold / right_hold)
        wrapped.append(left["wrapped_ms"] / right["wrapped_ms"])
    return {
        "shape": shape,
        "numerator": first,
        "denominator": second,
        "lock_hold_ratio_range": [round(min(holds), 4), round(max(holds), 4)] if holds else None,
        "lock_hold_ratios": [round(one, 4) for one in holds],
        "wrapped_ratio_range": [round(min(wrapped), 4), round(max(wrapped), 4)],
        "wrapped_ratios": [round(one, 4) for one in wrapped],
    }


def main():
    """The whole measurement: for every shape, all arms run pass by pass, so the two builds share the machine's load."""
    parser = argparse.ArgumentParser()
    parser.add_argument("--binary", required=True)
    parser.add_argument("--other")
    parser.add_argument("--root", required=True)
    parser.add_argument("--runtime", required=True)
    parser.add_argument("--shape", required=True)
    parser.add_argument("--passes", type=int, default=4)
    parser.add_argument("--label", default="run")
    options = parser.parse_args()
    binary = os.path.realpath(options.binary)
    other = os.path.realpath(options.other) if options.other else None
    root = options.root
    runtime = options.runtime
    shapes = [word.strip() for word in options.shape.split(",")]
    arms = ["carried"] if other is None else ["carried", "proved"]
    for name in ("home", "cache", "state", "config"):
        os.makedirs(os.path.join(root, name), exist_ok=True)
    os.makedirs(runtime, exist_ok=True)
    os.makedirs(os.path.join(runtime, SOCKET_DIRECTORY), exist_ok=True)
    for arm in arms:
        build = other if (arm == "proved" and other is not None) else binary
        os.makedirs(os.path.join(root, "bin-" + arm), exist_ok=True)
        link = os.path.join(root, "bin-" + arm, "git")
        if os.path.lexists(link):
            os.unlink(link)
        os.symlink(build, link)
    for shape in shapes:
        shape_root = os.path.join(root, shape)
        fixture = os.path.join(shape_root, "fixture")
        if not os.path.isdir(os.path.join(fixture, ".git")):
            plain_fixture(fixture, root, runtime, "carried")
        runs = []
        for arm in arms:
            build = other if (arm == "proved" and other is not None) else binary
            # One pair of repositories per arm: both arms run the same passes, and a pass that meets a repository the
            # other arm has already committed would have nothing of its own to commit.
            directories = {
                "direct": os.path.join(shape_root, "direct-" + arm),
                "wrapped": os.path.join(shape_root, "wrapped-" + arm),
            }
            for directory in directories.values():
                copy_tree(fixture, directory)
            service_log = os.path.join(shape_root, "service-" + arm + ".log")
            stop = start_service(shape, arm, directories["wrapped"], service_log, build, root, runtime)
            runs.append({"arm": arm, "rows": [], "stop": stop, "log": service_log, "directories": directories})
        try:
            for pass_number in range(options.passes):
                order = runs if pass_number % 2 == 0 else list(reversed(runs))
                for run in order:
                    run["rows"].append(run_pass(shape, run["arm"], run["directories"], run["log"], pass_number, root, runtime))
        finally:
            for run in runs:
                run["stop"]()
        for run in runs:
            print(json.dumps(summary_of(shape, run["arm"], run["rows"]), indent=2), flush=True)
        if len(runs) == 2:
            print(json.dumps(paired(shape, arms, runs), indent=2), flush=True)


if __name__ == "__main__":
    main()
