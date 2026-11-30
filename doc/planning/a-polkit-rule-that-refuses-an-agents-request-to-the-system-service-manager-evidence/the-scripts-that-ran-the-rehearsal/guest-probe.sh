#!/bin/sh
# Runs inside a unit or a session scope of the guest, as the account that unit runs
# as. Records the control group it is in, polkit's answer to each action, what a
# request for a transient unit does, and what of a run's ordinary work works here.
# Usage: guest-probe.sh <label>
label=${1:?a label}
out=/var/tmp/za/results/probe-$label.log
exec >"$out" 2>&1
echo "PROBE_START $(date --iso-8601=seconds) label=$label"
echo "cgroup=$(sed -n 's/^0:://p' /proc/self/cgroup)"
echo "uid=$(id -u) user=$(id -un)"
echo "uid_map=$(cat /proc/self/uid_map | tr '\n' ' ')"
echo "groups=$(id -G)"
pid=$$
starttime=$(sed 's/^.*) //' /proc/$$/stat | awk '{print $20}')
echo "pid=$pid starttime=$starttime"

echo "--- pkcheck (no interaction asked, so no agent can be reached and no dialog can open)"
for a in \
  org.freedesktop.systemd1.manage-units \
  org.freedesktop.login1.reboot \
  org.freedesktop.login1.reboot-multiple-sessions \
  org.freedesktop.login1.reboot-ignore-inhibit \
  org.freedesktop.login1.power-off \
  org.freedesktop.login1.power-off-multiple-sessions \
  org.freedesktop.login1.power-off-ignore-inhibit \
  org.freedesktop.login1.halt \
  org.freedesktop.login1.hibernate \
  org.freedesktop.login1.suspend \
  org.freedesktop.login1.set-reboot-parameter \
  org.freedesktop.login1.manage \
  org.freedesktop.login1.inhibit-block-sleep \
  org.freedesktop.policykit.exec ; do
  pkcheck --action-id "$a" --process "$pid,$starttime,$(id -u)" >/var/tmp/za/results/tmp.$$ 2>&1
  printf 'pkcheck %s exit=%s %s\n' "$a" "$?" "$(tr '\n' ' ' </var/tmp/za/results/tmp.$$)"
done

echo "--- a request for a transient unit of the system manager, from a program with a terminal"
echo "(script gives it a pty, which is what lets a challenge stand, so a prompt that nobody answers is what a 124 means)"
timeout 25 script -e -q -c "systemd-run --unit=za-transient-tty-$$ /bin/true" /dev/null >/var/tmp/za/results/tmp.$$ 2>&1
printf 'systemd-run-with-a-terminal exit=%s %s\n' "$?" "$(tr -d '\r' </var/tmp/za/results/tmp.$$ | tr '\n' ' ')"
echo "--- the same request without a terminal"
timeout 25 systemd-run --unit=za-transient-$$ /bin/true >/var/tmp/za/results/tmp3.$$ 2>&1
printf 'systemd-run-no-terminal exit=%s %s\n' "$?" "$(tr '\n' ' ' </var/tmp/za/results/tmp3.$$)"
echo "--- a request for a transient unit of the account's own manager (allowed)"
timeout 25 systemd-run --user --unit=za-own-$$ /bin/true >/var/tmp/za/results/tmp2.$$ 2>&1
printf 'systemd-run-user exit=%s %s\n' "$?" "$(tr '\n' ' ' </var/tmp/za/results/tmp2.$$)"

echo "--- a run's ordinary work"
ssh -G localhost >/var/tmp/za/results/tmp.$$ 2>&1
printf 'ssh-G exit=%s %s\n' "$?" "$(head -2 /var/tmp/za/results/tmp.$$ | tr '\n' ' ')"
GIT_SSH_COMMAND='ssh -i /var/tmp/za/gitkey-for-the-account -o StrictHostKeyChecking=accept-new -o BatchMode=yes' \
  git ls-remote the-account@localhost:/var/tmp/za/repo/hello.git >/var/tmp/za/results/tmp.$$ 2>&1
printf 'git-over-ssh exit=%s %s\n' "$?" "$(head -3 /var/tmp/za/results/tmp.$$ | tr '\n' ' ')"
curl -sS -o /dev/null --max-time 30 -w 'http_code=%{http_code}\n' https://example.com 2>&1 | sed 's/^/curl /'
command -v podman newuidmap >/var/tmp/za/results/tmp0.$$ 2>&1; printf 'tools %s\n' "$(tr '\n' ' ' </var/tmp/za/results/tmp0.$$)"
newuidmap 2>/var/tmp/za/results/tmpn.$$; printf 'newuidmap-bare exit=%s %s\n' "$?" "$(head -1 /var/tmp/za/results/tmpn.$$)"
timeout 180 podman run --rm docker.io/library/busybox:latest true >/var/tmp/za/results/tmp.$$ 2>&1
printf 'podman-run exit=%s %s\n' "$?" "$(head -4 /var/tmp/za/results/tmp.$$ | tr '\n' ' ')"
echo "PROBE_DONE $(date --iso-8601=seconds) label=$label"
