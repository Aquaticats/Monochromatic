#!/usr/bin/env python3
"""Stands in for dbus-daemon while refusing its parent every further thread, then runs the real daemon."""

import os
import resource
import sys
import time

# What:     The real dbus-daemon path found before this stand-in shadows the name on PATH.
# Why:      execv must run the real daemon, not find this script again.
real_daemon = os.environ["MONOCHROMATIC_NO_THREAD_DBUS_REAL"]
# What:     The directory-name part that must appear in the argument list before the limit is lowered.
# Why:      The session starts its own bus before the accessibility bus; a test can target only one.
wanted = os.environ.get("MONOCHROMATIC_NO_THREAD_DBUS_LABEL", "")
if wanted and not any(wanted in argument for argument in sys.argv[1:]):
    os.execv(real_daemon, [real_daemon, *sys.argv[1:]])

# What:     The thread name the private-bus start gives the thread that reads the address line.
# Why:      Waiting for it proves the start got one thread before the next one is refused.
reader_name = b"nested-bus-addr"
parent = os.getppid()
while True:
    try:
        entries = os.listdir(f"/proc/{parent}/task")
    except OSError:
        break
    found = False
    for entry in entries:
        try:
            with open(f"/proc/{parent}/task/{entry}/comm", "rb") as comm_file:
                if comm_file.read().strip() == reader_name:
                    found = True
                    break
        except OSError:
            continue
    if found:
        break
    time.sleep(0.005)

# What:     Lower the parent's soft process limit to one, which refuses every later thread.
# Why:      The reader thread already exists; the next clone must fail with EAGAIN.
_, hard = resource.getrlimit(resource.RLIMIT_NPROC)
resource.prlimit(parent, resource.RLIMIT_NPROC, (1, hard))
os.execv(real_daemon, [real_daemon, *sys.argv[1:]])
