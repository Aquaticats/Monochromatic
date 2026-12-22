# Start-probe guest reference fixtures

## Status

Unapproved and non-final reference capture for issue 6360.
It records the TypeScript behavior before the Rust port of the start-probe guest driver.
The owner has not accepted the Rust port or these fixtures.

## Boundary

These fixtures are the durable oracle for the start-probe guest driver,
its arm modules and the shared guest operations they call.
They capture the current TypeScript answers on fixed inputs.
They do not define Rust names,
crate layout,
task bindings or production rollout.
All fixture paths cited here are repository-relative.

## Captured revision

Captured at commit `4a41056d5f0927d0543cc1a8cdb0cb0249f04242`
before any Rust source edit of this task.
The captured TypeScript sources are:

- `package/git-policy/cli/e2e/start-probe-guest.ts`
- `package/git-policy/cli/e2e/start-probe-arms/crate-build.ts`
- `package/git-policy/cli/e2e/start-probe-arms/fixture-arms.ts`
- `package/git-policy/cli/e2e/start-probe-arms/green-arm.ts`
- `package/git-policy/cli/e2e/start-probe-arms/key-arms.ts`
- `package/git-policy/cli/e2e/start-probe-arms/kill-matrix-arm.ts`
- `package/git-policy/cli/e2e/start-probe-arms/no-configuration-arm.ts`
- `package/git-policy/cli/e2e/start-probe-arms/probe-fixture.ts`
- `package/git-policy/cli/e2e/start-probe-arms/refusal-arms.ts`
- `package/git-policy/cli/e2e/start-probe-arms/scan-arm.ts`
- `package/git-policy/cli/e2e/start-probe-arms/table-window-arm.ts`
- `package/git-policy/cli/e2e/start-probe-arms/timing-arms.ts`
- `package/git-policy/cli/e2e/start-probe-arms/whole-run.ts`

The shared guest helpers were inspected for their command inputs and environment rules:

- `package/git-policy/cli/bin/mvm-guest-arm-log.ts`
- `package/git-policy/cli/bin/mvm-guest-backend.ts`
- `package/git-policy/cli/bin/mvm-guest-bounds.ts`
- `package/git-policy/cli/bin/mvm-guest-command-line.ts`
- `package/git-policy/cli/bin/mvm-guest-detached-script.ts`
- `package/git-policy/cli/bin/mvm-guest-detached-script-the-guest-log-files.ts`
- `package/git-policy/cli/bin/mvm-guest-error.ts`
- `package/git-policy/cli/bin/mvm-guest-guest-facts.ts`
- `package/git-policy/cli/bin/mvm-guest-host-command.ts`
- `package/git-policy/cli/bin/mvm-guest-live-steps.ts`
- `package/git-policy/cli/bin/mvm-guest-options.ts`
- `package/git-policy/cli/bin/mvm-guest-recipe-step.ts`
- `package/git-policy/cli/bin/mvm-guest-script.ts`
- `package/git-policy/cli/bin/mvm-guest-shared-folder.ts`
- `package/git-policy/cli/bin/mvm-guest-step-command.ts`
- `package/git-policy/cli/bin/mvm-guest-step-command-the-step-ending.ts`
- `package/git-policy/cli/bin/mvm-guest-whole-run.ts`

The capture ran with Node v26.15.1.
No TypeScript generator is committed.

## Reproduction

The capture ran from a disposable copy of those TypeScript sources and their
transitive relative imports under a temporary work tree.
The copied shebang of `start-probe-guest.ts` was removed.
The copied `wait` of `@monochromatic-dev/async-time-core` was made immediate
so the reboot-poll refusal is captured without waiting real seconds.
No TypeScript unit test file was copied into the capture tree.
The temporary process tree had a fixed `PATH` holding only a compiled inert Rust stand-in
for `mvm`,
`node`,
`tar` and `python3`.
The stand-in recorded every invocation as a JSON argument line,
read and wrote only the disposable control directory,
and never ran a guest,
VM,
container,
ZFS command,
network request,
credential,
installer or host service.
A minimal repository-shaped package tree and a copy of `chromapm.lock.json`
sat in the temporary work tree so the snapshot code could run against fixed bytes.
Every case ran in its own disposable case folder and the whole capture ran twice,
with the two output directories compared byte for byte.
Both comparisons matched.

To reproduce from a checkout at the captured revision,
repeat the same steps with a disposable copy and inert stand-ins on a fixed `PATH`,
then compare the resulting JSON with the committed files.
The temporary capture generator is not kept.

## Determinism and normalization

Only two path prefixes are replaced:

- the temporary capture work tree root is written as `<work>`;
- the disposable case folder is written as `<case>`.

The replacement applies to command arguments,
standard output,
standard error,
returned strings and error messages.
No other machine or time value appears in a fixture.

The capture wrapper prints an uncaught top-level error as one `name: message` line
without Node stack frames,
and the recorded `outcome.error` holds that name and message.
Direct arm calls record the returned value or the caught error name and message
rather than a stack,
and their standard error holds only console lines the call printed.
Each case starts from valid control files built from the captured marker arrays.
`control_changes` records complete replacement contents for files a case changes.
A `status`,
`test`,
`exit`,
`launcher-status` or `.node-status` control file
selects a rejected path or a command status without changing the TypeScript code.
File modes are recorded as four octal digits,
and the `snapshot/` subtree is excluded from file contents and listings.
The inert `tar` writes a fixed ASCII `subject.tar.gz` with mode `0644`.
The inert `mvm pull` copies the guest control file with mode `0644`.

## Fixtures

- `fixture-constants.json`:
  every exported constant of `probe-fixture.ts`,
  the two arm log names and the marker and assertion arrays.
- `scripts.json`:
  exact `probeScript` samples,
  the record-line assertion,
  the detached build step and launch files,
  and the script text sent by each direct arm call.
- `probe-fixture-cases.json`:
  `logTailOf` and `guestBuildEndOf` results over fixed logs.
- `cases.json`:
  the 66 captured cases with argv,
  environment backend,
  control changes,
  outcome,
  ordered commands and log artifacts.
- `sample_library.rs.fixture` and `Cargo.toml.fixture`:
  fixed sample files the snapshot copy reads.

## Case families

- `cli-*`:
  the captured `start-probe-guest.ts` entry with its defaults,
  flags,
  first-occurrence values,
  last-word flags,
  backend selection,
  unknown step and backend refusals,
  every arm step with `--no-build`,
  probe dataset,
  marker checks and the boot-first step.
- `driver-*`:
  the driver step ordering and whole-run lifecycle,
  build before arm,
  create,
  prepare,
  work and destroy order,
  keep-guest,
  destroy after work refusal,
  destroy failure after work failure and marker rejections.
- `direct-*`:
  one arm function in a disposable case folder,
  covering every arm success,
  rejected guest commands,
  the timed reboot poll and the detached crate build's
  success,
  launcher statuses,
  ended statuses,
  pull failures and archive failure.

## Limitations

- The capture never ran a real guest,
  VM,
  container runtime,
  ZFS tool,
  network request,
  credential,
  installer or host service.
- A detached script's own shell is not executed.
  Its exact generated `.step.sh` and `.launch.sh` bytes are recorded as artifacts,
  and its waited status is supplied by control files.
- The boot-first timeout case records the TypeScript poll sequence with an
  immediate wait.
  The Rust reference tests inject the same immediate wait through a testable binding.
- Real snapshots of the repository are not recorded.
  The `snapshot/` subtree is excluded and replaced by a fixed minimal tree.
- The missing-readback console line quotes Node's `ENOENT` wording.
  The Rust port reports the same refusal and its own operating-system wording.
  That one console line is compared as a marked normalization limit.
