#!/usr/bin/env python3
"""Count the mount-namespace links this account is refused, and what else it can read.

Reads only: /proc/<pid>/ns/mnt (readlink), /proc/<pid>/status (Kthread line),
/proc/<pid>/mountinfo (open), stat of /proc/<pid> for the owning uid.
Prints counts only: no account name, no process name.
"""

import os
import sys
import time

MY_UID = os.getuid()


def owner_uid(pid):
    try:
        return os.stat(f"/proc/{pid}").st_uid
    except OSError:
        return None


def is_kernel_thread(pid):
    try:
        with open(f"/proc/{pid}/status", "r", encoding="utf-8", errors="replace") as handle:
            for line in handle:
                if line.startswith("Kthread:"):
                    return line.split(":", 1)[1].strip() == "1"
    except OSError:
        return None
    return None


def link_state(pid):
    try:
        return ("readable", os.readlink(f"/proc/{pid}/ns/mnt"))
    except OSError as error:
        return ("refused", error.strerror)


def mountinfo_state(pid):
    try:
        with open(f"/proc/{pid}/mountinfo", "r", encoding="utf-8", errors="replace") as handle:
            rows = 0
            zfs_rows = 0
            for line in handle:
                rows += 1
                if " - zfs " in line:
                    zfs_rows += 1
            return ("readable" if rows else "empty", rows, zfs_rows)
    except OSError as error:
        return (f"refused:{error.strerror}", 0, 0)


def main():
    started = time.time()
    entries = sorted(
        name for name in os.listdir("/proc") if name.isdigit()
    )
    tally = {
        "entries": 0,
        "process_links_readable": 0,
        "process_links_refused": 0,
        "refused_kernel_threads": 0,
        "refused_userspace": 0,
        "refused_userspace_own": 0,
        "refused_userspace_other": 0,
        "readable_userspace_own": 0,
        "readable_userspace_other": 0,
        "readable_kernel_threads": 0,
        "mountinfo_readable": 0,
        "mountinfo_empty": 0,
        "mountinfo_refused": 0,
        "mountinfo_zfs_rows_total": 0,
        "namespaces_readable": set(),
    }
    refused_detail = []
    for pid in entries:
        tally["entries"] += 1
        uid = owner_uid(pid)
        kthread = is_kernel_thread(pid)
        state, detail = link_state(pid)
        if state == "readable":
            tally["process_links_readable"] += 1
            tally["namespaces_readable"].add(detail)
            if kthread:
                tally["readable_kernel_threads"] += 1
            elif uid == MY_UID:
                tally["readable_userspace_own"] += 1
            else:
                tally["readable_userspace_other"] += 1
            continue
        tally["process_links_refused"] += 1
        if kthread:
            tally["refused_kernel_threads"] += 1
            continue
        tally["refused_userspace"] += 1
        if uid == MY_UID:
            tally["refused_userspace_own"] += 1
            group = "own"
        else:
            tally["refused_userspace_other"] += 1
            group = "other"
        kind, rows, zfs_rows = mountinfo_state(pid)
        if kind == "readable":
            tally["mountinfo_readable"] += 1
            tally["mountinfo_zfs_rows_total"] += zfs_rows
        elif kind == "empty":
            tally["mountinfo_empty"] += 1
        else:
            tally["mountinfo_refused"] += 1
        refused_detail.append((pid, group, kind, rows, zfs_rows))

    print(f"moment={time.strftime('%Y-%m-%dT%H:%M:%S%z')}")
    print(f"account_uid={MY_UID}")
    for key in (
        "entries",
        "process_links_readable",
        "process_links_refused",
        "refused_kernel_threads",
        "refused_userspace",
        "refused_userspace_own",
        "refused_userspace_other",
        "readable_kernel_threads",
        "readable_userspace_own",
        "readable_userspace_other",
        "mountinfo_readable",
        "mountinfo_empty",
        "mountinfo_refused",
        "mountinfo_zfs_rows_total",
    ):
        print(f"{key}={tally[key]}")
    print(f"distinct_namespaces_readable={len(tally['namespaces_readable'])}")
    print("refused_userspace_detail=pid,group,mountinfo,rows,zfs_rows")
    for row in refused_detail:
        print("  " + ",".join(str(cell) for cell in row))
    print(f"elapsed_seconds={time.time() - started:.3f}")


if __name__ == "__main__":
    sys.exit(main())
