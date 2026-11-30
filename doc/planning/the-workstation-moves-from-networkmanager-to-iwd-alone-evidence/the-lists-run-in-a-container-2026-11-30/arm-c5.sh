#!/bin/sh
set -u
S=/home/user/temp/agent/planning-the-move-to-iwd-alone-is-revised-against-its-second-gate-read-so-no-order-of-its-steps-leaves-the-machine-without-a-network-scratch
. "$S/lib.sh"
for f in state.sh 00-reset.sh fixture-route.sh; do ccp "$S/cells/$f" /root/cells/"$f"; done
cell c2-00-packages-back c2-00-packages-back.sh 420
cell c2-10-offline-reinstall-alone c2-10-offline-reinstall-alone.sh 420
echo "arm 5 finished"
