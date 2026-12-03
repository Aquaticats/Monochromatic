#!/bin/sh
set -eu
# package/git-policy/cli: one round's measurement of the carry's staging-index read inside the rented machine,
# called by its path with plain words by a `mise exec -- mvm --backend ovh exec`.
# The tree it runs in is the one the rented machine's own action pushed, and the harness it appends is one the
# round keeps in the page's evidence folder and never commits.
# The test runs as the test binary cargo builds, run by its path, because nextest ends a test at five minutes and
# this measurement's fixture is built in the same run.
export HOME=/home/ubuntu
export CARGO_HOME=/home/ubuntu/.cargo
export RUSTUP_HOME=/home/ubuntu/.rustup
export PATH=/opt/git/bin:/home/ubuntu/.cargo/bin:/usr/local/bin:/usr/bin:/bin
export CARGO_TARGET_DIR=/home/ubuntu/git-policy-cli-rented/target
export CLI_GIT_TEST_ROOT=/home/ubuntu/git-policy-cli-rented/btrfs-fixture
ulimit -n "$(ulimit -Hn)"
echo "MEASURE: $(date --iso-8601=seconds) starts arm=$1"
cd /home/ubuntu/git-policy-cli-rented/repository/package/git-policy/cli
# The pushed copy of the controls' file, and then the round's harness after it, so a second run starts from the
# same text and never from the run before.
cp /mnt/shared/tests-pushed.rs src/native/index/index_reset_worktree_stat_carried_tests.rs
cat /mnt/shared/harness-appended.txt >> src/native/index/index_reset_worktree_stat_carried_tests.rs
echo "MEASURE: the harness is appended to the controls' file"
cargo test --release --locked --offline --lib --features test-only-switches --no-run --message-format json > /mnt/shared/test-build.json
BINARY="$(python3 -c 'import json; [print(record["executable"]) for record in map(json.loads, open("/mnt/shared/test-build.json")) if record.get("profile", {}).get("test") and record.get("executable")]')"
echo "MEASURE: the test binary is $BINARY"
"$BINARY" --exact index::index_reset_file::carried_stat_tests::scratch_measure_the_carries_staging_index_read_for_one_path_and_for_many --nocapture
echo "MEASURE: $(date --iso-8601=seconds) ends arm=$1"
