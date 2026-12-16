#!/bin/bash
# Host-side loop: installs the rule this page carries in the rented guest, measures
# what it refuses and what it misses, and then the second account. Prints the
# guest's own log lines, which hold no address and no label.
set -u
S=/home/user/temp/agent/planning-the-polkit-rule-page-is-revised-against-its-third-gate-read-with-every-measured-claim-kept-or-struck-scratch
export ZP_VM=zp-polkit-third-read
zp() { timeout 200 "$S/zp.sh" "$@" 2>&1 | grep --invert-match '^Running as unit:'; }
up() { timeout 30 "$S/zp.sh" sh 'echo SSH_UP' >/dev/null 2>&1; }
boot() { timeout 30 "$S/zp.sh" sh 'cat /proc/sys/kernel/random/boot_id' | tail -1; }

wait_back() {
  local i
  for i in $(seq 1 60); do
    if up; then echo "## the machine answers again at attempt $i"; return 0; fi
    sleep 5
  done
  echo "## NEVER CAME BACK"; return 1
}

echo "######## install the rule this page carries"
zp install page

echo "######## probe with the rule installed"
zp probe with-the-rule || true
sleep 30
zp results probe-with-the-rule.log

echo "######## routes the rule should refuse, with the machine expected to stay up"
for route in reboot-absolute reboot-typed reboot-dbussend reboot-busctl poweroff-typed poweroff-dbussend reboot-shutdown-now; do
  echo "## route $route: boot before $(boot)"
  zp route with-the-rule "$route" || true
  sleep 8
  echo "## boot after: $(boot)"
done
zp results routes.log | tail -18

echo "######## the route the rule misses: a unit a run starts beside the agent slice"
echo "## boot before $(boot)"
zp route with-the-rule reboot-manager-unit || true
wait_back || true
echo "## boot after: $(boot)"
zp results routes.log | tail -3

echo "######## the route the rule misses: the session's own scope"
echo "## boot before $(boot)"
zp session-route reboot-dbussend || true
wait_back || true
echo "## boot after: $(boot)"
zp results routes.log | tail -3

echo "######## the second account, its own tree"
zp second-tree probe || true
sleep 10
zp second-tree reboot || true
sleep 10
echo "## boot after the second account's own tree: $(boot)"
zp results probe-second-tree-probe.log probe-second-tree-reboot.log routes.log | tail -30

echo "######## the second account, inside the owner's tree"
zp route with-the-rule probe-as-second-account || true
sleep 20
zp results probe-second-account-owner-tree.log
echo "######## on this machine: the polkitd journal, the helper removed"
zp install nohelper
zp probe no-helper || true
sleep 30
zp results probe-no-helper.log
zp sh 'journalctl --unit polkit --since "-6 minutes" --no-hostname --output=cat --lines 60' | tail -40
echo "######## done"
