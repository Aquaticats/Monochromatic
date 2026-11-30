#!/usr/bin/env python3
"""Why this account's own tasks' ns/mnt links are refused: counts and per-task checks.

Names each task by its program name only (the first word of the command line),
never by its arguments.
"""

import os
import time

MY_UID = os.getuid()


def read(path):
    try:
        with open(path, encoding="utf-8", errors="replace") as handle:
            return handle.read()
    except OSError:
        return None


def link_ok(path):
    try:
        os.readlink(path)
        return "readable"
    except OSError as error:
        return f"refused:{error.strerror}"


def cap_eff(pid):
    text = read(f"/proc/{pid}/status")
    if not text:
        return None
    for line in text.splitlines():
        if line.startswith("CapEff:"):
            return line.split(":", 1)[1].strip()
    return None


started = time.time()
print(f"moment={time.strftime('%Y-%m-%dT%H:%M:%S%z')}")
own = 0
rows = []
for pid in (name for name in os.listdir("/proc") if name.isdigit()):
    try:
        if os.stat(f"/proc/{pid}").st_uid != MY_UID:
            continue
    except OSError:
        continue
    if link_ok(f"/proc/{pid}/ns/mnt") == "readable":
        continue
    own += 1
    try:
        ns_stat = os.stat(f"/proc/{pid}/ns")
        ns_owner = f"{ns_stat.st_uid}:{ns_stat.st_gid}"
    except OSError as error:
        ns_owner = f"unreadable:{error.strerror}"
    program = read(f"/proc/{pid}/comm")
    rows.append(
        (
            program.strip() if program else "unknown",
            link_ok(f"/proc/{pid}/ns/user"),
            ns_owner,
            cap_eff(pid),
            link_ok(f"/proc/{pid}/cwd"),
        )
    )
print(f"own_tasks_with_refused_mount_link={own}")
print("program,ns_user_link,ns_directory_owner,cap_eff,cwd_link")
for row in rows:
    print("  " + ",".join(str(cell) for cell in row))
print(f"elapsed_seconds={time.time() - started:.3f}")
