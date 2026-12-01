#!/bin/bash
# Host-side driver for the rehearsal in the rented OVHcloud guest. Every command is
# one `mvm exec`; the guest-side work is in the scripts pushed beside this one.
#
# The machine keeps its name in ZP_VM and nothing here writes it anywhere.
set -u
VM=${ZP_VM:?the name of the machine, in ZP_VM}
HERE=/home/user/temp/agent/planning-the-polkit-rule-page-is-revised-against-its-third-gate-read-with-every-measured-claim-kept-or-struck-scratch
W=/home/user/Monochromatic/.claude/worktrees/pi-planning-the-polkit-rule-page-is-revised-against-its-third-gate-read-with-every-measured-claim-kept-or-struck
export MVM_BACKEND=ovh
mvm() { ( cd -- "$W" && mise exec -- mvm "$@" ); }
case "${1:-}" in
  push)
    mvm exec "$VM" -- 'sudo -n install -d -m 0777 /var/tmp/zp && sudo -n install -d -m 0777 /var/tmp/zp/results && echo DIR_OK'
    for f in "$HERE"/guest-*.sh ; do
      mvm push "$VM" "$f" "/var/tmp/zp/$(basename -- "$f")" | tail -1
    done
    mvm push "$VM" "$HERE/helper-as-the-page-carries-it.sh" /var/tmp/zp/helper-as-the-page-carries-it.sh | tail -1
    mvm push "$VM" "$HERE/rule-the-widened-list.js" /var/tmp/zp/rule-as-the-page-carries-it.js.txt | tail -1
    mvm exec "$VM" -- 'chmod 755 /var/tmp/zp/*.sh; chmod 644 /var/tmp/zp/*.txt; ls -l /var/tmp/zp/ | grep -v results'
    ;;
  setup-start)
    mvm exec "$VM" -- 'sudo -n setsid nohup bash /var/tmp/zp/guest-01-setup.sh >/var/tmp/zp/01-run.log 2>&1 </dev/null & echo SETUP_STARTED'
    ;;
  setup-wait)
    for i in $(seq 1 90); do
      if mvm exec "$VM" -- 'grep -q SETUP_EXIT /var/tmp/zp/results/setup.log' >/dev/null 2>&1; then
        mvm exec "$VM" -- 'cat /var/tmp/zp/results/setup.log'; exit 0
      fi
      sleep 5
    done
    echo "setup did not finish within 450 s"; exit 1
    ;;
  session)
    mvm exec "$VM" -- 'sudo -n setsid nohup bash /var/tmp/zp/guest-02-session.sh >/var/tmp/zp/02.log 2>&1 </dev/null & echo SESSION_STARTED'
    for i in $(seq 1 60); do
      if mvm exec "$VM" -- 'sudo -n grep -q SESSION_DONE /var/tmp/zp/results/session.log' >/dev/null 2>&1; then
        mvm exec "$VM" -- 'sudo -n cat /var/tmp/zp/results/session.log'; exit 0
      fi
      sleep 3
    done
    echo "session did not settle"; exit 1
    ;;
  install)
    mvm exec "$VM" -- "sudo -n bash /var/tmp/zp/guest-10-install-rule.sh ${2:-none}"
    ;;
  probe)
    mvm exec "$VM" -- "sudo -n bash /var/tmp/zp/guest-30-start-unit.sh pi-zp-probe-$(date +%s) probe ${2}"
    ;;
  route)
    mvm exec "$VM" -- "sudo -n bash /var/tmp/zp/guest-30-start-unit.sh pi-zp-route-${2}-${3}-$(date +%s) route ${2} ${3}"
    ;;
  session-route)
    mvm exec "$VM" -- "printf '%s\\n' '/var/tmp/zp/guest-21-session-route.sh ${2}' > /var/tmp/zp/session-cmds; sleep 1; echo QUEUED"
    ;;
  second-tree)
    mvm exec "$VM" -- "sudo -n bash /var/tmp/zp/guest-31-second-tree.sh zp-second-${2} ${2}"
    ;;
  results)
    shift
    for f in "$@"; do echo "===== $f"; mvm exec "$VM" -- "sudo -n cat /var/tmp/zp/results/$f"; done
    ;;
  ls-results)
    mvm exec "$VM" -- 'sudo -n ls -l /var/tmp/zp/results/'
    ;;
  sh)
    shift
    mvm exec "$VM" -- "$*"
    ;;
  wait-ssh)
    for i in $(seq 1 80); do
      if mvm exec "$VM" -- 'echo SSH_UP' >/dev/null 2>&1; then echo SSH_UP; exit 0; fi
      sleep 3
    done
    echo "ssh did not come back"; exit 1
    ;;
  boot)
    mvm exec "$VM" -- 'cat /proc/sys/kernel/random/boot_id; uptime --pretty'
    ;;
  *)
    echo "usage: zp.sh push|setup-start|setup-wait|session|install|probe|route|session-route|second-tree|results|ls-results|sh|wait-ssh|boot"
    exit 2
    ;;
esac
