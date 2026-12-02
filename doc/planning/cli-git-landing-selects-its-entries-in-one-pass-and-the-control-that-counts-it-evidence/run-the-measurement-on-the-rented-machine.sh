set -eu
# package/git-policy/cli: one round's measurement inside its rented machine, started by
# `mise exec -- mvm --backend ovh exec <machine> bash <the pushed tree>/doc/planning/<this round's evidence folder>/run-the-measurement-on-the-rented-machine.sh`
# beside the tree the rented-machine action pushed. Every deletion takes a path written out, never a variable.

export HOME=/home/ubuntu
export CARGO_HOME=/home/ubuntu/.cargo
export RUSTUP_HOME=/home/ubuntu/.rustup
export PATH=/opt/git/bin:/home/ubuntu/.cargo/bin:/usr/local/bin:/usr/bin:/bin
ulimit -n "$(ulimit -Hn)"

# The folder this round's evidence is pushed into on the machine, beside the archive the action pushed.
EVIDENCE="${EVIDENCE:-/mnt/shared}"
# The archive the rented-machine action pushed, which both measurement trees are extracted from.
ARCHIVE=/mnt/shared/subject.tar.gz

echo "MEASURE: $(date --iso-8601=seconds) starts, as $(id --user --name)"

# Two trees of the same pushed snapshot: the branch's selection, and the rule of every entry against every name.
# Each of the three patches carries the same measurement code, so the two builds differ in the selection alone,
# and the third patch adds the same measurement-only control to either of them.
rm --recursive --force /home/ubuntu/git-policy-cli-rented/per-name
mkdir --parents /home/ubuntu/git-policy-cli-rented/per-name
tar --extract --gzip --file "$ARCHIVE" --directory /home/ubuntu/git-policy-cli-rented/per-name
cd /home/ubuntu/git-policy-cli-rented/per-name
git apply -p1 "$EVIDENCE/measurement-per-name-search.patch"
git apply -p1 "$EVIDENCE/measurement-ten-times-list.patch"
echo "MEASURE: the per-name-search tree is ready"

rm --recursive --force /home/ubuntu/git-policy-cli-rented/every-entry
mkdir --parents /home/ubuntu/git-policy-cli-rented/every-entry
tar --extract --gzip --file "$ARCHIVE" --directory /home/ubuntu/git-policy-cli-rented/every-entry
cd /home/ubuntu/git-policy-cli-rented/every-entry
git apply -p1 "$EVIDENCE/measurement-every-entry.patch"
git apply -p1 "$EVIDENCE/measurement-ten-times-list.patch"
echo "MEASURE: the every-entry tree is ready"

# What the two instrumented selections differ in: the selection's body, and nothing around it.
echo "MEASURE: the two instrumented selection files differ in this:"
diff -u \
  /home/ubuntu/git-policy-cli-rented/every-entry/package/git-policy/cli/src/native/index/index_reset_selection.rs \
  /home/ubuntu/git-policy-cli-rented/per-name/package/git-policy/cli/src/native/index/index_reset_selection.rs \
  || true

cd /home/ubuntu/git-policy-cli-rented/per-name/package/git-policy/cli
CARGO_TARGET_DIR=/home/ubuntu/git-policy-cli-rented/per-name-target cargo build --locked --offline --release --bin monochromatic-git-policy-cli
cd /home/ubuntu/git-policy-cli-rented/every-entry/package/git-policy/cli
CARGO_TARGET_DIR=/home/ubuntu/git-policy-cli-rented/every-entry-target cargo build --locked --offline --release --bin monochromatic-git-policy-cli
echo "MEASURE: both builds made at $(date --iso-8601=seconds)"

mkdir --parents /home/ubuntu/rt/monochromatic-git-policy-cli

# First the spread of one build against itself, which is the floor every later difference is read against.
python3 "$EVIDENCE/select-measure.py" \
  --binary /home/ubuntu/git-policy-cli-rented/every-entry-target/release/monochromatic-git-policy-cli \
  --other /home/ubuntu/git-policy-cli-rented/every-entry-target/release/monochromatic-git-policy-cli \
  --root /home/ubuntu/git-policy-cli-rented/spread \
  --runtime /home/ubuntu/rt \
  --shape a,b,c \
  --passes 3 \
  --label the-rule-that-asked-every-entry-twice
echo "MEASURE: the spread run ended at $(date --iso-8601=seconds)"

# Then the two builds, pass by pass, alternating which goes first.
python3 "$EVIDENCE/select-measure.py" \
  --binary /home/ubuntu/git-policy-cli-rented/per-name-target/release/monochromatic-git-policy-cli \
  --other /home/ubuntu/git-policy-cli-rented/every-entry-target/release/monochromatic-git-policy-cli \
  --root /home/ubuntu/git-policy-cli-rented/two-builds \
  --runtime /home/ubuntu/rt \
  --shape a,b,c \
  --passes 3 \
  --label two-builds
echo "MEASURE: the landings' run ended at $(date --iso-8601=seconds)"

# Then the change list ten times as long, which no landing reaches:
# the same measurement-only control in each tree, five scans a call, three calls an arm, alternating.
for pass in 0 1 2; do
  if test $((pass % 2)) -eq 0; then ORDER="per-name every-entry"; else ORDER="every-entry per-name"; fi
  for arm in $ORDER; do
    cd "/home/ubuntu/git-policy-cli-rented/$arm/package/git-policy/cli"
    echo "MEASURE: the ten-times list, arm $arm, call $pass, at $(date --iso-8601=seconds)"
    CARGO_TARGET_DIR="/home/ubuntu/git-policy-cli-rented/$arm-target" cargo nextest run --locked --offline --release --lib --features test-only-switches --no-capture the_selection_over_ten_times_the_names_is_measured
  done
done
echo "MEASURE: $(date --iso-8601=seconds) ends"
