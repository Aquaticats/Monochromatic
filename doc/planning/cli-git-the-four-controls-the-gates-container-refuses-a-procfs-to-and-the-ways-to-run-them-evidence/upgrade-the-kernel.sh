#!/bin/sh
# Does the newest kernel this machine's own archive offers carry the exemption?
#
# Installs the archive's `linux-image-generic`, restarts the machine, reads what it boots, and runs the two arms that
# matter: the gate's arrangement with nothing unmasked, and with `unmask=ALL`.
set -u
exec 2>&1

echo '== before'
uname --kernel-release

echo '== installing the archive kernel'
sudo --non-interactive apt-get install --yes --quiet linux-image-generic
echo "install exit=$?"

echo '== restarting'
sudo --non-interactive systemctl reboot &
sleep 5
echo 'the restart was asked for'
