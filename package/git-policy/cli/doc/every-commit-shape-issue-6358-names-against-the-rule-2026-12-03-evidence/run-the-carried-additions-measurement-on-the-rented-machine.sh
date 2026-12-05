#!/bin/sh
set -eu
# package/git-policy/cli: one round's measurement of every commit shape issue 6358 names, inside its rented machine, on
# the build this round's branch makes. Called by its own path with plain words:
#   `timeout 7000 mise exec -- mvm --backend ovh exec <the round's machine> -- /mnt/shared/run-the-carried-additions-measurement-on-the-rented-machine.sh`
# after this file and the two harness scripts beside it were pushed into the machine's `/mnt/shared`, and beside the
# tree a rented call of this round pushed. Every deletion takes a path written out, never a variable.
#
# The names are this round's own, so no file of an earlier round's measurement is written over:
# the byte-pass round's files are `measured-2026-12-04-the-byte-pass-*`, and this round's are
# `measured-2026-12-04-the-carried-additions-stat-data-*`.

# The whole transcript is written on the machine as well as streamed: a dropped ssh connection loses the stream while the
# harness itself goes on.
LOG=/mnt/shared/measured-2026-12-04-the-carried-additions-stat-data.out
exec >>"$LOG" 2>&1

export HOME=/home/ubuntu
export CARGO_HOME=/home/ubuntu/.cargo
export RUSTUP_HOME=/home/ubuntu/.rustup
export PATH=/opt/git/bin:/home/ubuntu/.cargo/bin:/usr/local/bin:/usr/bin:/bin
export CARGO_TARGET_DIR=/home/ubuntu/git-policy-cli-rented/target
ulimit -n "$(ulimit -Hn)"

# The socket of a worktree's commit service lives under this directory, and a `sun_path` holds only about a hundred
# bytes, so this path is short on purpose.
RUNTIME=/home/ubuntu/rt
REPOSITORY=/home/ubuntu/git-policy-cli-rented/repository/package/git-policy/cli
BINARY=/home/ubuntu/git-policy-cli-rented/target/release/monochromatic-git-policy-cli
MEASURE=/mnt/shared/measure-every-shape-against-real-git.py
SUMMARIZE=/mnt/shared/summarize-the-four-shapes.py
FULL=/mnt/shared/measured-2026-12-04-the-carried-additions-stat-data-four-shapes.json
PLANTED=/mnt/shared/measured-2026-12-04-the-carried-additions-stat-data-planted-control.json
STEPS=/mnt/shared/steps-dropped-2026-12-04-the-carried-additions-stat-data-four-shapes.json
ROOT=/home/ubuntu/git-policy-cli-rented/carried-additions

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
cp "$BINARY" /home/ubuntu/bins/carried-additions
# The one build this round measures, named by the digest and the release line its own binary prints.
sha256sum /home/ubuntu/bins/carried-additions
/home/ubuntu/bins/carried-additions --version
echo "MEASURE: $(date --iso-8601=seconds) kept the measured binary"

echo "MEASURE: $(date --iso-8601=seconds) starts the measurement of the issue's four shapes"
python3 "$MEASURE" \
  --binary /home/ubuntu/bins/carried-additions \
  --root "$ROOT" \
  --runtime "$RUNTIME" \
  --spread-rounds 4 \
  --paired-rounds 6 \
  --shape edits-20000,new-files-20000,corrections-10000,commit-a-4096 \
  --output "$FULL"
echo "MEASURE: $(date --iso-8601=seconds) ends the measurement of the issue's four shapes"

# The harness's own planted control, and never a figure for a shape: the `-a` route over two hundred files with 6,000
# milliseconds planted inside the wrapped arm's timed commit. A harness that cannot report this round outside the rule
# could not report any round outside it, so this is what shows the judge path works when a round is over.
echo "MEASURE: $(date --iso-8601=seconds) starts the planted control"
python3 "$MEASURE" \
  --binary /home/ubuntu/bins/carried-additions \
  --root "$ROOT-planted" \
  --runtime "$RUNTIME" \
  --tracked 200 \
  --scale 0.005 \
  --spread-rounds 2 \
  --paired-rounds 2 \
  --plant-milliseconds 6000 \
  --shape commit-a-4096 \
  --output "$PLANTED"
echo "MEASURE: $(date --iso-8601=seconds) ends the planted control"

echo "MEASURE: $(date --iso-8601=seconds) the four shapes, compact"
python3 "$SUMMARIZE" "$FULL" \
  --compact /mnt/shared/kept-samples-2026-12-04-the-carried-additions-stat-data-four-shapes.json
echo "MEASURE: $(date --iso-8601=seconds) the planted control, compact"
python3 "$SUMMARIZE" "$PLANTED" \
  --compact /mnt/shared/kept-samples-2026-12-04-the-carried-additions-stat-data-planted-control.json

# What a split can attribute, for this round's own record: per shape and per wrapped round, the `stepsDropped` figure of
# the commit's own timing record, the step names it still lists with their own figures, and the `index` part's figure.
# The compact sample above keeps no per-round ledger, so this is the only kept file that says it.
echo "MEASURE: $(date --iso-8601=seconds) the step ledgers' dropped counts"
python3 - "$FULL" "$STEPS" <<'PYTHON'
import json
import sys

source = sys.argv[1]
target = sys.argv[2]
with open(source, encoding="utf-8") as handle:
    document = json.load(handle)
kept = {"binary": document["binary"], "shapes": []}
for shape in document["shapes"]:
    one = {"shape": shape["shape"], "wrapped_rounds": []}
    for row in shape["paired_rows"]:
        if row["arm"] != "wrapped":
            continue
        record = row["timing"]
        if record is None:
            continue
        one["wrapped_rounds"].append({
            "round": row["round"],
            "totalMs": record.get("totalMs"),
            "prepareMs": record.get("prepareMs"),
            "stepsDropped": record.get("stepsDropped"),
            "steps": [
                {"name": step.get("name"), "durationMs": step.get("durationMs")}
                for step in (record.get("steps") or [])
            ],
            "parts": record.get("prepareParts"),
        })
    kept["shapes"].append(one)
with open(target, "w", encoding="utf-8") as handle:
    handle.write(json.dumps(kept, indent=2) + "\n")
print("MEASURE wrote {}".format(target))
PYTHON

echo "MEASURE: $(date --iso-8601=seconds) the whole run ended"
