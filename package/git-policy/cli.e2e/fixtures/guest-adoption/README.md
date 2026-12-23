# Guest adoption reference fixtures

## The dev-tools image marker

On 2026-12-23 the captured build-step scripts in `cases.json` were edited over the
parsed JSON,
not recaptured,
to replace the fixed `rustup toolchain install` line
with the generated guest toolchain lines.
Those lines read `/opt/mvm-dev-tools/manifest`,
use `/opt/mvm-dev-tools/rustup` with
`/root/.cargo` when the marker names the pinned nightly,
and fall back to installing
the pinned toolchain into `/root/.rustup` with `/root/.cargo` otherwise.
The script ends with one log line naming what was found,
used from the image and installed.

## Status

Unapproved and non-final reference capture for issue 6360.
It records the TypeScript behavior before the Rust port of the adoption guest driver.
The owner has not accepted the Rust port or these fixtures.
What was done,
checked and what stays open is stated in this file.

## Boundary

These fixtures are the durable oracle for the adoption guest driver,
its arm modules and the detached-step and fixture operations they share with other callers.
They capture the current TypeScript answers on fixed inputs.
They do not define Rust names,
crate layout,
task bindings,
shared interfaces or production rollout.
All fixture input paths and paths cited in this file are repository-relative.

## Captured revision

Captured at commit `6e6ed82e785153f75c33eebc1f583f51b9fa46b2`
before any TypeScript or Rust source edit of this task.
The captured TypeScript sources are unchanged at that commit.
They are:

- `package/git-policy/cli/e2e/mount-git-worktree-clone-datasets-guest.ts`
- `package/git-policy/cli/e2e/adoption-guest-arms/adoption-arm.ts`
- `package/git-policy/cli/e2e/adoption-guest-arms/adoption-fixture.ts`
- `package/git-policy/cli/e2e/adoption-guest-arms/crate-build.ts`
- `package/git-policy/cli/e2e/adoption-guest-arms/delegation-arm.ts`
- `package/git-policy/cli/e2e/adoption-guest-arms/detached-step.ts`
- `package/git-policy/cli/e2e/adoption-guest-arms/holder-scan-arm-script-fixture.ts`
- `package/git-policy/cli/e2e/adoption-guest-arms/holder-scan-arm.ts`
- `package/git-policy/cli/e2e/adoption-guest-arms/snapdir-arm-script-fixture.ts`
- `package/git-policy/cli/e2e/adoption-guest-arms/snapdir-arm.ts`
- `package/git-policy/cli/e2e/adoption-guest-arms/store-dataset-and-fsync.ts`
- `package/git-policy/cli/e2e/adoption-guest-arms/sweep-arm.ts`
- `package/git-policy/cli/e2e/adoption-guest-arms/unmount-arm.ts`

The capture ran with Node v26.15.1.
No TypeScript generator is committed.

## Reproduction

The capture ran from a disposable copy of those TypeScript sources and their
transitive relative imports under a temporary work tree.
No TypeScript unit test file was copied into the capture tree,
and the copied shebang and doc comment naming `process.execPath` were removed.
The temporary process tree had a fixed `PATH` holding only a compiled inert Rust stand-in
for `mvm`,
`node`,
`tar` and `python3`.
The stand-in recorded every invocation as a length-prefixed argument record,
read and wrote only the disposable control directory,
and never ran a guest,
VM,
container,
ZFS command,
network request or host command.
A minimal repository-shaped package tree and a copy of `chromapm.lock.json`
sat in the temporary work tree so the snapshot code could run against fixed bytes.
Every case ran twice in separate disposable case folders and the two JSON answers were compared byte for byte.
The whole capture then ran again into a second output directory and the two directories were compared byte for byte.
Both comparisons matched.

To reproduce from a checkout at the captured revision,
repeat the same steps with a disposable copy and inert stand-ins on a fixed `PATH`,
then compare the resulting JSON with the committed files.
The temporary capture generator is not kept.

## Determinism and normalization

Only two path prefixes are replaced:

- the temporary capture work tree root is written as `<work>`;
- the disposable case folder is written as `<case>`;
- the Rust release `chromapm.lock.json` pins is written as `<lockedRust>`,
  because the daily toolchain update moves it.

The replacement applies to command arguments,
stdout,
stderr,
returned strings and error messages.
No other machine or time value appears in a fixture.

Node prints source frame lines,
throw caret lines and its version banner around an uncaught error.
Those lines are excluded from `outcome.stderr`.
The remaining stderr lines are kept exactly,
including whole-run reporter lines.
`outcome.error` is the first remaining line matching an error class name and message.
Standard output is kept exactly after path normalization.
Direct arm calls record the returned value or the caught error name and message rather than a stack.

Each case starts from a set of valid control files built from the captured marker arrays.
`control_changes` records the complete replacement contents for files a case changes.
It is empty when the case uses the valid controls unchanged.
A `status`,
`test`,
`exit`,
`launcher-status` or `.node-status` control file
selects a rejected path or a command status without changing the TypeScript code.
The `scripts.json` file holds exact script text returned by the two exported script builders.
The `fixture-constants.json` file holds every exported constant of `adoption-fixture.ts`.
The `cases.json` file holds the captured cases,
their command traces and their created log artifacts.
It also holds `cli-build-add-success` and `cli-build-batch-success`,
two steps the TypeScript driver did not have:
their commands and files are those of the captured direct builds,
and the list of steps in `cli-unknown-step` names them.
File modes are recorded as four octal digits and the `snapshot/` subtree is excluded
from file contents because the push snapshot test uses its own fixed tree.
Pull destinations are written by the inert stand-in,
so their file mode records the stand-in copy mode rather than a mode chosen by the TypeScript driver.
Files created by the shared step command in the TypeScript driver keep the mode it gives them.

## Case families

- `cli-*`:
  the captured `mount-git-worktree-clone-datasets-guest.ts` entry as a child process.
  It covers default options,
  image and kernel option order,
  first-occurrence flags,
  unknown flags,
  a last-word flag,
  a backend named on the command line,
  unknown step,
  missing and unknown backend,
  recipe failure,
  delegation and snapdir success and rejection,
  and the `all` create failure reporter line.
- `direct-*`:
  one arm or detached helper called in a disposable case folder.
  It covers adoption,
  publication fsync,
  store dataset,
  build suites,
  sweep,
  holder scan,
  unmount,
  delegation and snapdir success and rejected paths,
  including missing markers,
  a skipped line,
  pull failures,
  launcher failures,
  a non-zero ended script and a non-zero guest command.
- `driver-run-*`,
  `driver-sweep-*` and `driver-all-*`:
  the driver step ordering
  and whole-run lifecycle with a fixed minimal snapshot tree.
  They cover the whole arm order,
  the sweep-only order,
  a work refusal that stops later arms,
  keep-guest,
  destroy-after-work-failure,
  and destroy failure after successful work.

## Limitations

- The capture never ran a real guest,
  VM,
  container runtime,
  ZFS tool,
  network request,
  credential,
  installer or host service.
- Real snapshots of the repository are not recorded.
  The `snapshot/` subtree is excluded and replaced by a fixed minimal tree.
- A detached script's own shell is not executed.
  Its exact generated `.step.sh` and `.launch.sh` bytes are recorded as artifacts,
  and its waited status is supplied by control files.
- The captured TypeScript still contains its unit tests and shared modules outside this scope.
  Those files are not captured here.
