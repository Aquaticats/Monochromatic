# `fs-id` on macOS and Windows in the daily run

## What is open

CI has not yet run `package/fs-id` on macOS or Windows since the TypeScript package began calling the Rust library through `node:ffi`,
nor since the ZFS and Windows changes of 2026-12-19,
nor built the `fs-id` command of `package/fs-id/cli`,
whose tests `package/fs-id/core/bin/run-host-evidence.ts` runs since `9b6a5283074`.
Linux passed in the push checks.
A push starts only the Linux job:
the daily run of `push-checks` starts `fs-id-macos` and `fs-id-windows`
(`package/monorepo-task/core-exec/src/ci-push-checks-types.ts`,
`CheckPlatform`).

## What waits for it

The systemd user unit `fs-id-ci-daily-run-wait` runs `~/temp/agent/fs-id-ci-check-2026-12-19/wait-for-daily-run.ts` from the main checkout.
Every two minutes it writes `wait-status.txt` in that folder.
When both `fs-id` jobs of the first daily run created after 2026-12-19T02:20:00Z have ended,
it writes `daily-summary.txt`,
`daily-run.json`,
`daily-macos.log` and `daily-windows.log` there and exits 0.
It exits 3 at 2026-12-20T02:30:00Z and 2 after twenty failed polls in a row.

## How to read the result

- The run steps carry `continue-on-error`,
  so a step conclusion of `success` proves nothing.
  A system passed only when its `record fs-id-<system> ci-push-checks-fs-id-v2` step concluded `success`.
- A job that was cancelled or skipped is no evidence:
  start the unit again for the next daily run,
  with `START` in the script moved past the cancelled run.
- The run tests the head commit of its time;
  read `headSha` in `daily-run.json` before blaming `node:ffi` or a later change.
- A real failure gets fixed on `main`,
  and its log goes into the decision record it concerns:
  `doc/decision/the-typescript-filesystem-identity-package-calls-the-rust-one.md`,
  `doc/decision/the-filesystem-identity-of-a-zfs-dataset-survives-a-reboot.md` or
  `doc/decision/windows-reads-the-volume-serial-of-the-file-itself.md`.
- When both systems passed,
  record that in the first of those records and delete this handover.
