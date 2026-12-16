#!/bin/sh
# Arm 1: the unit-file lists, with NetworkManager's packages installed.
# Every cell starts from a state this script builds, runs the design's own files, and prints the state it
# left.  A cell that needs the next boot gets one: the container's own systemd reboots with the fixture's
# wireless device, which is the only way /run is emptied and the timer fires as the machine's does.
set -u
S=/home/user/temp/agent/planning-the-move-to-iwd-alone-is-revised-against-its-second-gate-read-so-no-order-of-its-steps-leaves-the-machine-without-a-network-scratch
. "$S/lib.sh"

for f in state.sh check.sh kill-at.sh wait-guard.sh fingerprint.sh 00-reset.sh after-boot.sh; do
	ccp "$S/cells/$f" /root/cells/"$f"
done
ccp "$S/fixtures/nm-cannot-start.conf" /root/iwd-alone/nm-cannot-start.conf

cell c1-01-switch-twice c1-01-switch-twice.sh 240
cell c1-02-switch-after-way-back c1-02-switch-after-way-back.sh 420
cell c1-10-failure-rolls-back c1-10-failure-rolls-back.sh 240
cell c1-11-guard-both-enabled c1-11-guard-both-enabled.sh 180
cell c1-13-guard-window-closed c1-13-guard-window-closed.sh 300
cell c1-14-guard-progress-marker c1-14-guard-progress-marker.sh 300
cell c1-16-nm-cannot-start c1-16-nm-cannot-start.sh 300
cell c1-15-hand-undo c1-15-hand-undo.sh 300

cell c1-17a-switch-complete c1-17a-switch-complete.sh 240
boot 0 0
cell c1-17b-boot-with-no-link after-boot.sh 420

cell c1-12a-guard-success-armed c1-12a-guard-success-armed.sh 240
boot 1 1
cell c1-12b-guard-success-at-boot after-boot.sh 420

for name in \
	c1-03-kill-after-the-guard-is-armed \
	c1-04-kill-inside-the-networkmanager-masks \
	c1-05-kill-after-the-networkmanager-masks \
	c1-06-kill-after-iwd-is-enabled \
	c1-07-kill-after-the-runtime-mask \
	c1-08-kill-after-the-passphrase \
	c1-09-kill-after-the-configuration; do
	cell "$name" "$name.sh" 180
	boot 0 0
	cell "$name-boot" after-boot.sh 420
done

echo "arm 1 finished"
