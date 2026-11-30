#!/bin/sh
# Arm 3: the cells that had to be re-run after a fix to the list they measure, and the waiter's own test.
# Run after arm 1, in the same container.
set -u
S=/home/user/temp/agent/planning-the-move-to-iwd-alone-is-revised-against-its-second-gate-read-so-no-order-of-its-steps-leaves-the-machine-without-a-network-scratch
. "$S/lib.sh"

for f in state.sh check.sh kill-at.sh wait-guard.sh fingerprint.sh 00-reset.sh after-boot.sh; do
	ccp "$S/cells/$f" /root/cells/"$f"
done
ccp "$S/fixtures/nm-cannot-start.conf" /root/iwd-alone/nm-cannot-start.conf

cell c1-18-waiter-does-not-start-iwd c1-18-waiter-does-not-start-iwd.sh 180
cell c1-19-kill-before-the-masks c1-19-kill-before-the-masks.sh 180
boot 0 0
cell c1-19-kill-before-the-masks-boot after-boot.sh 420
cell c1-10-failure-rolls-back c1-10-failure-rolls-back.sh 240
cell c1-15-hand-undo c1-15-hand-undo.sh 300

echo "arm 3 finished"
