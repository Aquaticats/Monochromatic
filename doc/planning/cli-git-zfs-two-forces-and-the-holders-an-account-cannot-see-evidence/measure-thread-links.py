#!/usr/bin/env python3
"""Count thread-level ns/mnt links this account is refused, and split kernel threads out.

Reads only: /proc/<pid>/task/<tid>/ns/mnt (readlink) and /proc/<pid>/status (Kthread line).
Prints counts only: no account name, no process name, no command line.
"""

import os
import time


def is_kthread(pid):
    try:
        with open(f"/proc/{pid}/status", encoding="utf-8", errors="replace") as handle:
            for line in handle:
                if line.startswith("Kthread:"):
                    return line.split(":", 1)[1].strip() == "1"
    except OSError:
        return None
    return None


started = time.time()
read = refused = refused_kthread = refused_userspace = 0
ended = 0
for pid in (name for name in os.listdir("/proc") if name.isdigit()):
    kthread = is_kthread(pid)
    try:
        tids = os.listdir(f"/proc/{pid}/task")
    except OSError:
        continue
    for tid in tids:
        try:
            os.readlink(f"/proc/{pid}/task/{tid}/ns/mnt")
            read += 1
        except OSError as error:
            if error.errno in (2, 3, 22):
                ended += 1
            else:
                refused += 1
                if kthread:
                    refused_kthread += 1
                else:
                    refused_userspace += 1
print(f"moment={time.strftime('%Y-%m-%dT%H:%M:%S%z')}")
print(f"thread_links_read={read}")
print(f"thread_links_refused={refused}")
print(f"thread_links_ended_during_read={ended}")
print(f"refused_kernel_thread_links={refused_kthread}")
print(f"refused_userspace_thread_links={refused_userspace}")
print(f"detail_budget=1024 exceeded_by_refused={refused > 1024}")
print(f"elapsed_seconds={time.time() - started:.3f}")
