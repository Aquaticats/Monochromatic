#!/bin/bash
set -euxo pipefail
run_pub() {
  sudo --non-interactive --user=publisher --set-home -- env HOME=/home/publisher XDG_RUNTIME_DIR=/home/publisher/runtime "$@"
}
run_con() {
  sudo --non-interactive --user=consumer --set-home -- env HOME=/home/consumer XDG_RUNTIME_DIR=/home/consumer/runtime XDG_DATA_HOME=/home/consumer/.local/share XDG_CACHE_HOME=/home/consumer/.cache XDG_CONFIG_HOME=/home/consumer/.config "$@"
}
rotate_log() {
  name="$1"
  if [ -f /var/log/nginx/flatpak.access.log ]; then
    mv /var/log/nginx/flatpak.access.log "/root/report/$name"
  fi
  nginx -s reopen
  sleep 0.5
}
clear_log() { rotate_log "pre-$1.log"; }
save_log() { rotate_log "$1.log"; }
FPR_A=$(run_pub cat /home/publisher/fpr-a)

# Build version 2 from the v1 tree, changing the binary's version string and adding a marker file.
rm -rf /home/publisher/v2
run_pub ostree --repo=/srv/publish/repo checkout --user-mode app/dev.monochromatic.musicplayer/x86_64/stable /home/publisher/v2
run_pub python3 -c "from pathlib import Path; p=Path('/home/publisher/v2/files/bin/music-player'); b=p.read_bytes(); print('VERSION_0_1_21_OCCURRENCES', b.count(b'0.1.21')); p.write_bytes(b.replace(b'0.1.21', b'0.1.22'))"
run_pub bash -c "mkdir -p /home/publisher/v2/files/share/doc && printf 'version 2\n' > /home/publisher/v2/files/share/doc/version-2.txt"
run_pub flatpak build-export --arch=x86_64 --subject='Test version 2 (0.1.22)' --gpg-sign="$FPR_A" --gpg-homedir=/home/publisher/.gnupg /srv/publish/repo /home/publisher/v2 stable
run_pub flatpak build-update-repo --gpg-sign="$FPR_A" --gpg-homedir=/home/publisher/.gnupg --gpg-import=/home/publisher/pubkey-a.gpg --generate-static-deltas --title='Music Player test repository' --comment='Throwaway test repository' --description='Throwaway test repository for the music player' --homepage='https://aquati.cat' --default-branch=stable /srv/publish/repo

find /srv/publish/repo -type f -printf '%P\t%s\n' | LC_ALL=C sort > /root/report/v2-files.txt
du -sb /srv/publish/repo > /root/report/v2-du-bytes.txt
find /srv/publish/repo -type f | wc -l > /root/report/v2-file-count.txt
python3 /root/v2diff.py > /root/report/v2-change-report.txt

# Half-upload A: summary.idx points to a summary blob that is not uploaded yet.
rsync -a --delete /srv/publish/v1-repo/ /srv/www/repo/
cp -a /srv/publish/repo/summary.idx /srv/www/repo/summary.idx
chmod -R a+rX /srv/www
clear_log half-a
set +e
run_con flatpak update --user --noninteractive > /root/report/half-a.out 2>&1
HALF_A=$?
set -e
echo "half_a_status=$HALF_A" > /root/report/half-a.status
save_log half-a

# Half-upload B: summary.idx and the new summary blobs are present, new objects and deltas are missing.
rsync -a --delete /srv/publish/v1-repo/ /srv/www/repo/
cp -a /srv/publish/repo/summary.idx /srv/www/repo/summary.idx
cp -a /srv/publish/repo/summaries/. /srv/www/repo/summaries/
chmod -R a+rX /srv/www
clear_log half-b
set +e
run_con flatpak update --user --noninteractive > /root/report/half-b.out 2>&1
HALF_B=$?
set -e
echo "half_b_status=$HALF_B" > /root/report/half-b.status
save_log half-b

# Safe half state: every immutable file first, old summary.idx still live: update must see nothing to do.
rsync -a --delete /srv/publish/v1-repo/ /srv/www/repo/
rsync -a --exclude=/summary --exclude=/summary.sig --exclude=/summary.idx --exclude=/summary.idx.sig /srv/publish/repo/ /srv/www/repo/
chmod -R a+rX /srv/www
clear_log safe-half
set +e
run_con flatpak update --user --noninteractive > /root/report/safe-half.out 2>&1
SAFE_HALF=$?
set -e
echo "safe_half_status=$SAFE_HALF" > /root/report/safe-half.status
save_log safe-half

# Final atomic switch of summary.idx, then the measured update.
cp -a /srv/publish/repo/summary.idx /srv/www/repo/summary.idx.tmp
mv /srv/www/repo/summary.idx.tmp /srv/www/repo/summary.idx
chmod -R a+rX /srv/www
clear_log update-v2
set +e
run_con flatpak update --user --noninteractive > /root/report/update-v2.out 2>&1
UPDATE_V2=$?
set -e
echo "update_v2_status=$UPDATE_V2" > /root/report/update-v2.status
save_log update-v2
run_con flatpak info --user dev.monochromatic.musicplayer > /root/report/info-v2.out 2>&1 || true
run_con flatpak run --user dev.monochromatic.musicplayer --version > /root/report/run-v2-version.out 2>&1 || true
run_con flatpak run --user --command=cat dev.monochromatic.musicplayer /app/share/doc/version-2.txt > /root/report/run-v2-marker.out 2>&1 || true
# Complete the rest of the repository files (legacy summary pair, refs and config).
rsync -a /srv/publish/repo/ /srv/www/repo/
chmod -R a+rX /srv/www

# Prune test on a copy of the full v2 repository.
rm -rf /srv/publish/prune-test
cp -a /srv/publish/repo /srv/publish/prune-test
find /srv/publish/prune-test -type f -printf '%P\t%s\n' | LC_ALL=C sort > /root/report/prune-before-files.txt
run_pub flatpak build-update-repo --gpg-sign="$FPR_A" --gpg-homedir=/home/publisher/.gnupg --gpg-import=/home/publisher/pubkey-a.gpg --generate-static-deltas --prune --prune-depth=1 --title='Music Player test repository' --comment='Throwaway test repository' --description='Throwaway test repository for the music player' --homepage='https://aquati.cat' --default-branch=stable /srv/publish/prune-test
find /srv/publish/prune-test -type f -printf '%P\t%s\n' | LC_ALL=C sort > /root/report/prune-after-files.txt
du -sb /srv/publish/prune-test > /root/report/prune-after-du-bytes.txt
python3 -c "a={l.split(chr(9))[0]:int(l.split(chr(9))[1]) for l in open('/root/report/prune-before-files.txt')}; b={l.split(chr(9))[0]:int(l.split(chr(9))[1]) for l in open('/root/report/prune-after-files.txt')}; gone=sorted(set(a)-set(b)); new=sorted(set(b)-set(a)); print('prune before',len(a),sum(a.values())); print('prune after',len(b),sum(b.values())); print('prune removed',len(gone),sum(a[k] for k in gone)); print('prune added',len(new),sum(b[k] for k in new)); [print('REMOVED',a[k],k) for k in gone]; [print('ADDED',b[k],k) for k in new]" > /root/report/prune-report.txt

echo stage5-done half_a=$HALF_A half_b=$HALF_B safe_half=$SAFE_HALF update=$UPDATE_V2
