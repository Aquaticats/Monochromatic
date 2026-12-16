set -eu
# package/git-policy/cli: one release build of the tree the rented machine already holds, kept under the arm's name.
# The pushed tree keeps the worktree's own file times, and a tree pushed after another arm's build is older than that
# build's outputs, so cargo would answer "up to date" and this script would keep the other arm's binary: every source
# of the crate is given the moment of this build first.
export HOME=/home/ubuntu
export CARGO_HOME=/home/ubuntu/.cargo
export RUSTUP_HOME=/home/ubuntu/.rustup
export PATH=/opt/git/bin:/home/ubuntu/.cargo/bin:/usr/local/bin:/usr/bin:/bin
export CARGO_TARGET_DIR=/home/ubuntu/git-policy-cli-rented/target
ulimit -n "$(ulimit -Hn)"
ARM="$1"
REPOSITORY=/home/ubuntu/git-policy-cli-rented/repository/package/git-policy/cli
mkdir --parents /home/ubuntu/bins
find "$REPOSITORY/src" -name '*.rs' -exec touch {} +
touch "$REPOSITORY/Cargo.toml"
if [ -f "$REPOSITORY/build.rs" ]; then touch "$REPOSITORY/build.rs"; fi
cd "$REPOSITORY"
echo "BUILD: $(date --iso-8601=seconds) starts the $ARM release build"
cargo build --locked --offline --release --bin monochromatic-git-policy-cli
cp /home/ubuntu/git-policy-cli-rented/target/release/monochromatic-git-policy-cli "/home/ubuntu/bins/$ARM"
echo "BUILD: $(date --iso-8601=seconds) kept the $ARM binary"
ls -l /home/ubuntu/bins
