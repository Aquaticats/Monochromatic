#!/bin/bash
# Runs as root in the rented guest: installs what the rehearsal needs, makes the
# console session on tty1, and records the versions it found. Writes under
# /var/tmp/zp and the guest's own /etc only.
set -u
export DEBIAN_FRONTEND=noninteractive
mkdir -p /var/tmp/zp/results
chmod 777 /var/tmp/zp/results
mkdir -p /run/zp-helper
chmod 777 /run/zp-helper
log=/var/tmp/zp/results/setup.log
{
  echo "SETUP_START $(date --iso-8601=seconds)"
  echo "os: $(. /etc/os-release; echo "$PRETTY_NAME")"
  apt-get update -qq 2>&1 | tail -2
  apt-get install -y -qq polkitd pkexec dbus apparmor apparmor-utils apparmor-profiles jq 2>&1 | tail -4
  echo "polkitd: $(dpkg-query -W -f='${Version}' polkitd 2>/dev/null)"
  echo "polkit-version: $(pkaction --version 2>&1 | head -1)"
  echo "systemd: $(systemctl --version | head -1)"
  echo "kernel: $(uname -r)"
  echo "apparmor-enabled: $(cat /sys/module/apparmor/parameters/enabled 2>&1)"
  echo "polkitd-binary: $(systemctl cat polkit.service | sed -n 's/^ExecStart=//p' | awk '{print $1}')"
  echo "policy-files: $(find /usr/share/polkit-1/actions -name '*.policy' | wc -l)"
  echo "action-ids: $(grep --count --no-filename '<action id=' /usr/share/polkit-1/actions/*.policy | paste --serial --delimiters=+ | bc)"
  echo "rules-dirs: $(ls -d /etc/polkit-1/rules.d /usr/share/polkit-1/rules.d 2>&1 | tr '\n' ' ')"
  echo "rules-now: $(ls /etc/polkit-1/rules.d /usr/share/polkit-1/rules.d 2>&1 | tr '\n' ' ')"
  echo "local-polkitd: $(ls -l /etc/apparmor.d/local/polkitd 2>&1)"
  echo "sh-path-tunable: $(grep --no-filename '^@{sh_' /etc/apparmor.d/tunables/multiarch.d/path/core 2>&1 | tr '\n' ' ')"
  echo "bash: $(command -v bash) dash: $(command -v dash) sh: $(readlink -f /bin/sh)"

  # A real console session on tty1 for the account, made the way logind.conf(5) and
  # pam_systemd(8) describe: the getty template's own drop-in autologs the account in.
  install -d -m 0755 /etc/systemd/system/getty@tty1.service.d
  cat >/etc/systemd/system/getty@tty1.service.d/autologin.conf <<'DROPIN'
[Service]
ExecStart=
ExecStart=-/sbin/agetty --autologin ubuntu --noclear %I $TERM
DROPIN
  systemctl daemon-reload
  systemctl restart getty@tty1.service
  sleep 6
  echo "sessions: $(loginctl list-sessions --no-legend | tr '\n' '|')"
  s=$(loginctl list-sessions --no-legend | awk '$3 == "ubuntu" && $5 == "seat0" {print $1; exit}')
  echo "console-session: ${s:-none}"
  if [ -n "${s:-}" ]; then
    loginctl show-session "$s" --property=Id --property=User --property=Seat --property=TTY --property=Remote --property=Type --property=Class --property=Active --property=State
    echo "session-scope-procs: $(cat "/sys/fs/cgroup/user.slice/user-1000.slice/session-$s.scope/cgroup.procs" 2>&1 | tr '\n' ' ')"
  fi
  echo "user-dir: $(cat /run/systemd/users/1000 2>&1 | tr '\n' '|')"
  echo "SETUP_DONE $(date --iso-8601=seconds)"
} >"$log" 2>&1
echo "SETUP_EXIT $?" >>"$log"
