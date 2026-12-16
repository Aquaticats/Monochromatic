#!/bin/sh
# Runs INSIDE the run-shaped unit, as the account that unit runs as. Records the
# control group it is in, polkit's answer to every action the page's rule names,
# a few the rule leaves alone, and a request for a transient system unit.
#
# No interaction is asked of pkcheck, so no agent can be reached and no dialog can
# open. Usage: guest-40-probe.sh <label>
label=${1:?a label}
out=/var/tmp/zp/results/probe-$label.log
exec >"$out" 2>&1
echo "PROBE_START $(date --iso-8601=seconds) label=$label"
echo "cgroup=$(sed -n 's/^0:://p' /proc/self/cgroup)"
echo "uid=$(id -u) user=$(id -un)"
second=$(id -u za-second 2>/dev/null)
echo "za-second-uid=${second:-none}"
pid=$$
starttime=$(sed 's/^.*) //' /proc/$$/stat | awk '{print $20}')
echo "pid=$pid starttime=$starttime"
echo "boot=$(cat /proc/sys/kernel/random/boot_id)"

echo "--- pkcheck, the 26 action ids the page's list names"
for a in \
  org.freedesktop.systemd1.manage-units \
  org.freedesktop.systemd1.manage-unit-files \
  org.freedesktop.systemd1.reload-daemon \
  org.freedesktop.systemd1.set-environment \
  org.freedesktop.systemd1.bypass-dump-ratelimit \
  org.freedesktop.systemd1.reply-password \
  org.freedesktop.login1.power-off \
  org.freedesktop.login1.power-off-multiple-sessions \
  org.freedesktop.login1.power-off-ignore-inhibit \
  org.freedesktop.login1.reboot \
  org.freedesktop.login1.reboot-multiple-sessions \
  org.freedesktop.login1.reboot-ignore-inhibit \
  org.freedesktop.login1.halt \
  org.freedesktop.login1.halt-multiple-sessions \
  org.freedesktop.login1.halt-ignore-inhibit \
  org.freedesktop.login1.suspend \
  org.freedesktop.login1.suspend-multiple-sessions \
  org.freedesktop.login1.suspend-ignore-inhibit \
  org.freedesktop.login1.hibernate \
  org.freedesktop.login1.hibernate-multiple-sessions \
  org.freedesktop.login1.hibernate-ignore-inhibit \
  org.freedesktop.login1.set-reboot-parameter \
  org.freedesktop.login1.set-reboot-to-firmware-setup \
  org.freedesktop.login1.set-reboot-to-boot-loader-menu \
  org.freedesktop.login1.set-reboot-to-boot-loader-entry \
  org.freedesktop.policykit.exec ; do
  pkcheck --action-id "$a" --process "$pid,$starttime,$(id -u)" >/var/tmp/zp/results/tmp.$$ 2>&1
  printf 'pkcheck %s exit=%s %s\n' "$a" "$?" "$(tr '\n' ' ' </var/tmp/zp/results/tmp.$$)"
done

echo "--- pkcheck, actions the list leaves alone"
for a in \
  org.freedesktop.login1.manage \
  org.freedesktop.login1.inhibit-block-sleep \
  org.freedesktop.login1.set-self-linger \
  org.freedesktop.login1.lock-sessions \
  org.freedesktop.resolve1.flush-caches \
  org.freedesktop.hostname1.set-hostname \
  org.freedesktop.timedate1.set-time ; do
  pkcheck --action-id "$a" --process "$pid,$starttime,$(id -u)" >/var/tmp/zp/results/tmp.$$ 2>&1
  printf 'pkcheck-left %s exit=%s %s\n' "$a" "$?" "$(tr '\n' ' ' </var/tmp/zp/results/tmp.$$)"
done

echo "--- a request for a transient unit of the system manager, from a program with a terminal"
echo "(script gives it a pty, which is what lets a challenge stand, so a prompt nobody answers is what a 124 means)"
start=$(date --iso-8601=seconds)
echo "journal-before ${start}"
timeout 25 script -e -q -c "systemd-run --unit=zp-transient-tty-$$ /bin/true" /dev/null >/var/tmp/zp/results/tmp.$$ 2>&1
printf 'systemd-run-with-a-terminal exit=%s %s\n' "$?" "$(tr -d '\r' </var/tmp/zp/results/tmp.$$ | tr '\n' ' ')"
echo "--- the same request without a terminal"
timeout 25 systemd-run --unit=zp-transient-$$ /bin/true >/var/tmp/zp/results/tmp3.$$ 2>&1
printf 'systemd-run-no-terminal exit=%s %s\n' "$?" "$(tr '\n' ' ' </var/tmp/zp/results/tmp3.$$)"
echo "--- a request for a transient unit of the account's own manager (allowed)"
timeout 25 systemd-run --user --unit=zp-own-$$ /bin/true >/var/tmp/zp/results/tmp2.$$ 2>&1
printf 'systemd-run-user exit=%s %s\n' "$?" "$(tr '\n' ' ' </var/tmp/zp/results/tmp2.$$)"

echo "--- polkitd's journal, the lines it holds since this probe's own start"
journalctl --unit polkit --since "$start" --no-hostname --output=cat --lines 40 2>&1 | sed 's/^/journal /'
echo "PROBE_DONE $(date --iso-8601=seconds) label=$label"
