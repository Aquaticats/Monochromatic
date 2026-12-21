#!/bin/sh
# What:
# A stand-in command for one slow prompt segment in screen tests.
# It writes a started marker, waits for its trigger file, and then prints its value.
# Why:
# Each slow segment must arrive only when the test chooses,
# so the test can check what the screen shows between results.

printf 'started' > "$1"
while [ ! -e "$2" ]; do
  sleep 0.01
done
printf '%s' "$3"
