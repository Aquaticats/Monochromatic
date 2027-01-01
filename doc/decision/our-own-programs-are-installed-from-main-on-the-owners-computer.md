# Our own programs are installed from `main` on the owner's computer

**Written by Claude**.
The decision is the owner's.

## What the owner said

On 2026-12-31 about 12:44,
on the plan of `mvm` in Rust:

> "a built program needs a release each time" - not necessarily true.

On 2026-12-31 about 14:20,
when a session had written that two repairs of the Git wrapper reach their computer with the next release:

> What?
> With next release?
> Didn't we just talk about this and say it's fine to install from source?

On 2027-01-01 at 15:13,
asked whether a new version of `cargo-shadow` may be released now or with the next changes:

> cargo-shadow:
> with the next changes.
> But we don't need a release to be able to use the latest commit.

## What follows

- A repair that is on `main` and tested is installed on the owner's computer from `main`.
  It does not wait for a release.
- A release is for people who have no checkout.
  When to release stays as `AGENTS.md` says it.
- The same holds for machines `mvm` rents:
  they are ours,
  so they use what is on `main` and wait for no release either.
- `cargo-shadow` is released together with its next changes,
  and nobody asks again before those are in.
- What needs the owner's key stays theirs:
  the copy of the Git wrapper that root runs is replaced only when its part changed,
  with one touch ([why](owner-answer-of-2026-12-30-on-version-153-and-the-part-that-runs-as-root.md)).

## How it is done for the Git wrapper today

This part is Claude's choice.

1.  GitHub builds the program from `main` and runs the tests of a release,
    as a rehearsal that publishes nothing:
    `pants --no-pantsd run //package/git-policy/cli:native.release -- --dry-run --build-and-test-only --ref main <from> <to> '<note>'`.
    The word `--build-and-test-only` leaves out the ZFS suite and the release check,
    which take about twenty machines and would make the check of `main` wait.
    Omit the word when the ZFS suite or the release check has not run for what is new since the last installed version.
    The run keeps the built archive for a day.
2.  The program goes into the folder chromapm keeps for the locked version,
    in a folder of its own beside the released one:
    `<version folder>/monochromatic-git-policy-cli-<version>-from-main-<commit>/monochromatic-git-policy-cli`.
    Anywhere else `gh` cannot start it,
    because the AppArmor rule for Git (`/etc/apparmor.d/local/git`) allows the program only there.
3.  In the version folder the program is a link.
    That one link is switched to the new program,
    by its path relative to the version folder.
    The released file stays,
    so the way back is the same step.
4.  After the switch these are tried in the repository:
    `git monochromatic-git-policy-cli zfs-root --version`,
    `gh run list --limit 1`,
    and a new worktree with a commit in it.
    On 2026-12-31 the first program lay in a folder outside,
    `gh` was not tried,
    and it failed for every session for four minutes.

A `chromapm install` does not undo it,
because it leaves a complete version folder as it is.
The next version in the lock replaces it by itself.

A command of chromapm for these steps is being built.
