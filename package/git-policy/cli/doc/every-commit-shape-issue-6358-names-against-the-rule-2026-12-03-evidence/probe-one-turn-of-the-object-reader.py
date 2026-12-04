# package/git-policy/cli: what one turn of the wrapper's object reader costs on this machine, measured against
# `git cat-file --batch` alone, with no wrapper and no watcher in the way.
#
# One turn is what one candidate's read costs today: one request line written, one wake of Git, and one reply read.
# The arms differ in nothing but how many request lines travel before the replies are read, so the difference between
# them is the round trip a read-ahead removes.

# `json` is not used here; this probe prints lines a person and a report read.
# `os` gives this script paths and sizes, the way node's `fs` and `path` do.
import os
# `subprocess` starts the one Git process and holds its two pipes, the way `child_process.spawn` does.
import subprocess
# `sys` carries the exit status this script ends with.
import sys
# `time` gives the monotonic readings a timing needs, the way `process.hrtime.bigint()` does.
import time

# The Git this probe starts, by absolute path so that no wrapper on a PATH answers for it.
REAL_GIT = "/usr/bin/git"

# How many request lines one run of the read-ahead arm carries: the window the wrapper is being measured for.
WINDOW = 64


def object_names(repository):
    """The object names of every tracked file, in index order, out of one `git ls-files --stage`."""
    listed = subprocess.run(
        [REAL_GIT, "ls-files", "--stage"],
        cwd=repository,
        capture_output=True,
        check=True,
    )
    names = []
    for line in listed.stdout.decode("utf-8", "replace").split("\n"):
        if line.strip() == "":
            continue
        # `<mode> <object> <stage>\t<path>`
        names.append(line.split(" ")[1])
    return names


def read_reply(handle):
    """One reply: its header line, then the object's bytes and the line feed Git ends them with."""
    header = handle.readline()
    if header == b"":
        raise SystemExit("git cat-file --batch ended before answering")
    size = int(header.split(b" ")[2])
    body = handle.read(size)
    handle.read(1)
    return size


def alternating(repository, names):
    """The arm the wrapper reads with today: one request line, then its reply, one candidate at a time."""
    started = time.monotonic()
    process = subprocess.Popen(
        [REAL_GIT, "cat-file", "--batch"],
        cwd=repository,
        stdin=subprocess.PIPE,
        stdout=subprocess.PIPE,
        stderr=subprocess.DEVNULL,
    )
    total = 0
    for name in names:
        process.stdin.write(name.encode() + b"\n")
        process.stdin.flush()
        total += read_reply(process.stdout)
    process.stdin.close()
    process.wait()
    return (time.monotonic() - started) * 1000.0, total


def in_runs(repository, names):
    """The arm a read-ahead gives: a window of request lines, then that window's replies."""
    started = time.monotonic()
    process = subprocess.Popen(
        [REAL_GIT, "cat-file", "--batch"],
        cwd=repository,
        stdin=subprocess.PIPE,
        stdout=subprocess.PIPE,
        stderr=subprocess.DEVNULL,
    )
    total = 0
    for begin in range(0, len(names), WINDOW):
        window = names[begin:begin + WINDOW]
        process.stdin.write(b"".join(name.encode() + b"\n" for name in window))
        process.stdin.flush()
        for _name in window:
            total += read_reply(process.stdout)
    process.stdin.close()
    process.wait()
    return (time.monotonic() - started) * 1000.0, total


def in_one_write(repository, names):
    """The floor: every request line in one write, and the whole reply stream read in bulk.

    This arm has no turn of ours at all, so what it costs is what Git itself spends on each object plus what reading
    its replies costs: no run of request lines can make the reader cheaper than this.
    """
    started = time.monotonic()
    process = subprocess.Popen(
        [REAL_GIT, "cat-file", "--batch"],
        cwd=repository,
        stdin=subprocess.PIPE,
        stdout=subprocess.PIPE,
        stderr=subprocess.DEVNULL,
    )
    answers, _errors = process.communicate(b"".join(name.encode() + b"\n" for name in names))
    return (time.monotonic() - started) * 1000.0, len(answers)


def main():
    """Both arms over the same objects, alternating, with the per-turn and per-byte figures each gives."""
    repository = sys.argv[1]
    rounds = int(sys.argv[2])
    names = object_names(repository)
    print("PROBE repository={} objects={} window={} rounds={}".format(repository, len(names), WINDOW, rounds), flush=True)
    for round_number in range(rounds):
        # Alternating the arms in one round is what keeps a slow moment from being read as one arm's cost.
        alternating_ms, alternating_bytes = alternating(repository, names)
        runs_ms, runs_bytes = in_runs(repository, names)
        floor_ms, floor_bytes = in_one_write(repository, names)
        turns = len(names)
        windows = (len(names) + WINDOW - 1) // WINDOW
        print(
            "PROBE round={} alternatingMs={:.1f} alternatingTurns={} alternatingNsPerTurn={:.0f} "
            "runsMs={:.1f} runsTurns={} runsNsPerTurn={:.0f} floorMs={:.1f} floorNsPerObject={:.0f} bytes={}".format(
                round_number,
                alternating_ms,
                turns,
                1000000.0 * alternating_ms / turns,
                runs_ms,
                windows,
                1000000.0 * runs_ms / windows,
                floor_ms,
                1000000.0 * floor_ms / turns,
                alternating_bytes,
            ),
            flush=True,
        )
        print(
            "PROBE round={} differenceMs={:.1f} differenceNsPerObject={:.0f}".format(
                round_number,
                alternating_ms - runs_ms,
                1000000.0 * (alternating_ms - runs_ms) / turns,
            ),
            flush=True,
        )
    print("PROBE the whole run ended", flush=True)
    return 0


if __name__ == "__main__":
    sys.exit(main())
