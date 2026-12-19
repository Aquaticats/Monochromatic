set -eu
# package/git-policy/cli: the long shape's own measurement, on the machine whose two measurement builds stand already.
# Run from the machine's shared folder, where `mvm push` wrote this round's files:
# `mise exec -- mvm --backend ovh exec wc-r1 bash /mnt/shared/measure-the-long-shape-on-the-rented-machine.sh`
# The shape's first form (41,000 files added, so a 41,000-entry index) landed through Git's own `reset` and measured
# nothing of the scan; this form deletes 41,000 files, so the change list is ten times the plain fixture's count while
# the index the landing updates keeps the plain fixture's 4,098 entries.

export HOME=~
export CARGO_HOME=~/.cargo
export RUSTUP_HOME=~/.rustup
export PATH=/opt/git/bin:~/.cargo/bin:/usr/local/bin:/usr/bin:/bin
ulimit -n "$(ulimit -Hn)"

EVIDENCE="${EVIDENCE:-/mnt/shared}"
ONE_PASS=~/git-policy-cli-rented/one-pass-target/release/monochromatic-git-policy-cli
EVERY_ENTRY=~/git-policy-cli-rented/every-entry-target/release/monochromatic-git-policy-cli

echo "MEASURE: $(date --iso-8601=seconds) starts the long shape, as $(id --user --name)"
mkdir --parents ~/rt/monochromatic-git-policy-cli

python3 "$EVIDENCE/select-measure.py" \
  --binary "$EVERY_ENTRY" \
  --other "$EVERY_ENTRY" \
  --root ~/git-policy-cli-rented/long-spread \
  --runtime ~/rt \
  --shape d \
  --passes 3 \
  --label the-rule-that-asked-every-entry-twice
echo "MEASURE: the long shape's spread run ended at $(date --iso-8601=seconds)"

python3 "$EVIDENCE/select-measure.py" \
  --binary "$ONE_PASS" \
  --other "$EVERY_ENTRY" \
  --root ~/git-policy-cli-rented/long-two-builds \
  --runtime ~/rt \
  --shape d \
  --passes 3 \
  --label two-builds
echo "MEASURE: $(date --iso-8601=seconds) ends"
