#!/bin/sh
set -eu
# package/git-policy/cli: one round's measurement of the three shapes this round is about, on THREE arms, inside its
# rented machine: real Git, the wrapper of this branch (the `wrapped` arm the rule judges), and the wrapper of main's
# tip (the `before` arm, whose ratio against this branch says what the one-pack staging bought).
# Called by its own path with plain words:
#   `timeout 14400 mise exec -- mvm --backend ovh exec ex-r1 -- /mnt/shared/run-the-three-arms-measurement.sh`
# after this file was pushed into the machine's /mnt/shared, beside the tree the round's rented call pushed and the
# archive of main's tip. Every deletion takes a path written out, never a variable.

LOG=/mnt/shared/measured-2026-12-07-run6-the-five-shapes.out
exec >>"$LOG" 2>&1

export HOME=/home/ubuntu
export CARGO_HOME=/home/ubuntu/.cargo
export RUSTUP_HOME=/home/ubuntu/.rustup
export PATH=/opt/git/bin:/home/ubuntu/.cargo/bin:/usr/local/bin:/usr/bin:/bin
ulimit -n "$(ulimit -Hn)"

# A `sun_path` holds about a hundred bytes, so this directory is short on purpose.
RUNTIME=/home/ubuntu/rt
BRANCH_TREE=/home/ubuntu/git-policy-cli-rented/repository
MAIN_ARCHIVE=/mnt/shared/tree-main-tip-2026-12-07-run6.tar.gz
MAIN_TREE=/home/ubuntu/trees/main-tip
BRANCH_BINARY=/home/ubuntu/bins/branch
MAIN_BINARY=/home/ubuntu/bins/main-tip
MEASURE=/mnt/shared/measure-three-arms-against-real-git.py
SUMMARIZE=/mnt/shared/summarize-the-three-arms.py
ROOT=/home/ubuntu/git-policy-cli-rented/three-arms

mkdir --parents "$RUNTIME"
mkdir --parents "$RUNTIME/monochromatic-git-policy-cli"
mkdir --parents /home/ubuntu/bins
mkdir --parents /home/ubuntu/trees

echo "MEASURE: $(date --iso-8601=seconds) the machine is $(nproc) vCPUs; free space on /home/ubuntu:"
df --human-readable --output=avail /home/ubuntu

echo "MEASURE: $(date --iso-8601=seconds) starts the release build of this branch"
# The pushed tree keeps the worktree's own file times, and a tree pushed after the machine's last build is older than
# that build's outputs, so cargo would answer "up to date" and keep an older binary: every source takes this moment.
find "$BRANCH_TREE/package/git-policy/cli/src" -name '*.rs' -exec touch {} +
touch "$BRANCH_TREE/package/git-policy/cli/Cargo.toml"
cd "$BRANCH_TREE/package/git-policy/cli"
CARGO_TARGET_DIR=/home/ubuntu/git-policy-cli-rented/target cargo build --locked --offline --release --bin monochromatic-git-policy-cli
cp /home/ubuntu/git-policy-cli-rented/target/release/monochromatic-git-policy-cli "$BRANCH_BINARY"
echo "MEASURE: $(date --iso-8601=seconds) kept this branch's build"
sha256sum "$BRANCH_BINARY"
"$BRANCH_BINARY" --version

echo "MEASURE: $(date --iso-8601=seconds) starts the release build of main's tip"
mkdir --parents "$MAIN_TREE"
tar --extract --gzip --file "$MAIN_ARCHIVE" --directory "$MAIN_TREE"
cd "$MAIN_TREE/package/git-policy/cli"
CARGO_TARGET_DIR=/home/ubuntu/target-main-tip cargo build --locked --offline --release --bin monochromatic-git-policy-cli
cp /home/ubuntu/target-main-tip/release/monochromatic-git-policy-cli "$MAIN_BINARY"
echo "MEASURE: $(date --iso-8601=seconds) kept main's tip build"
sha256sum "$MAIN_BINARY"
"$MAIN_BINARY" --version

# A cheap run of the harness's own path first, on a fixture a thousandth of the size, so a broken three-arm harness is
# named here rather than after an hour of measured rounds.
echo "MEASURE: $(date --iso-8601=seconds) starts the smoke run"
python3 "$MEASURE" \
  --binary "$BRANCH_BINARY" \
  --binary-before "$MAIN_BINARY" \
  --root "$ROOT-smoke" \
  --runtime "$RUNTIME" \
  --tracked 200 \
  --scale 0.005 \
  --spread-rounds 1 \
  --paired-rounds 2 \
  --shape corrections-10000,corrections-20000,edits-20000,new-files-20000,commit-a-4096 \
  --output /mnt/shared/measured-2026-12-07-run6-smoke.json
echo "MEASURE: $(date --iso-8601=seconds) ends the smoke run"

echo "MEASURE: $(date --iso-8601=seconds) starts the measurement of the three shapes"
python3 "$MEASURE" \
  --binary "$BRANCH_BINARY" \
  --binary-before "$MAIN_BINARY" \
  --root "$ROOT" \
  --runtime "$RUNTIME" \
  --spread-rounds 2 \
  --paired-rounds 3 \
  --shape corrections-10000,corrections-20000,edits-20000,new-files-20000,commit-a-4096 \
  --output /mnt/shared/measured-2026-12-07-run6.json
echo "MEASURE: $(date --iso-8601=seconds) ends the measurement"

echo "MEASURE: $(date --iso-8601=seconds) the three shapes, compact"
python3 "$SUMMARIZE" /mnt/shared/measured-2026-12-07-run6.json \
  --compact /mnt/shared/kept-samples-2026-12-07-the-one-pack-staging.json

echo "MEASURE: $(date --iso-8601=seconds) the whole run ended"
