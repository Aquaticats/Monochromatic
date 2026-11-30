#!/bin/sh
# Arm 2: the second moment, the offline reinstall, and the guard at a boot with no network at all.
# Run after arm 1 has finished, in the same container, with the machine's other packages installed.
set -u
S=/home/user/temp/agent/planning-the-move-to-iwd-alone-is-revised-against-its-second-gate-read-so-no-order-of-its-steps-leaves-the-machine-without-a-network-scratch
. "$S/lib.sh"

for f in state.sh check.sh kill-at.sh wait-guard.sh fingerprint.sh 00-reset.sh after-boot.sh \
	fixture-route.sh; do
	ccp "$S/cells/$f" /root/cells/"$f"
done

cell c2-01-second-moment c2-01-second-moment.sh 420
cell c2-02-offline-reinstall c2-02-offline-reinstall.sh 420
cell c2-03-reinstall-control c2-03-reinstall-control.sh 420
cell c2-04-copies-cannot-be-had c2-04-copies-cannot-be-had.sh 300

cell c2-05a-second-moment-and-cleanup c2-05a-second-moment-and-cleanup.sh 420
boot 0 0 down
cell c2-05b-boot-with-no-network after-boot.sh 600

echo "arm 2 finished"
