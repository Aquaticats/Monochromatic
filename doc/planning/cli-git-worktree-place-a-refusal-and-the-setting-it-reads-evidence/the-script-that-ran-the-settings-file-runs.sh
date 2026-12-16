#!/usr/bin/env bash
# Which settings file an add reads: the one in the worktree the command runs in.
# Fixture: <scratch>/fixture/two (main checkout) and <scratch>/fixture/two-linked (branch other).
set -u
S=/home/user/temp/agent/git-policy-cli-the-worktree-place-page-is-revised-against-its-first-gate-read-with-the-refusal-examined-as-a-policy-scratch
export HOME="$S/run-home"
export XDG_RUNTIME_DIR="$S/run-runtime"
unset DBUS_SESSION_BUS_ADDRESS
BAD='{
  // a key the schema does not accept
  "worktrees": { "place": ".claude/worktrees" }
}'

step () { printf '\n== %s ==\n' "$1"; }

step "E1 control: no settings file anywhere, add from the main checkout"
cd -- "$S/fixture/two" || exit 9
git worktree add ../outside-d/topicE1 -b topicE1 2>&1
printf 'E1 exit %s\n' "$?"

step "E5a: an invalid settings file in the main checkout, add from the main checkout"
printf '%s\n' "$BAD" > monochromatic-git-policy-cli.config.jsonc
git worktree add ../outside-d/topicE5a -b topicE5a 2>&1
printf 'E5a exit %s\n' "$?"

step "E5b: the main checkout still holds the invalid file, add from the linked worktree (branch other)"
cd -- "$S/fixture/two-linked" || exit 9
git worktree add ../outside-d/topicE5b -b topicE5b 2>&1
printf 'E5b exit %s\n' "$?"

step "E2a: the invalid file removed from the main checkout, added to the linked worktree"
cd -- "$S/fixture/two" || exit 9
rm -- /home/user/temp/agent/git-policy-cli-the-worktree-place-page-is-revised-against-its-first-gate-read-with-the-refusal-examined-as-a-policy-scratch/fixture/two/monochromatic-git-policy-cli.config.jsonc
cd -- "$S/fixture/two-linked" || exit 9
printf '%s\n' "$BAD" > monochromatic-git-policy-cli.config.jsonc
git worktree add ../outside-d/topicE2a -b topicE2a 2>&1
printf 'E2a exit %s\n' "$?"

step "E2b: the linked worktree holds the invalid file, add from the main checkout"
cd -- "$S/fixture/two" || exit 9
git worktree add ../outside-d/topicE2b -b topicE2b 2>&1
printf 'E2b exit %s\n' "$?"

step "E2c: read-only command in the linked worktree, whose invalid file is present"
cd -- "$S/fixture/two-linked" || exit 9
git status --short 2>&1
printf 'E2c exit %s\n' "$?"

step "cleanup: remove the invalid file from the linked worktree"
rm -- /home/user/temp/agent/git-policy-cli-the-worktree-place-page-is-revised-against-its-first-gate-read-with-the-refusal-examined-as-a-policy-scratch/fixture/two-linked/monochromatic-git-policy-cli.config.jsonc
printf 'cleanup exit %s\n' "$?"
