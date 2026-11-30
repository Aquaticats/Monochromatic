#!/bin/sh
# Answers "run" when the process named is inside an agent run's slice, and "leave" otherwise, on standard output,
# with the status zero for both, so the rule can tell a verdict from a helper that could not run.
verdict=leave
while read -r line; do
  case "$line" in
    0::*)
      case "$line" in
        */agent.slice/*|*/app.slice/pi-*) verdict=run ;;
      esac
      ;;
  esac
done 2>/dev/null < "/proc/$1/cgroup"
printf '%s\n' "$verdict"
exit 0
