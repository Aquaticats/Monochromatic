#!/bin/bash
set -euxo pipefail
run_late() {
  sudo --non-interactive --user=late --set-home -- env HOME=/home/late XDG_RUNTIME_DIR=/home/late/runtime XDG_DATA_HOME=/home/late/.local/share XDG_CACHE_HOME=/home/late/.cache XDG_CONFIG_HOME=/home/late/.config "$@"
}
id late 2>/dev/null || useradd --create-home --shell /bin/bash late
mkdir -p /home/late/.local/share /home/late/.cache /home/late/.config /home/late/runtime
chmod 700 /home/late/runtime
chown -R late:late /home/late
cp /home/publisher/pubkey-a.gpg /home/late/pubkey-a.gpg
cp /home/publisher/pubkey-b.gpg /home/late/pubkey-b.gpg
chown late:late /home/late/pubkey-a.gpg /home/late/pubkey-b.gpg
BASE64_A=$(base64 --wrap=0 /home/publisher/pubkey-a.gpg)
printf '%s\n' \
  '[Flatpak Repo]' \
  'Title=Old key test' \
  'Url=http://127.0.0.1:8080/repo/' \
  'Homepage=https://aquati.cat' \
  'DefaultBranch=stable' \
  "GPGKey=$BASE64_A" \
  > /srv/www/oldkey.flatpakrepo
chmod 644 /srv/www/oldkey.flatpakrepo
run_late flatpak remote-add --user --if-not-exists oldkey http://127.0.0.1:8080/oldkey.flatpakrepo > /root/report/late-remote-add.out 2>&1 || true
before=$(wc -l < /var/log/nginx/flatpak.access.log)
set +e
run_late flatpak remote-ls --user oldkey > /root/report/late-ls-oldkey.out 2>&1
OLDKEY=$?
set -e
echo "oldkey_status=$OLDKEY" > /root/report/late-ls-oldkey.status
start="$((before + 1))"
sed -n "${start},\$p" /var/log/nginx/flatpak.access.log > /root/report/late-ls-oldkey.log || true
run_late flatpak remote-modify --user --gpg-import=/home/late/pubkey-b.gpg oldkey > /root/report/late-import-b.out 2>&1 || true
before=$(wc -l < /var/log/nginx/flatpak.access.log)
set +e
run_late flatpak remote-ls --user oldkey > /root/report/late-ls-after-b.out 2>&1
AFTERB=$?
set -e
echo "afterb_status=$AFTERB" > /root/report/late-ls-after-b.status
start="$((before + 1))"
sed -n "${start},\$p" /var/log/nginx/flatpak.access.log > /root/report/late-ls-after-b.log || true
echo stage8-done oldkey=$OLDKEY afterb=$AFTERB
