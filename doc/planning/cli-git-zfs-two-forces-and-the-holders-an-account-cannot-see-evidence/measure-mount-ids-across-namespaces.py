#!/usr/bin/env python3
"""Whether two mount namespaces this account can read ever share a mount number.

Mount numbers are per namespace in the sense that each number names a mount in
one table; `proc_pid_mountinfo(5)` calls a number "a unique ID for the mount (may
be reused after umount(2))". This program asks the question the page states:
whether two readable namespaces' tables share a number.

It takes one task for each distinct `/proc/<pid>/ns/mnt` link this account may
read, reads that task's `/proc/<pid>/mountinfo`, and compares the number sets
pairwise across those tables, and also against this account's own table.
Counts only: no namespace number, no path, no account name, no program name.
"""

import itertools
import os
import time


def table_ids(pid):
    try:
        with open(f"/proc/{pid}/mountinfo", encoding="utf-8", errors="replace") as handle:
            return {line.split()[0] for line in handle if line.split()}
    except OSError:
        return None


def main():
    started = time.time()
    print(f"moment={time.strftime('%Y-%m-%dT%H:%M:%S%z')}")
    one_task_each = {}
    for pid in (name for name in os.listdir("/proc") if name.isdigit()):
        try:
            link = os.readlink(f"/proc/{pid}/ns/mnt")
        except OSError:
            continue
        if link not in one_task_each:
            one_task_each[link] = pid
    namespace_tables = 0
    tables = []
    for link, pid in one_task_each.items():
        ids = table_ids(pid)
        if ids is None:
            continue
        namespace_tables += 1
        tables.append(ids)
    pairs = 0
    pairs_sharing_a_number = 0
    for left, right in itertools.combinations(tables, 2):
        pairs += 1
        if left & right:
            pairs_sharing_a_number += 1
    own = table_ids(os.getpid())
    own_sharing = sum(1 for ids in tables if ids & own and ids != own)
    print(f"distinct_namespaces_readable={namespace_tables}")
    print(f"pairs_compared={pairs}")
    print(f"pairs_sharing_a_mount_number={pairs_sharing_a_number}")
    print(f"tables_that_differ_from_ours_but_share_a_number_with_ours={own_sharing}")
    print(f"elapsed_seconds={time.time() - started:.3f}")


if __name__ == "__main__":
    main()
