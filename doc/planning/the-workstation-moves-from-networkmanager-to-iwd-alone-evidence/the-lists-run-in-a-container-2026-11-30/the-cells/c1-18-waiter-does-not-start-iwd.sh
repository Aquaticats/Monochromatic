#!/bin/sh
# The waiter no longer wants iwd.service: starting only it must not start iwd.
# The control is the same question for NetworkManager's own waiter, which still requires its daemon.
set -u
sh /root/cells/00-reset.sh
install -D -m 0644 /root/iwd-alone/iwd-wait-online.service /etc/systemd/system/iwd-wait-online.service
install -D -m 0644 /root/iwd-alone/iwd-alone-way-back.service /etc/systemd/system/iwd-alone-way-back.service
install -D -m 0644 /root/iwd-alone/iwd-alone-way-back.timer /etc/systemd/system/iwd-alone-way-back.timer
systemctl daemon-reload
systemctl enable iwd-wait-online.service
# The reset above leaves iwd in whatever state the last cell left it in; a failed unit is not an inactive
# one, and the question here is whether starting the waiter starts iwd.
systemctl reset-failed iwd.service
echo '=== the design waiter unit, read whole'
systemctl cat iwd-wait-online.service | grep -E '^(#|Wants|Requires|After|Before|ExecStart)'
echo '=== iwd before'
systemctl is-active iwd.service
echo '=== start only the design waiter'
systemctl start iwd-wait-online.service
echo "waiter rc=$?"
echo '=== iwd after: it must still be inactive'
systemctl is-active iwd.service
echo '=== the control: NetworkManager own waiter, which still requires its daemon'
systemctl stop NetworkManager.service
systemctl is-active NetworkManager.service
systemctl start NetworkManager-wait-online.service
echo "nm waiter rc=$?"
systemctl is-active NetworkManager.service
