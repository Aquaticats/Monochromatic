#!/bin/bash
# Host-side driver for the rehearsal in the rented OVHcloud guest. Every guest command
# is one `mvm exec`; the guest-side work is in the scripts pushed beside this one.
# The machine keeps its name in ZP_VM and nothing here writes it anywhere.
set -u
VM=${ZP_VM:?the name of the machine, in ZP_VM}
HERE=/home/user/temp/agent/planning-the-polkit-rule-is-written-to-the-projects-four-answers-and-shown-end-to-end-on-a-rented-machine-scratch/guest-scripts
W=/home/user/Monochromatic/.claude/worktrees/pi-planning-the-polkit-rule-is-written-to-the-projects-four-answers-and-shown-end-to-end-on-a-rented-machine
mvm() { ( cd -- "$W" && mise exec -- mvm --backend ovh "$@" ); }
case "${1:-}" in
  push)
    mvm exec "$VM" -- 'sudo -n install -d -m 0777 /var/tmp/zp /var/tmp/zp/results && echo DIR_OK' | tail -1
    for f in "$HERE"/*.sh "$HERE"/polkitd.profile "$HERE"/apparmor-local-polkitd-ubuntu "$HERE"/zp-spawn-probe.rules "$HERE"/helper-slow-counting.sh "$HERE"/helper-early-run-slow.sh "$HERE"/zp-diagnose.rules "$HERE"/za-helper-read-denied.profile; do
      [ -e "$f" ] || continue
      mvm push "$VM" "$f" "/var/tmp/zp/$(basename -- "$f")" | tail -1
    done
    mvm push "$VM" "$W/package/pi-shared/subagent-driver/polkit/an-agent-run-asked-polkit.sh" \
      /var/tmp/zp/helper-shipped.sh | tail -1
    mvm push "$VM" "$W/package/pi-shared/subagent-driver/polkit/10-an-agent-run-is-refused.rules" \
      /var/tmp/zp/rule-shipped.rules | tail -1
    mvm push "$VM" "$W/package/pi-shared/subagent-driver/polkit/apparmor-local-polkitd" \
      /var/tmp/zp/apparmor-local-polkitd | tail -1
    mvm exec "$VM" -- 'chmod 755 /var/tmp/zp/*.sh; chmod 644 /var/tmp/zp/*.rules /var/tmp/zp/*.profile /var/tmp/zp/apparmor-local-polkitd 2>/dev/null; ls /var/tmp/zp' | tail -30
    ;;
  setup-start)
    mvm exec "$VM" -- 'sudo -n setsid nohup bash /var/tmp/zp/guest-01-setup.sh >/var/tmp/zp/01-run.log 2>&1 </dev/null & echo SETUP_STARTED' | tail -1
    ;;
  setup-wait)
    for i in $(seq 1 90); do
      if mvm exec "$VM" -- 'sudo -n grep -q SETUP_EXIT /var/tmp/zp/results/setup.log' >/dev/null 2>&1; then
        mvm exec "$VM" -- 'sudo -n cat /var/tmp/zp/results/setup.log'; exit 0
      fi
      sleep 5
    done
    echo "setup did not finish within 450 s"; exit 1
    ;;
  install) mvm exec "$VM" -- "sudo -n bash /var/tmp/zp/guest-10-install.sh ${2:-status}" ;;
  shapes) mvm exec "$VM" -- "sudo -n bash /var/tmp/zp/guest-20-shapes.sh ${2:?arm} ${3:-all}" ;;
  shapes-start)
    mvm exec "$VM" -- "sudo -n setsid nohup bash /var/tmp/zp/guest-20-shapes.sh ${2:?arm} ${3:-all} >/var/tmp/zp/results/20-run.log 2>&1 </dev/null & echo SHAPES_STARTED" | tail -1
    ;;
  route-start)
    mvm exec "$VM" -- "sudo -n setsid nohup bash /var/tmp/zp/guest-40-route.sh ${2:?arm} ${3:?route} >/var/tmp/zp/results/40-run.log 2>&1 </dev/null & echo ROUTE_STARTED" | tail -1
    ;;
  cost-start)
    mvm exec "$VM" -- "sudo -n setsid nohup bash /var/tmp/zp/guest-50-cost.sh ${2:-10} >/var/tmp/zp/results/50-run.log 2>&1 </dev/null & echo COST_STARTED" | tail -1
    ;;
  cost-wait)
    for i in $(seq 1 120); do
      if mvm exec "$VM" -- 'sudo -n grep -q COST_DONE /var/tmp/zp/results/cost.log' >/dev/null 2>&1; then
        mvm exec "$VM" -- 'sudo -n cat /var/tmp/zp/results/cost.log'; exit 0
      fi
      sleep 5
    done
    echo "cost round did not finish"; exit 1
    ;;
  wait-ssh)
    for i in $(seq 1 100); do
      if mvm exec "$VM" -- 'echo SSH_UP' >/dev/null 2>&1; then echo SSH_UP; exit 0; fi
      sleep 3
    done
    echo "ssh did not come back"; exit 1
    ;;
  boot) mvm exec "$VM" -- 'cat /proc/sys/kernel/random/boot_id; uptime --pretty' ;;
  results)
    shift
    for f in "$@"; do echo "##### $f"; mvm exec "$VM" -- "sudo -n cat /var/tmp/zp/results/$f 2>&1"; done
    ;;
  ls-results) mvm exec "$VM" -- 'sudo -n ls -l /var/tmp/zp/results/' ;;
  sh)
    shift
    mvm exec "$VM" -- "$*"
    ;;
  apparmor) mvm exec "$VM" -- "sudo -n bash /var/tmp/zp/guest-60-apparmor.sh $2 ${3:-} ${4:-}" ;;
  precheck) mvm exec "$VM" -- "sudo -n bash /var/tmp/zp/guest-66-precheck.sh ${2:?grant or no-grant}" ;;
  *)
    echo "usage: drive.sh push|setup-start|setup-wait|install|shapes|route-start|cost-start|cost-wait|wait-ssh|boot|results|ls-results|sh|apparmor"
    exit 2
    ;;
esac
