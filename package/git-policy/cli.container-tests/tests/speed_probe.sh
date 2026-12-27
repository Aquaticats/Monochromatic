#!/bin/bash
set -euo pipefail

ROOT=$(pwd)
WRAPPER="$ROOT/package/git-policy/cli/target/debug/monochromatic-git-policy-cli"
SCRATCH="${HOME}/temp/agent/speed-probe-$$"
RUNROOT="/run/gp-$$"
mkdir -p "$SCRATCH" "$RUNROOT"
SERVICE_PID=""

kill_service() {
  if [ -n "${SERVICE_PID:-}" ]; then
    kill "$SERVICE_PID" 2>/dev/null || true
    wait "$SERVICE_PID" 2>/dev/null || true
    SERVICE_PID=""
  fi
}

# Fetch the locked crates this machine's Cargo home lacks, then build the wrapper.
cargo fetch --locked --manifest-path package/git-policy/cli/Cargo.toml
cargo fetch --locked --manifest-path package/git-policy/cli.container-tests/Cargo.toml
pants --no-pantsd export-codegen //package/git-policy/cli:native.build

printf '[maintenance]\n\tauto = false\n' > "$SCRATCH/gitconfig"

instance_of() {
  python3 -c 'import os,sys; p=os.path.realpath(sys.argv[1]).encode(); h=0x6c62272e07bb014262b821756295c58d; prime=0x0000000001000000000000000000013b
for b in p:
    h ^= b; h = (h * prime) & ((1 << 128) - 1)
print(f"{h:032x}")' "$1"
}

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

start_service() {
  local repo="$1"
  local runtime="$2"
  mkdir -p "$runtime/monochromatic-git-policy-cli"
  local instance
  instance=$(instance_of "$repo/.git")
  local socket="$runtime/monochromatic-git-policy-cli/$instance.sock"
  local journal="$SCRATCH/journal-$(basename "$repo")"
  mkdir -p "$journal"
  local home="$3"
  mkdir -p "$home"
  (
    cd "$repo"
    env -i PATH=/usr/bin:/bin HOME="$home" XDG_RUNTIME_DIR="$runtime" \
      GIT_CONFIG_NOSYSTEM=1 GIT_CONFIG_GLOBAL="$SCRATCH/gitconfig" \
      GIT_AUTHOR_NAME=Fixture GIT_AUTHOR_EMAIL=fixture@example.invalid \
      GIT_COMMITTER_NAME=Fixture GIT_COMMITTER_EMAIL=fixture@example.invalid \
      "$WRAPPER" monochromatic-git-policy-cli service run \
      --journal "$journal" --instance "$instance" --path "$socket" \
      >"$SCRATCH/service.log" 2>&1
  ) &
  SERVICE_PID=$!
  for _ in $(seq 1 100); do
    if [ -S "$socket" ]; then return 0; fi
    sleep 0.05
  done
  echo "service did not start" >&2
  cat "$SCRATCH/service.log" >&2
  exit 1
}

count_run() {
  local label="$1" program="$2"; shift 2
  local repo="$1"; shift
  local runtime="$1"; shift
  local home="$1"; shift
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
      -e trace=open,openat,openat2,stat,lstat,newfstatat,statx,fstat,fsync,fdatasync,syncfs,sync_file_range,execve,execveat \
      "$program" "$@" >"$out" 2>"$err"
  )
  local opens stats syncs execs
  opens=$(grep -cE ' (open|openat|openat2)\(' "$trace" || true)
  stats=$(grep -cE ' (stat|lstat|newfstatat|statx|fstat)\(' "$trace" || true)
  syncs=$(grep -cE ' (fsync|fdatasync|syncfs|sync_file_range)\(' "$trace" || true)
  execs=$(grep -cE ' (execve|execveat)\(' "$trace" || true)
  echo "$label opens=$opens stats=$stats syncs=$syncs execs=$execs"
}

# Status at two sizes.
for size in small large; do
  if [ "$size" = small ]; then files=8; branches=4; worktrees=1; else files=400; branches=400; worktrees=32; fi
  for arm in wrapper real; do
    repo="$SCRATCH/repo-status-$size-$arm"
    make_repo "$repo" "$files" "$branches" "$worktrees"
    runtime="$RUNROOT/status-$size-$arm"
    home="$SCRATCH/home-status-$size-$arm"
    mkdir -p "$runtime/monochromatic-git-policy-cli" "$home"
    if [ "$arm" = wrapper ]; then
      start_service "$repo" "$runtime" "$home"
      count_run "status-$size-$arm" "$WRAPPER" "$repo" "$runtime" "$home" status --short
      kill_service
    else
      count_run "status-$size-$arm" /usr/bin/git "$repo" "$runtime" "$home" status --short
    fi
  done
done

# Commit one file at two sizes.
for size in small large; do
  if [ "$size" = small ]; then files=8; branches=4; worktrees=1; else files=400; branches=400; worktrees=32; fi
  for arm in wrapper real; do
    repo="$SCRATCH/repo-commit-$size-$arm"
    make_repo "$repo" "$files" "$branches" "$worktrees"
    printf 'changed\n' > "$repo/file-00001"
    runtime="$RUNROOT/commit-$size-$arm"
    home="$SCRATCH/home-commit-$size-$arm"
    mkdir -p "$runtime/monochromatic-git-policy-cli" "$home"
    if [ "$arm" = wrapper ]; then
      start_service "$repo" "$runtime" "$home"
      count_run "commit-$size-$arm" "$WRAPPER" "$repo" "$runtime" "$home" commit --quiet --message=update -- file-00001
      kill_service
    else
      count_run "commit-$size-$arm" /usr/bin/git "$repo" "$runtime" "$home" commit --quiet --message=update -- file-00001
    fi
  done
done
