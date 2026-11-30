#!/bin/bash
# Runs as root in the rented guest. Installs what the rehearsal needs, makes the
# second account, and records the versions it found. Writes only under /var/tmp/za
# and the guest's own /etc.
set -u
export DEBIAN_FRONTEND=noninteractive
mkdir -p /var/tmp/za/results
chmod 777 /var/tmp/za/results
log=/var/tmp/za/results/setup.log
{
  echo "SETUP_START $(date --iso-8601=seconds)"
  echo "os: $(. /etc/os-release; echo "$PRETTY_NAME")"
  apt-get update -qq 2>&1 | tail -3
  apt-get install -y -qq polkitd pkexec dbus uidmap podman git openssh-client openssh-server curl jq varlinkctl 2>&1 | tail -8
  echo "polkitd: $(dpkg-query -W -f='${Version}' polkitd 2>/dev/null)"
  echo "systemd: $(systemctl --version | head -1)"
  echo "pkcheck: $(command -v pkcheck)"
  echo "pkttyagent: $(command -v pkttyagent)"
  echo "varlinkctl: $(command -v varlinkctl)"
  echo "ps: $(ps --version 2>/dev/null | head -1)"
  id the-second-account >/dev/null 2>&1 || useradd --create-home --shell /bin/bash the-second-account
  echo "the-second-account uid: $(id -u the-second-account)"
  loginctl enable-linger the-account
  systemctl start user@$(id -u the-account).service 2>/dev/null || true
  sleep 2
  echo "user manager socket: $(ls -l /run/user/$(id -u the-account)/bus 2>&1)"
  mkdir -p /var/tmp/za/repo && cd /var/tmp/za/repo || exit 1
  git init -q --bare /var/tmp/za/repo/hello.git
  git init -q /var/tmp/za/repo/work
  cd /var/tmp/za/repo/work || exit 1
  git config user.email za@example.invalid
  git config user.name za-rehearsal
  echo hello > README.md
  git add README.md
  git commit -qm first
  git push -q /var/tmp/za/repo/hello.git HEAD:refs/heads/main
  # A keypair made inside the guest, for Git over SSH to the guest's own sshd.
  # The account's authorized_keys file is never truncated: the keys mvm reaches
  # the machine with stay in it.
  if [ ! -f /var/tmp/za/gitkey ]; then
    ssh-keygen -q -t ed25519 -N '' -f /var/tmp/za/gitkey
  fi
  mkdir -p /home/the-account/.ssh
  touch /home/the-account/.ssh/authorized_keys
  grep -qxF "$(cat /var/tmp/za/gitkey.pub)" /home/the-account/.ssh/authorized_keys \
    || cat /var/tmp/za/gitkey.pub >> /home/the-account/.ssh/authorized_keys
  chown -R the-account:the-account /home/the-account/.ssh
  chmod 700 /home/the-account/.ssh
  chmod 600 /home/the-account/.ssh/authorized_keys
  cp /var/tmp/za/gitkey /var/tmp/za/gitkey-for-the-account
  chown the-account:the-account /var/tmp/za/gitkey-for-the-account
  chmod 600 /var/tmp/za/gitkey-for-the-account
  systemctl enable --now ssh 2>/dev/null || systemctl enable --now sshd 2>/dev/null || true
  echo "polkit rules dir: $(ls -ld /etc/polkit-1/rules.d 2>&1)"
  echo "polkit actions dir: $(ls -ld /usr/share/polkit-1/actions 2>&1)"
  echo "existing rules: $(ls /etc/polkit-1/rules.d /usr/share/polkit-1/rules.d 2>&1 | tr '\n' ' ')"
  echo "apparmor: $(cat /sys/module/apparmor/parameters/enabled 2>&1)"
  echo "aa profiles: $(grep -c . /sys/kernel/security/apparmor/profiles 2>&1)"
  ls -l /sys/kernel/security/apparmor/profiles 2>&1 | head -2
  echo "seat: $(ls /sys/class/tty/tty0/device 2>&1 | head -1)"
  loginctl list-seats 2>&1 | head -3
  echo "SETUP_DONE $(date --iso-8601=seconds)"
} >"$log" 2>&1
echo "SETUP_EXIT $?" >>"$log"
