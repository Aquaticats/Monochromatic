#!/usr/bin/env python3
"""One arm of run 5 again, printing the descriptors the holder keeps.

Asked because run 5's `mmap-shared-closed` arm reported one descriptor naming
the mount even though the holder closed the file's descriptor, and the page's
claim needs a holder that keeps only the mapping.
"""
import ctypes
import ctypes.util
import errno as errno_module
import os
import shutil
import signal
import subprocess
import sys
import time

BASE = "/measure"
MOUNT = BASE + "/bind-mmap-closed-check"
READY = BASE + "/ready-mmap-closed-check"
libc = ctypes.CDLL(ctypes.util.find_library("c"), use_errno=True)


def umount_path(path):
    rc = libc.umount2(path.encode(), 0)
    if rc == 0:
        return 0, "ok"
    number = ctypes.get_errno()
    return number, os.strerror(number)


def say(*parts):
    print(*parts, flush=True)


source = BASE + "/source-mmap-closed-check"
shutil.rmtree(source, ignore_errors=True)
os.makedirs(source)
with open(os.path.join(source, "payload"), "w", encoding="utf-8") as handle:
    handle.write("payload " * 64)
os.makedirs(MOUNT, exist_ok=True)
subprocess.run(["mount", "--bind", source, MOUNT], check=True)
subprocess.run(["mount", "--make-private", MOUNT], check=True)
say("control_unmount_errno=%d" % umount_path(MOUNT)[0])
subprocess.run(["mount", "--bind", source, MOUNT], check=True)
subprocess.run(["mount", "--make-private", MOUNT], check=True)
code = (
    "import mmap,os,time\n"
    f"handle = open({os.path.join(MOUNT, 'payload')!r},'r+b')\n"
    "map = mmap.mmap(handle.fileno(), 0, access=mmap.ACCESS_WRITE)\n"
    "handle.close()\n"
    "first = map[0:8]\n"
    f"open({READY!r},'w').write('ready')\n"
    f"open({BASE + '/mmap-closed-check'!r},'wb').write(first)\n"
    "time.sleep(120)\n"
)
if os.path.exists(READY):
    os.unlink(READY)
process = subprocess.Popen([sys.executable, "-c", code], stdout=subprocess.PIPE, stderr=subprocess.STDOUT)
deadline = time.time() + 20
while time.time() < deadline and not os.path.exists(READY):
    time.sleep(0.05)
time.sleep(0.5)
say("holder_pid_class=a child of this probe")
folder = f"/proc/{process.pid}/fd"
for one in sorted(os.listdir(folder)):
    try:
        target = os.readlink(os.path.join(folder, one))
    except OSError as broken:
        target = f"unreadable {broken!r}"
    say("fd=%s -> %s" % (one, target))
with open(f"/proc/{process.pid}/maps", encoding="utf-8") as handle:
    for line in handle:
        if MOUNT in line:
            say("map=%s" % line.strip())
number, message = umount_path(MOUNT)
say("held_unmount_errno=%d is_EBUSY=%s message=%s" % (number, number == errno_module.EBUSY, message))
process.send_signal(signal.SIGKILL)
process.wait(timeout=20)
say("unmount_after_the_end_errno=%d" % umount_path(MOUNT)[0])
