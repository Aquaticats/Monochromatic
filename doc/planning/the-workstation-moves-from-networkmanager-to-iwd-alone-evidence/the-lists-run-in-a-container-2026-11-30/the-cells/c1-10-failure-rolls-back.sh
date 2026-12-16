#!/bin/sh
# A step of the list fails after the decisive mask: the list must undo itself and leave the machine on
# NetworkManager with nothing half switched.
set -u
sh /root/cells/00-reset.sh
echo "=== iwd's state folder replaced by a file, so the passphrase step fails at step 9"
rm -rf /var/lib/iwd
printf 'not a folder\n' >/var/lib/iwd
echo '=== the list'
sh /root/iwd-alone/the-switch
echo "rc=$?"
echo '=== the state it must leave: NetworkManager unmasked and enabled, iwd disabled'
sh /root/cells/state.sh
rm -f /var/lib/iwd
