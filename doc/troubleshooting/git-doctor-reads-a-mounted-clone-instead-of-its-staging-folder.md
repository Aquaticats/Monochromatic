# Git wrapper 0.6.1-alpha.94 reports the mounted clone's permissions as a staging folder fault

Codex reproduced this on a disposable ZFS guest at 2026-12-13T10:50:07+00:00.
The fix and report await owner review.

## Symptom

In a checkout with a managed clone,
run `git monochromatic-git-policy-cli doctor`.
A removal that stopped after moving its clone can produce these lines together.
The folder in this guest was empty,
owned by the account and mode `0700` before the move.

```text
# Git wrapper 0.6.1-alpha.94, standard error
zfs: staging-folder: finding: mode: /home/ubuntu/.cache/monochromatic-git-policy-cli-staging-6368050681624432241 is mode 0755 and the design makes a staging folder 0700
zfs: staging-bind-propagation: pass: 2 staging bind(s) are private and bind their own folder
```

The `clone-state` finding correctly located the clone at the staging path.
Its files remained visible there.
The warning about the folder's mode came from the root of that clone.
A separate bind of another folder bearing the same name also produced the false ownership of the path.

## Root cause

All excerpts refer to `b0891d4701`.
Paths here start under `package/git-policy/cli/src/`.

The code collecting the report had the mount rows.
It passed only the paths and account to the staging folder reader.
See `the_machines_route_facts.rs:316` in
`extra_working_folders_for_one_project/printing_the_zfs_route_section_from_one_gather_of_facts/`.

```rust
// the_machines_route_facts.rs:316
the_staging_facts(places, account);
```

For each name the reader looked through the mount at the path.
See `the_staging_folders_read.rs:212` in
`the_doctor_report_of_your_setup/the_facts_of_this_machine_the_zfs_route_report_reads/`.

```rust
// the_staging_folders_read.rs:212
state: the_path_state(path.as_path()),
empty: holds_no_entry(path.as_path()),
```

The mode test then judged those permissions.
The propagation report counted the matching mounts and credited each with binding its own folder.
See `staging_folder_checks.rs:180` and `staging_folder_checks.rs:335` in
`the_doctor_report_of_your_setup/the_doctor_report_of_the_zfs_route/`.

```rust
// staging_folder_checks.rs:180
if *mode != STAGING_FOLDER_MODE {
```

```rust
// staging_folder_checks.rs:335
"{} staging bind(s) are private and bind their own folder",
```

## Verification

Run the regression from `28470f736f` or a descendant that has it.

```sh
# package/git-policy/cli/mise.toml
mise run //package/git-policy/cli:native:test:host -- a_staged_clone_hides_the_folders_permissions_and_entries
```

The real guest used a private mount namespace and disposable copies of the registrations and cache.
A private bind exposed the `0700` staging folder.
Moving the `0755` clone onto the bind produced the warning.
Moving the clone back restored a pass with the original staging inode and mode.
The original namespace retained its mount ID,
dataset and protected file contents.
Reversing the two mount rows in the source test checks that printed order does not decide the answer.

### Check the fix at 2026-12-13T11:22:09+00:00

Codex verified the failure and the repair in a disposable guest.
This result awaits owner review.

The first regression check at `28470f736f` failed on the covered folder.
At `25343c2d00` the follow-up with a different directory of the same name also failed.
The published `0.6.1-alpha.95` binary passed both cases on OpenZFS `2.4.4-1`.

- The bind of the staging directory onto itself passed.
  A bind of a different directory with the same name gave `unknown`.
- A shared mount was still a propagation finding.
  With a private clone stacked on the bind the folder became `unknown`,
  and the two private mount rows passed the propagation check.
- A neighbouring invalid name was still a finding.
  Moving the clone back restored the original passing directory.
  Its device,
  inode and mode agreed.
  The mount ID and source outside the test namespace and the protected file checksums agreed too.

The [guest record](../../package/git-policy/cli/doc/zfs-startup-and-worktree-checks-on-the-current-kernel-2026-12-11.md)
separates the original observation from the released result.

## Verified workarounds

Use `findmnt` on the exact directory named by `clone-state`.
This inspection changes no mount and proves only what this namespace currently shows.

```sh
# Read the guest path from the diagnostic. Substitute the GUID of the affected clone.
findmnt --mountpoint "$HOME/.cache/monochromatic-git-policy-cli-staging-6368050681624432241" \
  --output SOURCE,PROPAGATION
```

The guest showed both the clone and its private bind.
The folder's permissions could be checked again once the clone was back at its slot.

## What does not work

A private mount can hide a different folder.
Using the last component of the mount root also fails when a different directory has the same name.
Changing the visible permissions would change the clone.
Leave its files and registration in place.

## Upstream filing artifact

The reader and its diagnostic belong to this repository.
There is no external filing.
