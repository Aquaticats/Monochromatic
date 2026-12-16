#!/usr/bin/env python3
"""Probe what a Linux kernel and an OpenZFS dataset do about holders of a mount.

Written for a throwaway guest rented for the round
`planning-a-two-force-removal-ends-what-stops-the-clones-own-unmount-before-the-plan...`
(the page it feeds is `doc/planning/cli-git-zfs-a-two-force-removal-ends-the-holder-of-the-clones-unmount-before-the-plan-design.md`).

Every arm prints lines of the form `arm=<name> field=value`, so a log is grepped,
never read whole.  Each arm runs a control first (the same mount with no holder)
and an action, and the action's opposite is shown by the control:
a control that unmounts cleanly is the state the holder is made against.

Runs as root inside the guest.  Nothing here touches a pool of any host:
the pool it uses is a file inside the guest (`zpool create zkpool /zkpool.img`).
"""

import ctypes
import ctypes.util
import errno as errno_module
import mmap
import os
import shutil
import signal
import subprocess
import sys
import time

BASE = "/measure"
POOL = "zkpool"
DATASET = "zkpool/clone"
SLOT = "/slot"
IMAGE = "/zkpool.img"

PROBE = os.path.abspath(__file__)
libc = ctypes.CDLL(ctypes.util.find_library("c"), use_errno=True)
MNT_DETACH = 2
failures = []


def say(*parts):
    print(*parts, flush=True)


def note(arm, field, value):
    say(f"arm={arm} {field}={value}")


def failed(arm, what, detail=""):
    failures.append(f"{arm}: {what}")
    note(arm, "unexpected", f"{what} {detail}".strip())


def run(argv, bound=60):
    """Run a command, return (status, stdout+stderr)."""
    try:
        done = subprocess.run(
            argv,
            stdout=subprocess.PIPE,
            stderr=subprocess.STDOUT,
            timeout=bound,
            text=True,
        )
        return done.returncode, done.stdout.strip()
    except subprocess.TimeoutExpired:
        return 124, "timeout"


def umount_path(path):
    """umount(2) without helpers; returns (errno, message)."""
    rc = libc.umount2(path.encode(), 0)
    if rc == 0:
        return 0, "ok"
    number = ctypes.get_errno()
    return number, os.strerror(number)


def umount_lazy(path):
    rc = libc.umount2(path.encode(), MNT_DETACH)
    if rc == 0:
        return 0, "ok"
    number = ctypes.get_errno()
    return number, os.strerror(number)


def in_mountinfo(path):
    with open("/proc/self/mountinfo", encoding="utf-8") as handle:
        for line in handle:
            fields = line.split()
            if len(fields) > 4 and fields[4] == path:
                return fields[0]
    return None


def bind_mount(source, target, private=True):
    os.makedirs(target, exist_ok=True)
    rc, out = run(["mount", "--bind", source, target], 30)
    if rc != 0:
        raise RuntimeError(f"bind {source} -> {target} failed: {out}")
    if private:
        rc, out = run(["mount", "--make-private", target], 30)
        if rc != 0:
            raise RuntimeError(f"make-private {target} failed: {out}")


def write_file(path, text="x"):
    os.makedirs(os.path.dirname(path), exist_ok=True)
    with open(path, "w", encoding="utf-8") as handle:
        handle.write(text)


def make_source(name):
    source = os.path.join(BASE, "source-" + name)
    shutil.rmtree(source, ignore_errors=True)
    os.makedirs(source)
    write_file(os.path.join(source, "payload"), "payload " * 64)
    # An executable reached through the mount itself, for the exe arm.
    shutil.copy("/bin/sleep", os.path.join(source, "sleep"))
    return source


def start_holder(argv, ready_path):
    """Start a holder and wait until it says it holds what the arm needs."""
    if os.path.exists(ready_path):
        os.unlink(ready_path)
    process = subprocess.Popen(argv, stdout=subprocess.PIPE, stderr=subprocess.STDOUT)
    deadline = time.time() + 20
    while time.time() < deadline:
        if os.path.exists(ready_path):
            return process
        if process.poll() is not None:
            out = process.stdout.read().decode("utf-8", "replace")
            raise RuntimeError(f"holder exited early: {out}")
        time.sleep(0.05)
    raise RuntimeError("holder never said it was ready")


def stop_holder(process, hard=True):
    if process.poll() is None:
        process.send_signal(signal.SIGKILL if hard else signal.SIGTERM)
    try:
        process.wait(timeout=20)
    except subprocess.TimeoutExpired:
        note("cleanup", "holder_would_not_end", process.pid)


def holder_cwd(directory, ready):
    code = (
        "import os,time,sys\n"
        f"os.chdir({directory!r})\n"
        f"open({ready!r},'w').write('ready')\n"
        "time.sleep(120)\n"
    )
    return [sys.executable, "-c", code]


def holder_open(path, ready, unlink=False, keep_open=True):
    code = (
        "import os,time\n"
        f"handle = open({path!r},'r')\n"
        + (f"os.unlink({path!r})\n" if unlink else "")
        + f"open({ready!r},'w').write('ready')\n"
        "time.sleep(120)\n"
    )
    return [sys.executable, "-c", code]


def holder_mmap(path, ready, shared):
    access = "mmap.ACCESS_WRITE" if shared else "mmap.ACCESS_COPY"
    code = (
        "import mmap,os,time\n"
        f"handle = open({path!r},'r+b')\n"
        f"map = mmap.mmap(handle.fileno(), 0, access={access})\n"
        f"open({ready!r},'w').write('ready')\n"
        "time.sleep(120)\n"
    )
    return [sys.executable, "-c", code]


def holder_chroot(directory, ready):
    code = (
        "import os,time\n"
        f"os.chroot({directory!r})\n"
        f"open('/ready','w').write('ready')\n"
        "time.sleep(120)\n"
    )
    return [sys.executable, "-c", code]


def arm_plain(name, holder_argv, mount_point, ready, kill=True):
    """Control, holder, unmount, end the holder, unmount again."""
    arm = name
    state = {"source": None, "process": None}
    try:
        source = make_source(name)
        state["source"] = source
        bind_mount(source, mount_point)
        code, message = umount_path(mount_point)
        note(arm, "control_unmount_errno", code)
        note(arm, "control_unmount_message", message)
        if code != 0:
            failed(arm, "control did not unmount an unheld mount", f"{code} {message}")
            return
        bind_mount(source, mount_point)
        process = start_holder(holder_argv(mount_point, ready), ready)
        state["process"] = process
        note(arm, "holder_pid_class", "a child of this probe, reaped by it")
        code, message = umount_path(mount_point)
        note(arm, "held_unmount_errno", code)
        note(arm, "held_unmount_is_EBUSY", code == errno_module.EBUSY)
        note(arm, "held_unmount_message", message)
        if code == 0:
            failed(arm, "an unheld-control mount unmounted while a holder stood", message)
        if kill:
            stop_holder(process)
            state["process"] = None
            code, message = umount_path(mount_point)
            note(arm, "unmount_after_the_holder_was_ended_errno", code)
            note(arm, "unmount_after_the_holder_was_ended_message", message)
            if code != 0:
                failed(arm, "the unmount still refused after the holder was ended", message)
    except Exception as broken:  # noqa: BLE001 - an arm that breaks is a finding
        failed(arm, "arm raised", repr(broken))
    finally:
        cleanup(state, mount_point)


def cleanup(state, mount_point):
    process = state.get("process")
    if process is not None:
        stop_holder(process)
    try:
        umount_path(mount_point)
    except Exception:  # noqa: BLE001
        pass
    try:
        run(["umount", "--recursive", "--lazy", mount_point], 30)
    except Exception:  # noqa: BLE001
        pass


def arm_exe():
    """A running binary whose file was reached through the mount holds it."""
    arm = "exe"
    state = {"source": None, "process": None}
    mount = BASE + "/bind-exe"
    try:
        source = make_source(arm)
        state["source"] = source
        bind_mount(source, mount)
        code, message = umount_path(mount)
        note(arm, "control_unmount_errno", code)
        if code != 0:
            failed(arm, "control did not unmount an unheld mount", message)
            return
        bind_mount(source, mount)
        process = subprocess.Popen([os.path.join(mount, "sleep"), "120"])
        state["process"] = process
        deadline = time.time() + 10
        exe = ""
        while time.time() < deadline:
            try:
                exe = os.readlink(f"/proc/{process.pid}/exe")
                if exe.startswith(mount):
                    break
            except FileNotFoundError:
                pass
            time.sleep(0.05)
        note(arm, "holder_exe", exe.replace(" (deleted)", " (deleted)"))
        code, message = umount_path(mount)
        note(arm, "held_unmount_errno", code)
        note(arm, "held_unmount_is_EBUSY", code == errno_module.EBUSY)
        note(arm, "held_unmount_message", message)
        stop_holder(process)
        state["process"] = None
        code, message = umount_path(mount)
        note(arm, "unmount_after_the_holder_was_ended_errno", code)
        if code != 0:
            failed(arm, "the unmount still refused after the running binary was ended", message)
    except Exception as broken:  # noqa: BLE001
        failed(arm, "arm raised", repr(broken))
    finally:
        cleanup(state, mount)


def arm_control_and_holders():
    arm_plain("cwd", lambda mount, ready: holder_cwd(mount, ready), BASE + "/bind-cwd", BASE + "/ready-cwd")
    arm_plain(
        "open",
        lambda mount, ready: holder_open(os.path.join(mount, "payload"), ready),
        BASE + "/bind-open",
        BASE + "/ready-open",
    )
    arm_plain(
        "open-unlinked",
        lambda mount, ready: holder_open(os.path.join(mount, "payload"), ready, unlink=True),
        BASE + "/bind-unlinked",
        BASE + "/ready-unlinked",
    )
    arm_plain(
        "mmap-shared",
        lambda mount, ready: holder_mmap(os.path.join(mount, "payload"), ready, True),
        BASE + "/bind-mmap-shared",
        BASE + "/ready-mmap-shared",
    )
    arm_plain(
        "mmap-private",
        lambda mount, ready: holder_mmap(os.path.join(mount, "payload"), ready, False),
        BASE + "/bind-mmap-private",
        BASE + "/ready-mmap-private",
    )
    arm_plain(
        "root-chroot",
        lambda mount, ready: [
            sys.executable,
            "-c",
            (
                "import os,time\n"
                f"os.chroot({mount!r})\n"
                f"os.chdir('/')\n"
                f"open('/ready','w').write('ready')\n"
                "time.sleep(120)\n"
            ),
        ],
        BASE + "/bind-chroot",
        BASE + "/bind-chroot/ready",
    )


def arm_stopped():
    """A holder that was stopped, not ended, keeps the mount: the ending must end it."""
    arm = "stopped"
    state = {"source": None, "process": None}
    mount = BASE + "/bind-stopped"
    ready = BASE + "/ready-stopped"
    try:
        source = make_source(arm)
        state["source"] = source
        bind_mount(source, mount)
        process = start_holder(holder_cwd(mount, ready), ready)
        state["process"] = process
        process.send_signal(signal.SIGSTOP)
        time.sleep(0.2)
        code, message = umount_path(mount)
        note(arm, "stopped_holder_unmount_errno", code)
        note(arm, "stopped_holder_unmount_is_EBUSY", code == errno_module.EBUSY)
        note(arm, "stopped_holder_unmount_message", message)
        process.send_signal(signal.SIGCONT)
        stop_holder(process)
        state["process"] = None
        code, message = umount_path(mount)
        note(arm, "unmount_after_SIGCONT_and_end_errno", code)
        if code != 0:
            failed(arm, "the unmount still refused after the stopped holder was ended", message)
    except Exception as broken:  # noqa: BLE001
        failed(arm, "arm raised", repr(broken))
    finally:
        cleanup(state, mount)


def arm_zombie():
    """A holder killed but never reaped: does the mount still count as held?"""
    arm = "zombie"
    state = {"source": None, "process": None}
    mount = BASE + "/bind-zombie"
    ready = BASE + "/ready-zombie"
    pid_file = BASE + "/zombie-pid"
    try:
        source = make_source(arm)
        state["source"] = source
        bind_mount(source, mount)
        note(arm, "control_unmount_errno_before", umount_path(mount)[0])
        bind_mount(source, mount)
        # A keeper that forks the holder and never reaps it: the holder becomes a
        # zombie whose parent is still alive, which is what a wrapper that ends a
        # process and does not wait leaves.
        keeper = (
            "import os,time\n"
            f"pid = os.fork()\n"
            "if pid == 0:\n"
            f"    os.chdir({mount!r})\n"
            f"    open({ready!r},'w').write('ready')\n"
            "    time.sleep(120)\n"
            "    os._exit(0)\n"
            f"open({pid_file!r},'w').write(str(pid))\n"
            "time.sleep(120)\n"
        )
        process = start_holder([sys.executable, "-c", keeper], ready)
        state["process"] = process
        holder_pid = int(open(pid_file, encoding="utf-8").read())
        code, message = umount_path(mount)
        note(arm, "held_unmount_errno", code)
        note(arm, "held_unmount_is_EBUSY", code == errno_module.EBUSY)
        os.kill(holder_pid, signal.SIGKILL)
        time.sleep(0.5)
        state_path = ""
        try:
            with open(f"/proc/{holder_pid}/stat", encoding="utf-8") as handle:
                state_path = handle.read().rsplit(")", 1)[1].split()[0]
        except FileNotFoundError:
            state_path = "gone"
        note(arm, "holder_state_after_SIGKILL", state_path)
        note(arm, "holder_still_in_proc", os.path.exists(f"/proc/{holder_pid}"))
        code, message = umount_path(mount)
        note(arm, "unmount_with_the_holder_a_zombie_errno", code)
        note(arm, "unmount_with_the_holder_a_zombie_message", message)
        if state_path == "Z" and code != 0:
            failed(arm, "a zombie still held the mount", message)
    except Exception as broken:  # noqa: BLE001
        failed(arm, "arm raised", repr(broken))
    finally:
        cleanup(state, mount)


def arm_lazy_bind():
    """MNT_DETACH over a bind mount: accepted, invisible, and still held."""
    arm = "lazy-bind"
    state = {"source": None, "process": None}
    mount = BASE + "/bind-lazy"
    ready = BASE + "/ready-lazy"
    try:
        source = make_source(arm)
        state["source"] = source
        bind_mount(source, mount)
        process = start_holder(holder_cwd(mount, ready), ready)
        state["process"] = process
        code, message = umount_path(mount)
        note(arm, "control_plain_unmount_errno", code)
        note(arm, "control_plain_unmount_is_EBUSY", code == errno_module.EBUSY)
        code, message = umount_lazy(mount)
        note(arm, "lazy_unmount_errno", code)
        note(arm, "lazy_unmount_accepted", code == 0)
        note(arm, "mountinfo_row_after_lazy", in_mountinfo(mount))
        note(arm, "the_path_after_lazy_names_a_folder_whose_rows_are", sorted(os.listdir(mount)))
        seen = run(
            [
                sys.executable,
                "-c",
                (
                    "import os\n"
                    f"print('cwd=' + os.readlink('/proc/{process.pid}/cwd'))\n"
                    f"print('rows=' + repr(sorted(os.listdir('/proc/{process.pid}/cwd'))))\n"
                ),
            ],
            30,
        )
        note(arm, "the_holder_reads_through_its_cwd_after_lazy", seen[1].replace("\n", " "))
        os.makedirs(mount, exist_ok=True)
        bind_mount(source, mount)
        note(arm, "a_new_mount_at_the_point_after_lazy", in_mountinfo(mount))
        code, message = umount_path(mount)
        note(arm, "the_new_mount_unmounts_errno", code)
        holder_pid = process.pid
        stop_holder(process)
        state["process"] = None
        note(arm, "holder_state_after_the_end", os.path.exists(f"/proc/{holder_pid}"))
    except Exception as broken:  # noqa: BLE001
        failed(arm, "arm raised", repr(broken))
    finally:
        cleanup(state, mount)


def zfs(*argv, bound=120):
    return run(["zfs"] + list(argv), bound)


def zfs_setup():
    """Make the file-backed pool; a failure is reported and the ZFS arms are skipped."""
    code, out = run(["zpool", "list", "-H", "-o", "name", POOL], 60)
    if code == 0:
        say(f"pool_reused={out}")
    else:
        run(["truncate", "--size", "2G", IMAGE], 60)
        code, out = run(["zpool", "create", "-f", POOL, IMAGE], 120)
        say(f"pool_create_status={code}")
        say(f"pool_create_output={out}")
    code, out = run(["zfs", "list", "-H", "-o", "name", DATASET], 60)
    if code == 0:
        say(f"dataset_reused={out}")
    else:
        code, out = run(["zfs", "create", "-o", f"mountpoint={SLOT}", DATASET], 120)
        say(f"dataset_create_status={code}")
        say(f"dataset_create_output={out}")
        if code != 0:
            return False
    code, out = run(["zfs", "mount", DATASET], 120)
    say(f"dataset_mount_status={code}")
    say(f"dataset_mount_output={out}")
    say(f"kernel={os.uname().release}")
    say(f"zfs_version={zfs('version')[1].replace(chr(10), ' / ')}")
    return True


def zfs_dataset_state(label):
    code, out = zfs("list", "-H", "-o", "name,mounted,mountpoint", DATASET)
    say(f"{label}_dataset_row={out}")


def arm_zfs_plain():
    """The clone's own dataset mount, a holder of it, and `zfs unmount`."""
    arm = "zfs-plain"
    ready = BASE + "/ready-zfs-plain"
    state = {"process": None}
    try:
        zfs_dataset_state("before")
        code, out = zfs("unmount", DATASET)
        note(arm, "control_zfs_unmount_status", code)
        note(arm, "control_zfs_unmount_output", out)
        zfs("mount", DATASET)
        process = start_holder(holder_cwd(SLOT, ready), ready)
        state["process"] = process
        code, out = zfs("unmount", DATASET)
        note(arm, "held_zfs_unmount_status", code)
        note(arm, "held_zfs_unmount_output", out)
        code, message = umount_path(SLOT)
        note(arm, "held_umount_errno", code)
        note(arm, "held_umount_is_EBUSY", code == errno_module.EBUSY)
        note(arm, "held_umount_message", message)
        stop_holder(process)
        state["process"] = None
        time.sleep(0.3)
        code, out = zfs("unmount", DATASET)
        note(arm, "zfs_unmount_after_the_end_status", code)
        note(arm, "zfs_unmount_after_the_end_output", out)
    except Exception as broken:  # noqa: BLE001
        failed(arm, "arm raised", repr(broken))
    finally:
        if state.get("process") is not None:
            stop_holder(state["process"])
        zfs("mount", DATASET)


def arm_zfs_lazy_destroy():
    """MNT_DETACH over the dataset's own mount, then `zfs destroy`: does it hold it?"""
    arm = "zfs-lazy-destroy"
    ready = BASE + "/ready-zfs-lazy"
    state = {"process": None}
    holder_pid = None
    try:
        zfs("mount", DATASET)
        process = start_holder(holder_cwd(SLOT, ready), ready)
        state["process"] = process
        holder_pid = process.pid
        code, message = umount_path(SLOT)
        note(arm, "control_plain_unmount_errno", code)
        note(arm, "control_plain_unmount_is_EBUSY", code == errno_module.EBUSY)
        code, message = umount_lazy(SLOT)
        note(arm, "lazy_unmount_errno", code)
        note(arm, "lazy_unmount_accepted", code == 0)
        note(arm, "mountinfo_row_after_lazy", in_mountinfo(SLOT))
        zfs_dataset_state("after_lazy")
        code, out = zfs("destroy", DATASET)
        note(arm, "destroy_while_the_detached_copy_is_held_status", code)
        note(arm, "destroy_while_the_detached_copy_is_held_output", out)
        if code == 0:
            failed(arm, "the dataset went while a task still held its detached copy")
        code, out = zfs("mount", DATASET)
        note(arm, "mount_again_while_the_detached_copy_is_held_status", code)
        note(arm, "mount_again_while_the_detached_copy_is_held_output", out)
        note(arm, "mountinfo_row_after_mounting_again", in_mountinfo(SLOT))
        code, out = zfs("unmount", "-f", DATASET)
        note(arm, "unmount_after_mounting_again_status", code)
        note(arm, "unmount_after_mounting_again_output", out)
        stop_holder(process)
        state["process"] = None
        for attempt in range(20):
            code, out = zfs("destroy", DATASET)
            if code == 0:
                note(arm, "destroy_after_the_end_succeeded_on_attempt", attempt + 1)
                break
            time.sleep(0.5)
        note(arm, "destroy_after_the_end_status", code)
        note(arm, "destroy_after_the_end_output", out)
        if code != 0:
            failed(arm, "the dataset still refused the destroy after the holder was ended", out)
        else:
            zfs("create", "-o", f"mountpoint={SLOT}", DATASET)
    except Exception as broken:  # noqa: BLE001
        failed(arm, "arm raised", repr(broken))
    finally:
        if state.get("process") is not None:
            stop_holder(state["process"])
        time.sleep(0.3)
        code, out = zfs("list", "-H", "-o", "name", DATASET)
        if code != 0:
            zfs("create", "-o", f"mountpoint={SLOT}", DATASET)


def arm_zfs_control_destroy():
    """The same destroy with no holder at all: the control that can show the opposite."""
    arm = "zfs-control-destroy"
    try:
        zfs("mount", DATASET)
        code, out = zfs("destroy", DATASET)
        note(arm, "destroy_with_no_holder_status", code)
        note(arm, "destroy_with_no_holder_output", out)
        if code != 0:
            failed(arm, "an unheld dataset refused the destroy", out)
        else:
            zfs("create", "-o", f"mountpoint={SLOT}", DATASET)
    except Exception as broken:  # noqa: BLE001
        failed(arm, "arm raised", repr(broken))


def arm_zfs_unmount_force():
    """`zfs unmount -f` on a held dataset: what is it, and does it release the dataset?"""
    arm = "zfs-unmount-force"
    ready = BASE + "/ready-zfs-force"
    state = {"process": None}
    try:
        zfs("mount", DATASET)
        process = start_holder(holder_cwd(SLOT, ready), ready)
        state["process"] = process
        code, out = zfs("unmount", "-f", DATASET)
        note(arm, "held_zfs_unmount_force_status", code)
        note(arm, "held_zfs_unmount_force_output", out)
        note(arm, "mountinfo_row_after_force", in_mountinfo(SLOT))
        zfs_dataset_state("after_force")
        code, out = zfs("destroy", DATASET)
        note(arm, "destroy_after_force_status", code)
        note(arm, "destroy_after_force_output", out)
        if code == 0:
            failed(arm, "a force unmount let the dataset go while a holder stood")
    except Exception as broken:  # noqa: BLE001
        failed(arm, "arm raised", repr(broken))
    finally:
        if state.get("process") is not None:
            stop_holder(state["process"])
        time.sleep(0.3)
        zfs("unmount", "-f", DATASET)
        code, out = zfs("list", "-H", "-o", "name", DATASET)
        if code != 0:
            zfs("create", "-o", f"mountpoint={SLOT}", DATASET)


SIGHUP_CHILD = r"""
import os, signal, sys, time
mode = sys.argv[1]
target = sys.argv[2]
if mode == "ignore":
    signal.signal(signal.SIGHUP, signal.SIG_IGN)
if mode == "own-session":
    os.setsid()
time.sleep(2.0)
with open(target + ".done", "w") as handle:
    handle.write("the child survived and wrote this")
with open(target + ".survived", "w") as handle:
    handle.write("survived")
"""

SIGHUP_LEADER = r"""
import os, signal, subprocess, sys, time
child = sys.argv[1]
mode = sys.argv[2]
target = sys.argv[3]
subprocess.Popen([sys.executable, "-c", open(child).read(), mode, target])
time.sleep(0.5)
os.kill(os.getpid(), signal.SIGKILL)
"""


def arm_sighup(mode):
    """A session leader ends: does the child in its foreground group live?

    `script` gives the command a controlling terminal and makes it the session
    leader, which is the shape of a shell in a terminal.
    """
    arm = "sighup-" + mode
    child_file = BASE + "/sighup-child.py"
    leader_file = BASE + "/sighup-leader.py"
    write_file(child_file, SIGHUP_CHILD)
    write_file(leader_file, SIGHUP_LEADER)
    target = BASE + "/sighup-" + mode
    for suffix in ("", ".done", ".survived"):
        if os.path.exists(target + suffix):
            os.unlink(target + suffix)
    line = (
        f"{sys.executable} {leader_file} {child_file} {mode} {target}"
    )
    code, out = run(["script", "-q", "-e", "-c", line, "/dev/null"], 60)
    time.sleep(3.0)
    note(arm, "script_status", code)
    note(arm, "child_wrote", os.path.exists(target + ".done"))
    note(arm, "child_survived", os.path.exists(target + ".survived"))
    note(arm, "script_output", out.replace("\n", " ")[:400])


def main():
    os.makedirs(BASE, exist_ok=True)
    say(f"started={time.strftime('%Y-%m-%dT%H:%M:%S%z')}")
    say(f"kernel={os.uname().release}")
    say(f"probe={PROBE}")
    pool_ready = False
    try:
        pool_ready = zfs_setup()
    except Exception as broken:  # noqa: BLE001
        say(f"pool_setup_error={broken!r}")
    arm_control_and_holders()
    arm_exe()
    arm_stopped()
    arm_zombie()
    arm_lazy_bind()
    if pool_ready:
        arm_zfs_control_destroy()
        arm_zfs_plain()
        arm_zfs_lazy_destroy()
        arm_zfs_unmount_force()
    else:
        say("zfs_arms=skipped")
    for mode in ("default", "ignore", "own-session"):
        arm_sighup(mode)
    say(f"failures={len(failures)}")
    for one in failures:
        say(f"failure={one}")
    say(f"finished={time.strftime('%Y-%m-%dT%H:%M:%S%z')}")
    return 0


if __name__ == "__main__":
    sys.exit(main())
