# Git status removes saved files named like locks

## Symptom

Codex reproduced this on an isolated repository at 2026-12-13T10:17:20+00:00.
The installed Git wrapper `0.6.1-alpha.93` and Git 2.56.1 returned zero for `git status --short`.
The wrapper printed a clearance naming a saved copy.
With the fixture path shortened,
the line began

```text
# package/git-policy/cli/src/waiting_your_turn_to_change_git_files/
# clearing_the_locks_left_by_processes_that_have_ended/abandoned_lock_words.rs
monochromatic-git-policy-cli: cleared <sample>/.git/cli-git/discarded/copy/topic.lock
```

The file and its companion `topic~pid.lock` were gone.
The fixture deliberately gave both the saved pair and a reference lock the same dead holder.
A filename alone did not supply that evidence.
Codex has no evidence of this loss in the person's checkout.
This investigation is unapproved.

## Root cause

The files cited here are in `package/git-policy/cli/src/waiting_your_turn_to_change_git_files/`
under `clearing_the_locks_left_by_processes_that_have_ended/`.
The source at `ca490d0bf5` has the new control and the old walk.

In `abandoned_locks.rs:242` to `248`,
the walk exempted one job queue and displaced package locks.
It did not recognize worktree copy records,
discarded files or the queues below linked worktrees.

```rust
// abandoned_locks.rs
if !in_refs
    && (SKIPPED_FOLDERS.contains(&name.to_string_lossy().as_ref())
        || child == jobs
        || (depth == 0 && name == DISPLACED_DIRECTORY))
{
    continue;
}
```

That let a saved file enter the list at `abandoned_locks.rs:257` to `258`.

```rust
// abandoned_locks.rs
if kind.is_file() && is_a_lock_name(entry.file_name().to_string_lossy().as_ref()) {
    found.push(entry.path());
```

Once the holder and file checks succeeded,
`abandoned_lock_proving.rs:343` removed the candidate and line 366 removed its verified companion.

```rust
// abandoned_lock_proving.rs
std::fs::remove_file(lock).ok()?;
```

```rust
// abandoned_lock_proving.rs
let _removed = std::fs::remove_file(pid_file.as_path());
```

The change in `07ba9f25dc`,
formatted at `991bd89ab4`,
checks a path relative to the Git directory before descending.
The check at `abandoned_locks.rs:286` to `288` remains inside the guard for paths outside `refs`.

```rust
// abandoned_locks.rs
|| child
    .strip_prefix(root)
    .is_ok_and(is_copy_storage_or_job_queue)
```

## Verification

Use the disposable controls on a filesystem with file creation times.

```sh
# package/git-policy/cli/mise.toml
mise run //package/git-policy/cli:native:test:host -- saved_files_and_linked_worktree_jobs_are_not_git_locks
mise run //package/git-policy/cli:native:test:binary:host -- a_dead_holder_only_clears_the_reference_lock_beside_a_saved_pair
```

At `ca490d0bf5`,
the test reported `only private copies and queues are outside the lock walk`.
The second control checks the bytes of both saved files and the absence of the reference lock and its PID file.

- For the released binary,
  an initial status in a disposable repository left a real process record.
  Codex waited for that process to exit and used its process number in each companion.
  The repeat checked that every companion's creation time was later than its lock's.
- For both the current and earlier names,
  the worktree copy directory,
  the discarded copy directory and the linked worktree's job queue all lost both files.
  Both runs left zero of those twelve files.
  The system call trace includes successful removals under both discarded directories.
- All seven reference locks with that proof were cleared.
  These included the same paths below `refs/heads` and a separate control branch.
- The executable from `1ad76c486e` retained all twelve saved files with the original device,
  inode and distinct contents.
  Eight remained at their exact paths.
  The normal migration renamed the other four with `.from-earlier-release`.
  Checking the old spelling alone would have reported a false loss.
  The same command cleared all seven genuine reference locks and their PID files.
- A read-only inventory of the main and linked Git directories covered 36,409 files under 113 private folders.
  The twelve names ending in `.lock` were displaced Cargo copies.
  None had a matching PID file.
  This inventory excludes the holder records themselves and cannot reconstruct previous losses.

## Check the published repair at 2026-12-13T10:46:49+00:00

Codex verified [release `0.6.1-alpha.94`][saved-pairs] and its installation.
The report awaits owner review.

The [release job][bump-saved-pairs] signed `b0891d4701`.
The [binary workflow][build-saved-pairs] ran its smoke checks on x86-64 and ARM64 Linux.
It skipped crates.io for this alpha.
Both archives passed the checksum and build attestation checks.
The x86-64 download kept the original device,
inode and contents of all twelve private files while clearing all seven reference locks.
Four preserved files moved to their migration names.

The toolchain change `aba34fc61b` matched a clean checkout's generated lock byte for byte.
It left the working change to `rumdl` out.
The global install changed one tool and kept 59.
The repository install reused all 69.
The running commit service answered and its executable matched the download.

### Observe the directory walk before Git starts

Codex traced the installed versions on this checkout with

```sh
# package/git-policy/cli/src/waiting_your_turn_to_change_git_files/
GIT_OPTIONAL_LOCKS=0 git status --short --untracked-files=no
```

Each trace counted `openat` calls with `O_DIRECTORY` before the first `execve` of `/usr/bin/git`.
This includes unsuccessful calls.
The same filter counted 1,411 calls on `.93` and 400 on `.94`.

- The saved worktree copies accounted for 479 calls on `.93`,
  the discarded copies for 307 and linked queues for 225.
  No call matched any of these groups on `.94`.
- The reference directories accounted for 49 calls under `.git/refs` and 28 under linked registrations on each version.
- Each wrapped command's standard output matched its direct Git control.
  These counts establish where the walk went.
  They do not measure elapsed time.

[saved-pairs]: https://github.com/Aquaticats/Monochromatic/releases/tag/monochromatic-git-policy-cli-v0.6.1-alpha.94
[bump-saved-pairs]: https://github.com/Aquaticats/Monochromatic/actions/runs/49098836900
[build-saved-pairs]: https://github.com/Aquaticats/Monochromatic/actions/runs/49098976625

## Verified workarounds

No workaround restored a removed copy in these checks.
Use the corrected program for the lock scan.
If a saved file has already disappeared,
look for a separate copy or snapshot before writing over the affected path.

## What does not work

A successful exit from `status` did not imply that saved files survived.
A test that only checked that the real reference locks disappeared would have passed on the affected release.

## Upstream filing artifact

Nothing to file upstream.
The wrapper chose the files and removed them before running Git.
