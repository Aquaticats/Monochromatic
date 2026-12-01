test "$(hostname)" = mvm-yq-b16-r2-1205 || { echo "DONE=1" >> /mnt/shared/step-21-build.log; exit 1; }
sudo --non-interactive -- timeout 10740 sh -ec 'set -eu
test -f /mnt/shared/subject.tar.gz
tries=0; until grep --quiet '\''f48399c3c1c0aa808f2f5b1bc0f02f46d8b943b5d4218257ceaa0c144704587b'\'' /mnt/shared/step-21-archive.sha256 2>/dev/null; do tries=$((tries+1)); test "$tries" -lt 600 || { echo '\''the pushed archive never reached the guest'\''; exit 3; }; sleep 1; done
cp /mnt/shared/subject.tar.gz /root/subject.tar.gz
printf '\''%s  %s
'\'' '\''f48399c3c1c0aa808f2f5b1bc0f02f46d8b943b5d4218257ceaa0c144704587b'\'' /root/subject.tar.gz | sha256sum --check --strict -
mkdir --parents /opt/step21-arms
tar --extract --gzip --file /root/subject.tar.gz --directory /opt/step21-arms
cd /opt/step21-arms/package/git-policy/cli
export PATH=/root/.cargo/bin:$PATH
df --human-readable / /mnt/shared
free
if ! swapon --show | grep --quiet /swapfile; then fallocate --length 6G /swapfile; chmod 600 /swapfile; mkswap /swapfile; swapon /swapfile; fi
free
echo "build-started $(date --iso-8601=seconds)"
CARGO_BUILD_JOBS=1 cargo build --release --tests --locked > /root/step21-build.log 2>&1
echo "build-ended $(date --iso-8601=seconds)"
tail --lines=3 /root/step21-build.log' > /mnt/shared/step-21-build.log 2>&1
status=$?
echo "DONE=$status" >> /mnt/shared/step-21-build.log
