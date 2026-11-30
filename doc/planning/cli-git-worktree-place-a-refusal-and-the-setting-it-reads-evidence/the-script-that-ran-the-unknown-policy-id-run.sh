#!/usr/bin/env bash
# G: an older/newer wrapper meeting a settings file that names a policy id it does not know.
# Fixture: <scratch>/fixture/two (main checkout).
set -u
S=/home/user/temp/agent/git-policy-cli-the-worktree-place-page-is-revised-against-its-first-gate-read-with-the-refusal-examined-as-a-policy-scratch
export HOME="$S/run-home"
export XDG_RUNTIME_DIR="$S/run-runtime"
unset DBUS_SESSION_BUS_ADDRESS

printf '\n== G1: a listed policy id this wrapper does not know, add from the main checkout ==\n'
cd -- "$S/fixture/two" || exit 9
printf '{\n  // the shape the policy option would take\n  "policies": { "worktree-place": ["error", { "place": ".claude/worktrees" }] }\n}\n' > monochromatic-git-policy-cli.config.jsonc
git worktree add ../outside-d/topicG -b topicG 2>&1
printf 'G1 exit %s\n' "$?"

printf '\n== G2: the same file, a read-only command in the same checkout ==\n'
git status --short 2>&1
printf 'G2 exit %s\n' "$?"

printf '\n== G3: remove the settings file ==\n'
rm -- /home/user/temp/agent/git-policy-cli-the-worktree-place-page-is-revised-against-its-first-gate-read-with-the-refusal-examined-as-a-policy-scratch/fixture/two/monochromatic-git-policy-cli.config.jsonc
printf 'G3 exit %s\n' "$?"
