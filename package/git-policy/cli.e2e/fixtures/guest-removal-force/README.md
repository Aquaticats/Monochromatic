# Guest removal-force reference fixtures

## Status

Unapproved and non-final reference capture for issue 6360.
They record the TypeScript behavior of
`package/git-policy/cli/e2e/removal-force-guest.ts`,
`package/git-policy/cli/e2e/removal-force-guest-arms.ts` and
`package/git-policy/cli/e2e/removal-force-guest-arm-scripts.ts`
before the Rust port.
The owner has not accepted the Rust port or these fixtures.

## Boundary

These fixtures are the durable oracle for
`check_guest_removal_force` and the reusable removal-force Rust module.
They capture the current TypeScript answers on fixed inputs:
the arm catalog,
arm selection,
nextest filtersets,
marker lists,
the build and arm scripts,
the parent driver's options,
backend resolution,
recipe and detached-script argument arrays,
written guest files,
host logs and modes,
stdout,
stderr,
and error class names and messages.
They do not define Rust names,
crate layout,
task bindings,
shared interfaces or production rollout.

The capture never contacted a real guest,
VM or container service,
ZFS tool,
network,
rental,
credential,
installer or system state.
A disposable repository-shaped copy ran with a fixed `PATH` of inert local
stand-ins named `node`,
`mvm` and `tar`.
The copy replaced the hard-wired external recipe runner path with the literal
`<recipe-driver>` before any case ran,
and created no runner file there.
No stand-in executed a shell script,
opened a guest or performed a guest action.

## Captured revision

Captured at commit
`6e6ed82e785153f75c33eebc1f583f51b9fa46b2`.
The TypeScript sources read by the capture were unchanged by the fixture
commit, and the old TypeScript and commands were left untouched.
The capture ran with Node v26.15.1.

The reachable TypeScript modules are listed in each document's `sources` field.
The capture also read the shared
`package/caught-value/core/src/index.ts`,
`package/async-time/core/src/index.ts` and its sibling timing modules,
and
`package/test-harness/core/src/git-fixture-environment-for-tests.ts`
through their package entry points.

## Fixtures

`arms_cases.json` holds the arm catalog and the actual TypeScript answers of
`selectedArms`,
`filtersetOf` and `markersOf`.
Its selection cases cover the empty word,
one arm,
an arm with a suffix,
reordered and duplicated names,
a single unknown name,
several unknown names,
an empty segment,
a trailing comma and a leading space.
Its filterset and marker cases cover an empty selection,
one arm,
two arms,
an arm with two markers,
and the whole catalog.

`scripts_cases.json` holds the exported constants,
the `THE_POOLS` records,
`buildScript` with `fresh` false and true,
and `armScript` for a default guest name,
a name and markers containing quotes,
empty markers and a marker containing spaces.
The guest files written into the log folder pin the same scripts byte for byte
through the driver cases.

`driver_cases.json` holds cases over the actual TypeScript entry point in
disposable repository-shaped copies.
Each case records the input
(argument words,
environment,
seed files and scripted stand-in answers)
and the normalized observed result:

- process exit status,
  standard output and standard error,
  including console lines before the final error,
- ordered program calls with each complete argument array,
- the log folder path,
  existence and permission mode,
- whether the snapshot folder and a stale file under it exist,
- every remaining file under the log folder with its mode and text,
  excluding the copied snapshot contents.

The cases cover:

- missing,
  empty,
  unknown and flag-over-environment backends,
  and environment-only backends;
- unknown steps,
  an empty step,
  and unknown arms before step dispatch,
  with backend validation first;
- the default guest name and log folder,
  and explicit `--name`,
  `--log-dir`,
  `--keep-guest`,
  `--fresh`,
  `--arms` and `--backend`;
- the `create`,
  `prepare` and `destroy` recipe steps for every backend,
  their argument order and the create-only machine words,
  and a refused recipe step with forwarded output;
- the `build` step's snapshot removal and copy,
  tar archive and push,
  detached step and launcher files,
  pushes,
  launcher call,
  last-line wait,
  pull,
  every backend's shared-folder preparation once per guest,
  a refused tar,
  snapshot push,
  shared-folder command,
  step push and launch push,
  launcher statuses three and one,
  a nonzero ending,
  a missing status,
  an empty pulled log,
  and a failed pull whose guest probed held,
  absent or unknown;
- the `arm` step's selected arm order,
  filterset and marker lines,
  all-arm default,
  one arm with two markers,
  missing markers with a successful and a failed shell wait,
  a `SKIPPED` line and a near miss inside a longer line,
  missing markers checked before `SKIPPED`,
  a nonzero shell ending,
  an empty shell log with complete markers,
  a launcher status,
  a held or unknown arm-log pull,
  and a virtual provider record naming libvirt;
- `all` in create,
  prepare,
  work and destroy order,
  create refusal without destruction,
  prepare refusal with destruction,
  work refusal with successful destruction,
  work and destruction both refusing with both lines and the work error,
  destruction refusal after success,
  `--keep-guest` on success,
  on a refused prepare step and on a refused arm,
  and a refused arm marker under destruction.

## Normalizations and limits

Each capture ran twice in separate work and output folders and
`cmp` reported the three JSON documents byte-identical.
Only these normalizations were applied:

- Each disposable case folder appears as `<case>`.
- The disposable repository mirror root appears as `<repo>`.
- The fixed stand-in `PATH` folder appears as `<standin-bin>`.
- The hard-wired recipe driver path is the literal `<recipe-driver>`.
- Node's uncaught-error source echo and stack frames are excluded;
  console lines printed before the error stay before the
  `ErrorName: message` line.
- Snapshot copy contents and modes are not stored;
  only the snapshot folder's and a stale marker file's existence are recorded.
- The capture copy removed the driver shebang only through Node's normal
  TypeScript loading.

Process scheduling,
the detached completion timeout,
signals,
interrupts,
real `mvm` transport and real ZFS or Git actions are not captured.
A timeout case would wait out the driver's complete timing bound,
and the shared completion state machine owns that branch in
`git_policy_cli_container_tests`.
The TypeScript command line scans flags by hand and ignores unknown flags,
while the Rust port uses `clap` for its documented flags.
The captured cases pass documented flags once after the step word;
Rust CLI tests cover rejected grammar inputs separately.

## Reproduction

The capture program was a disposable Node module under the run's scratch
folder and is not committed.
From the repository root, with a disposable output and work folder each:

1. Copy the reachable TypeScript files of the driver and its helpers into a
   disposable repository-shaped mirror preserving `package/git-policy/cli`.
2. Recreate the workspace package links for `@monochromatic-dev/caught-value-core`,
   `@monochromatic-dev/async-time-core` and
   `@monochromatic-dev/test-harness-core`.
3. Replace the `RECIPE_DRIVER` path expression in the copied
   `mvm-guest-recipe-step.ts` with the literal `<recipe-driver>`,
   and create no recipe runner file.
4. Seed placeholder files for every wrapper snapshot entry under the mirror's
   `package` folders.
5. Write inert Node stand-ins named `node`,
   `mvm` and `tar` in one fixed `PATH` folder;
   each records its complete argument array and replays answers from the case.
6. Run the copied driver with the real Node executable and a cleaned
   environment holding only `PATH`,
   disposable `HOME`,
   `XDG_RUNTIME_DIR`,
   `TMPDIR`,
   `LANG=C`,
   `LC_ALL=C`,
   the stand-in case folder and the case's backend or provider variables.
7. Run every case twice and compare the output documents byte for byte.

The same captured cases are replayed by the Rust tests under
`package/git-policy/cli.e2e/tests/` without starting Node.
