set -eu
# package/git-policy/cli: read which step of the reset refused the long shape's landing, in one measurement build.
# Run from the machine's shared folder after `run-the-measurement-on-the-rented-machine.sh` has built both trees:
# `mise exec -- mvm --backend ovh exec wc-r1 bash /mnt/shared/read-why-a-ten-times-change-list-declines.sh`
# The build this makes says its own name at every step that declines; it is never committed, and the tree's two
# files are put back from the pushed archive and the measurement patch re-applied at the end, so a second call starts
# where the first one did and the binary of the round's own measurement is not touched.

export HOME=/home/ubuntu
export CARGO_HOME=/home/ubuntu/.cargo
export RUSTUP_HOME=/home/ubuntu/.rustup
export PATH=/opt/git/bin:/home/ubuntu/.cargo/bin:/usr/local/bin:/usr/bin:/bin
ulimit -n "$(ulimit -Hn)"

EVIDENCE="${EVIDENCE:-/mnt/shared}"
TREE=/home/ubuntu/git-policy-cli-rented/one-pass
ARCHIVE=/mnt/shared/subject.tar.gz
RESET=package/git-policy/cli/src/native/index/index_reset_file_reset.rs
SELECTION_CALL=package/git-policy/cli/src/native/index/index_reset.rs
NAMES=package/git-policy/cli/src/native/index/index_reset_file_names_and_checksums.rs
CHANGED=package/git-policy/cli/src/native/index/index_reset_tree.rs
WALK=package/git-policy/cli/src/native/repo_read/repo_read_tree.rs

# The two files the diagnostic writes, put back as the pushed archive holds them, and the measurement patch applied to
# the reset again: the archive is not a git repository, so this is a second extract rather than a restore.
tar --extract --gzip --file "$ARCHIVE" --directory "$TREE" "$RESET" "$SELECTION_CALL" "$NAMES" "$CHANGED" "$WALK"
cd "$TREE"
git apply -p1 --include="$SELECTION_CALL" "$EVIDENCE/measurement-one-pass.patch"
python3 "$EVIDENCE/diagnose-the-decline-in-a-measurement-build.py" "$TREE"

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

# The tree goes back to the files the round's own measurement build was made from.
tar --extract --gzip --file "$ARCHIVE" --directory "$TREE" "$RESET" "$SELECTION_CALL" "$NAMES" "$CHANGED" "$WALK"
cd "$TREE"
git apply -p1 --include="$SELECTION_CALL" "$EVIDENCE/measurement-one-pass.patch"
echo "MEASURE: $(date --iso-8601=seconds) ends"
