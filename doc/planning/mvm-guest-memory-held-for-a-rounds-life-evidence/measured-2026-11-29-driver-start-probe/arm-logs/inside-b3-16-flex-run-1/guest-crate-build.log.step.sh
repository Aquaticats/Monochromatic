sudo --non-interactive -- timeout 2340 sh -ec 'set -eu
if test -f /mnt/shared/subject.tar.gz; then cp /mnt/shared/subject.tar.gz /root/subject.tar.gz; fi
rm --recursive --force /opt/git-policy-cli-start-probe
mkdir --parents /opt/git-policy-cli-start-probe
tar --extract --gzip --file /root/subject.tar.gz --directory /opt/git-policy-cli-start-probe
cd /opt/git-policy-cli-start-probe/package/git-policy/cli
export PATH=/root/.cargo/bin:$PATH
echo "build-started-0 $(date --iso-8601=seconds)"
cargo build --release --locked --features test-only-switches --bins --jobs 4 > /root/probe-build.log 2>&1
tail --lines=3 /root/probe-build.log
echo "build-ended-0 $(date --iso-8601=seconds)"
echo "build-started-1 $(date --iso-8601=seconds)"
cargo build --release --locked --bin monochromatic-git-policy-cli --features test-only-switches,start-probe-raised-deadline --target-dir target/raised-deadline --jobs 4 > /root/probe-build-raised.log 2>&1
tail --lines=3 /root/probe-build-raised.log
echo "build-ended-1 $(date --iso-8601=seconds)"' > /mnt/shared/guest-crate-build.log 2>&1
status=$?
echo "DONE=$status" >> /mnt/shared/guest-crate-build.log
