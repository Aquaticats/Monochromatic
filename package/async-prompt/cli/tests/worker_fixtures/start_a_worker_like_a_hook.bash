#!/usr/bin/env bash
# What:
# Starts async-prompt the way a shell hook does, with a liveness pipe whose
# writing end this shell keeps open until it closes the descriptor or exits.
# Why:
# The worker must end its group when the shell closes the pipe or exits,
# and every case needs an actual shell holding that pipe.
set -euo pipefail

binary=$1
folder=$2
mode=$3
wait_file=${4-}

cd -- "$folder"
# The shell owns both ends in one read-write descriptor so opening it never blocks.
exec {holder}<> <(:)
# A read-only duplicate goes to start, while the shell keeps the read-write descriptor open.
exec {reader}<"/proc/self/fd/$holder"
# Closing holder in the child keeps the worker from inheriting the writing end.
"$binary" start --liveness-fd="$reader" {holder}>&-

if [[ -n $wait_file ]]; then
  for (( attempt = 0; attempt < 500; attempt++ )); do
    [[ -s $wait_file ]] && break
    sleep 0.01
  done
fi

case $mode in
  hold)
    # Keep the pipe open until the test closes this shell's standard input.
    cat >/dev/null || true
    exec {holder}>&-
    ;;
  close)
    # Close the shell's end explicitly, then stay alive until the test is done.
    exec {holder}>&-
    cat >/dev/null || true
    ;;
  exit)
    # Exiting closes every descriptor this shell held, the pipe included.
    exit 0
    ;;
  *)
    printf 'unknown mode %s\n' "$mode" >&2
    exit 2
    ;;
esac
