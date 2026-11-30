#!/bin/bash
# Host-side driver for the rehearsal in the rented OVHcloud guest. Every command
# is one `mvm exec`; the guest-side work is in the scripts pushed beside this one.
set -u
VM=${ZA_VM:-the-rented-machine}
HERE=/home/user/temp/agent/planning-how-a-run-is-kept-from-asking-the-system-for-anything-is-settled-by-a-rehearsal-in-a-real-active-session-scratch/keep
W=/home/user/Monochromatic/.claude/worktrees/pi-planning-how-a-run-is-kept-from-asking-the-system-for-anything-is-settled-by-a-rehearsal-in-a-real-active-session
export MVM_BACKEND=ovh
mvm() { ( cd -- "$W" && mise exec -- mvm "$@" ); }
case "${1:-}" in
  push)
    mvm exec "$VM" -- 'sudo -n mkdir -p /var/tmp/za/results && sudo -n chown -R the-account:the-account /var/tmp/za && echo DIR_OK'
    for f in "$HERE"/guest-*.sh "$HERE"/helper-as-the-page-states-it.sh "$HERE"/helper-mended.sh \
             "$HERE"/rule-as-the-page-states-it.js "$HERE"/rule-mended.js "$HERE"/rule-spy.js "$HERE"/spy.sh "$HERE"/rule-three-state.js ; do
      mvm push "$VM" "$f" "/var/tmp/za/$(basename -- "$f")" | tail -1
    done
    mvm exec "$VM" -- 'chmod 755 /var/tmp/za/*.sh; ls /var/tmp/za/'
    ;;
  setup-start)
    mvm exec "$VM" -- 'sudo -n setsid nohup bash /var/tmp/za/guest-01-setup.sh >/var/tmp/za/01-run.log 2>&1 </dev/null & echo SETUP_STARTED'
    ;;
  setup-wait)
    for i in $(seq 1 60); do
      if mvm exec "$VM" -- 'grep -q SETUP_EXIT /var/tmp/za/results/setup.log' >/dev/null 2>&1; then
        mvm exec "$VM" -- 'cat /var/tmp/za/results/setup.log'; exit 0
      fi
      sleep 5
    done
    echo "setup did not finish within 300 s"; exit 1
    ;;
  session)
    mvm exec "$VM" -- 'sudo -n setsid nohup bash /var/tmp/za/guest-02-session.sh >/var/tmp/za/02.log 2>&1 </dev/null & echo SESSION_STARTED'
    for i in $(seq 1 40); do
      if mvm exec "$VM" -- 'sudo -n grep -q SESSION_DONE /var/tmp/za/results/session.log' >/dev/null 2>&1; then
        mvm exec "$VM" -- 'sudo -n cat /var/tmp/za/results/session.log'; exit 0
      fi
      sleep 2
    done
    echo "session did not settle"; exit 1
    ;;
  agent-on)
    mvm exec "$VM" -- 'printf "%s\n" "setsid script -q -c pkttyagent /var/tmp/za/results/prompt.log >/dev/null 2>&1 &" > /var/tmp/za/session-cmds; sleep 3; sudo -n busctl --system list-names 2>/dev/null | grep -i PolicyKit'
    ;;
  agent-off)
    mvm exec "$VM" -- 'sudo -n pkill --full pkttyagent; echo AGENT_OFF'
    ;;
  install)
    mvm exec "$VM" -- "sudo -n bash /var/tmp/za/guest-10-install-rule.sh ${2:-none}"
    ;;
  probe)
    mvm exec "$VM" -- "sudo -n bash /var/tmp/za/guest-30-start-unit.sh pi-za-probe-$(date +%s) probe ${2} ${3:-}"
    ;;
  route)
    mvm exec "$VM" -- "sudo -n bash /var/tmp/za/guest-30-start-unit.sh pi-za-route-${2}-${3}-$(date +%s) route ${2} ${3} ${4:-}"
    ;;
  session-route)
    mvm exec "$VM" -- "printf '%s\\n' '/var/tmp/za/guest-21-session-route.sh ${2} ${3}' > /var/tmp/za/session-cmds; sleep 1; echo QUEUED"
    ;;
  single)
    mvm exec "$VM" -- "sudo -n bash /var/tmp/za/guest-11-install-single-refusal.sh ${2:-none}"
    ;;
  run-guest)
    mvm exec "$VM" -- "sudo -n bash /var/tmp/za/${2}"
    ;;
  second-tree)
    mvm exec "$VM" -- "sudo -n bash /var/tmp/za/guest-31-second-tree.sh za-second-${2} ${2}"
    ;;
  results)
    shift
    for f in "$@"; do echo "===== $f"; mvm exec "$VM" -- "sudo -n cat /var/tmp/za/results/$f"; done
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
    echo "usage: za.sh push|setup-start|setup-wait|session|agent-on|agent-off|install|probe|route|session-route|second-tree|results|sh|wait-ssh|boot"
    exit 2
    ;;
esac
