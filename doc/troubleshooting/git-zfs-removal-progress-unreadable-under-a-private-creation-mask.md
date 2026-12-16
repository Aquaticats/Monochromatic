# The ZFS removal records can lose their read bits under a private creation mask

## Symptom

At 2026-12-13T04:47:28+00:00 Codex checked the `.89` repair.
These findings await owner review.

Under `umask 0077` the staged folder record and the optional progress file were `0600`.
An ordinary account could not read the root record.
A subsequent open checks the exact mode.
File creation alone gave the writer no warning.

## Root cause

The kernel applies the process mask to the mode requested at creation.
The writer passed `0644` when opening the exclusive temporary file.
It did not set the final mode on the new descriptor.
A rename preserved the narrower mode.

Commit `7ada64c586` sets `0644` on that open descriptor before writing.
Failure takes the existing unpublished file path.
No process mask changes and no path is reopened to change its mode.
The root result folder stays owned by root and mode `0755`.
The staging folder stays private to the account at `0700`.

## Verification

- The mode controls at `0287518387` failed under `0077` before the change.
  Both `the_write_leaves_one_whole_record`
  and `the_first_stage_and_its_counter_are_published_before_anything_is_read` exposed the narrower mode.
  The focused Btrfs set then passed all 12 checks under each of `0077` and `0022`.
- On ZFS the syscall trace showed `fchmod` on the temporary descriptors.
  In a disposable guest the privileged writer controls also passed under `0077`.
  That trace showed the call for the JSON record and both progress publications.
- On an encrypted checkout the published x86-64 `.89` executable handled a real unmount under `0077`.
  Codex invoked the handler directly with the event daemon stopped.
  The trace showed the mode change before rename.
  The request and handler both succeeded.
  After this removal and one with the daemon,
  the account could read both root records and both empty stage directories had mode `0700`.
- These removals exercised real staging.
  They did not require the optional progress file.
  The separate writer test proves mode preservation only when creation succeeds.
  `ProgressFile::live` targets `/run/git-worktree-clone-mount-results`.
  The guest account could not write there.
  The detached child already treats that write as optional in `the_acts_the_child_makes.rs`.
  The receipt and the answer through the pipe are separate.

## Verified workarounds

The published [Git release][git] contains the fix.
Codex verified the installed file against the downloaded binary before copying it to the guest.
The checks used temporary folders on ZFS and Btrfs.
The host pool was left alone.

## What does not work

Setting `UMask=0077` on the daemon unit did not test a handler under that mask.
The guest trace showed `zed` changing its own mask to `0000`
and its child setting `0022`.
Giving the account write access to the root result folder would break the trust boundary
and is unnecessary for either fix.

## Upstream filing artifact

This was in the repository's writers.
The failing tests and the source repair are in the Git wrapper.
There is no external filing.

[git]: https://github.com/Aquaticats/Monochromatic/releases/tag/monochromatic-git-policy-cli-v0.6.1-alpha.89
