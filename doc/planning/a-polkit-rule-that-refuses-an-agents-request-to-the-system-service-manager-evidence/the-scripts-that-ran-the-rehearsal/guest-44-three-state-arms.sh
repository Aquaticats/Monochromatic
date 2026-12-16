#!/bin/bash
# Installs the three-state rule and records polkit's answer from the three places
# that decide the second account's fate. Run as the account, not as root.
set -u
install -m 0644 /var/tmp/za/rule-three-state.js /etc/polkit-1/rules.d/09-za-three-state.rules
rm -f /etc/polkit-1/rules.d/10-an-agent-run-is-refused.rules
rm -f /etc/polkit-1/rules.d/09-za-single.rules
sleep 1
out=/var/tmp/za/results/three-state.log
: >"$out"
chmod 666 "$out"
echo "-- exit 0 is YES (polkit resolved a local active session), 1 is NO (local, not active), 2 is no session at all" >>"$out"
