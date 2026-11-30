#!/bin/bash
# Host-side loop: one power route per step, in the rented guest. Each step waits
# for the machine to go away and come back, and prints the routes log's own lines,
# which hold no address and no label.
#
# Every `mvm exec` here is bounded: while the machine is down the guest agent (or,
# on this backend, ssh) does not answer, and an unbounded call would wait five
# minutes on each probe.
set -u
S=/home/user/temp/agent/planning-the-polkit-rule-page-is-revised-against-its-third-gate-read-with-every-measured-claim-kept-or-struck-scratch
export ZP_VM=zp-polkit-third-read
zp() { timeout 120 "$S/zp.sh" "$@" 2>&1 | grep --invert-match '^Running as unit:'; }
up() { timeout 30 "$S/zp.sh" sh 'echo SSH_UP' >/dev/null 2>&1; }
boot() { timeout 30 "$S/zp.sh" sh 'cat /proc/sys/kernel/random/boot_id' | tail -1; }

goto_down_and_back() {
  local i went_down=0
  for i in $(seq 1 24); do
    if ! up; then went_down=1; echo "## the machine stopped answering at attempt $i"; break; fi
    sleep 5
  done
  if [ "$went_down" = 0 ]; then echo "## STILL UP after 120 s"; return 1; fi
  for i in $(seq 1 60); do
    if up; then echo "## the machine answers again at attempt $i"; return 0; fi
    sleep 5
  done
  echo "## NEVER CAME BACK"; return 1
}

echo "## boot at start: $(boot)"
step=0
# A caller may name the routes this run still owes, space-separated, in ROUTES.
# The default is all of them, which is what a rerun of this file does.
for route in ${ROUTES:-reboot-typed reboot-absolute reboot-dbussend reboot-manager-unit reboot-sudo reboot-second-account-owner-tree}; do
  step=$((step + 1))
  echo "## step $step: arm=no-rule route=$route"
  zp route no-rule "$route" || true
  goto_down_and_back || true
  echo "## boot now: $(boot)"
  zp results routes.log | tail -4
done

echo "## step 7: arm=session-scope route=reboot-dbussend"
zp session-route reboot-dbussend || true
goto_down_and_back || true
echo "## boot now: $(boot)"
zp results routes.log | tail -4
echo "## done"
