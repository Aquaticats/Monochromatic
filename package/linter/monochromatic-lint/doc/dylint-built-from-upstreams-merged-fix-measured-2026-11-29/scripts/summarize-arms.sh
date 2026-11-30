#!/usr/bin/env bash
# What this script is for: one line per arm, taken from the log the arm wrote, so the record's figures are read out of the
# logs rather than typed.
#
# Usage: summarize-arms.sh <measurements-directory>
#
# It prints, for every `arm-*.log` in the directory, the arm's own `summary:` line, and the counts the record cites
# (the six finding offsets, the driver binary's size, the crates a cold cargo home fetched) beside it.

set -o nounset -o pipefail

measurements="$1"

printf 'read %s\n' "$(date --iso-8601=seconds)"
printf 'each line is the `summary:` line the arm wrote, taken whole from its log\n\n'

for log in "$measurements"/arm-*.log
do
  printf '%s\n' "$(basename "$log")"
  grep --no-messages '^summary: ' "$log" || printf '  no summary line\n'
  printf '  finding offsets: %s\n' "$(grep --only-matching '"offset":[0-9]*' "$log" | tr '\n' ' ')"
  printf '  driver binary: %s\n' "$(grep --no-messages '^f [0-9]* .*/dylint-driver$' "$log" | awk '{print $2 " bytes"}')"
  printf '  crate archives the warm added to the registry cache: %s\n' \
    "$(sed --quiet '/=== crates the warm put/,/=== what the warm left/p' "$log" | grep --count '\.crate$')"
  printf '\n'
done
