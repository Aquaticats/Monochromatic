#!/bin/bash
# Runs as root in the rented guest, detached from the launching ssh session.
# Makes a console login on tty1 (ubuntu, autologged in) that polkit takes as local
# and active, a second user's console login on tty2, and a command runner inside
# the console session's own control group.
set -u
mkdir -p /var/tmp/zp/results
exec >>/var/tmp/zp/results/session.log 2>&1
echo "SESSION_START $(date --iso-8601=seconds)"
# The launching ssh command's own session of uid 1000 must be gone before the
# console session can be elected as the account's display session.
sleep 5

rm -f /var/tmp/zp/session-cmds
mkfifo /var/tmp/zp/session-cmds
chmod 666 /var/tmp/zp/session-cmds
chmod 777 /var/tmp/zp/results

cat > /home/ubuntu/.bash_profile <<'PROFILE'
while true; do
  if read -r line < /var/tmp/zp/session-cmds; then
    printf 'RUN %s\n' "$line" >> /var/tmp/zp/results/session-cmds.log
    sh -c "$line" >> /var/tmp/zp/results/session-out.log 2>&1
    printf 'DONE %s\n' "$line" >> /var/tmp/zp/results/session-cmds.log
  fi
done
PROFILE
chown ubuntu:ubuntu /home/ubuntu/.bash_profile

cat > /home/za-second/.bash_profile <<'PROFILE2'
while :; do sleep 3600; done
PROFILE2
chown za-second:za-second /home/za-second/.bash_profile

# The getty template's own drop-in is how a console login is autologged in.
install -d -m 0755 /etc/systemd/system/getty@tty1.service.d /etc/systemd/system/getty@tty2.service.d
printf '[Service]\nExecStart=\nExecStart=-/sbin/agetty --autologin ubuntu --noclear %%I $TERM\n' \
  > /etc/systemd/system/getty@tty1.service.d/autologin.conf
printf '[Service]\nExecStart=\nExecStart=-/sbin/agetty --autologin za-second --noclear %%I $TERM\n' \
  > /etc/systemd/system/getty@tty2.service.d/autologin.conf
systemctl daemon-reload
systemctl stop getty@tty1.service getty@tty2.service 2>/dev/null
systemctl reset-failed getty@tty1.service getty@tty2.service 2>/dev/null
systemctl start getty@tty1.service getty@tty2.service
sleep 6
chvt 1 2>/dev/null || true
sleep 2

echo "--- getty states"
systemctl is-active getty@tty1.service getty@tty2.service
echo "--- sessions"
loginctl list-sessions --no-legend
for s in $(loginctl list-sessions --no-legend | awk '{print $1}'); do
  echo "--- session $s"
  loginctl show-session "$s" --property=Id --property=User --property=UID --property=Seat \
    --property=TTY --property=Remote --property=State --property=Type --property=Class \
    --property=Active --property=Leader
done
echo "--- /run/systemd/users"
for u in /run/systemd/users/*; do echo "== $u"; cat "$u"; done
echo "SESSION_DONE $(date --iso-8601=seconds)"
