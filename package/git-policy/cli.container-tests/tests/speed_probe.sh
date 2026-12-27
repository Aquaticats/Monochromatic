#!/bin/bash
set -euo pipefail

ROOT=$(pwd)
WRAPPER="$ROOT/package/git-policy/cli/target/debug/monochromatic-git-policy-cli"
COUNTER="$ROOT/package/test-harness/core/src/count-disk-work-for-a-test-in-another-language.ts"
NODE_BIN=$(command -v node)
PARSER="$ROOT/package/git-policy/cli.container-tests/tests/speed_parse_counts.py"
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
  local err="$SCRATCH/counter-$label.err"
  (
    cd "$repo"
    env -i PATH=/usr/bin:/bin HOME="$home" XDG_RUNTIME_DIR="$runtime" \
      GIT_CONFIG_NOSYSTEM=1 GIT_CONFIG_GLOBAL="$SCRATCH/gitconfig" \
      GIT_AUTHOR_NAME=Fixture GIT_AUTHOR_EMAIL=fixture@example.invalid \
      GIT_COMMITTER_NAME=Fixture GIT_COMMITTER_EMAIL=fixture@example.invalid \
      "$NODE_BIN" "$COUNTER" --what "$label" --folder "$repo" --must-open "$repo/.git/HEAD" -- "$@" \
      >"$SCRATCH/counter-$label.out" 2>"$err" || true
  )
  echo "$label $(python3 "$PARSER" < "$err")"
  sed -n '1,8p' "$err" | sed 's/^/  ERR /'
}

run_case() {
  local name="$1" files="$2" branches="$3" worktrees="$4"
  for command in status commit; do
    for arm in wrapper real; do
      local repo="$SCRATCH/repo-$command-$name-$arm"
      make_repo "$repo" "$files" "$branches" "$worktrees"
      if [ "$command" = commit ]; then
        printf 'changed\n' > "$repo/file-00001"
      fi
      local runtime="$RUNROOT/$command-$name-$arm"
      local home="$SCRATCH/home-$command-$name-$arm"
      mkdir -p "$runtime/monochromatic-git-policy-cli" "$home"
      if [ "$command" = status ]; then
        if [ "$arm" = wrapper ]; then
          count_run "$command-$name-$arm" "$repo" "$runtime" "$home" "$WRAPPER" status --short
        else
          count_run "$command-$name-$arm" "$repo" "$runtime" "$home" /usr/bin/git status --short
        fi
      else
        if [ "$arm" = wrapper ]; then
          count_run "$command-$name-$arm" "$repo" "$runtime" "$home" bash -ec 'cd "$1"; "$2" commit --quiet --message=update -- file-00001; rc=$?; "$2" monochromatic-git-policy-cli service stop >/dev/null 2>&1 || true; exit $rc' _ "$repo" "$WRAPPER"
        else
          count_run "$command-$name-$arm" "$repo" "$runtime" "$home" bash -ec 'cd "$1"; exec /usr/bin/git commit --quiet --message=update -- file-00001' _ "$repo"
        fi
      fi
    done
  done
}

run_case small 8 1 0
run_case branches 8 400 0
run_case worktrees 8 1 32
