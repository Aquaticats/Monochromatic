#!/bin/sh
set -eu
# package/git-policy/cli: one round's measurement of every commit shape issue 6358 names, inside its rented machine, on
# the build this round's mends make. Called by its own path with plain words:
#   `timeout 6900 mise exec -- mvm --backend ovh exec aq-r1 -- /mnt/shared/run-the-mendment-measurement-on-the-rented-machine.sh`
# after this file and the two harness scripts beside it were pushed into the machine's `/mnt/shared`, and beside the
# tree a rented call of this round pushed. Every deletion takes a path written out, never a variable.

# The whole transcript is written on the machine as well as streamed: on 2026-12-03 an ssh connection of a round timed
# out after the harness had printed one line of its measurement, and everything after it was lost with the stream while
# the harness itself went on. A log on the machine survives that.
LOG=/mnt/shared/measured-2026-12-04-the-mendment-the-measurement.out
exec >>"$LOG" 2>&1

export HOME=/home/ubuntu
export CARGO_HOME=/home/ubuntu/.cargo
export RUSTUP_HOME=/home/ubuntu/.rustup
export PATH=/opt/git/bin:/home/ubuntu/.cargo/bin:/usr/local/bin:/usr/bin:/bin
export CARGO_TARGET_DIR=/home/ubuntu/git-policy-cli-rented/target
ulimit -n "$(ulimit -Hn)"

# The socket of a worktree's commit service lives under this directory, and a `sun_path` holds only about a hundred
# bytes, so this path is short on purpose: the measurement's own root is long and may not hold it.
RUNTIME=/home/ubuntu/rt
REPOSITORY=/home/ubuntu/git-policy-cli-rented/repository/package/git-policy/cli
BINARY=/home/ubuntu/git-policy-cli-rented/target/release/monochromatic-git-policy-cli
# The harness is pushed beside this script, because the tree a rented call pushes is the crate's own folder and not
#  this package's documentation: the round copies the three files into the machine's shared folder before it runs this.
MEASURE=/mnt/shared/measure-every-shape-against-real-git.py
SUMMARIZE=/mnt/shared/summarize-the-four-shapes.py
ROOT=/home/ubuntu/git-policy-cli-rented/mendment

mkdir --parents "$RUNTIME"
mkdir --parents "$RUNTIME/monochromatic-git-policy-cli"
mkdir --parents /home/ubuntu/bins

echo "MEASURE: $(date --iso-8601=seconds) the measurement starts the release build of the branch's mended tree"
# The pushed tree keeps the worktree's own file times, and a tree pushed after this machine's last build is older than
# that build's outputs, so cargo would answer "up to date" and keep an older binary: every source is given this build's
# moment first, and the release binary is kept under a name of this round's own.
find "$REPOSITORY/src" -name '*.rs' -exec touch {} +
touch "$REPOSITORY/Cargo.toml"
if [ -f "$REPOSITORY/build.rs" ]; then touch "$REPOSITORY/build.rs"; fi
cd "$REPOSITORY"
cargo build --locked --offline --release --bin monochromatic-git-policy-cli
cp "$BINARY" /home/ubuntu/bins/mended
# The one build this round measures, named by the digest and the release line its own binary prints.
sha256sum /home/ubuntu/bins/mended
/home/ubuntu/bins/mended --version
echo "MEASURE: $(date --iso-8601=seconds) kept the measured binary"

echo "MEASURE: $(date --iso-8601=seconds) starts the measurement of the issue's four shapes"
python3 "$MEASURE" \
  --binary /home/ubuntu/bins/mended \
  --root "$ROOT" \
  --runtime "$RUNTIME" \
  --spread-rounds 4 \
  --paired-rounds 6 \
  --shape edits-20000,new-files-20000,corrections-10000,commit-a-4096 \
  --output /mnt/shared/measured-2026-12-04-the-mendment-four-shapes.json
echo "MEASURE: $(date --iso-8601=seconds) ends the measurement of the issue's four shapes"

# The harness's own planted control, and never a figure for a shape: the `-a` route over twenty files with 6,000
# milliseconds planted inside the wrapped arm's timed commit. A harness that cannot report this round outside the rule
# could not report any round outside it, so this is what shows the judge path works when a round is over.
echo "MEASURE: $(date --iso-8601=seconds) starts the planted control"
python3 "$MEASURE" \
  --binary /home/ubuntu/bins/mended \
  --root "$ROOT-planted" \
  --runtime "$RUNTIME" \
  --tracked 200 \
  --scale 0.005 \
  --spread-rounds 2 \
  --paired-rounds 2 \
  --plant-milliseconds 6000 \
  --shape commit-a-4096 \
  --output /mnt/shared/measured-2026-12-04-the-mendment-planted-control.json
echo "MEASURE: $(date --iso-8601=seconds) ends the planted control"

echo "MEASURE: $(date --iso-8601=seconds) the four shapes, compact"
python3 "$SUMMARIZE" /mnt/shared/measured-2026-12-04-the-mendment-four-shapes.json \
  --compact /mnt/shared/kept-samples-2026-12-04-the-mendment-four-shapes.json
echo "MEASURE: $(date --iso-8601=seconds) the planted control, compact"
python3 "$SUMMARIZE" /mnt/shared/measured-2026-12-04-the-mendment-planted-control.json \
  --compact /mnt/shared/kept-samples-2026-12-04-the-mendment-planted-control.json

echo "MEASURE: $(date --iso-8601=seconds) the whole run ended"
