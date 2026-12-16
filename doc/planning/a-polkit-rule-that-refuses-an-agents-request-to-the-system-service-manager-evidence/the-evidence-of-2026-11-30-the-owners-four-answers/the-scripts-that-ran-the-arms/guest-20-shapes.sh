#!/bin/bash
# Starts one process in each requester shape, asks pkcheck about each, and ends them.
# Runs as root; every request names a process rather than being typed by the root
# shell, and pkcheck is asked without --allow-user-interaction, so no dialog can stand.
# usage: guest-20-shapes.sh <arm label>
set -u
arm=${1:?the arm label}
which=${2:-all}
R=/var/tmp/zp/results
hr() { runuser -u ubuntu -- env XDG_RUNTIME_DIR=/run/user/1000 "$@"; }
out=$R/shapes-$arm.log
exec > >(tee "$out") 2>&1

pid_of_unit() { hr systemctl --user show --property=MainPID --value "$1"; }

echo "===== ARM $arm at $(date --iso-8601=seconds)"
echo "root cgroup: $(awk -F: '$1 == "0" {print $3}' /proc/self/cgroup)"

# 1. a unit shaped like a Pi run's: the account's own user manager, named pi-, in app.slice.
u1=pi-zp-probe-$$
hr systemd-run --user --unit="$u1" --slice=app.slice --collect --quiet -- sleep 300
p1=$(pid_of_unit "$u1")

# 2. a unit under agent.slice, as RXS of AGENTS.md sends every non-trivial command.
u2=zp-agentslice-$$
hr systemd-run --user --unit="$u2" --slice=agent-work.slice --collect --quiet -- sleep 300
p2=$(pid_of_unit "$u2")

# 3. a process in a group shaped like Claude Code's shared command group: the census of
# 2026-11-30 read that group's path as app.slice/claude-code-bash with no unit suffix,
# so the group is made directly and a process of the account is moved into it.
g=/sys/fs/cgroup/user.slice/user-1000.slice/user@1000.service/app.slice/claude-code-bash
mkdir -p "$g"
chown ubuntu:ubuntu "$g"
setpriv --reuid=1000 --regid=1000 --init-groups -- sleep 300 &
p3=$!
printf '%s\n' "$p3" >"$g/cgroup.procs"

# 4. the console session's own process: the login shell of the tty1 session.
s=$(loginctl list-sessions --no-legend | awk '$3 == "ubuntu" && $4 == "seat0" {print $1; exit}')
p4=$(awk 'NR == 1 {print $1}' "/sys/fs/cgroup/user.slice/user-1000.slice/session-$s.scope/cgroup.procs")

for one in "$p1" "$p2" "$p3" "$p4"; do
  if [ -z "$one" ] || [ ! -r "/proc/$one/cgroup" ]; then echo "SHAPE-MISSING pid=$one"; fi
done

bash /var/tmp/zp/ask-ids.sh "$arm/pi-unit" "$p1" 1000 "$which"
bash /var/tmp/zp/ask-ids.sh "$arm/agent-slice" "$p2" 1000 "$which"
bash /var/tmp/zp/ask-ids.sh "$arm/claude-code-bash" "$p3" 1000 "$which"
bash /var/tmp/zp/ask-ids.sh "$arm/console-session" "$p4" 1000 "$which"

hr systemctl --user stop "$u1" "$u2" >/dev/null 2>&1
kill "$p3" 2>/dev/null
echo "===== ARM $arm done at $(date --iso-8601=seconds)"
