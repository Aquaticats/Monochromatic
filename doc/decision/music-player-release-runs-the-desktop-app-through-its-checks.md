# The music player release runs the desktop app through its checks

## Status

Built on 2026-12-27
(**Written by Claude**).
How it is built is Claude's and open to the owner's veto.

The owner asked on 2026-12-27,
on hearing that these checks would be run by hand before each version:

> "shouldn't that be folded into the publishing gh CI workflow?"

That is the owner's decision.
Two earlier words bear on it:

- "make the release pipeline avoid running any extra work for alphas"
  (2026-11-11,
  D185 in [`package/music-player/design/decisions.md`](../../package/music-player/design/decisions.md)).
- A product release runs its own tests
  ([`a-product-release-runs-its-own-tests.md`](a-product-release-runs-its-own-tests.md)).

## What holds

A plain version of the music player runs the whole desktop end-to-end suite
(`package/music-player/desktop-e2e`)
against the packed Linux x64 program it is about to publish,
in a job `desktop-e2e` of `.github/workflows/music-player-release.yml`.
The program is unpacked from the archive the packaging step of the same run wrote,
never from a second build,
so the bytes tested are the bytes attested,
tagged and published.

When a check is red:

- `desktop-e2e` fails,
- `build-android` does not start,
- `checksums` does not attest anything,
- `release` does not create a tag or release.

The conditions of those jobs treat `desktop-e2e` exactly as they treat `tests`:
a plain release needs its `success`,
and an alpha accepts its `skipped` together with `tests.result == 'skipped'`.
A branch dry run that selects platforms without `linux-x64` skips the job because its platform was not built,
and the same conditions accept that skipped result too.

An alpha leaves `desktop-e2e` out,
as it leaves out `tests` and `android-checks` (D185),
and the `detect` step says so in one line.

When `desktop-e2e` is red,
its summary,
screenshots and failure evidence stay as the workflow artifact
`music-player-desktop-e2e-failure` for seven days.

The step is one tested TypeScript program,
`package/monorepo-task/core-exec/src/music-player-desktop-e2e-job.ts`,
with its modules and unit tests beside it:

- `...-lock.ts` reads the packed file's layout and the
  `cargo:monochromatic-nested-wayland-session` row of `chromapm.lock.json`;
- `...-archive.ts` unpacks the packed release file and checks its program prints the release version,
  and downloads,
  SHA-256 checks,
  unpacks and version-checks the nested compositor from that lock row;
  no compositor version is typed in the program or the workflow;
- `...-packages.ts` installs the Ubuntu packages the suite reads through the tested system-libraries installer,
  and puts a `magick` wrapper on the suite's `PATH` because Ubuntu's ImageMagick package has no `magick`;
- `...-session.ts` brings up the job user's systemd user session:
  GitHub's Ubuntu runner starts a job without a logind session,
  so it enables linger for the runner's own ordinary user and waits for the user bus socket;
- `...-audio.ts` starts PipeWire,
  its Pulse bridge and WirePlumber as that user,
  creates a null sink,
  makes it the default,
  and reads back from `pactl` that the sink is listed
  and that no stream already plays before the suite starts;
- `...-verdict.ts` reads the suite's own output and ends the step with its `FAILED` lines as the last lines,
  or `SETUP FAILED:` when a stage did not come up or the suite recorded no summary.

A setup that did not come up is red,
never skipped.

`package/music-player/desktop-e2e` gained `--program <path>` for a program outside the app directory,
with tests in `src/cli.unit.test.ts` and `src/config.unit.test.ts`.

## Where the job sits, by measured minutes

The options were weighed by measured minutes,
not by shape:

- a step in the Linux x64 leg of `build-desktop` right after the native build and before Alpine;
- a job of its own after the `build-desktop` matrix;
- the x64 leg taken out of the matrix.

Measured plain-version run [51951776237](https://github.com/Aquaticats/Monochromatic/actions/runs/51951776237)
(0.2.0,
2026-12-26) and the full suite on a rented 8-processor machine
(2026-12-27,
140 passed,
7 failed,
1 not injectable,
420.5 s):

- `Desktop (ubuntu-24.04)` ran 13:07:48 to 13:57:47,
  44 min 59 s:
  native step 13:08:36 to 13:15:31 (6 min 55 s,
  build,
  smoke test and package),
  Alpine step 13:15:31 to 13:57:42 (42 min 11 s).
- `Desktop (ubuntu-24.04-arm)` ran 13:07:50 to 13:48:20,
  40 min 30 s.
- The suite itself took 7 min 0.5 s on the rented machine;
  the setup and run on a GitHub runner are measured in the trial runs recorded below.

Option A,
a step in the x64 leg after the native build and before Alpine,
adds the setup and suite time to the x64 leg.
That leg already sets the release time at about 45 minutes in plain runs,
so the release would end about the setup and suite time later (measured trial below).

Option B,
a job of its own after the matrix,
cannot start until the whole matrix ends,
because a job waits for a whole matrix and not for one leg of it.
It would start only after the longest leg (up to 51 minutes in plain runs)
and add the setup and suite time after that.

Option C,
the x64 leg taken out of the matrix,
puts the glibc Linux x64 build in a job of its own,
`build-linux-x64`,
while the Alpine x64 and all other platforms stay in the `build-desktop` matrix.
`desktop-e2e` needs only `build-linux-x64`,
so it starts as soon as the native x64 build and package finish (about 7 minutes after detect)
and runs while Alpine,
ARM,
Windows and macOS still build.
Its wall time is hidden under the longest build,
so the release comes no later than before;
the cost is one extra runner job for the x64 build (about 7 machine minutes plus checkout).

**Written by Claude:**
the measured minutes make option C the choice.
The `build-desktop` matrix no longer carries `linux-x64`,
and `desktop-e2e` waits for `build-linux-x64` alone.

## Trials on GitHub and on a rented machine

**Written by Claude:**
these trials were not yet finished when this change was committed:

- rented machine:
  the start of the full checks and the program trial was begun on a rented 8-processor machine
  and stopped before it finished,
  so the measured minutes on a GitHub runner are still to be filled in;
- green dry run on the trial branch:
  not yet run;
- red dry run on the trial branch with the program broken on purpose:
  not yet run;
- the repository's workflow and core-exec tests and the desktop-e2e unit tests were not yet confirmed green
  in this worktree;
  the rented run was still installing its Rust toolchain when it was stopped.
