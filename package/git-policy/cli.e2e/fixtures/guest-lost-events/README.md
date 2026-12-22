# Guest lost-events reference fixtures

## Status

Unapproved and non-final reference capture for issue 6360.
It records the TypeScript behavior before the Rust port of the lost-event guest driver.
The owner has not accepted the Rust port or these fixtures.
What was done,
checked and what stays open is stated in this file.

## Boundary

These fixtures are the durable oracle for the lost-event guest driver,
its `lost-event-arms` modules and the prebuilt guest test installation they use.
They capture the current TypeScript answers on fixed inputs.
They do not define Rust names,
crate layout,
task bindings,
shared interfaces or production rollout.
All fixture input paths and paths cited in this file are repository-relative.

## Captured revision

Captured at commit `4a41056d5f0927d0543cc1a8cdb0cb0249f04242`
before any TypeScript or Rust source edit of this task.
The captured TypeScript sources are unchanged at that commit.
They are:

- `package/git-policy/cli/e2e/lost-event-triggers-guest.ts`
- `package/git-policy/cli/e2e/lost-event-arms/zed-arms.ts`
- `package/git-policy/cli/e2e/lost-event-arms/prebuilt-guest-test.ts`
- their transitive relative imports under `package/git-policy/cli/bin/` and
  `package/git-policy/cli/e2e/adoption-guest-arms/detached-step.ts`.

The capture ran with Node v26.15.1.
No TypeScript generator is committed.

## Reproduction

The capture ran from a disposable copy of those TypeScript sources and their
transitive relative imports under a temporary work tree.
No TypeScript unit test file was copied into the capture tree.
The copied driver's shebang was removed,
and the hard-wired recipe runner file named by `mvm-guest-recipe-step.ts` was not
copied into the work tree.
The three workspace packages imported at load time were provided as plain
JavaScript under `node_modules` inside the disposable work tree.
The temporary process tree had a fixed `PATH` holding only a compiled inert Rust stand-in
for `mvm`,
`node`,
`tar` and `python3`.
The stand-in recorded every invocation as a JSON array,
read and wrote only the disposable control directory,
and never ran a guest,
VM,
container,
ZFS command,
network request or host command.
Every case ran twice in separate disposable case folders and the two JSON
answers were compared byte for byte.
The whole capture then ran again into a second output directory and the two
directories were compared byte for byte.
Both comparisons matched.

To reproduce from a checkout at the captured revision,
repeat the same steps with a disposable copy and inert stand-ins on a fixed `PATH`,
then compare the resulting JSON with the committed files.
The temporary capture generator is not kept.

## Determinism and normalization

Four varying fields are normalized:

- the temporary capture work tree root is written as `<work>`;
- the disposable case folder is written as `<case>`;
- the six-character random suffix of a `mkdtemp` folder under `logs/zed-test-`
  is written as `<temp>`;
- the 64 hexadecimal digits of the stand-in executable's SHA-256 are written as
  `<sha256>`.

The replacement applies to command arguments,
stdout,
stderr,
returned values and error messages.
No other machine or time value appears in a fixture.

Node prints source frame lines,
throw caret lines and its version banner around an uncaught error.
Those lines are excluded from `outcome.stderr`.
The remaining stderr lines are kept exactly,
including whole-run reporter lines.
`outcome.error` is the first remaining line matching an error class name and message.
Standard output is kept exactly after path normalization.
Direct calls record the returned value or the caught error name and message rather than a stack.

Each case starts from a set of valid control files built from the captured marker arrays.
`control_changes` records the complete replacement contents for files a case changes,
or `null` for a removed control.
It is empty when the case uses the valid controls unchanged.
A `status`,
`test`,
`exit`,
`launcher-status`,
`.node-status` or `.tail` control file
selects a rejected path or a command status without changing the TypeScript code.
The `.tail` control answers the guest log's last line independently so an empty
pulled log reaches its own refusal without waiting out the poll bound.
`preFiles` records files a case needs before the driver starts,
including virtual provider records.
`env` records variables a case adds to the fixed environment.

`constants.json` holds every exported constant of `zed-arms.ts`.
`cases.json` holds the 85 cases,
their command traces and their created log artifacts.
File modes are recorded as four octal digits.
Pull destinations are written by the inert stand-in,
so their file mode records the stand-in copy mode rather than a mode chosen by the TypeScript driver.
Files created by the shared step command in the TypeScript driver keep the mode it gives them.

## Case families

- `cli-*`:
  the captured `lost-event-triggers-guest.ts` entry as a child process.
  It covers default options,
  default archive and log folder,
  first-occurrence flags,
  last-word flags,
  ignored unknown flags,
  backend from the command line and the environment,
  unknown step,
  missing and unknown backend,
  the check step that needs no backend,
  archive listing and extraction refusals,
  missing test names,
  recipe failure for create,
  prepare and destroy,
  judge success and refusals,
  arms success for libvirt and ssh-backed backends,
  missing markers,
  empty logs,
  an ended script without a status,
  nonzero ended scripts,
  launcher failures,
  pull failures,
  install push and exec failures,
  shared-folder failure,
  whole-run success,
  keep-guest,
  destroy after work refusal,
  destroy failure after success,
  and virtual-provider hostnames from the home record and the record override.
- `direct-*`:
  one exported function called in a disposable case folder.
  It covers `judgeArguments`,
  `caseScript` success and failure,
  `pullArmLog` success for libvirt and ssh-backed backends and its refusals,
  `checkGuestTest` success and its archive and name refusals,
  and `installGuestTest` success,
  invalid digests,
  push failure,
  exec failure and shared-folder failure.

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
- The extracted test executable is a hard link to the inert stand-in,
  so its digest varies with the stand-in build and is normalized as `<sha256>`.
- The captured TypeScript still contains its unit tests and shared modules outside this scope.
  Those files are not captured here.
