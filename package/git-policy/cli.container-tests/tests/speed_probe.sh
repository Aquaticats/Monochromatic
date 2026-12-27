#!/bin/bash
set -euo pipefail

ROOT=$(pwd)
WRAPPER="$ROOT/package/git-policy/cli/target/debug/monochromatic-git-policy-cli"
SCRATCH="${HOME}/temp/agent/speed-probe-$$"
RUNROOT="/run/gp-$$"
mkdir -p "$SCRATCH" "$RUNROOT"

cargo fetch --locked --manifest-path package/git-policy/cli/Cargo.toml >/dev/null 2>&1
cargo fetch --locked --manifest-path package/git-policy/cli.container-tests/Cargo.toml >/dev/null 2>&1
pants --no-pantsd export-codegen //package/git-policy/cli:native.build >/dev/null

printf '[maintenance]\n\tauto = false\n' > "$SCRATCH/gitconfig"

make_repo() {
  local repo="$1" files="$2" branches="$3" worktrees="$4"
  mkdir -p "$repo"
  (
    cd "$repo"
    PATH=/usr/bin:/bin git init --quiet --initial-branch=main
    PATH=/usr/bin:/bin git config user.name Fixture
    PATH=/usr/bin:/bin git config user.email fixture@example.invalid
    for i in $(seq 1 "$files"); do
      printf 'line %s\n' "$i" > "file-$(printf '%05d' "$i")"
    done
    PATH=/usr/bin:/bin git add -A
    PATH=/usr/bin:/bin git commit --quiet --message=files
    for i in $(seq 1 "$branches"); do
      PATH=/usr/bin:/bin git branch "branch-$i"
    done
    for i in $(seq 1 "$worktrees"); do
      PATH=/usr/bin:/bin git worktree add --quiet --detach "$SCRATCH/wt-$(basename "$repo")-$i" HEAD
    done
  )
}

count_run() {
  local label="$1" repo="$2" runtime="$3" home="$4"
  shift 4
  local trace="$SCRATCH/trace-$label"
  local out="$SCRATCH/out-$label"
  local err="$SCRATCH/err-$label"
  (
    cd "$repo"
    env -i PATH=/usr/bin:/bin HOME="$home" XDG_RUNTIME_DIR="$runtime" \
      GIT_CONFIG_NOSYSTEM=1 GIT_CONFIG_GLOBAL="$SCRATCH/gitconfig" \
      GIT_AUTHOR_NAME=Fixture GIT_AUTHOR_EMAIL=fixture@example.invalid \
      GIT_COMMITTER_NAME=Fixture GIT_COMMITTER_EMAIL=fixture@example.invalid \
      strace -f --quiet=all -s 4096 -o "$trace" \
      -e trace=open,openat,openat2,stat,lstat,newfstatat,statx,fstat,fsync,fdatasync,syncfs,sync_file_range,execve,execveat,getdents64 \
      "$@" >"$out" 2>"$err"
  )
  local opens stats syncs execs listings
  opens=$(grep -cE ' (open|openat|openat2)\(' "$trace" || true)
  stats=$(grep -cE ' (stat|lstat|newfstatat|statx|fstat)\(' "$trace" || true)
  syncs=$(grep -cE ' (fsync|fdatasync|syncfs|sync_file_range)\(' "$trace" || true)
  execs=$(grep -cE ' (execve|execveat)\(' "$trace" || true)
  listings=$(grep -c ' getdents64(' "$trace" || true)
  echo "$label opens=$opens stats=$stats syncs=$syncs execs=$execs listings=$listings"
}

run_case() {
  local name="$1" files="$2" branches="$3" worktrees="$4"
  local repo="$SCRATCH/repo-$name"
  make_repo "$repo" "$files" "$branches" "$worktrees"
  printf 'changed\n' > "$repo/file-00001"
  local runtime="$RUNROOT/$name"
  local home="$SCRATCH/home-$name"
  mkdir -p "$runtime/monochromatic-git-policy-cli" "$home"
  count_run "$name" "$repo" "$runtime" "$home" bash -ec 'cd "$1"; "$2" commit --quiet --message=update -- file-00001; rc=$?; "$2" monochromatic-git-policy-cli service stop >/dev/null 2>&1 || true; exit $rc' _ "$repo" "$WRAPPER"
}

run_case small 8 1 0
run_case branches 8 400 0
run_case worktrees 8 1 32

echo "DIFF small branches"
python3 package/git-policy/cli.container-tests/tests/speed_diff.py "$SCRATCH/trace-small" "$SCRATCH/trace-branches"
echo "DIFF small worktrees"
python3 package/git-policy/cli.container-tests/tests/speed_diff.py "$SCRATCH/trace-small" "$SCRATCH/trace-worktrees"
