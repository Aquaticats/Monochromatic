# `gh` 2.108.0 fails in every ZFS worktree, because the `git` AppArmor profile denies `/proc/<pid>/fdinfo`

## Status

Recorded on 2026-12-28 at about 02:05 (-05:00).
Written by Claude.
AppArmor 5.0.2,
apparmor.d 0.4918.0,
the `git` and `gh` profiles in enforce mode,
GitHub CLI 2.108.0 and the Git wrapper 0.6.1-alpha.149.
The rule that ends it is loaded on the owner's computer since 2026-12-28T03:19:31-05:00
(section "Verified workarounds").

## Symptom

A `gh` command that asks Git for the repository fails in a linked worktree that is a ZFS clone:

```text
failed to determine base repo: failed to run git: monochromatic-git-policy-cli: the worktree <path> is not mounted
(…) The mount request did not put the clone back within its bound
(whether the clone is mounted at its slot could not be read).
```

- It fails every time,
  in every such worktree.
- `git` typed in the same folder works,
  and the root helper's log shows the clone attached the whole time.
- `gh` in the main checkout works,
  and `gh --repo <owner>/<name>` works in the worktree,
  because neither makes the wrapper look at a clone's mount.

## Root cause

1. `gh` runs under its own profile and starts Git under the profile `git`:
   `/etc/apparmor.d/gh:24` is `@{bin}/git px,`,
   and `/etc/apparmor.d/local/gh` sends the wrapper's launchers there too with `px -> git`.
   A `git` typed in a terminal is unconfined.
2. For a worktree with a ZFS record the wrapper reads which mount its folder stands on,
   from the kernel's `fdinfo` of an open descriptor.
   `package/git-policy/cli/src/the_parts_that_run_as_root_and_the_scans_they_make/the_root_start_probe/probe_mount_calls.rs:195`:

   ```rust
   let path: String = format!("/proc/self/fdinfo/{fd}");
   ```
3. Neither `/etc/apparmor.d/git` nor `/etc/apparmor.d/local/git` has a rule for `fdinfo`,
   so the read is denied.
   Both allow `mountinfo`,
   `mounts` and the folder `fd/`.
4. Release 0.6.1-alpha.149 turns every failed reading into "is not mounted",
   which is the wrong half of the message.

An earlier reading of this failure was wrong.
It took it for a race:
`/proc/self/mountinfo` can leave out a standing mount while others go,
seen in 4 of 12,662 reads.
That happens,
but it does not explain a failure that comes every time and only under `gh`.

## Verification

Run in a ZFS worktree:

```sh
for file in /proc/self/mountinfo /proc/self/mounts /proc/self/fdinfo/0; do
  aa-exec -p git -- /usr/bin/head -c 40 "$file"
done
aa-exec -p git -- git remote --verbose
gh repo view --json name
```

- Works under the profile:
  `/proc/self/mountinfo`,
  `/proc/self/mounts`.
- Fails under the profile:
  `/proc/self/fdinfo/0` with "Permission denied",
  the wrapper with "is not mounted",
  and `gh repo view` with the message of the symptom (4 of 4 times,
  and once each in two other worktrees).
- Works without the profile:
  all of them,
  with `git remote --verbose` 4 of 4 times.

## Verified workarounds

- The rule in `/etc/apparmor.d/local/git`,
  loaded on 2026-12-28T03:19:31-05:00 with `sudo apparmor_parser --replace /etc/apparmor.d/git`:

  ```text
  owner @{PROC}/@{pid}/fdinfo/{,*} r,
  ```

  Tradeoff:
  a confined Git may read the descriptor facts of all of this account's own processes.
  Before it the audit log held the refusal
  (`profile="git" name="/proc/102310/fdinfo/4" comm="monochromatic-g" requested_mask="r"`);
  after it `aa-exec -p git -- /usr/bin/head -c 12 /proc/self/fdinfo/0`
  and `gh repo view` in a ZFS worktree both exited 0.
- Name the repository:
  `gh --repo <owner>/<name> …`,
  or run `gh` from the main checkout.
  Tradeoff:
  `gh` then knows nothing about the branch of the worktree,
  so commands that guess it need it as an argument.

- The wrapper's repair,
  in the release after `0.6.1-alpha.149`,
  for computers without the rule:
  after a failed reading it asks the kernel a second way (`statmount`),
  and it no longer calls a failed reading "not mounted".
  The ZFS guest test
  `an_apparmor_profile_denying_fdinfo_still_runs_status_and_commit_in_a_zfs_worktree_clone`
  loads a profile that denies `/proc/*/fdinfo`,
  shows that the denial is real,
  and runs `git status` and a commit in a worktree clone under it.
  On 2026-12-28 it was green with the repair and red without it,
  with the message of the symptom.
  Tradeoff:
  none known;
  the refused read still leaves its line in the audit log.

## What does not work

- Typing the command again.
  The message advises it,
  and the profile denies the next read as well.

## Upstream filing decision

Nothing to file:
apparmor.d wrote the profile for Git itself,
which does not read `fdinfo`,
and the program that does is this repository's wrapper.
