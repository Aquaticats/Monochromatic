#!/bin/bash
set -euxo pipefail
run_short() {
  sudo --non-interactive --user=short --set-home -- env HOME=/home/short XDG_RUNTIME_DIR=/home/short/runtime XDG_DATA_HOME=/home/short/.local/share XDG_CACHE_HOME=/home/short/.cache XDG_CONFIG_HOME=/home/short/.config "$@"
}
cp /home/publisher/pubkey-b.gpg /home/short/pubkey-b.gpg
chown short:short /home/short/pubkey-b.gpg
before=$(wc -l < /var/log/nginx/flatpak.access.log)
set +e
run_short flatpak update --user --noninteractive > /root/report/short-missed-overlap-update.out 2>&1
MISSED=$?
set -e
echo "missed_status=$MISSED" > /root/report/short-missed-overlap.status
start="$((before + 1))"
sed -n "${start},\$p" /var/log/nginx/flatpak.access.log > /root/report/short-missed-overlap.log || true
run_short flatpak remote-modify --user --gpg-import=/home/short/pubkey-b.gpg music-player > /root/report/short-import-b.out 2>&1 || true
before=$(wc -l < /var/log/nginx/flatpak.access.log)
set +e
run_short flatpak update --user --noninteractive > /root/report/short-after-import-b-update.out 2>&1
AFTER=$?
set -e
echo "after_status=$AFTER" > /root/report/short-after-import-b.status
start="$((before + 1))"
sed -n "${start},\$p" /var/log/nginx/flatpak.access.log > /root/report/short-after-import-b.log || true
run_short flatpak run --user dev.monochromatic.musicplayer --version > /root/report/short-after-version.out 2>&1 || true
echo stage7-done missed=$MISSED after=$AFTER
