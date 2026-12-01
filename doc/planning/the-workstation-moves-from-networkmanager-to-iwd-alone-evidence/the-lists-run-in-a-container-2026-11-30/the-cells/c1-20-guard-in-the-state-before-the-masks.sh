#!/bin/sh
# State F, built rather than caught: the switch's step 5 has run (the guard's timer is enabled) and nothing
# has been taken away (NetworkManager is unmasked and running, iwd is disabled).  The window in the list is
# a few milliseconds wide, so a kill landed after it every time it was tried; the state is what matters,
# and the guard's answer to it is the same one a power cut there would get.
set -u
sh /root/cells/00-reset.sh
echo '=== step 5 of the switch, and nothing of step 6'
install -D -m 0644 /root/iwd-alone/iwd-wait-online.service /etc/systemd/system/iwd-wait-online.service
install -D -m 0644 /root/iwd-alone/iwd-alone-way-back.service /etc/systemd/system/iwd-alone-way-back.service
install -D -m 0644 /root/iwd-alone/iwd-alone-way-back.timer /etc/systemd/system/iwd-alone-way-back.timer
systemctl daemon-reload
systemctl enable iwd-alone-way-back.timer
echo '=== state F before the guard'
sh /root/cells/state.sh
echo '=== the guard'
sh /root/iwd-alone/way-back
echo "rc=$?"
echo '=== the state after the guard: nothing was taken away'
sh /root/cells/state.sh
