#!/bin/bash
# Host-side loop: the second account's own tree, after the console sessions are
# made again (a reboot takes the tty2 login away, and with it that account's user
# manager).
set -u
S=/home/user/temp/agent/planning-the-polkit-rule-page-is-revised-against-its-third-gate-read-with-every-measured-claim-kept-or-struck-scratch
export ZP_VM=zp-polkit-third-read
zp() { timeout 200 "$S/zp.sh" "$@" 2>&1 | grep --invert-match '^Running as unit:'; }
boot() { timeout 30 "$S/zp.sh" sh 'cat /proc/sys/kernel/random/boot_id' | tail -1; }

echo "######## the sessions, made again"
zp session || true
zp sh 'loginctl list-sessions --no-legend; ls -l /run/user/' || true

echo "######## the second account's own tree: the probe"
echo "## boot before $(boot)"
zp second-tree probe || true
sleep 10
zp results probe-second-tree-probe.log

echo "######## the second account's own tree: the reboot"
echo "## boot before $(boot)"
zp second-tree reboot || true
sleep 25
echo "## boot after: $(boot)"
zp results probe-second-tree-reboot.log routes.log | tail -12
echo "######## done"
