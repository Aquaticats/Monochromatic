sudo --non-interactive -- timeout 5340 sh -ec '#!/bin/sh
# The driver'\''s own build words (e2e/step-19-guest-arms/build.ts, buildInGuest), with only the job
# count taken from the first word, so a size that holds more jobs can be measured on the same words.
set -eu
jobs=${1:-1}
if test -f /mnt/shared/subject.tar.gz; then cp /mnt/shared/subject.tar.gz /root/subject.tar.gz; fi
rm --recursive --force /opt/git-policy-cli-step19
mkdir --parents /opt/git-policy-cli-step19
tar --extract --gzip --file /root/subject.tar.gz --directory /opt/git-policy-cli-step19
cd /opt/git-policy-cli-step19/package/git-policy/cli
export PATH=/root/.cargo/bin:$PATH
if ! swapon --show | grep --quiet /swapfile; then fallocate --length 6G /swapfile; chmod 600 /swapfile; mkswap /swapfile; swapon /swapfile; fi
echo "STEP19-BUILD jobs=${jobs} release-start=$(date --iso-8601=seconds)"
CARGO_BUILD_JOBS="$jobs" cargo build --release --locked --bins > /root/step19-release-build.log 2>&1
tail --lines=3 /root/step19-release-build.log
echo "STEP19-BUILD release-end=$(date --iso-8601=seconds)"
echo "STEP19-BUILD test-start=$(date --iso-8601=seconds)"
CARGO_BUILD_JOBS="$jobs" cargo test --release --locked --lib --features test-only-switches --no-run > /root/step19-test-build.log 2>&1
tail --lines=3 /root/step19-test-build.log
echo "STEP19-BUILD test-end=$(date --iso-8601=seconds)"
test -x /opt/git-policy-cli-step19/package/git-policy/cli/target/release/monochromatic-git-policy-cli

exit 0
' > /mnt/shared/guest-step19-build.log 2>&1
status=$?
echo "DONE=$status" >> /mnt/shared/guest-step19-build.log
