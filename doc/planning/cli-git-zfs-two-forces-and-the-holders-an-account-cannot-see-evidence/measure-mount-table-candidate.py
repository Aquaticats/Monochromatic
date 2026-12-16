#!/usr/bin/env python3
"""Test the mount-table read's kernel facts, counts only.

1. Whether a task's own /proc/<pid>/mountinfo is readable by this account.
2. Whether a table whose rows are this account's own table's rows is the same
   mount namespace (identical mount ids), and whether a table that differs is
   detectable by mount id alone.

Prints counts only: no path, no dataset name, no account name, no program name.
"""

import os
import time

MY_UID = os.getuid()


def table(pid):
    """Rows of one task's mountinfo: (mount id, source, filesystem type)."""
    try:
        with open(f"/proc/{pid}/mountinfo", encoding="utf-8", errors="replace") as handle:
            rows = []
            for line in handle:
                fields = line.split()
                if len(fields) < 7:
                    continue
                mount_id = fields[0]
                separator = fields.index("-") if "-" in fields else None
                if separator is None or len(fields) < separator + 3:
                    continue
                file_system = fields[separator + 1]
                source = fields[separator + 2]
                rows.append((mount_id, source, file_system))
            return rows
    except OSError:
        return None


def main():
    started = time.time()
    print(f"moment={time.strftime('%Y-%m-%dT%H:%M:%S%z')}")
    own = table(os.getpid())
    own_ids = {row[0] for row in own}
    own_zfs = {row[1] for row in own if row[2] == "zfs"}
    print(f"own_rows={len(own)} own_distinct_ids={len(own_ids)} own_zfs_sources={len(own_zfs)}")

    entries = [name for name in os.listdir("/proc") if name.isdigit()]
    readable = 0
    unreadable = 0
    same_ids = 0
    different_ids = 0
    different_with_a_zfs_source_of_ours = 0
    same_ids_but_zfs_source_of_ours_at_another_id = 0
    different_own_account = 0
    different_other_account = 0
    for pid in entries:
        rows = table(pid)
        if rows is None:
            unreadable += 1
            continue
        readable += 1
        ids = {row[0] for row in rows}
        if ids == own_ids:
            same_ids += 1
            # A shared namespace: a mount of one of our datasets must be at our id.
            for mount_id, source, file_system in rows:
                if file_system == "zfs" and source in own_zfs and mount_id not in own_ids:
                    same_ids_but_zfs_source_of_ours_at_another_id += 1
                    break
            continue
        different_ids += 1
        try:
            owner = os.stat(f"/proc/{pid}").st_uid
        except OSError:
            owner = None
        if owner == MY_UID:
            different_own_account += 1
        else:
            different_other_account += 1
        for mount_id, source, file_system in rows:
            if file_system == "zfs" and source in own_zfs and mount_id not in own_ids:
                different_with_a_zfs_source_of_ours += 1
                break
    print(f"proc_entries={len(entries)}")
    print(f"mountinfo_readable={readable}")
    print(f"mountinfo_unreadable={unreadable}")
    print(f"tables_with_our_exact_id_set={same_ids}")
    print(f"tables_with_a_different_id_set={different_ids}")
    print(f"  of_those_this_account={different_own_account}")
    print(f"  of_those_another_account={different_other_account}")
    print(f"tables_sharing_our_ids_but_naming_our_dataset_at_another_id={same_ids_but_zfs_source_of_ours_at_another_id}")
    print(f"tables_differing_and_naming_our_dataset_at_an_id_we_lack={different_with_a_zfs_source_of_ours}")
    print(f"elapsed_seconds={time.time() - started:.3f}")


if __name__ == "__main__":
    main()
