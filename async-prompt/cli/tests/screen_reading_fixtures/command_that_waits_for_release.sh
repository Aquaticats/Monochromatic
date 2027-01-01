#!/bin/sh
# What:
# A stand-in shell command for the no-row-changes-after-command-start screen test.
# It writes a started marker and waits until its release file exists, printing nothing.
# Why:
# The test must hold a running command with no output while a late result is triggered.

printf 'started' > "$SCREEN_TEST_COMMAND_STARTED"
while [ ! -e "$SCREEN_TEST_COMMAND_RELEASE" ]; do
  sleep 0.01
done
