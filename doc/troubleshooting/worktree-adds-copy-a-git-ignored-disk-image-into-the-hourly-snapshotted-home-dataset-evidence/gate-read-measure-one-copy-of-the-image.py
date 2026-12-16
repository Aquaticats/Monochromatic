# One measurement: copy the image from its cache-folder place into a folder under the review's scratch,
# with the wrapper's sequence of calls (FICLONE, then a copy_file_range loop as Rust's std::io::copy does),
# reading the pool's allocated, bcloneused and bclonesaved before (twice, for drift), after a settle,
# and after the copy is removed. Reads only; the one write is the copy and its removal.
import errno
import fcntl
import os
import subprocess
import sys
import time
from datetime import datetime

FICLONE = 0x40049409
SOURCE = "/home/user/.cache/monochromatic-dev/vm-builder/output/qcow2/disk.qcow2"
COPY = "/home/user/temp/agent/gate-read-of-the-free-space-record-and-proposal-2026-11-30/copy-of-the-image-for-the-one-measurement/disk.qcow2"
SETTLE_SECONDS = 15
HOME_DATASET = "zpcachyos/ROOT/cos/home"


def stamp() -> str:
    return datetime.now().astimezone().isoformat(timespec="seconds")


def read(label: str) -> None:
    pool = subprocess.run(
        ["zpool", "get", "-Hp", "-o", "property,value", "allocated,bcloneused,bclonesaved", "zpcachyos"],
        capture_output=True, text=True, check=True).stdout.split()
    dataset = subprocess.run(
        ["zfs", "get", "-Hp", "-o", "property,value", "used,referenced,usedbysnapshots,written", HOME_DATASET],
        capture_output=True, text=True, check=True).stdout.split()
    print(f"{stamp()} READING {label} pool {' '.join(pool)} home {' '.join(dataset)}", flush=True)


read("before-1")
time.sleep(SETTLE_SECONDS)
read("before-2-after-15s-of-nothing-to-show-drift")

source_fd = os.open(SOURCE, os.O_RDONLY)
destination_fd = os.open(COPY, os.O_WRONLY | os.O_CREAT | os.O_EXCL, 0o600)
size = os.fstat(source_fd).st_size
print(f"{stamp()} COPY start source-size {size}", flush=True)
cloned = False
try:
    fcntl.ioctl(destination_fd, FICLONE, source_fd)
    cloned = True
    print(f"{stamp()} FICLONE succeeded", flush=True)
except OSError as error:
    print(f"{stamp()} FICLONE failed {errno.errorcode[error.errno]}", flush=True)
copied = 0
calls = 0
if not cloned:
    while copied < size:
        count = os.copy_file_range(source_fd, destination_fd, size - copied)
        calls += 1
        if count == 0:
            break
        copied += count
os.close(source_fd)
os.close(destination_fd)
print(f"{stamp()} COPY end copy_file_range-calls {calls} bytes {copied}", flush=True)

time.sleep(SETTLE_SECONDS)
read("after-copy-15s-settle")
status = os.stat(COPY)
print(f"{stamp()} COPY-FILE st_size {status.st_size} st_blocks*512 {status.st_blocks * 512}", flush=True)
time.sleep(SETTLE_SECONDS)
read("after-copy-30s-settle")

os.unlink("/home/user/temp/agent/gate-read-of-the-free-space-record-and-proposal-2026-11-30/copy-of-the-image-for-the-one-measurement/disk.qcow2")
print(f"{stamp()} COPY removed", flush=True)
time.sleep(SETTLE_SECONDS)
read("after-removal-15s-settle")
time.sleep(SETTLE_SECONDS)
read("after-removal-30s-settle")
