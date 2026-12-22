# Guest propagation driver reference fixtures

## Status

Unapproved and non-final reference capture for issue 6360.
It records the TypeScript behavior of
`package/git-policy/cli/e2e/propagation-step-guest.ts`
and the imported guest helpers before the Rust port.
The owner has not accepted the Rust port or these fixtures.

## Boundary

This corpus is the durable oracle for the Rust module,
its binary and its tests.
It captures the driver's options,
environment defaults,
validation order,
recipe delegates,
build and arm scripts,
detached-step logs,
snapshot push arguments,
output,
errors including multiple failures,
log files and modes.
It defines no Rust names,
crate layout,
task bindings,
shared interfaces or production rollout.

The capture ran the actual TypeScript entry point with inert local Node stand-ins
for `mvm`,
`node`,
`tar` and `python3`
on a fixed `PATH` holding only the case's stand-in folder.
No guest,
VM,
container service,
ZFS tool,
network,
rental,
credential,
installer or system state was used.

## Captured revision

Captured at worktree commit
`4a41056d5f0927d0543cc1a8cdb0cb0249f04242`
before any Rust edit of this task.
The last change to the captured driver sources was
`3cb0fba3992470f190d66028512655b23e55fcb8`.
The captured TypeScript sources are unchanged by this capture.

- `package/git-policy/cli/e2e/propagation-step-guest.ts`
- `package/git-policy/cli/e2e/adoption-guest-arms/adoption-fixture.ts`
- `package/git-policy/cli/e2e/adoption-guest-arms/detached-step.ts`
- `package/git-policy/cli/bin/mvm-guest-arm-log.ts`
- `package/git-policy/cli/bin/mvm-guest-backend.ts`
- `package/git-policy/cli/bin/mvm-guest-bounds.ts`
- `package/git-policy/cli/bin/mvm-guest-command-line.ts`
- `package/git-policy/cli/bin/mvm-guest-detached-script.ts`
- `package/git-policy/cli/bin/mvm-guest-detached-script-the-guest-log-files.ts`
- `package/git-policy/cli/bin/mvm-guest-error.ts`
- `package/git-policy/cli/bin/mvm-guest-guest-facts.ts`
- `package/git-policy/cli/bin/mvm-guest-host-command.ts`
- `package/git-policy/cli/bin/mvm-guest-options.ts`
- `package/git-policy/cli/bin/mvm-guest-recipe-step.ts`
- `package/git-policy/cli/bin/mvm-guest-shared-folder.ts`
- `package/git-policy/cli/bin/mvm-guest-step-command.ts`
- `package/git-policy/cli/bin/mvm-guest-step-command-the-step-ending.ts`
- `package/git-policy/cli/bin/mvm-guest-whole-run.ts`
- `package/git-policy/cli/bin/native-gate-run.ts`
- `package/git-policy/cli/bin/native-wrapper-snapshot.ts`
- `package/git-policy/cli/bin/the-home-a-check-gives-its-children-for-tests.ts`

The capture ran with Node `v26.15.1`.

## Reproduction

The capture ran from a disposable copy of those TypeScript sources and their
transitive relative imports under
`<work>/package/git-policy/cli`,
with a symlink to that package's existing `node_modules`
and minimal package-shaped placeholder files for every wrapper snapshot entry.
No TypeScript unit test file was copied into the capture tree.
In that temporary copy only,
the hard-wired recipe driver expression in `bin/mvm-guest-recipe-step.ts`
was replaced before execution by the inert literal
`/guest-propagation-capture-inert/run-fixture.ts`,
and no ZFS recipe file was copied.

Every case ran in its own disposable `<case>` folder and its own `<work>` copy.
The child `PATH` was only `<case>/bin`,
holding four copies of one inert Node stand-in named
`mvm`,
`node`,
`tar` and `python3`.
The environment was cleared to
`PATH`,
`HOME`,
`XDG_RUNTIME_DIR`,
`TMPDIR`,
`MVM_BACKEND` when the case named a backend,
and `CHECK_HOME` when the case set it.
The stand-ins recorded every invocation with the selected child environment,
answered from per-case control files,
copied pulled logs with mode `0600`,
and never ran a guest,
VM,
container,
ZFS command,
network request or host command.
The driver child caught the thrown value at its entry and printed
`<Name>: <message>` on standard error before exiting 1,
so no Node stack frame entered a fixture.

The whole capture ran twice in separate folders and the two `cases.json`
files were compared with `cmp` and matched byte for byte,
including every rejection path.
No temporary capture generator is committed.

## Determinism and normalization

Only two path prefixes are replaced:

- the disposable work copy root is written as `<work>`;
- the disposable case folder is written as `<case>`.

The replacement applies to command arguments,
child environment values,
standard output,
standard error,
returned errors and log file contents.
The recipe driver literal is `/guest-propagation-capture-inert/run-fixture.ts`.
No time,
process identifier,
host name or machine field appears in a fixture.

Artifacts record the log folder's directories and files relative to it,
with modes as four octal digits.
The `snapshot` directory mode is recorded,
but its recursive copied contents are not,
so the Rust tests materialize `sample_library.rs.fixture` and
`Cargo.toml.fixture` into a disposable package tree instead of copying the
checkout.
Pulled log files are written by the inert stand-in with mode `0600`,
which the Rust test stand-in also states explicitly.

## Cases

`cases.json` holds 45 cases over the TypeScript driver entry point.
Every case records its argument words,
backend environment,
CHECK_HOME flag,
control file changes,
exit status,
stdout,
stderr,
parsed error name and message,
every stand-in call with its selected child environment,
and the log folder artifacts.

- Option and validation cases cover:
  default guest name and log folder,
  `--name`,
  `--log-dir`,
  `--keep-guest`,
  `--backend`,
  `MVM_BACKEND`,
  first-occurrence flags,
  unknown flags,
  a last-word flag,
  an empty argument list,
  a flag-shaped first word,
  a missing backend,
  an unknown backend,
  a backend refusal before unknown-step validation,
  an unknown step with a valid backend,
  recipe success and failure,
  and a named `CHECK_HOME` child environment.
- Build cases cover:
  the libvirt and OVH backends,
  snapshot archive and push arguments,
  clearing an old guest log without root words,
  shared-folder preparation and its failure,
  tar and push failures with kept `.failed` logs,
  launcher status 3,
  a non-zero `DONE=` status,
  an ended line with no status,
  and pull failures for a file the guest holds,
  a file the guest does not hold and an unanswerable guest.
- Run cases cover:
  the libvirt and OVH arm scripts and commands,
  the `SKIPPED` grep and marker checks in the exact `.step.sh` bytes,
  a successful pulled marker log,
  missing first,
  middle and last markers,
  an absent pulled log,
  pull failures held and unknown,
  launcher refusal status 1,
  and a non-zero detached status.
- Whole-run cases cover:
  create,
  prepare,
  build,
  run and destroy order,
  `--keep-guest` without destroy,
  keep after a work refusal,
  create refusal without destroy,
  prepare refusal with destroy,
  work refusal with destroy success,
  work refusal with destroy failure reported beside the first refusal,
  and destroy refusal after successful work.

## Terms covered by the TypeScript tests

`package/git-policy/cli/bin/mvm-guest-backend.unit.test.ts` checks:
every `*-guest.ts` driver refuses a run with no backend named before an
unknown step,
naming `propagation-step-guest.ts` in its reading,
and the e2e sources never spell a backend at a call site.
The Rust corpus covers the backend-before-step refusal through
`cli-no-backend`,
`cli-no-backend-create`,
`cli-unknown-backend`,
`cli-unknown-backend-over-unknown-step` and
`cli-unknown-step`;
the Rust source guard refuses literal backend names in the added
propagation sources.

`package/git-policy/cli/e2e/guest-driver-commands-name-env-local-json.unit.test.ts`
covers the printed usage command of the old TypeScript driver and the page's
fenced command, requiring the secret launcher before `node`.
The Rust binary has no printed usage command,
so this check stays with the TypeScript file.

`package/git-policy/cli/e2e/guest-drivers-ask-whether-their-guest-is-listed.unit.test.ts`
and
`package/git-policy/cli/e2e/a-check-gives-its-children-a-home.unit.test.ts`
do not name this driver;
the shared `CHECK_HOME` child environment is still captured by
`cli-create-check-home`.

The shared helper tests in `package/git-policy/cli/bin/mvm-guest-*.unit.test.ts`
remain the authority for the operations this driver imports.
The corpus exercises those imported paths through the driver itself:
option scanning,
backend resolution,
recipe arguments,
snapshot archive and push,
shared-folder preparation,
detached script files and launcher refusals,
tail and pull reads,
arm markers,
whole-run lifecycle and multiple failures.

## Limitations

- The stand-ins do not execute the generated guest shell scripts.
  Their exact `.step.sh` and `.launch.sh` bytes are recorded as artifacts.
- The detached completion timeout branch is not captured because it waits out
  the driver's complete timing bound.
  The shared completion state machine owns that branch in
  `git_policy_cli_container_tests` and its controls.
- The snapshot subtree contents are not recorded;
  its copy is exercised by the Rust test against the committed sample
  `.rs.fixture` and `Cargo.toml.fixture` files.
- The capture never ran a real guest,
  VM,
  container runtime,
  ZFS tool,
  network request,
  credential,
  installer or host service.
