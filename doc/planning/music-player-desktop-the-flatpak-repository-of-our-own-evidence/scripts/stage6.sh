#!/bin/bash
set -euxo pipefail
run_pub() {
  sudo --non-interactive --user=publisher --set-home -- env HOME=/home/publisher XDG_RUNTIME_DIR=/home/publisher/runtime "$@"
}
run_con() {
  sudo --non-interactive --user=consumer --set-home -- env HOME=/home/consumer XDG_RUNTIME_DIR=/home/consumer/runtime XDG_DATA_HOME=/home/consumer/.local/share XDG_CACHE_HOME=/home/consumer/.cache XDG_CONFIG_HOME=/home/consumer/.config "$@"
}
slice_after() {
  file_out="$1"
  before="$2"
  start="$((before + 1))"
  sed -n "${start},\$p" /var/log/nginx/flatpak.access.log > "/root/report/$file_out" || true
}
FPR_A=$(run_pub cat /home/publisher/fpr-a)
FPR_B=$(run_pub cat /home/publisher/fpr-b)
publish_repo() {
  rsync -a --delete --exclude=/uncompressed-objects-cache --exclude=/.lock /srv/publish/repo/ /srv/www/repo/
  chmod -R a+rX /srv/www
  cp -a /srv/publish/repo/summary.idx /srv/www/repo/summary.idx.tmp
  mv /srv/www/repo/summary.idx.tmp /srv/www/repo/summary.idx
  chmod -R a+rX /srv/www
}

# Version 3: signed by both keys, key set A and B listed in summary.
rm -rf /home/publisher/v3
run_pub ostree --repo=/srv/publish/repo checkout --user-mode app/dev.monochromatic.musicplayer/x86_64/stable /home/publisher/v3
run_pub python3 -c "from pathlib import Path; p=Path('/home/publisher/v3/files/bin/music-player'); b=p.read_bytes(); p.write_bytes(b.replace(b'0.1.22', b'0.1.23'))"
run_pub bash -c "mkdir -p /home/publisher/v3/files/share/doc && printf 'version 3\n' > /home/publisher/v3/files/share/doc/version-3.txt"
run_pub flatpak build-export --arch=x86_64 --subject='Test version 3, both keys (0.1.23)' --gpg-sign="$FPR_A" --gpg-sign="$FPR_B" --gpg-homedir=/home/publisher/.gnupg /srv/publish/repo /home/publisher/v3 stable
run_pub flatpak build-update-repo --gpg-sign="$FPR_A" --gpg-sign="$FPR_B" --gpg-homedir=/home/publisher/.gnupg --gpg-import=/home/publisher/pubkey-a.gpg --gpg-import=/home/publisher/pubkey-b.gpg --generate-static-deltas --title='Music Player test repository' --comment='Throwaway test repository' --description='Throwaway test repository for the music player' --homepage='https://aquati.cat' --default-branch=stable /srv/publish/repo
publish_repo
before=$(wc -l < /var/log/nginx/flatpak.access.log)
set +e
run_con flatpak update --user --noninteractive > /root/report/update-v3-overlap.out 2>&1
UPDATE_V3=$?
set -e
echo "update_v3_status=$UPDATE_V3" > /root/report/update-v3-overlap.status
slice_after update-v3-overlap.log "$before"
run_con flatpak run --user dev.monochromatic.musicplayer --version > /root/report/run-v3-version.out 2>&1 || true
run_con flatpak run --user --command=cat dev.monochromatic.musicplayer /app/share/doc/version-3.txt > /root/report/run-v3-marker.out 2>&1 || true
run_con ostree --repo=/home/consumer/.local/share/flatpak/repo remote gpg-list-keys music-player > /root/report/consumer-keys-after-v3.out 2>&1 || true
run_con cat /home/consumer/.local/share/flatpak/repo/config > /root/report/consumer-repo-config-after-v3.out 2>&1 || true

# Update flatpakrepo to key A only? No: new users get both during overlap.
BASE64_AB=$(cat /home/publisher/pubkey-a.gpg /home/publisher/pubkey-b.gpg | base64 --wrap=0)
printf '%s\n' \
  '[Flatpak Repo]' \
  'Title=Music Player test repository' \
  'Url=http://127.0.0.1:8080/repo/' \
  'Homepage=https://aquati.cat' \
  'Comment=Throwaway test repository' \
  'Description=Throwaway test repository for the music player' \
  'DefaultBranch=stable' \
  "GPGKey=$BASE64_AB" \
  > /srv/www/music-player-overlap.flatpakrepo
chmod 644 /srv/www/music-player-overlap.flatpakrepo

# Version 4: signed by B only, key set B only.
rm -rf /home/publisher/v4
run_pub ostree --repo=/srv/publish/repo checkout --user-mode app/dev.monochromatic.musicplayer/x86_64/stable /home/publisher/v4
run_pub python3 -c "from pathlib import Path; p=Path('/home/publisher/v4/files/bin/music-player'); b=p.read_bytes(); p.write_bytes(b.replace(b'0.1.23', b'0.1.24'))"
run_pub bash -c "mkdir -p /home/publisher/v4/files/share/doc && printf 'version 4\n' > /home/publisher/v4/files/share/doc/version-4.txt"
run_pub flatpak build-export --arch=x86_64 --subject='Test version 4, key B only (0.1.24)' --gpg-sign="$FPR_B" --gpg-homedir=/home/publisher/.gnupg /srv/publish/repo /home/publisher/v4 stable
run_pub flatpak build-update-repo --gpg-sign="$FPR_B" --gpg-homedir=/home/publisher/.gnupg --gpg-import=/home/publisher/pubkey-b.gpg --generate-static-deltas --title='Music Player test repository' --comment='Throwaway test repository' --description='Throwaway test repository for the music player' --homepage='https://aquati.cat' --default-branch=stable /srv/publish/repo
publish_repo
before=$(wc -l < /var/log/nginx/flatpak.access.log)
set +e
run_con flatpak update --user --noninteractive > /root/report/update-v4-b-only.out 2>&1
UPDATE_V4=$?
set -e
echo "update_v4_status=$UPDATE_V4" > /root/report/update-v4-b-only.status
slice_after update-v4-b-only.log "$before"
run_con flatpak run --user dev.monochromatic.musicplayer --version > /root/report/run-v4-version.out 2>&1 || true
run_con flatpak run --user --command=cat dev.monochromatic.musicplayer /app/share/doc/version-4.txt > /root/report/run-v4-marker.out 2>&1 || true
BASE64_B=$(base64 --wrap=0 /home/publisher/pubkey-b.gpg)
printf '%s\n' \
  '[Flatpak Repo]' \
  'Title=Music Player test repository' \
  'Url=http://127.0.0.1:8080/repo/' \
  'Homepage=https://aquati.cat' \
  'Comment=Throwaway test repository' \
  'Description=Throwaway test repository for the music player' \
  'DefaultBranch=stable' \
  "GPGKey=$BASE64_B" \
  > /srv/www/music-player.flatpakrepo
chmod 644 /srv/www/music-player.flatpakrepo

# A missing repository: temporarily move the served tree away, ask an installed user to update, restore.
mv /srv/www/repo /srv/www/repo.offline
before=$(wc -l < /var/log/nginx/flatpak.access.log)
set +e
run_con flatpak update --user --noninteractive > /root/report/update-repo-missing.out 2>&1
MISSING=$?
set -e
echo "missing_status=$MISSING" > /root/report/update-repo-missing.status
slice_after update-repo-missing.log "$before"
mv /srv/www/repo.offline /srv/www/repo
echo stage6-done v3=$UPDATE_V3 v4=$UPDATE_V4 missing=$MISSING
