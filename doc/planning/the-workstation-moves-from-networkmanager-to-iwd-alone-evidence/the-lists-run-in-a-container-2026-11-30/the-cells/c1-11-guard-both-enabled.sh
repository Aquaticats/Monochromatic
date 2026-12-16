#!/bin/sh
# The state only an edit by hand makes: NetworkManager unmasked and iwd enabled, which the guard must end
# on NetworkManager rather than leave both daemons enabled at the next boot.
set -u
sh /root/cells/00-reset.sh
install -D -m 0644 /root/iwd-alone/iwd-wait-online.service /etc/systemd/system/iwd-wait-online.service
install -D -m 0644 /root/iwd-alone/iwd-alone-way-back.service /etc/systemd/system/iwd-alone-way-back.service
install -D -m 0644 /root/iwd-alone/iwd-alone-way-back.timer /etc/systemd/system/iwd-alone-way-back.timer
systemctl daemon-reload
systemctl enable iwd.service iwd-wait-online.service iwd-alone-way-back.timer
echo '=== the state before the guard'
sh /root/cells/state.sh
echo '=== the guard'
sh /root/iwd-alone/way-back
echo "rc=$?"
echo '=== the state after'
sh /root/cells/state.sh
