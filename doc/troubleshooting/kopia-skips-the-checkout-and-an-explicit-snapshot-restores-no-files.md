# Kopia skips the checkout and an explicit snapshot restores no files

Note 2026-12-15T18:56:48-05:00:
`toolchain.lock.json` is now `chromapm.lock.json` (renamed on 2026-12-14 in `f6f0e0ef8b`);
the list in "Check actual tracked paths" records the snapshot made on 2026-12-13.

Codex checked this workstation at 2026-12-13T07:45:54+00:00.
This report is unapproved.
[Excluding the entire checkout][exclusion] is deliberate.
Keep the live policy and schedule intact.
Do not count this job as a recovery copy for a checkout migration.

## Symptom

The configured repository still lists copies of `Monochromatic`.
Its newest checkout snapshot ended at `2026-11-09T05:04:08.860282204Z`.
The [independent restore sample][sample] checked files from this older copy.

With the same checkout policy reproduced in a private repository,
`kopia snapshot create --all` backed up a neighboring source and skipped the checkout.
`kopia snapshot create "$HOME/Monochromatic"` exited successfully.
Its new snapshot restored an empty directory with zero failed files.

## Root cause

The installed service executes the toolchain exposure of Kopia `0.23.1` at
`~/.local/share/monochromatic-dev/toolchain-global/exposure/kopia`.
The service starts `snapshot create --all` after `/usr/bin/mountpoint --quiet /mnt/pcloud`.
The timer was disabled and inactive.
The parent was not a mount when checked.
Mounting only the configured repository's child path failed the preflight in isolation.
Mounting the parent passed it.

A read-only connection with automatic maintenance and actions disabled established the effective policy.
The repository client's hostname differs from the operating system hostname.
The client's host and account match all 51 checkout records.
The source inventory had no other source at the account's home,
the filesystem root or inside this checkout.
On the exact checkout the effective policy combined `scheduling.manual = true`
with `files.ignore = ["*"]` and `files.ignoreDotFiles = [".kopiaignore"]`.

The installed build and the source at tag `v0.23.1` identified commit
`72ec08fd8edb86c67ed27099bf1b955e1f308ffa` of `kopia/kopia`.

- In `cli/command_snapshot_create.go` lines 421 to 455,
  `snapshot.ListSources(ctx, rep)` supplies known sources.
  `shouldSnapshotSource` tests the repository client's host and account,
  then requires `!policy.IsManualSnapshot(policyTree)`.
- An explicit source bypasses that selection.
  In `fs/ignorefs/ignorefs.go` lines 41 to 60 and 360 to 386,
  `for _, rule := range fp.IgnoreRules` sets up the matchers.
  `m.Match(trimLeadingCurrentDir(path), e.IsDir())` still applies to each entry.
  The wildcard excluded all contents.
- In the same file at lines 69 to 74 and 369,
  `fp.OneFileSystem.OrDefault(false)` permits crossing by default.
  The enabled restriction requires `e.Device().Dev == parent.Device().Dev`.
  This cannot include anything excluded by a name filter.

These facts explain the reproduced behavior.
The date of the last snapshot alone cannot identify why a historical service run stopped.

## Verification

Use the installed executable in a disposable account with a fresh local filesystem repository.
The following commands use the isolated account's `HOME`,
including a fixture checkout.
Never set a policy on the live connection to run this check.

```bash
# Private guest with Kopia and a disposable repository
set -eu
root="$HOME/Monochromatic"
other="$HOME/snapshot-control"
test ! -e "$root"
test ! -e "$other"
test ! -e "$HOME/fixture-storage"
mkdir --mode=0700 "$root" "$other" "$HOME/fixture-storage"
export KOPIA_PASSWORD="$(head --bytes=32 /dev/urandom | base64)"
export KOPIA_USE_KEYRING=false
kopia repository create filesystem --path="$HOME/fixture-storage"
printf 'original\n' > "$root/Cargo.lock"
printf 'neighbor\n' > "$other/witness"
kopia snapshot create "$root"
kopia snapshot create "$other"
kopia policy set --manual '--add-ignore=*' "$root"
kopia policy show "$root" --json
kopia snapshot list --all --show-identical --incomplete --json
printf 'new bytes\n' > "$other/witness"
kopia snapshot create --all
kopia snapshot list --all --show-identical --incomplete --json
kopia snapshot create "$root"
kopia snapshot list --all --show-identical --incomplete --json
```

Read each source by its full path.
Take the newest `rootEntry.obj` by `endTime` for the intended source,
then run `kopia snapshot restore "$object" "$HOME/unused-destination"` with a fresh destination.
Verify the restored contents against the source.
Codex reran these commands in a fresh account at 2026-12-13T08:02:07+00:00.
The newest checkout restore was empty and the neighboring file held the new bytes.
In a separate run with prior history,
all six checkout snapshot IDs stayed identical through the service command.
The neighboring source advanced from one snapshot to two and its changed bytes matched.
With just the wildcard in effect the checkout acquired a new empty snapshot through `--all`.
With both rules the explicit request alone added an empty checkout snapshot.

### Test traversal on two filesystems at 2026-12-13T07:51:58+00:00

Codex used an isolated mount namespace and local repository without networking.
A read-only hourly ZFS copy of `.github/workflows` supplied 16 files at a nested worktree mount.
The fixture had the checkout's actual `.kopiaignore` and a same-device control.
Only the traversal tests used an included source.

- With the default traversal,
  all 16 nested files and seven others restored.
- With `--one-file-system=true`,
  all seven others restored and the nested mount was skipped.
  With that same policy the same-device folder restored its file.
  Returning to unrestricted traversal restored all 23 files.
- The local `*.lock` rule also excluded `package/git-policy/cli/Cargo.lock`.
  Removing just that line from the fixture restored the exact lockfile.
  Reinstating it omitted the lockfile again.
  Both the same-device file and the package manifest survived all these trials.

### Check actual tracked paths at 2026-12-13T07:50:11+00:00

Codex read the [saved Git tree][tree] from the hourly home snapshot.
A fresh directory held only those paths with their working contents.
This omitted Git administration,
untracked files,
the ignored root `.kopiaignore` and nested worktrees.
The copy retained the owner execute bit and used private modes.
An explicit snapshot of this staged source in the isolated repository restored 36,304 regular files
and 2,531 symbolic links.
All 955,075,674 regular file bytes,
139 owner execute bits and all link targets matched the saved working tree.
The comparison rejected altered bytes and an inverted execute bit before checking the restored files.

All 45 tracked `.lock` files restored.
Git object checks matched 34,554 regular blobs and 1,746 expanded Git LFS objects.
The other regular files matched their working versions in the snapshot.
They were `.idea/externalDependencies.xml`,
`.idea/mise.xml`,
`package/linter/monochromatic-lint.fuzz/seed/markdown/boundaries.md` and `toolchain.lock.json`.

## Verified workaround

For a pre-migration rehearsal use the [checkout recovery procedure][migration]
and verify a restore before switching datasets.
A disposable repository can validate the copy without uploading the checkout.
The tracked-file exercise only tests working contents.
The [encrypted guest rehearsal][guest] also checks Git administration,
configuration and a live clone.
Neither exercise supplies a new off-machine copy of this computer.

## What does not work

Checking whether Kopia is installed or whether old source records exist cannot prove current coverage.
Changing the traversal flag cannot override a manual-only policy or a wildcard.
Changing just a file rule with `policy set` can clear the manual setting in this build.
The isolated command printed `resetting manual snapshot field to false`.
In `cli/command_policy_set.go` line 121,
`setSchedulingPolicyFromFlags` also runs for file policy changes.
In `cli/command_policy_set_scheduling.go` lines 30 to 35 and 100 to 105,
omitting `--manual` takes the schedule branch that sets `sp.Manual = false`.
Set the intended schedule explicitly when testing changes in a disposable repository
and reread the effective policy before interpreting the next run.

## Upstream filing

Nothing to add upstream for the checkout exclusion.
The service follows the selected source policy.
The separate manual flag behavior is reproducible on this build and does not explain the live exclusion.

[exclusion]: ../decision/owner-answers-of-2026-11-05-to-2026-11-14-machine-housekeeping-and-tooling.md
[sample]: ../runbook/zfs-sanoid-coverage-and-the-space-guard.md
[tree]: ./apparmor-git-cannot-read-the-commit-in-an-hourly-checkout-snapshot.md
[migration]: ../runbook/zfs-checkout-migration-and-boot-setup.md
[guest]: ../../package/git-policy/cli/doc/zfs-startup-and-worktree-checks-on-the-current-kernel-2026-12-11.md
