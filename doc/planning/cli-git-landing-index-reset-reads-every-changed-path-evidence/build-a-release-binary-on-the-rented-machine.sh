set -eu
# package/git-policy/cli: one release build of the tree the rented machine already holds, kept under the arm's name.
# The pushed tree keeps the worktree's own file times, and a tree pushed after another arm's build is older than that
# build's outputs, so cargo would answer "up to date" and this script would keep the other arm's binary: every source
# of the crate is given the moment of this build first.
export HOME=~
export CARGO_HOME=~/.cargo
export RUSTUP_HOME=~/.rustup
export PATH=/opt/git/bin:~/.cargo/bin:/usr/local/bin:/usr/bin:/bin
export CARGO_TARGET_DIR=~/git-policy-cli-rented/target
ulimit -n "$(ulimit -Hn)"
ARM="$1"
REPOSITORY=~/git-policy-cli-rented/repository/package/git-policy/cli
mkdir --parents ~/bins
find "$REPOSITORY/src" -name '*.rs' -exec touch {} +
touch "$REPOSITORY/Cargo.toml"
if [ -f "$REPOSITORY/build.rs" ]; then touch "$REPOSITORY/build.rs"; fi
cd "$REPOSITORY"
echo "BUILD: $(date --iso-8601=seconds) starts the $ARM release build"
cargo build --locked --offline --release --bin monochromatic-git-policy-cli
cp ~/git-policy-cli-rented/target/release/monochromatic-git-policy-cli "~/bins/$ARM"
echo "BUILD: $(date --iso-8601=seconds) kept the $ARM binary"
ls -l ~/bins
