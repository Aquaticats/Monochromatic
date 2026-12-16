#!/usr/bin/env python3
"""run-one-arm: one arm of the four shapes, one clean daemon per shape.

usage: run-one-arm.py <arm> [<arm> ...]

    arm   one of the objects 01-prepare.sh built: master-stock,
          master-old-patch, master-mended, v1.8.0-stock, ...

For each arm it installs that arm's kernel program where the daemon loads it,
starts one listener on the loopback address and one daemon at debug level, and
runs the four shapes of this folder one after another, each against a daemon of
its own so that every reading starts from a nearly empty table:

    thread       the page's a-thread-exits in its thread shape: a thread that is
                 not the leader ends while the process lives
    single       the same program in its single shape: the only task that ends
                 is the process itself
    leader       leader-exits: the leader ends first and another thread runs on
    exec-thread  execs-from-a-thread: a thread that is not the leader calls
                 execve, which is the shape the record says leaves an entry

Each shape's readings are written under out/<arm>/<shape>/:

    measurements.txt   the arm's object, the table's shape, every reading the
                       run took and the probe's own words
    daemon.plain       the daemon's log with its colour codes off
    probe.out          the probe's own output
    table-<step>.json  the table's dump at that step, as bpftool gave it
    table-keys.txt     the same dumps reduced by table-entry.py --reduce
    read-back.txt      the daemon's own events for this shape, by their fields

A shape whose steps do not all happen stops the arm with status 2 and keeps what
it wrote, so a lost gate is a failed measurement and not a quiet pass.
"""
import os
import re
import shutil
import socket
import subprocess
import sys
import threading
import time

BASE = "/root/threadtable"
CURRENT = BASE + "/current"
PROBE = BASE + "/probe"
OBJECTS = BASE + "/objects"
OUT = BASE + "/out"
CONFIG = BASE + "/config.json"
RULES = PROBE + "/rules"
DAEMON = "/usr/local/bin/opensnitchd"
INSTALLED = "/usr/lib/opensnitchd/ebpf/opensnitch-procs.o"
PORT = 18080
GATE_WAIT_S = 180
ANSI = re.compile(r"\x1b\[[0-9;]*m")

SHAPES = ("thread", "single", "leader", "exec-thread")


class ShapeFailure(Exception):
    """A step of a shape did not happen."""


class Probe:
    """The shape's program, its output file, and a wait for a line of it."""

    def __init__(self, path, arguments, out_path):
        self.out_path = out_path
        self.handle = open(out_path, "w")
        self.process = subprocess.Popen(
            [path] + arguments, stdout=self.handle, stderr=subprocess.STDOUT
        )
        self.words = []

    def wait_for(self, prefix, limit_s=GATE_WAIT_S):
        deadline = time.time() + limit_s
        while time.time() < deadline:
            with open(self.out_path) as handle:
                lines = handle.read().splitlines()
            for line in lines:
                if line.startswith(prefix):
                    return line
            if self.process.poll() is not None and prefix not in lines:
                time.sleep(0.2)
                with open(self.out_path) as handle:
                    lines = handle.read().splitlines()
                for line in lines:
                    if line.startswith(prefix):
                        return line
                raise ShapeFailure(
                    "the probe ended with status %s before printing %r; it printed %r"
                    % (self.process.returncode, prefix, lines)
                )
            time.sleep(0.05)
        raise ShapeFailure("the probe printed no %r within %d s" % (prefix, limit_s))

    def wait_end(self, limit_s=GATE_WAIT_S):
        try:
            status = self.process.wait(timeout=limit_s)
        except subprocess.TimeoutExpired:
            raise ShapeFailure("the probe did not end within %d s" % limit_s)
        self.handle.close()
        return status

    def stop(self):
        if self.process.poll() is None:
            self.process.kill()
            self.process.wait()
        if not self.handle.closed:
            self.handle.close()


def say(lines, text):
    lines.append(text)
    print(text, flush=True)


def table_dump(path):
    with open(path, "w") as handle:
        subprocess.run(
            ["bpftool", "--json", "map", "dump", "name", "execMap"],
            stdout=handle,
            stderr=subprocess.DEVNULL,
            check=False,
        )


def table_reading(pid):
    """The table's entry or entries for one process id, as table-entry.py says."""
    result = subprocess.run(
        [sys.executable, CURRENT + "/scripts/table-entry.py", "show", str(pid)],
        capture_output=True,
        text=True,
    )
    return result.stdout.strip() or result.stderr.strip()


def table_shape():
    result = subprocess.run(
        ["bpftool", "--json", "map", "list"], capture_output=True, text=True
    )
    if result.returncode != 0:
        return "no bpftool answer"
    import json

    for entry in json.loads(result.stdout):
        if entry.get("name") == "execMap":
            return "%s max_entries=%s" % (entry.get("type"), entry.get("max_entries"))
    return "no execMap"


def wait_for_daemon(log_path):
    deadline = time.time() + 60
    while time.time() < deadline:
        nft = subprocess.run(
            ["nft", "list", "table", "inet", "opensnitch"],
            capture_output=True,
            text=True,
        )
        if nft.returncode == 0:
            break
        time.sleep(0.25)
    else:
        raise ShapeFailure("the daemon made no firewall table")
    deadline = time.time() + 60
    while time.time() < deadline:
        if table_shape() != "no execMap":
            return
        time.sleep(0.25)
    raise ShapeFailure("the kernel holds no table named execMap")


def start_daemon(out_dir):
    log_path = os.path.join(out_dir, "daemon.log")
    daemon_out = open(os.path.join(out_dir, "daemon.stdout"), "w")
    process = subprocess.Popen(
        [
            DAEMON,
            "-debug",
            "-config-file",
            CONFIG,
            "-log-file",
            log_path,
            "-rules-path",
            RULES,
        ],
        stdout=daemon_out,
        stderr=subprocess.STDOUT,
    )
    try:
        wait_for_daemon(log_path)
    except ShapeFailure:
        process.kill()
        process.wait()
        raise
    time.sleep(1)
    if process.poll() is not None:
        raise ShapeFailure("the daemon died at its start; see daemon.stdout")
    return process, log_path, daemon_out


def stop_daemon(process, log_path, daemon_out):
    if process.poll() is None:
        process.terminate()
        try:
            process.wait(timeout=20)
        except subprocess.TimeoutExpired:
            process.kill()
            process.wait()
    daemon_out.close()
    plain = os.path.join(os.path.dirname(log_path), "daemon.plain")
    with open(log_path, errors="replace") as handle:
        text = ANSI.sub("", handle.read())
    with open(plain, "w") as handle:
        handle.write(text)


def fresh_gate_dir(name):
    """A gate folder no earlier run used, made once and never emptied."""
    counter = 1
    while True:
        path = os.path.join(BASE, "gates", "%s-%d" % (name, counter))
        if not os.path.exists(path):
            os.makedirs(path)
            return path
        counter += 1


def singular(gate_dir, name):
    open(os.path.join(gate_dir, name), "w").close()


def run_thread_shape(out_dir, gate_dir, lines, mode):
    """The page's a-thread-exits: one program, one thread, two connections."""
    probe = Probe(
        PROBE + "/bin/a-thread-exits",
        [gate_dir, str(PORT), mode],
        os.path.join(out_dir, "probe.out"),
    )
    try:
        first = probe.wait_for("probe pid ")
        pid = int(first.split()[2])
        say(lines, "probe: %s" % first)
        time.sleep(1)
        say(lines, "table before go-1: %s" % table_reading(pid))
        table_dump(os.path.join(out_dir, "table-before.json"))

        singular(gate_dir, "go-1")
        say(lines, "probe: %s" % probe.wait_for("connect-1 "))
        time.sleep(1)

        singular(gate_dir, "go-2")
        say(lines, "probe: %s" % probe.wait_for("second-thread "))
        time.sleep(1)
        say(lines, "table after the thread stage: %s" % table_reading(pid))
        table_dump(os.path.join(out_dir, "table-after-thread.json"))

        singular(gate_dir, "go-3")
        say(lines, "probe: %s" % probe.wait_for("connect-2 "))
        time.sleep(1)
        say(lines, "table after connect-2: %s" % table_reading(pid))
        table_dump(os.path.join(out_dir, "table-after-connect-2.json"))

        singular(gate_dir, "go-4")
        say(lines, "probe exit status: %s" % probe.wait_end())
        time.sleep(1)
        say(lines, "table after the process ended: %s" % table_reading(pid))
        table_dump(os.path.join(out_dir, "table-after-exit.json"))
    finally:
        probe.stop()
    return pid


def run_leader_shape(out_dir, gate_dir, lines):
    """The leader ends first, and another thread of the process runs on."""
    probe = Probe(
        PROBE + "/bin/leader-exits",
        [gate_dir, str(PORT)],
        os.path.join(out_dir, "probe.out"),
    )
    try:
        first = probe.wait_for("probe pid ")
        pid = int(first.split()[2])
        say(lines, "probe: %s" % first)
        time.sleep(1)
        say(lines, "table before go-1: %s" % table_reading(pid))
        table_dump(os.path.join(out_dir, "table-before.json"))

        singular(gate_dir, "go-1")
        say(lines, "probe: %s" % probe.wait_for("leader exiting"))
        time.sleep(1)
        say(lines, "table after the leader ended: %s" % table_reading(pid))
        table_dump(os.path.join(out_dir, "table-after-leader.json"))

        singular(gate_dir, "go-2")
        say(lines, "probe: %s" % probe.wait_for("second-thread connect-1"))
        time.sleep(1)
        say(lines, "table after connect-1: %s" % table_reading(pid))
        table_dump(os.path.join(out_dir, "table-after-connect-1.json"))

        singular(gate_dir, "go-3")
        say(lines, "probe: %s" % probe.wait_for("second-thread connect-2"))
        time.sleep(1)
        say(lines, "table after connect-2: %s" % table_reading(pid))
        table_dump(os.path.join(out_dir, "table-after-connect-2.json"))

        singular(gate_dir, "go-4")
        say(lines, "probe: %s" % probe.wait_for("second-thread ending"))
        say(lines, "probe exit status: %s" % probe.wait_end())
        time.sleep(1)
        say(lines, "table after the process ended: %s" % table_reading(pid))
        table_dump(os.path.join(out_dir, "table-after-exit.json"))
    finally:
        probe.stop()
    return pid


def run_exec_thread_shape(out_dir, gate_dir, lines):
    """A thread that is not the leader calls execve; the target then connects."""
    probe = Probe(
        PROBE + "/bin/execs-from-a-thread",
        [gate_dir, PROBE + "/bin/connects-once", str(PORT)],
        os.path.join(out_dir, "probe.out"),
    )
    try:
        first = probe.wait_for("probe pid ")
        pid = int(first.split()[2])
        say(lines, "probe: %s" % first)
        time.sleep(1)
        say(lines, "table before go-1: %s" % table_reading(pid))
        table_dump(os.path.join(out_dir, "table-before.json"))

        singular(gate_dir, "go-1")
        say(lines, "probe: %s" % probe.wait_for("thread execs "))
        say(lines, "probe: %s" % probe.wait_for("target pid "))
        time.sleep(1)
        say(lines, "table after the exec from a thread: %s" % table_reading(pid))
        table_dump(os.path.join(out_dir, "table-after-exec.json"))

        singular(gate_dir, "go-2")
        say(lines, "probe: %s" % probe.wait_for("connect-1 "))
        time.sleep(1)
        say(lines, "table after connect-1: %s" % table_reading(pid))
        table_dump(os.path.join(out_dir, "table-after-connect-1.json"))

        singular(gate_dir, "go-3")
        say(lines, "probe: %s" % probe.wait_for("target ending"))
        say(lines, "probe exit status: %s" % probe.wait_end())
        time.sleep(1)
        say(lines, "table after the process ended: %s" % table_reading(pid))
        table_dump(os.path.join(out_dir, "table-after-exit.json"))
    finally:
        probe.stop()
    return pid


def reduce_dumps(out_dir):
    dumps = sorted(
        name for name in os.listdir(out_dir) if name.startswith("table-") and name.endswith(".json")
    )
    keys_path = os.path.join(out_dir, "table-keys.txt")
    with open(keys_path, "w") as handle:
        handle.write(
            "# The table of programs, entry by entry, at each step of this shape.\n"
            "# Each line is one entry of a dump kept beside it as table-<step>.json.\n"
            "# The dump's 9264-byte value is reduced to its comm and filename fields;\n"
            "# the key's two halves are printed high first, (group, thread).\n"
        )
        for name in dumps:
            subprocess.run(
                [sys.executable, CURRENT + "/scripts/table-entry.py", "--reduce", os.path.join(out_dir, name)],
                stdout=handle,
                stderr=subprocess.STDOUT,
                check=False,
            )


def read_back(out_dir, pid):
    result = subprocess.run(
        [sys.executable, CURRENT + "/scripts/read-one-daemon-log.py", os.path.join(out_dir, "daemon.plain"), str(pid)],
        capture_output=True,
        text=True,
    )
    with open(os.path.join(out_dir, "read-back.txt"), "w") as handle:
        handle.write(result.stdout or result.stderr)


def run_shape(arm, shape):
    out_dir = os.path.join(OUT, arm, shape)
    if os.path.exists(out_dir):
        raise ShapeFailure(
            "%s already holds a run; this arm writes nothing over it, so name another arm" % out_dir
        )
    os.makedirs(out_dir)
    lines = ["=== arm %s, shape %s, at %s" % (arm, shape, time.strftime("%Y-%m-%dT%H:%M:%S%z"))]
    gate_dir = fresh_gate_dir("%s-%s" % (arm, shape))
    say(lines, "gate folder %s" % gate_dir)
    daemon, log_path, daemon_out = start_daemon(out_dir)
    say(lines, "table: %s" % table_shape())
    try:
        if shape == "thread":
            pid = run_thread_shape(out_dir, gate_dir, lines, "thread")
        elif shape == "single":
            pid = run_thread_shape(out_dir, gate_dir, lines, "single")
        elif shape == "leader":
            pid = run_leader_shape(out_dir, gate_dir, lines)
        else:
            pid = run_exec_thread_shape(out_dir, gate_dir, lines)
    finally:
        stop_daemon(daemon, log_path, daemon_out)
    say(lines, "")
    reduce_dumps(out_dir)
    read_back(out_dir, pid)
    with open(os.path.join(out_dir, "measurements.txt"), "w") as handle:
        handle.write("\n".join(lines) + "\n")
    with open(os.path.join(out_dir, "read-back.txt")) as handle:
        text = handle.read()
    print(text, flush=True)
    return 0


def install_object(arm):
    source = os.path.join(OBJECTS, arm, "opensnitch-procs.o")
    if not os.path.exists(source):
        raise ShapeFailure("no object at %s; 01-prepare.sh builds it" % source)
    os.makedirs(os.path.dirname(INSTALLED), exist_ok=True)
    shutil.copyfile(source, INSTALLED)
    for neighbour in ("opensnitch.o", "opensnitch-dns.o"):
        shutil.copyfile(
            os.path.join(BASE, "work", "master-stock", "ebpf_prog", neighbour),
            os.path.join("/usr/lib/opensnitchd/ebpf", neighbour),
        )
    digest = subprocess.run(
        ["sha256sum", INSTALLED], capture_output=True, text=True
    ).stdout.strip()
    print("installed %s" % digest, flush=True)
    return digest


def start_listener():
    log = open(os.path.join(BASE, "logs", "listener.txt"), "a")
    process = subprocess.Popen(
        [sys.executable, CURRENT + "/scripts/run-on-the-rented-machine/listener.py", str(PORT)],
        stdout=log,
        stderr=subprocess.STDOUT,
    )
    time.sleep(1)
    if process.poll() is not None:
        raise ShapeFailure("the listener did not start; see logs/listener.txt")
    return process, log


def main() -> int:
    if len(sys.argv) < 2:
        print("usage: run-one-arm.py <arm> [<arm> ...]", file=sys.stderr)
        return 2
    for arm in sys.argv[1:]:
        try:
            digest = install_object(arm)
        except ShapeFailure as failure:
            print("arm %s: %s" % (arm, failure), file=sys.stderr)
            return 2
        os.makedirs(os.path.join(OUT, arm), exist_ok=True)
        with open(os.path.join(OUT, arm, "object.txt"), "w") as handle:
            handle.write(digest + "\n")
        listener, listener_log = start_listener()
        try:
            for shape in SHAPES:
                print("--- arm %s, shape %s" % (arm, shape), flush=True)
                try:
                    run_shape(arm, shape)
                except ShapeFailure as failure:
                    print("arm %s shape %s: %s" % (arm, shape, failure), file=sys.stderr)
                    return 2
        finally:
            listener.terminate()
            try:
                listener.wait(timeout=10)
            except subprocess.TimeoutExpired:
                listener.kill()
            listener_log.close()
    return 0


if __name__ == "__main__":
    sys.exit(main())
