# AppArmor's `git` profile denies the Git wrapper's built-file rebuild folder, so every merge that conflicts only in built files fails

Written by a Claude Code session on 2026-12-19 from its own run on this workstation:
`apparmor 5.0.2-2`,
`apparmor.d 0.4918.0-2`,
`git 2.56.1-2`,
the `git` profile in enforce mode.

## Symptom

A merge whose only conflict is a file listed under `builtFiles` in `monochromatic-git-policy-cli.config.jsonc`
(`sandbox-deps.json` here) stops with Git's own conflict message,
after one line from the wrapper:

```text
[builtFilesConflict] git merge: rebuilding built files failed: its build folder could not be made: git read-tree failed: fatal: Unable to create '~/.local/state/monochromatic-git-policy-cli/scratch/built-files-<id>.index.lock': Permission denied
CONFLICT (content): Merge conflict in sandbox-deps.json
```

The landing command `land-a-finished-branch-onto-main-one-at-a-time` prints only `NOT merged: conflicts` for it.
The audit log holds one denial per attempt:

```text
# /var/log/audit/audit.log, 2026-12-19T00:58:58 and after
apparmor="DENIED" operation="mknod" profile="git" name="~/.local/state/monochromatic-git-policy-cli/scratch/built-files-<id>.index.lock" comm="git" requested_mask="c"
```

## Root cause

The wrapper rebuilds conflicted built files in a private folder of its own scratch directory
(`package/git-policy/cli/src/merging_without_touching_your_files/reading_the_checkout_where_a_merge_or_pull_would_write/built_files_in_conflict_folder.rs`,
lines 337 to 339):

```rust
// package/git-policy/cli/src/merging_without_touching_your_files/reading_the_checkout_where_a_merge_or_pull_would_write/built_files_in_conflict_folder.rs
        root: scratch.join(format!("built-files-{name}")),
        index: scratch.join(format!("built-files-{name}.index")),
        state: scratch.join(format!("built-files-{name}-mise-state")),
```

It runs `git read-tree` into that private index and `git checkout-index` into that folder,
and both run under the `git` profile.
The profile's local rules allowed only numbered names in that scratch directory
(`/etc/apparmor.d/local/git`,
lines 83 and 84):

```text
# /etc/apparmor.d/local/git
owner @{HOME}/.local/state/monochromatic-git-policy-cli/scratch/ r,
owner @{HOME}/.local/state/monochromatic-git-policy-cli/scratch/#@{int} rw,
```

So creating `built-files-<id>.index.lock` was refused.
After a first rule for `built-files-*.index{,.lock}`,
one more name was refused at 01:01:59:
`built-files-<id>.index~pid.lock`,
which the widened rule in section "Verified workarounds" covers.

## Verification

The same merge was repeated in a throwaway worktree of `main`
(`git merge --no-ff --no-edit feat/probe-again-the-test-harness-and-file-edit-libraries`):

- Before the rules,
  at 01:00:17,
  it failed at `git read-tree` with the denial in section "Symptom".
- After the first rule,
  at 01:01:59,
  the wrapper made its build folder and ran the rebuild task `//package/monorepo-task/pants-build:write:sandbox-deps`,
  which then failed on its own:
  `Error: cannot find installed @fastly/cli@17.2.0 for package/ssg/aquati.cat/fastly-serve`.
  That failure is the generator's,
  not AppArmor's:
  the fresh folder holds no installed `node_modules` for most packages,
  and the agent `the-sandbox-deps-file-holds-only-what-the-lockfile-decides` was told to make the task work there.

Not yet seen:
a merge whose rebuild task succeeds under the widened rule.

## Verified workarounds

Lines appended to `/etc/apparmor.d/local/git` on 2026-12-19,
then `sudo apparmor_parser --replace /etc/apparmor.d/git` (exit 0);
the file before them is kept as `/etc/apparmor.d/local/git.before-the-built-files-rule-2026-12-19`:

```text
# /etc/apparmor.d/local/git, lines 195 to 197
owner @{HOME}/.local/state/monochromatic-git-policy-cli/scratch/built-files-*.index* rwlk,
owner @{HOME}/.local/state/monochromatic-git-policy-cli/scratch/built-files-*/ rw,
owner @{HOME}/.local/state/monochromatic-git-policy-cli/scratch/built-files-*/** rwlk,
```

Tradeoff:
any program confined as `git` may now write anything under a `built-files-` folder of the wrapper's own scratch directory,
which only the account itself can reach (`owner`,
mode `0700` on `scratch/`).
To undo,
copy the kept file back and reload the profile the same way.

## What does not work

- The first rule,
  `built-files-*.index{,.lock}`,
  missed Git's `built-files-<id>.index~pid.lock` name.

## Upstream filing decision

Nothing to file.
The denied paths are this repository's own wrapper's private scratch names,
which the `apparmor.d` profile cannot know;
the fix belongs in the local rules,
as for the earlier records under `doc/troubleshooting/apparmor-git-profile-*`.
`.out-of-scope/` was not consulted because no upstream report is drafted.
