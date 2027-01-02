# A release of the music player builds, tests and publishes, and nothing else

The owner,
on 2027-01-01:
"My impression:
Even the music player shouldn't need these scripts.
Maybe we are overcomplicating the release process too."

Asked how much a release should do besides that,
the owner chose "1.
Build,
test,
publish (Recommended)".
Asked which files it should carry,
the owner chose "3.
All of them,
as today",
against the recommendation to leave out Alpine and the Windows build without Microsoft's toolchain.

## What the first answer says

What the option named:

- Each file is made by one task of the app itself,
  which also works on the owner's computer.
- The release calls these tasks,
  runs the app's tests,
  writes the checksums and publishes.
- Signing,
  the license check and the version rule stay.
- The long desktop tests run at night and before landings,
  no longer inside the release.
- When a packed file does not start although its tests are green,
  the owner or a user notices it first.
  The owner accepted that.
- Nothing changes before the alpha planned for 2027-01-02 is out.

So these go:
choosing by program which systems a partial dry run builds,
comparing the list of files in three places,
starting each packed file in a made-up desktop session,
downloading everything again after publishing,
and trimming caches by program.

This replaces what
[the release decision](music-player-releases.md)
and [the release runs its own tests](a-product-release-runs-its-own-tests.md)
say about those parts for the music player.

## What was found

127 files with 36,300 lines,
all written in December 2026,
12,800 of them code that runs,
beside 1,072 lines of workflow.
95 are programs,
the others their tests.

GitHub still held 138 runs of the release since 2026-10-23.
22 had failed.
Read from their logs,
**Written by Claude**:

- about ten failed on the app's ordinary tests
- nine on the release machinery itself:
  a program it had forgotten to check out,
  `podman` missing on the runner,
  a path too long for Windows,
  a syntax error in the check of the published files
- two on a gate that is gone since
- one on something only a release check could see:
  the license notices did not name a crate (run 50708692187)

## How it came to this

- The linter allows two lines of shell in a workflow step,
  as the owner wants it,
  and its message named only a TypeScript program as the way out.
  One commit (d94668f405f) made 8,254 lines of programs and tests out of 1,298 lines of workflow.
  The message asks first now whether the step is needed.
- Every failure added a check and none ever left.
  The workflow had 742 lines on 2026-10-14 and 2,838 on 2026-12-03.
- Nobody asked whether a part was needed,
  not even when all of them were about to move into a package of their own.
  Rule `NDF` in `AGENTS.md` asks it now.
