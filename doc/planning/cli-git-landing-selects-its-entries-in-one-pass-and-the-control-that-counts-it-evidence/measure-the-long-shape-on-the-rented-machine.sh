set -eu
# package/git-policy/cli: the long shape's own measurement, on the machine whose two measurement builds stand already.
# Run from the machine's shared folder, where `mvm push` wrote this round's files:
# `mise exec -- mvm --backend ovh exec wc-r1 bash /mnt/shared/measure-the-long-shape-on-the-rented-machine.sh`
# The shape's first form (41,000 files added, so a 41,000-entry index) landed through Git's own `reset` and measured
# nothing of the scan; this form deletes 41,000 files, so the change list is ten times the plain fixture's count while
# the index the landing updates keeps the plain fixture's 4,098 entries.

export HOME=/home/ubuntu
export CARGO_HOME=/home/ubuntu/.cargo
export RUSTUP_HOME=/home/ubuntu/.rustup
export PATH=/opt/git/bin:/home/ubuntu/.cargo/bin:/usr/local/bin:/usr/bin:/bin
ulimit -n "$(ulimit -Hn)"

EVIDENCE="${EVIDENCE:-/mnt/shared}"
ONE_PASS=/home/ubuntu/git-policy-cli-rented/one-pass-target/release/monochromatic-git-policy-cli
EVERY_ENTRY=/home/ubuntu/git-policy-cli-rented/every-entry-target/release/monochromatic-git-policy-cli

echo "MEASURE: $(date --iso-8601=seconds) starts the long shape, as $(id --user --name)"
mkdir --parents /home/ubuntu/rt/monochromatic-git-policy-cli

python3 "$EVIDENCE/select-measure.py" \
  --binary "$EVERY_ENTRY" \
  --other "$EVERY_ENTRY" \
  --root /home/ubuntu/git-policy-cli-rented/long-spread \
  --runtime /home/ubuntu/rt \
  --shape d \
  --passes 3 \
  --label the-rule-that-asked-every-entry-twice
echo "MEASURE: the long shape's spread run ended at $(date --iso-8601=seconds)"

python3 "$EVIDENCE/select-measure.py" \
  --binary "$ONE_PASS" \
  --other "$EVERY_ENTRY" \
  --root /home/ubuntu/git-policy-cli-rented/long-two-builds \
  --runtime /home/ubuntu/rt \
  --shape d \
  --passes 3 \
  --label two-builds
echo "MEASURE: $(date --iso-8601=seconds) ends"
