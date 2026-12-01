#!/bin/bash
# Asks the ids given about a fresh unit shaped like a Pi run's, one line each, with the
# helpers and rule files that stand. For targeted questions about one arm.
# usage: guest-74-ask.sh <label> <action id> [<action id>...]
set -u
R=/var/tmp/zp/results
label=$1
shift
log=$R/ask.log
hr() { runuser -u ubuntu -- env XDG_RUNTIME_DIR=/run/user/1000 "$@"; }
{
  echo "===== ASK $label at=$(date --iso-8601=seconds) rule=$(md5sum /etc/polkit-1/rules.d/10-an-agent-run-is-refused.rules 2>/dev/null | cut -c1-8) helper=$(sha256sum /usr/local/libexec/an-agent-run-asked-polkit 2>/dev/null | cut -c1-8)"
  hr systemd-run --user --unit="pi-zp-ask-$label" --slice=app.slice --collect --quiet -- sleep 60
  p=$(hr systemctl --user show --property=MainPID --value "pi-zp-ask-$label")
  st=$(sed 's/^.*) //' "/proc/$p/stat" | awk '{print $20}')
  for action in "$@"; do
    t0=$(date +%s%N)
    pkcheck --action-id "$action" --process "$p,$st,1000" >/dev/null 2>&1
    echo "ask=$label action=$action exit=$? micros=$(( ($(date +%s%N) - t0) / 1000 ))"
  done
  hr systemctl --user stop "pi-zp-ask-$label" >/dev/null 2>&1
} >>"$log" 2>&1
tail -8 "$log"
