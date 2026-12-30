# Which unit tests write into the home of their runner, 2026-12-30

**Written by Claude**.
Unapproved and non-final.
No owner acceptance,
edit or rejection yet.

This page replaces the conclusion of the first run,
which called every file that failed with an empty home and passed with the ordinary home a file that needs the real home.
The first run was measured at commit `659faf2f144a2ac37cb0f8db716b51f1f82586e2` and recorded at `c06293763c6478ec9a98c7377589b6ffe431cd96`.
The second run was measured at commit `d8c797bcec3`.
Its script stands in `d8c797bcec3` at `doc/audit/which-unit-tests-write-into-the-home-of-their-runner-2026-12-30-evidence/measure-home-writes-short.ts`;
it is not in this branch's final tree.
The first run's script stands in `c06293763c6478ec9a98c7377589b6ffe431cd96` at `doc/audit/which-unit-tests-write-into-the-home-of-their-runner-2026-12-30-evidence/measure-home-writes.ts`.
The compact per-file list and home needs are in [the evidence file](which-unit-tests-write-into-the-home-of-their-runner-2026-12-30-evidence.json).

## What a reader deciding about homes for tests needs to know

### Files that write outside `HOME/temp/agent`

Of the 2,779 measured files,
1,070 wrote outside `HOME/temp/agent`,
as leftovers in their fresh home:

- 1,058 wrote only under the shared test scratch root `HOME/.cache/monochromatic-dev/test-scratch`.
  That is the test harness scratch root,
  not the `HOME/temp/agent` place the repository rules name.
- 12 wrote another path outside `HOME/temp/agent`:
  `package/agent-harness-shared/neuralwatt-listing/src/listing-recording-writer.unit.test.ts` wrote `HOME/.cache/monochromatic-dev/.cache/neuralwatt-listing-recording`;
  `package/config/pnpr/src/smoke-packed-tarball.unit.test.ts` wrote `.npm/_cacache` content and index files;
  `package/monorepo-task/pants-build/src/build-cache-scope.unit.test.ts` wrote under `HOME/.cache/nce`;
  `package/oxlint-plugin/prefer-readonly-parameter-type/src/external-consumer.unit.test.ts` wrote `.cache/pnpm` metadata;
  and eight `package/mvm/cli` tests wrote `.local/share/mvm/run-commit-locks` or `.cache/monochromatic-dev/mvm` or `.cache/mvm/price-lists`.
  The evidence file gives each file and up to three written paths,
  with ids replaced by `#`.

Files that wrote under `HOME/temp/agent`,
the rules' scratch place,
are counted apart:
79 files.
By package:
`package/mvm/cli` 24,
`package/mutation-test/cli-cargo-mutants` 21,
`package/crate-release/cli` 10,
`package/logger/core` 8,
`package/pi-shared/subagent-driver` 7,
`package/test-container/core` 3,
`package/gradle/switch-library-sites` 2,
`package/monorepo-task/core-exec` 2,
`package/gradle/write-library-checksums` 1,
and repository root 1.
Seven of those 79 also wrote outside `HOME/temp/agent`.
The other 1,637 files left nothing in the fresh home.
The second run also scanned its fresh `XDG_RUNTIME_DIR`;
14 files left entries there,
mostly in `package/desktop-notification/core`,
`package/garage-file-sync/linux-client`,
`package/hardware-error/watch`,
`package/pi-shared/subagent-driver` and `package/mvm/cli`.

### Whether a home of its own at a short path breaks anything

The 218 files that failed with the first run's long throwaway home were run again,
each with a fresh empty home at `/h/<id>` and a fresh runtime folder at `/r/<id>` with mode 0700 in `XDG_RUNTIME_DIR`:

- 143 of the 218 passed with the short empty home and short runtime folder.
- 3 files that passed in the first run were tried as controls with the same short way and all 3 passed:
  `package/logger/core/src/sink/file-retention-sweep.unit.test.ts`,
  `package/test-harness/core/src/fuzz-run-count.unit.test.ts`,
  and
  `package/test-harness/core/src/using-temp-directory.unit.test.ts`.
- 75 failed with the short empty home.
  Of those,
  74 were run with the ordinary home on the same machine:
  3 passed and 71 failed.
  The remaining file,
  `package/config/sudo-request-notice/src/show-sudo-request.unit.test.ts`,
  did not finish its ordinary run in the measurement harness;
  a separate 25-second ordinary-home run on the same machine failed two checks and timed out,
  and the first run also failed it with the ordinary home.

Only these 3 files passed with the ordinary home and failed with the short empty home,
so only they need something of the home:

- `package/mvm/cli/src/backend/asks-each-place-in-turn/auto-knows-the-hosts.unit.test.ts` needs the directory `$HOME/temp/agent` to exist.
  The code calls `mkdtemp(join(homedir(), 'temp', 'agent', 'ah-'))` without creating the parent (`package/mvm/cli/src/backend/asks-each-place-in-turn/auto-knows-the-hosts.unit.test.ts:357`,
  and 20 other calls in the file).
  Its short-home failure is `ENOENT` on `mkdtemp`;
  the ordinary home had `$HOME/temp/agent` because the measurement base was `$HOME/temp/agent/hw2/base`.
- `package/pi-shared/subagent-driver/src/a-socket-bound-under-the-temporary-folder-of-a-run-fits-its-path.unit.test.ts` needs the directory `$HOME/temp` to exist.
  The code calls `mkdtemp(join(homedir(), 'temp', 'p'))` without creating the parent (`package/pi-shared/subagent-driver/src/a-socket-bound-under-the-temporary-folder-of-a-run-fits-its-path.unit.test.ts:144`),
  and the short-home error is `ENOENT: no such file or directory, mkdtemp '/h/1916/temp/pDgBf3C'`.
- `package/pi-shared/subagent-driver/src/short-path-to-the-temporary-folder-of-a-run.unit.test.ts` likewise needs `$HOME/temp` to exist.
  The code calls `mkdtemp(join(homedir(), 'temp', 'p'))` at `package/pi-shared/subagent-driver/src/short-path-to-the-temporary-folder-of-a-run.unit.test.ts:82`,
  and its short-home error is `ENOENT: no such file or directory, mkdtemp '/h/2053/temp/p5GJ9tm'`.

None of the three fails because the path was short:
each fails because a fresh empty home has no `$HOME/temp` or `$HOME/temp/agent` parent folder,
while the ordinary home on the rented machine had it.
The 139 files of the first run's 146 that failed only because of the long socket path or missing `XDG_RUNTIME_DIR` now pass with the short home and short runtime folder.

## How it was measured

- First run:
  rented Beam machine,
  2,779 active non-expensive unit test files listed from Git,
  each in its own Node process with a fresh empty home under the long throwaway path,
  `XDG_CACHE_HOME`,
  `XDG_CONFIG_HOME`,
  `XDG_DATA_HOME`,
  `XDG_STATE_HOME`,
  `XDG_RUNTIME_DIR`,
  `DBUS_SESSION_BUS_ADDRESS` and `MONOCHROMATIC_TEST_SCRATCH` removed,
  each home scanned after the test for remaining leaf files,
  symlinks and empty folders.
- Second run:
  rented Beam machine at commit `d8c797bcec3`,
  with workspace dependencies installed from the lock file and the same 152 Pants `export-codegen` targets built before testing.
  Each of the 218 first-run failures and 3 controls ran with `HOME=/h/<id>`,
  `XDG_RUNTIME_DIR=/r/<id>` (mode 0700),
  and the same removed variables,
  then the home and runtime folder were scanned for leftovers.
  Files that failed that pass ran once more with the guest's ordinary home and environment (`/root`),
  and their status recorded.
- The script kept one JSON line per finished file as it ended;
  the evidence file was built from the first run's recorded results plus the second run's lines.
  Leftovers are what remained after the test process group was killed,
  so writes a test removed before ending do not appear.

## What the measurement cannot see

- Reads of the home,
  and writes that a test removed before it ended;
  only surviving leftovers are scanned.
- Changes outside the home,
  except the second run's scan of its fresh `XDG_RUNTIME_DIR`;
  `/tmp`,
  the checkout and other directories were not scanned.
- Buses and containers:
  `DBUS_SESSION_BUS_ADDRESS` was unset,
  and a test that starts a private bus or a container may write outside the home unseen.
- First-run failures that stopped early before writing,
  which the second run measured under the short home instead.
- The 7 files marked `.expensive.`,
  2,001 files in paused or deprecated trees and 1 quick-check file were not run.
- The ordinary-home run of `package/config/sudo-request-notice/src/show-sudo-request.unit.test.ts` did not finish in the harness,
  as noted above.
- The live-label class of the branch scan was not checked against a provider listing;
  the rented machine was destroyed and its listing no longer names it,
  and the session's scan before merge decides the live-label class.

No test or runner was changed;
that waits for discussion with the owner on issue 7374.
