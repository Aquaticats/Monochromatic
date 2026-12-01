#!/bin/sh
# The shipped helper's own text, with one line that records each run, so a check's
# number of helper runs can be counted. The record goes to /run because polkitd's unit
# sets PrivateTmp=yes, which makes /var/tmp another folder inside its namespace.
printf '%s\n' "called with $1" >> /run/zp-helper/calls.log
verdict=unreadable
while read -r line; do
  if [ "$verdict" = unreadable ]; then
    verdict=leave
  fi
  case "$line" in
    0::*)
      case "$line" in
        */agent.slice/*|*/app.slice/pi-*|*/app.slice/claude-code-bash|*/app.slice/claude-code-bash/*) verdict=run ;;
      esac
      ;;
  esac
done 2>/dev/null < "/proc/$1/cgroup"
printf '%s\n' "$verdict"
exit 0
