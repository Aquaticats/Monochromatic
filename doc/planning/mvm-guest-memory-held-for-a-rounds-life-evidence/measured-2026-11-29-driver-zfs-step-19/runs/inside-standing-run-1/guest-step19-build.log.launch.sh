test "$(hostname)" = mvm-yp-z19-i1 || exit 1
setsid nohup sudo --non-interactive -- sh /mnt/shared/guest-step19-build.log.step.sh < /dev/null > /dev/null 2>&1 &
exit 0
