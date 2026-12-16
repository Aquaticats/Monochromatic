#!/usr/bin/env python3
"""Whether this account may read another account's working directory, root, descriptors and user namespace.

For every task whose /proc/<pid> is owned by another account this program tries,
and records only the answer:

- readlink of /proc/<pid>/cwd,
- readlink of /proc/<pid>/root,
- listdir of /proc/<pid>/fd (the descriptor table),
- readlink of /proc/<pid>/ns/user.

It reads nothing inside a directory it may open and prints no path, no account
name and no command line: counts and errno words only.
"""

import errno
import os
import time

MY_UID = os.getuid()


def answer(call):
    """The word for one read's answer: 'readable' or the errno's own name."""
    try:
        call()
        return "readable"
    except OSError as error:
        return errno.errorcode.get(error.errno, f"errno{error.errno}")


def main():
    started = time.time()
    print(f"moment={time.strftime('%Y-%m-%dT%H:%M:%S%z')}")
    tasks = 0
    cwd = {}
    root = {}
    fd = {}
    ns_user = {}
    for pid in (name for name in os.listdir("/proc") if name.isdigit()):
        try:
            if os.stat(f"/proc/{pid}").st_uid == MY_UID:
                continue
        except OSError:
            continue
        tasks += 1
        for tally, call in (
            (cwd, lambda: os.readlink(f"/proc/{pid}/cwd")),
            (root, lambda: os.readlink(f"/proc/{pid}/root")),
            (fd, lambda: os.listdir(f"/proc/{pid}/fd")),
            (ns_user, lambda: os.readlink(f"/proc/{pid}/ns/user")),
        ):
            word = answer(call)
            tally[word] = tally.get(word, 0) + 1
    print(f"other_account_tasks_tried={tasks}")
    for name, tally in (
        ("cwd", cwd),
        ("root", root),
        ("fd", fd),
        ("ns_user", ns_user),
    ):
        for word in sorted(tally):
            print(f"{name}_{word}={tally[word]}")
    print(f"elapsed_seconds={time.time() - started:.3f}")


if __name__ == "__main__":
    main()
