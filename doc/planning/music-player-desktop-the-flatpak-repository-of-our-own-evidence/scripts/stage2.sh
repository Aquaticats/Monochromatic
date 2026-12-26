#!/bin/bash
set -euxo pipefail
run_pub() {
  sudo --non-interactive --user=publisher --set-home -- env HOME=/home/publisher XDG_RUNTIME_DIR=/home/publisher/runtime "$@"
}
mkdir -p /home/publisher/runtime
chmod 700 /home/publisher/runtime
chown publisher:publisher /home/publisher/runtime

# Throwaway key A on this machine only, discarded with the machine.
run_pub gpg --batch --pinentry-mode loopback --passphrase '' --quick-generate-key 'Flatpak Test Key A <a@example.invalid>' rsa4096 sign 0
FPR_A=$(run_pub gpg --list-secret-keys --with-colons | awk -F: '/^fpr/{print $10; exit}')
run_pub bash -c "printf '%s\n' '$FPR_A' > /home/publisher/fpr-a"
run_pub gpg --export "$FPR_A" > /home/publisher/pubkey-a.gpg
chown publisher:publisher /home/publisher/pubkey-a.gpg

# Throwaway key B, unused until a later stage.
run_pub gpg --batch --pinentry-mode loopback --passphrase '' --quick-generate-key 'Flatpak Test Key B <b@example.invalid>' rsa4096 sign 0
FPR_B=$(run_pub gpg --list-secret-keys --with-colons | awk -F: '/^fpr/{print $10}' | tail -n 1)
run_pub bash -c "printf '%s\n' '$FPR_B' > /home/publisher/fpr-b"
run_pub gpg --export "$FPR_B" > /home/publisher/pubkey-b.gpg
chown publisher:publisher /home/publisher/pubkey-b.gpg

run_pub mkdir -p /srv/publish/repo
run_pub flatpak build-import-bundle --no-update-summary --gpg-sign="$FPR_A" --gpg-homedir=/home/publisher/.gnupg /srv/publish/repo /home/publisher/dev.monochromatic.musicplayer.flatpak
run_pub flatpak build-update-repo --gpg-sign="$FPR_A" --gpg-homedir=/home/publisher/.gnupg --gpg-import=/home/publisher/pubkey-a.gpg --generate-static-deltas --title='Music Player test repository' --comment='Throwaway test repository' --description='Throwaway test repository for the music player' --homepage='https://aquati.cat' --default-branch=stable /srv/publish/repo

find /srv/publish/repo -type f -printf '%P\t%s\n' | LC_ALL=C sort > /root/report/v1-files.txt
du -sb /srv/publish/repo > /root/report/v1-du-bytes.txt
find /srv/publish/repo -type f | wc -l > /root/report/v1-file-count.txt
rm -rf /srv/publish/v1-repo
cp -a /srv/publish/repo /srv/publish/v1-repo

BASE64_KEY=$(base64 --wrap=0 /home/publisher/pubkey-a.gpg)
printf '%s\n' \
  '[Flatpak Repo]' \
  'Title=Music Player test repository' \
  'Url=http://127.0.0.1:8080/repo/' \
  'Homepage=https://aquati.cat' \
  'Comment=Throwaway test repository' \
  'Description=Throwaway test repository for the music player' \
  'DefaultBranch=stable' \
  "GPGKey=$BASE64_KEY" \
  > /srv/www/music-player.flatpakrepo
printf '%s\n' \
  '[Flatpak Ref]' \
  'Title=Music Player' \
  'Name=dev.monochromatic.musicplayer' \
  'Branch=stable' \
  'Url=http://127.0.0.1:8080/repo/' \
  'SuggestRemoteName=music-player' \
  'Homepage=https://aquati.cat' \
  'IsRuntime=false' \
  'RuntimeRepo=https://dl.flathub.org/repo/flathub.flatpakrepo' \
  "GPGKey=$BASE64_KEY" \
  > /srv/www/music-player.flatpakref
chmod 644 /srv/www/music-player.flatpakrepo /srv/www/music-player.flatpakref

mkdir -p /srv/www/repo
rsync -a --delete /srv/publish/repo/ /srv/www/repo/
chmod -R a+rX /srv/www

printf '%s\n' \
  "log_format flatpak '\$remote_addr [\$time_local] \"\$request\" \$status \$body_bytes_sent range=\"\$http_range\" ua=\"\$http_user_agent\"';" \
  'server {' \
  '  listen 127.0.0.1:8080;' \
  '  root /srv/www;' \
  '  access_log /var/log/nginx/flatpak.access.log flatpak;' \
  '  location / { try_files $uri $uri/ =404; }' \
  '}' \
  > /etc/nginx/conf.d/flatpak-test.conf
nginx -t
nginx
sleep 1
curl --silent --head http://127.0.0.1:8080/music-player.flatpakrepo | head -5
echo stage2-done
