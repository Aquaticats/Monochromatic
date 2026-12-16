sudo --non-interactive -- timeout 5340 sh -ec 'set -eu
if test -f /mnt/shared/subject.tar.gz; then cp /mnt/shared/subject.tar.gz /root/subject.tar.gz; fi
rm --recursive --force /opt/git-policy-cli-step19
mkdir --parents /opt/git-policy-cli-step19
tar --extract --gzip --file /root/subject.tar.gz --directory /opt/git-policy-cli-step19
cd /opt/git-policy-cli-step19/package/git-policy/cli
export PATH=/root/.cargo/bin:$PATH
if ! swapon --show | grep --quiet /swapfile; then fallocate --length 6G /swapfile; chmod 600 /swapfile; mkswap /swapfile; swapon /swapfile; fi
CARGO_BUILD_JOBS=1 cargo build --release --locked --bins > /root/step19-release-build.log 2>&1
tail --lines=3 /root/step19-release-build.log
CARGO_BUILD_JOBS=1 cargo test --release --locked --lib --features test-only-switches --no-run > /root/step19-test-build.log 2>&1
tail --lines=3 /root/step19-test-build.log
test -x /opt/git-policy-cli-step19/package/git-policy/cli/target/release/monochromatic-git-policy-cli' > /mnt/shared/guest-step19-build.log 2>&1
status=$?
echo "DONE=$status" >> /mnt/shared/guest-step19-build.log
