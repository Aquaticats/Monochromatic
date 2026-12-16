#!/bin/sh
# Answers "run" when the process named sits inside an agent run's group, "leave"
# when it does not, and "unreadable" when its control group could not be read, on
# standard output, with the status zero for all three, so the rule can tell a
# verdict from a helper that could not run.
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
