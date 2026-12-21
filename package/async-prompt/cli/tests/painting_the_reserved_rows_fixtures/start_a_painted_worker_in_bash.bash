#!/usr/bin/env bash
# What:
# Starts one prompt worker in the interactive shell that sources this file,
# keeping the liveness pipe's writing end open in that shell.
# Why:
# The worker ends only when the shell closes the pipe,
# and sourcing this file leaves the shell, its controlling terminal and that descriptor in place.
set -euo pipefail

binary=$1
start_output_file=$2
shift 2

# `exec {holder}<> <(:)` opens one read-write descriptor for the liveness pipe.
exec {holder}<> <(:)
# `exec {reader}<"/proc/self/fd/$holder"` makes a read-only duplicate for `start`.
exec {reader}<"/proc/self/fd/$holder"
# Closing `holder` only in the child keeps the shell's writing end open for the worker.
"$binary" start --liveness-fd="$reader" {holder}>&- "$@" > "$start_output_file"
