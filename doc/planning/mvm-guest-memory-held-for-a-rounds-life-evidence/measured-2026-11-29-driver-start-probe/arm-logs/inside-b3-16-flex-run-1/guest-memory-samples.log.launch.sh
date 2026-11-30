test "$(hostname)" = mvm-yo-probe-big-1 || exit 1
setsid nohup sudo --non-interactive -- sh /mnt/shared/guest-memory-samples.log.step.sh < /dev/null > /dev/null 2>&1 &
exit 0
