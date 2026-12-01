#!/bin/bash
# The check that the helper answers under the reloaded profile, run by hand under the
# profile's own name, so that the two lines can be judged before any rule is placed.
# usage: guest-66-precheck.sh <grant|no-grant>
set -u
R=/var/tmp/zp/results
log=$R/precheck.log
{
  echo "===== PRECHECK $1 at=$(date --iso-8601=seconds)"
  echo "local file: $(cat /etc/apparmor.d/local/polkitd 2>&1 | tr '\n' '|')"
  echo "aa-exec -p polkitd -- helper 1:"
  aa-exec -p polkitd -- /usr/local/libexec/an-agent-run-asked-polkit 1
  echo "exit=$?"
  echo "aa-exec -p polkitd -- helper \$\$: $(aa-exec -p polkitd -- /usr/local/libexec/an-agent-run-asked-polkit $$ 2>&1) exit=$?"
  journalctl --sync 2>/dev/null
  echo "denials:"
  journalctl -k --since '-1 min' --no-pager --no-hostname 2>/dev/null | grep 'apparmor="DENIED" operation="exec"' | tail -3
} >>"$log" 2>&1
tail -10 "$log"
