test "$(hostname)" = mvm-yq-ins-r2-1400 || { echo "DONE=1" >> /mnt/shared/step-21-build.log; exit 1; }
sudo --non-interactive -- timeout 10740 sh -ec 'set -eu
test -f /mnt/shared/subject.tar.gz
tries=0; until grep --quiet '\''30fda7325a254cb07a7e6f405be106c1eeaa8597ef36cb1f8626160ff987d110'\'' /mnt/shared/step-21-archive.sha256 2>/dev/null; do tries=$((tries+1)); test "$tries" -lt 600 || { echo '\''the pushed archive never reached the guest'\''; exit 3; }; sleep 1; done
cp /mnt/shared/subject.tar.gz /root/subject.tar.gz
printf '\''%s  %s
'\'' '\''30fda7325a254cb07a7e6f405be106c1eeaa8597ef36cb1f8626160ff987d110'\'' /root/subject.tar.gz | sha256sum --check --strict -
mkdir --parents /opt/step21-arms
tar --extract --gzip --file /root/subject.tar.gz --directory /opt/step21-arms
cd /opt/step21-arms/package/git-policy/cli
export PATH=/root/.cargo/bin:$PATH
df --human-readable / /mnt/shared
free
if ! swapon --show | grep --quiet /swapfile; then fallocate --length 6G /swapfile; chmod 600 /swapfile; mkswap /swapfile; swapon /swapfile; fi
free
CARGO_BUILD_JOBS=1 cargo build --release --tests --locked > /root/step21-build.log 2>&1
tail --lines=3 /root/step21-build.log' > /mnt/shared/step-21-build.log 2>&1
status=$?
echo "DONE=$status" >> /mnt/shared/step-21-build.log
