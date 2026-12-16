#!/bin/sh
# What the account's own manager does to a commit service and to a unit's work when the account's
# last login session ends, with lingering off and with it on.
#
# The clock file is the measurement: one line per second while the standing-in unit runs, so its
# last line is the second the work stopped. Every journal read keeps its own timestamps.
#
# Usage: sh ud-service-under-a-session-3.sh begin|read <moment-of-begin> <binary>
set -u
PHASE="$1"
MOMENT="$2"
BINARY="$3"
CLOCK=/home/ubuntu/ud-clock3.sh
CLOCK_TEXT=/home/ubuntu/ud-clock3.txt
REPO=/home/ubuntu/ud-service-scene-3/repo
BIN_FOLDER=/home/ubuntu/ud-bin-3
GIT=/home/ubuntu/ud-bin-3/git

say() {
  echo "==== $*"
}

case "$PHASE" in
begin)
  say "date"
  date --iso-8601=seconds
  say "linger, state and the sessions of this account"
  loginctl show-user ubuntu --property=Linger,State,Display 2>&1
  loginctl list-sessions --no-legend 2>&1
  ls -A /var/lib/systemd/linger 2>&1 || true
  say "the scene, and one commit through the built wrapper"
  mkdir --parents "$BIN_FOLDER"
  mkdir --parents "$REPO"
  if [ ! -d "$REPO/.git" ]; then
    git init --quiet "$REPO"
    echo "the scene's one file" > "$REPO/a.txt"
    git -C "$REPO" add a.txt
    git -C "$REPO" -c user.name=ud -c user.email=ud@example.invalid commit --quiet --message "the base"
  fi
  ln --symbolic --force "$BINARY" "$GIT"
  env PATH="/home/ubuntu/ud-bin-3:/usr/local/bin:/usr/bin:/bin" \
      git -C "$REPO" -c user.name=ud -c user.email=ud@example.invalid commit --quiet \
      --allow-empty --message "through the wrapper" 2>&1
  say "the units the manager now holds, and the service's own record"
  systemctl --user list-units --all --no-legend 'monochromatic*' 2>&1
  systemctl --user show 'monochromatic-git-policy-cli@*.service' \
    --property=Id --property=MainPID --property=ControlGroup --property=ActiveState 2>&1
  say "the tasks of this account, with the session and group the kernel gave each"
  ps --format pid=,ppid=,sid=,pgid=,tty=,args= -u ubuntu 2>&1 | head -20
  say "a unit of this account that stands in for a removal under way: a clock every second"
  printf '#!/bin/sh\nwhile :; do date --iso-8601=seconds >> %s; sleep 1; done\n' "$CLOCK_TEXT" > "$CLOCK"
  chmod 755 "$CLOCK"
  rm --force /home/ubuntu/ud-clock3.txt
  systemd-run --user --unit=ud-removal-under-way-3 --property=Type=exec /bin/sh "$CLOCK" 2>&1
  sleep 4
  systemctl --user show ud-removal-under-way-3 --property=Id --property=MainPID --property=ControlGroup --property=ActiveState 2>&1
  wc --lines "$CLOCK_TEXT" 2>&1
  tail --lines 1 "$CLOCK_TEXT" 2>&1
  say "the begin phase ends, and this session with it, at"
  date --iso-8601=seconds
  ;;
read)
  say "date"
  date --iso-8601=seconds
  say "linger, state and the sessions of this account now"
  loginctl show-user ubuntu --property=Linger,State 2>&1
  loginctl list-sessions --no-legend 2>&1
  ls -A /var/lib/systemd/linger 2>&1 || true
  say "the manager's own unit as the system manager reports it"
  systemctl show user@1000.service --property=ActiveState --property=SubState --property=MainPID --property=ControlGroup 2>&1
  say "the units of this account's manager now"
  systemctl --user list-units --all --no-legend 'monochromatic*' 2>&1
  systemctl --user is-active ud-removal-under-way-3 2>&1
  say "the clock: its count, its every line, and its last three"
  wc --lines "$CLOCK_TEXT" 2>&1
  cat "$CLOCK_TEXT" 2>&1
  tail --lines 3 "$CLOCK_TEXT" 2>&1
  say "the journal of this account's manager since the begin phase, with timestamps"
  journalctl --no-hostname --output=short-iso --since "$MOMENT" --lines 150 -u user@1000.service 2>&1
  say "the journal of the session itself since the begin phase, with timestamps"
  journalctl --no-hostname --output=short-iso --since "$MOMENT" --lines 60 -u systemd-logind.service 2>&1
  journalctl --no-hostname --output=short-iso --since "$MOMENT" --lines 40 -t sshd 2>&1
  ;;
esac
