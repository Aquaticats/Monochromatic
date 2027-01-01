#!/usr/bin/env python3
"""Stands in for dbus-daemon while starting: answers late, then runs the real daemon."""

import os
import sys
import time

# What:     The programmed delay a busy computer can make real, read from the test
#           that starts this stand-in.
# Why:      The test names the duration itself so it can assert the delay happened.
delay_text = os.environ["MONOCHROMATIC_SLOW_DBUS_SECONDS"]
# What:     The real dbus-daemon path found before this stand-in shadows the name on PATH.
# Why:      execv must run the real daemon, not find this script again.
real_daemon = os.environ["MONOCHROMATIC_SLOW_DBUS_REAL"]
time.sleep(float(delay_text))
# What:     Replace this process with the real daemon and pass its arguments on.
# Why:      The session sees one process that answers with the address and its exit status.
os.execv(real_daemon, [real_daemon, *sys.argv[1:]])
