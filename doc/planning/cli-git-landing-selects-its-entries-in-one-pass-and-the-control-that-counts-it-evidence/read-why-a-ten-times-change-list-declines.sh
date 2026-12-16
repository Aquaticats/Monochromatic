set -eu
# package/git-policy/cli: read which step of the tree walk refuses the change list ten times as long.
# Run from the machine's shared folder after `run-the-measurement-on-the-rented-machine.sh` has built both trees:
# `mise exec -- mvm --backend ovh exec <machine> bash /mnt/shared/read-why-a-ten-times-change-list-declines.sh`
# The build this makes says its own name at every step of the walk that declines,
# and the tree is put back from the pushed archive afterwards, so a second call starts where the first did.

export HOME=/home/ubuntu
export CARGO_HOME=/home/ubuntu/.cargo
export RUSTUP_HOME=/home/ubuntu/.rustup
export PATH=/opt/git/bin:/home/ubuntu/.cargo/bin:/usr/local/bin:/usr/bin:/bin
ulimit -n "$(ulimit -Hn)"

EVIDENCE="${EVIDENCE:-/mnt/shared}"
TREE=/home/ubuntu/git-policy-cli-rented/per-name
ARCHIVE=/mnt/shared/subject.tar.gz
WALK=package/git-policy/cli/src/native/repo_read/repo_read_tree.rs

# The walk put back as the pushed archive holds it, because the archive is not a git repository: this is a second
# extract rather than a restore. Nothing else in the tree is touched, so it stays the measurement build it was.
tar --extract --gzip --file "$ARCHIVE" --directory "$TREE" "$WALK"
cd "$TREE"
python3 "$EVIDENCE/diagnose-the-tree-walk.py" "$TREE"

cd "$TREE/package/git-policy/cli"
CARGO_TARGET_DIR=/home/ubuntu/git-policy-cli-rented/diagnose-target cargo build --locked --offline --release --bin monochromatic-git-policy-cli
echo "MEASURE: the diagnostic build is made at $(date --iso-8601=seconds)"

mkdir --parents /home/ubuntu/rt/monochromatic-git-policy-cli
rm --recursive --force /home/ubuntu/git-policy-cli-rented/diagnose
python3 "$EVIDENCE/select-measure.py" \
  --binary /home/ubuntu/git-policy-cli-rented/diagnose-target/release/monochromatic-git-policy-cli \
  --root /home/ubuntu/git-policy-cli-rented/diagnose \
  --runtime /home/ubuntu/rt \
  --shape d \
  --passes 1 \
  --label diagnose

tar --extract --gzip --file "$ARCHIVE" --directory "$TREE" "$WALK"
echo "MEASURE: $(date --iso-8601=seconds) ends"
