#!/usr/bin/env bash
# F: an add run from a bare repository, whose top level holds an invalid settings file.
# Fixture: a bare clone of <scratch>/fixture/two under <scratch>/fixture/two-bare.git.
set -u
S=/home/user/temp/agent/git-policy-cli-the-worktree-place-page-is-revised-against-its-first-gate-read-with-the-refusal-examined-as-a-policy-scratch
export HOME="$S/run-home"
export XDG_RUNTIME_DIR="$S/run-runtime"
unset DBUS_SESSION_BUS_ADDRESS
BAD='{
  // a key the schema does not accept
  "worktrees": { "place": ".claude/worktrees" }
}'

printf '\n== F1: make a bare clone ==\n'
cd -- "$S/fixture" || exit 9
git clone --quiet --bare two two-bare.git 2>&1
printf 'F1 exit %s\n' "$?"

printf '\n== F2: an invalid settings file at the bare repository top level, add from it ==\n'
cd -- "$S/fixture/two-bare.git" || exit 9
printf '%s\n' "$BAD" > monochromatic-git-policy-cli.config.jsonc
git worktree add ../outside-d/topicF -b topicF 2>&1
printf 'F2 exit %s\n' "$?"

printf '\n== F3: remove the invalid file, add from the bare repository again ==\n'
rm -- /home/user/temp/agent/git-policy-cli-the-worktree-place-page-is-revised-against-its-first-gate-read-with-the-refusal-examined-as-a-policy-scratch/fixture/two-bare.git/monochromatic-git-policy-cli.config.jsonc
git worktree add ../outside-d/topicF2 -b topicF2 2>&1
printf 'F3 exit %s\n' "$?"
