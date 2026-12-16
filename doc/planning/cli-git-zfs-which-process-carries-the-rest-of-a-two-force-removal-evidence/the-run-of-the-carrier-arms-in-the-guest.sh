#!/bin/sh
# Run the carrier measurement arms in this guest and keep the whole log in the shared folder,
# under a name the run's own suffix gives it so no run writes over another's evidence.
set -u
SUFFIX="$1"
LOG="/root/ud-carrier-arm-$SUFFIX.log"
echo "hostname=<the round's guest> /etc/hostname=<the round's guest> /etc/hostname)"
export PATH=/opt/openzfs-2.4.4/sbin:/opt/openzfs-2.4.4/bin:/root/.cargo/bin:$PATH
export CLI_GIT_ZFS_REMOVAL_FORCE_GUEST="$(cat /etc/hostname)"
export CLI_GIT_ZFS_SWEEP_SBIN=/opt/openzfs-2.4.4/sbin
cd /opt/removal-force-guest/package/git-policy/cli || exit 1
echo "== build the executable and the test target"
cargo build --release --locked --features test-only-switches --jobs 1 --test native_binary >> "$LOG" 2>&1
body=$?
echo "build status=$body"
if [ "$body" != "0" ]; then
  cp "$LOG" "/mnt/shared/ud-carrier-arm-$SUFFIX.log"
  tail --lines=80 "$LOG"
  exit 2
fi
echo "== run the carrier arms"
cargo nextest run --release --locked --features test-only-switches --test native_binary \
  --no-capture --no-fail-fast --status-level fail \
  --filterset 'test(ud_carrier_)' >> "$LOG" 2>&1
status=$?
cp "$LOG" "/mnt/shared/ud-carrier-arm-$SUFFIX.log"
echo "== the log's own end"
tail --lines=60 "$LOG"
echo "nextest status=$status"
