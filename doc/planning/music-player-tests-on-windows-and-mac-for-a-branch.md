# The desktop tests on Windows and macOS for a branch

Built:

- `.github/workflows/music-player-tests-on-windows-and-mac.yml`,
  callable by another workflow
  (`workflow_call`) or started by hand for any branch (`workflow_dispatch`).
- Two jobs side by side:
  Windows x64 MSVC on Namespace and macOS arm64 on Namespace.
- Both call `.github/actions/music-player-desktop` with the new `tests_only` input.
- Three new tests on main had failed the Windows job of release 0.2.0 first,
  in run 51948335447.

## Measurements on 2026-12-26

Unit rates come from `doc/planning/music-player-release-builds-on-namespace-measured-2026-12-26.md`
and `package/music-player/design/decisions.md` (Windows 32 units a minute for 16x32 and 16 for 8x16;
macOS 60 units a minute).
Job minutes run from the job's start to its finish,
checkout included.
**Written by Claude**.

- Windows 16x32,
  cold cache,
  run 51953435451:
  job 7.23 minutes (434 s),
  232 units;
  the desktop action 6.01 minutes (360.7 s),
  of which build tests 63.5 s,
  build binary 15.5 s and tests 161.9 s.
- Windows 8x16,
  cold cache,
  run 51954487630:
  job 7.87 minutes (472 s),
  126 units;
  the desktop action 6.60 minutes (396.2 s),
  of which build tests 81.6 s,
  build binary 19.1 s and tests 174.4 s.
  8x16 was 0.63 minutes slower for half the units,
  so the workflow uses 8x16
  (**Written by Claude**).
- macOS 6x14,
  cold cache,
  run 51953435451:
  job 3.60 minutes (216 s),
  216 units;
  the desktop action 161.5 s in its macOS tests step.
- macOS 6x14,
  warm cache,
  run 51954487630:
  job 3.03 minutes (182 s);
  macOS tests step 128.1 s,
  saving 33.3 s.
- Windows 16x32,
  warm cache,
  run 51955560253 (red run):
  action 327.9 s against 360.7 s cold,
  saving 32.7 s;
  build tests 34.7 s against 63.5 s.
- Windows 16x32,
  warm cache,
  run 51956509192 (green):
  job 6.82 minutes (409 s),
  action 331.9 s,
  saving 28.7 s against run 51953435451;
  build tests 39.9 s,
  build binary 16.7 s and tests 156.4 s.
- macOS 6x14,
  warm cache,
  run 51956509192 (green):
  job 3.05 minutes (183 s),
  macOS tests step 129.8 s,
  saving 31.7 s against run 51953435451.
- Cache restore:
  3.6 s for 534 MB on Windows and 3.2 s for 401 MB on macOS.
- Red once on purpose:
  run 51955560253 failed on each system with its planted failing test
  (`planted_failing_test_on_windows`,
  `planted_failing_test_on_macos`),
  then run 51956509192 passed with them taken out.

## Caches and the migration of keys

- Windows tests (`mp-win-v1`) and macOS tests (`mp-mac-v1`) both name the machine's runner label in key and restore
  prefix,
  as the release Mac cache does;
  an entry of one kind of machine never reaches another.
- `mp-mac-v1` is in the `FAMILIES` list of `package/monorepo-task/core-exec/src/cache-prune-rules.ts`.
- Branch runs restore and save none;
  only `main` saves (`doc/decision/ci-caching.md`).

## Built: the nightly check and its paths

Built on 2026-12-26 by Claude.
Status:
unapproved and non-final;
no review by another vendor has read it.

The check is `music-player-desktop-tests` in `.github/workflows/push-checks.yml`,
marked `nightly: true`.
It runs at night and in a manual run that names it,
never for a push or a request.
Its job `music-player-desktop-tests-run` calls this workflow with
`uses: ./.github/workflows/music-player-tests-on-windows-and-mac.yml` and `machines: github`.
A job that calls a reusable workflow has no steps of its own,
so the waiting job `music-player-desktop-tests`
reads the called jobs' result as the check's own answer,
carries the check's record step and ends with the gate the other check jobs use.
The status job therefore names a red night like every other daily check.

By hand,
`gh workflow run music-player-tests-on-windows-and-mac.yml --ref <branch>` still runs on Namespace:
the new `machines` input defaults to `namespace`.
With `machines: github` the Windows job takes GitHub's `windows-2025`,
and the Mac job stays on Namespace,
because GitHub gave no Mac on the day this was built
("Proof run on GitHub machines").
A night costs about 200 units of the month's 250,000 for it,
and only when something it reads has changed.
No push starts these tests:
a run by hand on Namespace costs about 340 units,
and twenty pushes a day would use up the month.
The player's session starts one by hand before it lands a change to the player.
Decided by Claude on 2026-12-26,
open to the owner's veto.
The tests-only Windows and macOS cache keys already name the platform's runner label,
so the Namespace and GitHub entries never reach each other.

A night compares what the check reads since the commit of its last green night:
a change starts the two tests jobs,
nothing starts nothing and carries a pass at the head,
a red night writes no record so the older anchor stands and the next night runs again,
and no record yet reads the whole tree.
`package/monorepo-task/core-exec/src/music-player-desktop-tests-check.unit.test.ts` holds those four decisions.

The reads are the desktop inputs of
`package/monorepo-task/core-exec/src/music-player-release-platform-inputs.ts`,
from which the releases read the same list,
plus the workflow and composite actions the tests call,
their step programs and the root toolchain inputs.

A check in `.github/workflows/push-checks.yml` calls this workflow as a job of its own with
`uses: ./.github/workflows/music-player-tests-on-windows-and-mac.yml`.
Its path list starts the nightly check when something the desktop tests read changed since their last green night:

- `package/music-player/desktop-app/` and the shared player libraries in
  `package/monorepo-task/core-exec/src/music-player-release-platform-inputs.ts` (`PLAYER_LIBRARIES`):
  - `package/file-read-ahead/core-rust/`
  - `package/music-player/paired-text/`
  - `package/music-player/search-core/`
  - `package/music-player/sound-output-recovery/`
  - `package/music-player/truepeak-core/`
  - `package/sound-engine/core-rust/`
- The other paths of `DESKTOP_INPUTS` in the same file:
  - `package/debounced-folder-watch/core-rust/`
  - `package/drive-answer/core-rust/`
  - `package/desktop-notification/core-rust/`
  - `package/drive-unmount-notice/core-rust/`
  - `package/fs-id/core-rust/`
  - `package/media-controls/core-rust/`
  - `package/mounted-volumes/core-rust/`
  - `package/common-folder/core-rust/`
  - `package/disk-stored-names/core-rust/`
  - `package/opened-files/core-rust/`
  - `package/speed-comparison-in-turns/core-rust/`
  - `package/trash-and-put-back/core-rust/`
- The workflow and the composite actions and step programs it runs:
  - `.github/workflows/push-checks.yml` and `.github/workflows/music-player-tests-on-windows-and-mac.yml`
  - `.github/actions/music-player-desktop/` and `.github/actions/music-player-windows-tests/`
  - `.github/actions/pants-setup/`
  - `package/monorepo-task/core-exec/src/music-player-app-packages-tests*`
  - `package/monorepo-task/core-exec/src/music-player-desktop-action*`
  - `package/monorepo-task/core-exec/src/music-player-windows-tests-action*`
  - `package/monorepo-task/core-exec/src/music-player-windows-tests-*.py`
  - `package/monorepo-task/core-exec/src/music-player-nextest-download.ts`
  - `package/monorepo-task/core-exec/src/music-player-release-action-support.ts`
  - `package/monorepo-task/core-exec/src/windows-nextest-install.ts`
  - `package/monorepo-task/core-exec/src/pants-setup.ts` and its `pants-setup-*.ts` siblings
  - `package/monorepo-task/core-exec/src/github-actions-step-support*`
  - `package/monorepo-task/core-exec/src/load-download-retry.ts`
  - `package/download-retry/core/src/`
  - `package/monorepo-task/core-exec/src/music-player-release-platform-inputs.ts` itself
- The toolchain and Cargo inputs:
  - `chromapm.lock.json`
  - `.cargo/config.toml`

The release's part of the same list is what `music-player-release-plan.ts` widens a branch dry run with
when a shared input changes.

## Proof run on GitHub machines

On 2026-12-26 a manual run with `machines: github` ran the Windows job on `windows-2025`
in run `51968081624` from 15:27:10Z to 15:41:53Z (14m43s,
success).
The macOS job in that run and in runs `51970161892` and `51972329446`
was cancelled after 15 minutes with no steps and no runner,
because GitHub's hosted macOS arm64 pool did not acquire a machine.
Run `51972329446` was retried once and its macOS job was cancelled the same way.
So the Mac job takes a Namespace machine at night as well.
