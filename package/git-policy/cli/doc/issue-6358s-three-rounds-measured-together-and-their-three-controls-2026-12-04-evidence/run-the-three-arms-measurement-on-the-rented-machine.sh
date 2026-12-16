#!/bin/sh
set -eu
# package/git-policy/cli: one round's measurement of every commit shape issue 6358 names, on THREE arms, inside its
# rented machine: real Git, the wrapper of main's tip, and the wrapper of the tree before the issue's three merges.
# Called by its own path with plain words:
#   `timeout 7200 mise exec -- mvm --backend ovh exec ck-r1 -- /mnt/shared/run-the-three-arms-measurement.sh`
# after this file was pushed into the machine's /mnt/shared, beside the tree a rented call of this round pushed and the
# archive of the tree before the three merges. Every deletion takes a path written out, never a variable.

# The whole transcript is written on the machine as well as streamed: a dropped ssh connection loses the stream while the
# harness itself goes on.
LOG=/mnt/shared/measured-2026-12-04-the-three-arms.out
exec >>"$LOG" 2>&1

export HOME=/home/ubuntu
export CARGO_HOME=/home/ubuntu/.cargo
export RUSTUP_HOME=/home/ubuntu/.rustup
export PATH=/opt/git/bin:/home/ubuntu/.cargo/bin:/usr/local/bin:/usr/bin:/bin
ulimit -n "$(ulimit -Hn)"

# The socket of a worktree's commit service lives under this directory, and a `sun_path` holds only about a hundred
# bytes, so this path is short on purpose.
RUNTIME=/home/ubuntu/rt
MAIN_TREE=/home/ubuntu/git-policy-cli-rented/repository
BEFORE_ARCHIVE=/mnt/shared/tree-before-the-three-merges-2026-12-04.tar.gz
BEFORE_TREE=/home/ubuntu/trees/tree-before-the-three-merges
MAIN_BINARY=/home/ubuntu/bins/main-tip
BEFORE_BINARY=/home/ubuntu/bins/tree-before-the-three-merges
# The evidence folder's own scripts are pushed beside this file: a rented call's snapshot carries no `.py`.
MEASURE=/mnt/shared/measure-three-arms-against-real-git.py
SUMMARIZE=/mnt/shared/summarize-the-three-arms.py
ROOT=/home/ubuntu/git-policy-cli-rented/three-arms

mkdir --parents "$RUNTIME"
mkdir --parents "$RUNTIME/monochromatic-git-policy-cli"
mkdir --parents /home/ubuntu/bins
mkdir --parents /home/ubuntu/trees

echo "MEASURE: $(date --iso-8601=seconds) the machine is $(nproc) vCPUs; free space on /home/ubuntu:"
df --human-readable --output=avail /home/ubuntu

echo "MEASURE: $(date --iso-8601=seconds) starts the release build of main's tip"
# The pushed tree keeps the worktree's own file times, and a tree pushed after this machine's last build is older than
# that build's outputs, so cargo would answer "up to date" and keep an older binary: every source is given this build's
# moment first.
find "$MAIN_TREE/package/git-policy/cli/src" -name '*.rs' -exec touch {} +
touch "$MAIN_TREE/package/git-policy/cli/Cargo.toml"
cd "$MAIN_TREE/package/git-policy/cli"
CARGO_TARGET_DIR=/home/ubuntu/git-policy-cli-rented/target cargo build --locked --offline --release --bin monochromatic-git-policy-cli
cp /home/ubuntu/git-policy-cli-rented/target/release/monochromatic-git-policy-cli "$MAIN_BINARY"
echo "MEASURE: $(date --iso-8601=seconds) kept main's build"
sha256sum "$MAIN_BINARY"
stat --format='%s bytes' "$MAIN_BINARY"
"$MAIN_BINARY" --version

echo "MEASURE: $(date --iso-8601=seconds) starts the release build of the tree before the three merges"
mkdir --parents "$BEFORE_TREE"
tar --extract --gzip --file "$BEFORE_ARCHIVE" --directory "$BEFORE_TREE"
cd "$BEFORE_TREE/package/git-policy/cli"
# A build folder of this tree's own, so neither build sees the other's outputs.
CARGO_TARGET_DIR=/home/ubuntu/target-tree-before-the-three-merges cargo build --locked --offline --release --bin monochromatic-git-policy-cli
cp /home/ubuntu/target-tree-before-the-three-merges/release/monochromatic-git-policy-cli "$BEFORE_BINARY"
echo "MEASURE: $(date --iso-8601=seconds) kept the build of the tree before the three merges"
sha256sum "$BEFORE_BINARY"
stat --format='%s bytes' "$BEFORE_BINARY"
"$BEFORE_BINARY" --version

# A cheap run of the harness's own path first, on a fixture a thousandth of the size, so a broken three-arm harness is
# named here rather than after an hour of measured rounds.
echo "MEASURE: $(date --iso-8601=seconds) starts the smoke run of the three-arm harness"
python3 "$MEASURE" \
  --binary "$MAIN_BINARY" \
  --binary-before "$BEFORE_BINARY" \
  --root "$ROOT-smoke" \
  --runtime "$RUNTIME" \
  --tracked 200 \
  --scale 0.005 \
  --spread-rounds 1 \
  --paired-rounds 2 \
  --shape edits-20000,corrections-10000,commit-a-4096 \
  --output /mnt/shared/measured-2026-12-04-the-three-arms-smoke.json
echo "MEASURE: $(date --iso-8601=seconds) ends the smoke run"

echo "MEASURE: $(date --iso-8601=seconds) starts the measurement of the issue's four shapes and its positive control"
python3 "$MEASURE" \
  --binary "$MAIN_BINARY" \
  --binary-before "$BEFORE_BINARY" \
  --root "$ROOT" \
  --runtime "$RUNTIME" \
  --spread-rounds 4 \
  --paired-rounds 6 \
  --shape edits-20000,new-files-20000,corrections-10000,commit-a-4096,corrections-20000 \
  --output /mnt/shared/measured-2026-12-04-the-three-arms.json
echo "MEASURE: $(date --iso-8601=seconds) ends the measurement"

echo "MEASURE: $(date --iso-8601=seconds) the four shapes and the positive control, compact"
python3 "$SUMMARIZE" /mnt/shared/measured-2026-12-04-the-three-arms.json \
  --compact /mnt/shared/kept-samples-2026-12-04-the-three-arms.json

echo "MEASURE: $(date --iso-8601=seconds) the whole run ended"
