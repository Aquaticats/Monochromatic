# A product release takes a commit whose suites the push checks passed

## Status

Built on 2026-12-25
(**Written by Claude**).

That a release publishes only after its suites passed is the owner's:

- For the music player,
  "The required checks must stop publication in that run"
  ([the player's release decision](music-player-releases.md)).
- For the IDE,
  the answer of 2026-12-25 at about 04:12
  ([tests before publishing](ide-releases.md#tests-before-publishing)).

How it is built is not the owner's:
the coordinating Claude session chose D under "What was weighed" on 2026-12-25,
and the choices under "Choices made while building it" are Claude's and open to the owner's veto.

## The question

The IDE release ran none of the IDE's suites,
and the music player's Linux and Android files shipped without theirs.
The push checks run those suites for every change.
How does a release learn that they passed,
without running them a second time?

## What holds

`.github/workflows/ide-release.yml` and `.github/workflows/music-player-release.yml` have a `proof` job,
`package/monorepo-task/core-exec/src/product-release-proof.ts`.
The builds start beside it.
The jobs that attest and publish need it,
so nothing public or immutable is made of a commit that has not passed:
the `checksums` job attests every file,
the builds attest nothing,
and the `release` job publishes.

The job needs all of this passed:

- IDE:
  the Rust tests of `package/ide/app`.
- Music player:
  the Rust tests of `package/music-player/desktop-app`,
  of the other tested crates of the player,
  and of every crate they reach through `path =` entries;
  and the Android host checks (`music-player-android-app`).

A suite counts as passed from a push run of `main`,
or from a manual run of the released commit,
that tested it as the commit holds it,
by the rule the push checks themselves use for what a change needs tested again.
A manual run counts only for the crates its record says it looked at.

- A suite already passed is not run again.
- A push run that is queued or in progress is waited for.
  A `pending` one may still be replaced by a newer push,
  so it is not.
- A suite no run passed,
  and none under way will,
  the job runs:
  it makes a branch `release-proof/<product>/<run>-<attempt>` at the released commit
  and starts `push-checks.yml` there with the checks and crates still open.
  Its own branch gives that run a concurrency group of its own,
  so it waits for no run of `main` and replaces none.
  The branch is removed however the job ends,
  and the run is cancelled when the release is.
- A red suite refuses the release,
  naming the suite and the run.
- A dry run does all of this,
  so it shows what a real release would do.
- The Windows,
  macOS,
  Alpine and Flatpak legs of the player's release run their own suites as before,
  because the push checks run on none of those.

The job holds `contents: write` and `actions: write`,
and no other job gained a permission.
The job's own token with `contents: write` creates and removes branches and tags
at a commit whose workflow files differ from the default branch's:
a branch head,
the head of `main` and older commits of `main`.
Without it the API answers `403`
([run 51757797934](https://github.com/Aquaticats/Monochromatic/actions/runs/51757797934),
2026-12-25).
No `workflows` permission is involved,
which a job's token cannot have.

## When GitHub refuses the branch

GitHub has refused a job's token new refs at some commits,
with `403 Resource not accessible by integration`,
and `gh release create` at the same commits
(measured with tags on 2026-10-26,
cause not found:
`doc/handover/slint-ide-0x.md`,
"THE 403").
The `proof` job then fails when it tries to make its branch,
says so,
and nothing is released.
A commit whose suites already passed needs no branch,
so there the refusal shows at publishing,
as it did before this job existed.
The way out in both cases is a newer commit of `main`.

A runner that dies takes the cleanup step with it,
and the branch stays.
It hurts no later release,
whose branch has another run and attempt in its name,
and `git push origin --delete <branch>` removes it.

## How much later a release comes

A release whose suites already passed waits about a minute,
mostly for the checkout.
One that has to start its tests was measured on 2026-12-25,
with dry runs at commits no run had tested:

- IDE
  ([run 51766564678](https://github.com/Aquaticats/Monochromatic/actions/runs/51766564678)).
  The builds took 24 minutes (x64) and 19 (arm64).
  The `proof` job took 29:
  2 of them planning the test run,
  11 waiting for a free runner and 15 testing.
  The release came 5 minutes later than its builds alone would have allowed.
  Without the wait for a runner the proof would have ended inside the builds.
- Music player
  ([run 51766589841](https://github.com/Aquaticats/Monochromatic/actions/runs/51766589841),
  the builds switched off).
  The `proof` job refused a red suite after 25 minutes.
  The test jobs ran 19 minutes (the Rust tests of 18 crates) and 21 (Android),
  beside each other,
  and were done 27 minutes after detection.
  A full release's longest build takes longer
  (61 minutes for Windows x64 in dry run 51723983874),
  so starting the tests would not delay it unless GitHub's runners are all taken.

## What the push checks pass, and what nobody runs

Read from the steps and logs of push run 51727000959 (commit `34f848695519`,
2026-12-24).
All of it on Linux x86_64.

Passed by the push checks:

- `//package/ide/app:test`:
  the library and integration tests without the `gui` feature.
- `//package/music-player/desktop-app:test`,
  and the `test` task of each other crate named under "What holds".
- The Android app's `test.native`,
  `test.unit.app`,
  `test.unit`,
  Clippy,
  detekt,
  Android Lint,
  and the build of the device test APKs.

Run by nobody,
so no release has them:

- The IDE's own tests in the program (`test.native`,
  `test.annotations-native`,
  `test.native.stress`),
  which need the `gui` feature,
  some of them a hardware GPU.
- The IDE's `cli_process` tests,
  compiled only with `gui`;
  its `test.bin`,
  `test.design` and `test.nextest-config`.
- The player's `desktop-app:test.e2e` and `desktop-app:test.release`.
- The Android app's tests on a device or emulator,
  which are built and not run.
- Tests marked `#[ignore]`.
- Anything of the IDE on ARM64,
  and anything of the player on ARM64 Linux with glibc,
  although both releases ship such files.

## What was weighed

The first build waited for a push run of `main` and refused when none could speak for the commit.
A push to `main` that arrives while a push run is under way replaces the run that waits behind it.
In the fourteen hours to 2026-12-25T02:28-05:00,
479 of the 500 newest push runs of `main` were replaced before they started.
For 120 of the replaced commits,
a quarter of them,
the next run that did start read the release's suites the same for 95 (IDE) and for 13 (music player).
So it would have refused most releases of the player for no fault of theirs.

- **A.**
  A push that raises a product's version gets a concurrency group of its own.
  Its run is never replaced.
  It goes against the owner's answer of 2026-12-18 that `main` has one whole run at a time and one waiting
  ([push runs on main finish](../planning/push-runs-on-main-finish.md)).
- **B.**
  The release runs the suites itself in jobs of its own.
  Push checks stay as they are,
  and each release workflow carries copies of the runner setup of two checks.
- **C.**
  A release takes the newest commit a push run passed.
  Cheapest in machine time,
  and it can ship what the changelog of the version does not name,
  in a release that cannot be changed.
- **D**,
  built.
  A release starts the push checks itself for what nothing else ran.
  The suites and their setups stay in one place,
  and the released commit is the one asked for.
  It costs machine time when `main` did not run the commit,
  one job that may write to the repository,
  and a second run of those suites when a later push run of `main` covers the same change:
  the push checks' plan reads push runs alone,
  so it does not know the release ran them.

`workflow_call` is not a way to do D:
a called run carries the caller's event,
so a release started by a push to `main` would start the jobs of `push-checks.yml` that publish to the registry.

## Choices made while building it

The release waits for a push run already queued or in progress instead of starting one beside it,
so that it runs no suite that is about to have a result.
This differs from the text the owner chose for the IDE,
which says the release starts the tests itself when the push checks have not passed them.

A refusal names the red suites,
their runs,
and the failing tests as far as the logs of the failed jobs name them.

A suite that is red in a push run of the commit refuses at once.
The release does not run a red suite again;
a failure that is not the commit's is cleared by re-running the failed jobs of that run.

The player is held by the tests of the shared crates it is built from,
not by its own crates alone,
because their code is in the released files.
`package/monorepo-task/core-exec/src/product-release-proof-products.data.ts` names each product's crate folders.
A release is refused when one of those crates has its tests run by another check,
because the Rust tests record would not say whether they passed.

The player's releases wait for their tests,
although each is a GitHub pre-release.
The owner's "an alpha waits for no tests" is about versions `-alpha.N`
([the owner's answers of 2026-11-11](wrapper-release-and-reviewer-owner-answers-of-2026-11-11.md)).
Neither product can have such a version:
their `detect` jobs refuse a suffix,
and [the player's release decision](music-player-releases.md) marks every release as a pre-release
because the project is under active development,
and asks that required checks stop publication in the production run.
