#!/bin/sh
# The list, run twice, from the machine as it is before this design touches it.
set -u
sh /root/cells/00-reset.sh
echo '=== the list, first run'
sh /root/iwd-alone/the-switch
echo "first run rc=$?"
echo '=== the state after the first run'
sh /root/cells/state.sh
sh /root/cells/fingerprint.sh >/root/fingerprint-first
echo '=== the list, second run'
sh /root/iwd-alone/the-switch
echo "second run rc=$?"
echo '=== the state after the second run'
sh /root/cells/state.sh
sh /root/cells/fingerprint.sh >/root/fingerprint-second
echo '=== what differs between the two runs; nothing below means the same state'
if diff /root/fingerprint-first /root/fingerprint-second; then
	echo 'no difference'
fi
