#!/bin/sh
# package/git-policy/cli: run the mixed-selection tree control under ONE planted fault inside the rented machine,
# keep its log, and put the file back. The fault is an uncommitted state of the machine's own tree: this script copies
# a prepared file over one source file, runs the control by its module path, and restores the file.
# Called by its own path with plain words:
#   `/mnt/shared/run-a-control-under-a-planted-fault.sh <path below src/native> <fault file> <control> <log name>`
# Every deletion takes a path written out, never a variable; the script deletes nothing.

REPOSITORY=/home/ubuntu/git-policy-cli-rented/repository/package/git-policy/cli
# The account's own toolchain, as the measurement script names it: `mvm exec` hands the guest's shell no login PATH.
export HOME=/home/ubuntu
export CARGO_HOME=/home/ubuntu/.cargo
export RUSTUP_HOME=/home/ubuntu/.rustup
export PATH=/opt/git/bin:/home/ubuntu/.cargo/bin:/usr/local/bin:/usr/bin:/bin
ulimit -n "$(ulimit -Hn)"
# The target file this fault stands in for, named from the crate's own source root.
TARGET_FILE="$REPOSITORY/src/native/$1"
FAULT_FILE="/mnt/shared/faults/$2"
CONTROL="$3"
LOG="/mnt/shared/$4"
BACKUP="/home/ubuntu/faults-backup/$2.original"

mkdir --parents /home/ubuntu/faults-backup
exec >>"$LOG" 2>&1

echo "FAULT: $(date --iso-8601=seconds) the control is $CONTROL"
echo "FAULT: the file this fault replaces is $TARGET_FILE"
echo "FAULT: the fault file's digest, which the target is given:"
sha256sum "$FAULT_FILE"

cp "$TARGET_FILE" "$BACKUP"
echo "FAULT: the target's digest before the fault, kept as the backup:"
sha256sum "$BACKUP"
cp "$FAULT_FILE" "$TARGET_FILE"
echo "FAULT: the target's digest with the fault in place:"
sha256sum "$TARGET_FILE"
echo "FAULT: the diff of the fault, so the change run is named in the log:"
diff --unified "$BACKUP" "$TARGET_FILE"

cd "$REPOSITORY"
CARGO_TARGET_DIR=/home/ubuntu/git-policy-cli-rented/target cargo nextest run \
  --locked \
  --offline \
  --test native_binary \
  --features test-only-switches \
  --no-fail-fast \
  "$CONTROL"
STATUS=$?

cp "$BACKUP" "$TARGET_FILE"
echo "FAULT: $(date --iso-8601=seconds) the target is restored; its digest and the backup's:"
sha256sum "$TARGET_FILE" "$BACKUP"
echo "FAULT: the control run ended with status $STATUS"
exit "$STATUS"
