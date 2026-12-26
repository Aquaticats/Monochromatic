# Release the system monitor from CI as GitHub pre-releases

## Status

Decided by the owner on 2026-12-26 between about 01:40 and 01:55 (-05:00),
through the question tool and in messages.
`.github/workflows/system-monitor-release.yml` builds a release,
and [the runbook](../runbook/release-the-system-monitor.md) says how to cut one.
How it is built is Claude's,
and open to the owner's veto.
Nothing is released yet.

## The owner's answers

- What counts as landed for [pull request 7314](https://github.com/Aquaticats/Monochromatic/pull/7314):
  "C,
  and install here."
  C was "Merge,
  install,
  publish releases".
- How the program behaves:
  "Accept as it is (Recommended)".
- Which untested parts block the merge:
  "Nothing".
- Which computers a release is built for:
  "Intel/AMD and ARM,
  64-bit (Recommended)",
  Linux only.
- The license Slint is used under:
  "Royalty-free,
  with a badge (Recommended)",
  as for the music player
  ([amendment of 2026-10-18](music-player-third-party-licenses.md#amendment-of-2026-10-18)).
- The first release:
  "Publish once the checks pass (Recommended)".
  The checks named in that answer:
  the tests pass on GitHub,
  the archive built there opens on the owner's computer,
  and its pool numbers match `zfs list`.
  A failed check stops the release.

Without being asked,
the owner added:

> State what's untested or cannot be tested in the README and release notes.

and later asked:

> On second thought:
> Does it really make sense to write limitations into release notes?

## Where the untested parts are written

**Written by Claude**,
as the answer to that question:
the list stands only in the README of `package/system-monitor/app`,
under "What is not tested".
The notes of a release have one line.
It says that the ARM build was never started on real hardware,
and links to that section at the release's own tag,
which records what was untested in exactly that version.
A list repeated in every release is read by nobody.

## The shape of a release

**Written by Claude**,
after [the IDE's releases](ide-releases.md),
whose reasons hold here too:

- A GitHub pre-release with the tag `system-monitor-v<version>`.
- One archive for each architecture,
  built on `ubuntu-24.04` and `ubuntu-24.04-arm`,
  with the program,
  its menu entry,
  its licenses and install notes.
- Published only after its own tests passed in the same run
  ([why](#the-tests-run-inside-the-release)),
  and after the built files were checked on a real computer
  ([why](#one-run-publishes-the-files-that-were-checked)).
- No crates.io:
  the crates it is built from are not there.

It differs from the IDE's in these points:

- The tests run inside the release,
  and no job waits for the push checks.

- The build is `cargo build --release --locked` on the runner and not in a container,
  because the program has no grammars or runtime folder to prepare.
- Slint is used under its Royalty-free license.
  The badge that license asks for stands in the notes before the downloads,
  because the program has no About screen.
- `0.1.0` was on `main` before the workflow was,
  so no push releases it.
  A push that raises the version in `package/system-monitor/app/Cargo.toml` starts the release of that version.

## The tests run inside the release

The owner wrote on 2026-12-26 at about 04:06 (-05:00):

> On publish - the publish workflow should include the tests directly
> and we shouldn't waste time and compute to run tests separately.

Until then a job named `proof` waited for the push checks to pass the released commit,
or started them on a branch of its own,
as [the IDE and the music player do](a-product-release-takes-a-commit-the-push-checks-passed.md).
In trial run 51924114304 it waited 13 minutes and no test ran,
while the whole Intel/AMD build took under 8.

**Written by Claude**,
how it is built now:

- The Intel/AMD leg of the `build` job runs the tests of every crate whose code is in the program,
  the window test included.
- The program's tests are built with the settings of the release,
  so each library is compiled once for both,
  and the window test starts the very program that is published.
  In trial run 51926643607 they still had the settings of development:
  compiling them took 6 minutes,
  for tests that run in under 5 seconds.
- The crate that asks ZFS is tested through `test.debug`,
  its Rust tests alone.
  Its `test` task also builds a container image for the checks of its own test machine.
  That took 3 minutes there and failed,
  because the Podman of Ubuntu 24.04 does not know `pull --policy`.
- The ARM leg runs no tests,
  as before.

## One run publishes the files that were checked

The owner also wrote that day,
about the rule `1GO` in `AGENTS.md`:

> And it should also prohibit running one part before running the whole anyway.

Until then a release was a dry run,
a check of its files on a real computer,
and a second run that tested and built everything again.
What was published was not what had been checked.

**Written by Claude**,
how it is built now:

- A real release tests and builds,
  then stops at the job `checked`.
- Its environment,
  `system-monitor-release`,
  asks for an approval.
  Whoever checked the files of that run gives it,
  a Claude session included:
  it says that the files were checked,
  not that the owner agreed to publish.
- After it,
  exactly those files are attested and published.
  A rejection ends the run and publishes nothing.
- A push that raises the version stops there too.
- A dry run needs no approval.
  It is for changes of the workflow itself.

## What was checked before the release

On 2026-12-26 the merged code read the pool of the owner's computer under ZFS 2.4.5.
`used` and `available` were the same numbers as those of `zfs list`,
to the byte,
and both Radeon cards were found.
The program compares the module's layout with that of OpenZFS 2.4.4,
so this also shows that 2.4.5 has the same one.
No window was opened in that check.
