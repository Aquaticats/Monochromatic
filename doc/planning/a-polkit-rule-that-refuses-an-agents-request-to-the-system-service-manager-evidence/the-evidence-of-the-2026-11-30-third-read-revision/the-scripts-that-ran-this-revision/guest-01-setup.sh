#!/bin/bash
# Runs as root in the rented guest. Installs what the rehearsal needs, makes the
# second account, and records the versions it found. Writes only under /var/tmp/zp
# and the guest's own /etc.
set -u
export DEBIAN_FRONTEND=noninteractive
mkdir -p /var/tmp/zp/results
chmod 777 /var/tmp/zp/results
log=/var/tmp/zp/results/setup.log
{
  echo "SETUP_START $(date --iso-8601=seconds)"
  echo "os: $(. /etc/os-release; echo "$PRETTY_NAME")"
  apt-get update -qq 2>&1 | tail -3
  apt-get install -y -qq polkitd pkexec dbus uidmap openssh-server jq 2>&1 | tail -6
  echo "polkitd: $(dpkg-query -W -f='${Version}' polkitd 2>/dev/null)"
  echo "systemd: $(systemctl --version | head -1)"
  echo "kernel: $(uname -r)"
  echo "pkcheck: $(command -v pkcheck)"
  echo "pkttyagent: $(command -v pkttyagent)"
  echo "varlinkctl: $(command -v varlinkctl)"
  echo "ps: $(ps --version 2>/dev/null | head -1)"
  echo "apparmor-enabled: $(cat /sys/module/apparmor/parameters/enabled 2>&1)"
  echo "auditd: $(systemctl is-active auditd 2>&1)"
  id za-second >/dev/null 2>&1 || useradd --create-home --shell /bin/bash za-second
  echo "za-second uid: $(id -u za-second)"
  loginctl enable-linger ubuntu
  systemctl start user@$(id -u ubuntu).service 2>/dev/null || true
  sleep 2
  echo "user manager socket: $(ls -l /run/user/$(id -u ubuntu)/bus 2>&1)"
  echo "polkit rules dir: $(ls -ld /etc/polkit-1/rules.d 2>&1)"
  echo "existing rules: $(ls /etc/polkit-1/rules.d /usr/share/polkit-1/rules.d 2>&1 | tr '\n' ' ')"
  echo "pkaction version: $(pkaction --version 2>&1 | head -1)"
  echo "action ids: $(grep --count --no-filename '<action id=' /usr/share/polkit-1/actions/*.policy | paste --serial --delimiters=+ | bc 2>/dev/null)"
  echo "SETUP_DONE $(date --iso-8601=seconds)"
} >"$log" 2>&1
echo "SETUP_EXIT $?" >>"$log"
