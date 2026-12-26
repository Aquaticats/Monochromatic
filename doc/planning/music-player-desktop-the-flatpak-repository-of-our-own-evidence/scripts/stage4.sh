#!/bin/bash
set -euxo pipefail
run_as() {
  user="$1"
  shift
  sudo --non-interactive --user="$user" --set-home -- env HOME="/home/$user" XDG_RUNTIME_DIR="/home/$user/runtime" XDG_DATA_HOME="/home/$user/.local/share" XDG_CACHE_HOME="/home/$user/.cache" XDG_CONFIG_HOME="/home/$user/.config" "$@"
}
rotate_log() {
  name="$1"
  if [ -f /var/log/nginx/flatpak.access.log ]; then
    mv /var/log/nginx/flatpak.access.log "/root/report/$name"
  fi
  nginx -s reopen
  sleep 0.5
}
for u in other short; do
  mkdir -p "/home/$u/.local/share" "/home/$u/.cache" "/home/$u/.config" "/home/$u/runtime"
  chmod 700 "/home/$u/runtime"
  chown -R "$u:$u" "/home/$u"
done

BASE64_B=$(base64 --wrap=0 /home/publisher/pubkey-b.gpg)
printf '%s\n' \
  '[Flatpak Repo]' \
  'Title=Music Player wrong key test' \
  'Url=http://127.0.0.1:8080/repo/' \
  'Homepage=https://aquati.cat' \
  'DefaultBranch=stable' \
  "GPGKey=$BASE64_B" \
  > /srv/www/wrongkey.flatpakrepo
chmod 644 /srv/www/wrongkey.flatpakrepo

# Wrong key: a remote trusting key B against a repository signed by key A.
run_as other flatpak remote-add --user --if-not-exists flathub https://dl.flathub.org/repo/flathub.flatpakrepo > /root/report/wrongkey-flathub.out 2>&1 || true
run_as other flatpak remote-add --user --if-not-exists wrongrepo http://127.0.0.1:8080/wrongkey.flatpakrepo > /root/report/wrongkey-remote-add.out 2>&1 || true
rotate_log wrongkey.access.log
set +e
run_as other flatpak install --user --noninteractive wrongrepo dev.monochromatic.musicplayer > /root/report/wrongkey-install.out 2>&1
WRONG_STATUS=$?
set -e
echo "wrongkey_status=$WRONG_STATUS" > /root/report/wrongkey.status
rotate_log wrongkey-after.access.log

# File cut short: truncate the from-empty app static delta part while a fresh user installs.
run_as short flatpak remote-add --user --if-not-exists music-player http://127.0.0.1:8080/music-player.flatpakrepo > /root/report/short-remote-add.out 2>&1
mkdir -p /srv/backup
DELTA_PART=$(find /srv/www/repo/deltas/ix -type f -name 0 -print -quit)
cp -a "$DELTA_PART" /srv/backup/v1-delta-ix-0
truncate -s 100 "$DELTA_PART"
rotate_log short-truncated.access.log
set +e
run_as short flatpak install --user --no-deps --noninteractive music-player dev.monochromatic.musicplayer > /root/report/short-truncated-install.out 2>&1
SHORT_STATUS=$?
set -e
echo "short_status=$SHORT_STATUS" > /root/report/short.status
rotate_log short-truncated-after.access.log
cp -a /srv/backup/v1-delta-ix-0 "$DELTA_PART"
run_as short flatpak install --user --no-deps --noninteractive music-player dev.monochromatic.musicplayer > /root/report/short-restored-install.out 2>&1 || true
rotate_log short-restored.access.log
echo stage4-done wrong=$WRONG_STATUS short=$SHORT_STATUS
