set -eu
# package/git-policy/cli: one round's measurement inside its rented machine, run by a `mise exec -- mvm --backend ovh
# exec` beside the tree the rented-machine action pushed. Every deletion takes a path written out, never a variable.

export HOME=/home/ubuntu
export CARGO_HOME=/home/ubuntu/.cargo
export RUSTUP_HOME=/home/ubuntu/.rustup
export PATH=/opt/git/bin:/home/ubuntu/.cargo/bin:/usr/local/bin:/usr/bin:/bin
ulimit -n "$(ulimit -Hn)"

echo "MEASURE: $(date --iso-8601=seconds) starts"

# The mended tree: the branch's own snapshot, with this round's counters added.
rm --recursive --force /home/ubuntu/git-policy-cli-rented/mended
mkdir --parents /home/ubuntu/git-policy-cli-rented/mended
tar --extract --gzip --file /mnt/shared/subject.tar.gz --directory /home/ubuntu/git-policy-cli-rented/mended
cd /home/ubuntu/git-policy-cli-rented/mended
git apply -p1 /mnt/shared/counters-mended.patch
echo "MEASURE: counters added to the mended tree"

# The unmended tree: the same snapshot with the walk's body from before the mend, and the same counters.
rm --recursive --force /home/ubuntu/git-policy-cli-rented/unmended
mkdir --parents /home/ubuntu/git-policy-cli-rented/unmended
tar --extract --gzip --file /mnt/shared/subject.tar.gz --directory /home/ubuntu/git-policy-cli-rented/unmended
cd /home/ubuntu/git-policy-cli-rented/unmended
git apply -p1 /mnt/shared/counters-and-the-walk-before-it.patch
echo "MEASURE: counters and the walk from before the mend added to the unmended tree"

# Both builds, from the crate's own release line.
cd /home/ubuntu/git-policy-cli-rented/mended/package/git-policy/cli
CARGO_TARGET_DIR=/home/ubuntu/git-policy-cli-rented/mended-target cargo build --locked --offline --release --bin monochromatic-git-policy-cli
cd /home/ubuntu/git-policy-cli-rented/unmended/package/git-policy/cli
CARGO_TARGET_DIR=/home/ubuntu/git-policy-cli-rented/unmended-target cargo build --locked --offline --release --bin monochromatic-git-policy-cli
echo "MEASURE: both builds made at $(date --iso-8601=seconds)"

# The red this round owes: the branch's own control, run against the walk from before the mend. It asserts that one
# landing of 34 names reads 3 trees, and the walk it meets reads one tree per name, so this run must fail. Its status
# is read here and the round goes on.
cd /home/ubuntu/git-policy-cli-rented/unmended/package/git-policy/cli
set +e
CARGO_TARGET_DIR=/home/ubuntu/git-policy-cli-rented/unmended-target cargo nextest run --locked --offline --lib --features test-only-switches one_landing_of_a_directorys_paths_reads_that_directorys_tree_once
echo "MEASURE: the control against the walk from before the mend ended with status $?"
set -e

# And the same control against the mended walk, which must pass.
cd /home/ubuntu/git-policy-cli-rented/mended/package/git-policy/cli
CARGO_TARGET_DIR=/home/ubuntu/git-policy-cli-rented/mended-target cargo nextest run --locked --offline --lib --features test-only-switches one_landing_of_a_directorys_paths_reads_that_directorys_tree_once
echo "MEASURE: the control against the mended walk ended with status $?"

# The measurement itself: both shapes, four passes, the two builds alternating in one round.
python3 /mnt/shared/walk-once-measure.py \
  --binary /home/ubuntu/git-policy-cli-rented/mended-target/release/monochromatic-git-policy-cli \
  --other /home/ubuntu/git-policy-cli-rented/unmended-target/release/monochromatic-git-policy-cli \
  --root /home/ubuntu/git-policy-cli-rented/measure \
  --runtime /home/ubuntu/rt \
  --shape a,b,c \
  --passes 4 \
  --label rented
echo "MEASURE: $(date --iso-8601=seconds) ends"
