# `fs-id` on macOS and Windows in the daily run

## What is open

CI has run `package/fs-id` on macOS since the TypeScript package began calling the Rust library through `node:ffi`,
and it passed there;
Windows still has to pass.
A push starts only the Linux job:
the daily run of `push-checks` and a manual dispatch start `fs-id-macos` and `fs-id-windows`
(`package/monorepo-task/core-exec/src/ci-push-checks-decision.ts`:
"a manual dispatch runs every check").

## What the daily run of 2026-12-19 showed

Run `50473600576` (head `01857bb8251`):

- macOS passed:
  the Rust library's tests,
  the `fs-id` command's tests,
  and the `node:ffi` call,
  which printed `{"platform":"darwin","architecture":"arm64","source":"volume-uuid","stable":true}`.
- Windows failed in `a_preserved_path_is_not_canonicalized`,
  a test that plays Linux on a Windows host and expected `/alias` where the host makes `D:\alias`.
  The library was not at fault;
  `bcec33d43fc` fixes the test.
  The rest of the Windows evidence (the command's tests and the `node:ffi` call) did not run,
  because the evidence script stops at the first failing step.

## What waits for it

A manual dispatch of `push-checks` on `bcec33d43fc`,
run `50474799855`,
re-runs both systems.
The systemd user unit `fs-id-ci-dispatch-run-wait` runs `~/temp/agent/fs-id-ci-check-2026-12-19/wait-for-dispatch-run.ts`:
it writes `dispatch-status.txt` there every minute,
saves `dispatch-macos.log` and `dispatch-windows.log` when both `fs-id` jobs have ended and exits 0,
and exits 3 after two hours or 2 after twenty failed polls in a row.

## How to read the result

- The run steps carry `continue-on-error`,
  so a step conclusion of `success` proves nothing.
- The record steps never run on a daily or dispatched run:
  `recordInstructionOf` in `package/monorepo-task/core-exec/src/ci-push-checks-decision.ts` answers `never` for every run but a push to `main`.
  So the job log is the evidence:
  every test result line `ok`,
  no `FAILED`,
  and the `node:ffi` line with `"stable":true` at the end.
- A finished job's log can be read through `gh api --allow-escape-sequences repos/Aquaticats/Monochromatic/actions/jobs/<job id>/logs`
  while the rest of the run is still going;
  `gh run view --log` refuses until the whole run ends.
- A real failure gets fixed on `main`,
  and its log goes into the decision record it concerns.
- When Windows passed too,
  record both systems in `doc/decision/the-typescript-filesystem-identity-package-calls-the-rust-one.md` and delete this handover.
