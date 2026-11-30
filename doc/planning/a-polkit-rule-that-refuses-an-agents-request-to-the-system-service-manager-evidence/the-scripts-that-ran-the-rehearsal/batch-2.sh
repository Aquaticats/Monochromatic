#!/bin/bash
# Everything the second guest owes: the mended rule's remaining routes, the closed
# bus, the helper's verdicts, the unreadable-helper arm, the AppArmor grammar, and
# the three-state probe. One log, read afterwards.
set -u
export ZA_VM=the-rented-machine
HERE=/home/user/temp/agent/planning-how-a-run-is-kept-from-asking-the-system-for-anything-is-settled-by-a-rehearsal-in-a-real-active-session-scratch/keep
out=$HERE/batch-2.log
exec >>"$out" 2>&1
echo "===== batch-2 start $(date --iso-8601=seconds)"

"$HERE/za.sh" wait-ssh
"$HERE/za.sh" push
"$HERE/za.sh" setup-start
"$HERE/za.sh" setup-wait
"$HERE/za.sh" session
"$HERE/za.sh" sh 'loginctl list-sessions --no-legend; grep ^DISPLAY /run/systemd/users/1000; loginctl show-session $(loginctl list-sessions --no-legend | awk "\$2==1000 && \$5==\"user\"{print \$1}" | head -1) --property=Remote --property=Active --property=Type --property=Class --property=TTY --property=Seat'

echo "===== the mended rule's remaining routes"
"$HERE/za.sh" install mended
"$HERE/routes.sh" mended2 poweroff-typed poweroff-dbussend reboot-shutdown desktop-reboot
"$HERE/za.sh" probe mended-2

echo "===== the closed bus"
"$HERE/za.sh" route closed-bus-masked reboot-typed masked
"$HERE/za.sh" probe closed-bus masked
sleep 20

echo "===== the helper's verdicts"
"$HERE/za.sh" run-guest guest-40-helper-verdicts.sh

echo "===== the unreadable helper"
"$HERE/za.sh" sh 'sudo -n chmod 000 /usr/local/libexec/an-agent-run-asked-polkit; pkcheck --action-id org.freedesktop.login1.reboot --process $$,$(sed "s/^.*) //" /proc/$$/stat | awk "{print \$20}"),1000 >/dev/null 2>&1; echo "unreadable-helper pkcheck-exit=$?"; sudo -n chmod 755 /usr/local/libexec/an-agent-run-asked-polkit'

echo "===== the AppArmor grammar"
"$HERE/za.sh" run-guest guest-42-apparmor-grammar.sh

echo "===== the three-state session probe"
"$HERE/za.sh" run-guest guest-43-three-state.sh
"$HERE/za.sh" route three-state-second-account-owner-tree probe-as-second-account
sleep 45
"$HERE/za.sh" second-tree probe
sleep 20
"$HERE/za.sh" results three-state.log probe-second-tree-probe.log

echo "===== what each arm's ordinary work did"
"$HERE/za.sh" results probe-mended-2.log probe-closed-bus.log
echo "===== batch-2 end $(date --iso-8601=seconds)"
