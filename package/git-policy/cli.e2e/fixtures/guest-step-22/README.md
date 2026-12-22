# Step 22 guest driver reference fixtures

## Status

Unapproved and non-final reference capture for issue 6360.
It records TypeScript behavior before the Rust port of
`package/git-policy/cli/e2e/zfs-step-22-measurements-guest.ts`,
`package/git-policy/cli/e2e/step-22-arms/`,
and their shared guest helpers.
The owner has not accepted the Rust port or these fixtures.

## Boundary

These files are the durable oracle for the step 22 measurement driver:
its command line,
defaults,
backend resolution,
recipe steps,
measurement arm order,
detached scripts,
host shared log readers,
backend-specific log reader selection,
refusals and multiple-failure lines.
They define no Rust names,
crate layout,
task bindings,
shared interfaces or production rollout.

The capture runs the actual TypeScript with inert local Node stand-ins
for `node`,
`mvm` and `tar` on a fixed `PATH` inside a disposable case tree.
The stand-ins record every call and write only fixture-local files.
No guest,
VM,
container service,
ZFS tool,
network,
rental,
credential,
installer or system state was used.

## Captured revision

Captured from the checked-out tree at commit
`6e6ed82e785153f75c33eebc1f583f51b9fa46b2`.
The last change to each captured TypeScript module is:

- `package/git-policy/cli/e2e/zfs-step-22-measurements-guest.ts`:
  `3cb0fba3992470f190d66028512655b23e55fcb8`
- `package/git-policy/cli/e2e/step-22-arms/crate-build.ts`:
  `4b1daf4e1d62a2dddf17bea3511b1bef4d952b8f`
- `package/git-policy/cli/e2e/step-22-arms/detached-step.ts`:
  `4b1daf4e1d62a2dddf17bea3511b1bef4d952b8f`
- `package/git-policy/cli/e2e/step-22-arms/holder-scan-arm.ts`:
  `4b1daf4e1d62a2dddf17bea3511b1bef4d952b8f`
- `package/git-policy/cli/e2e/step-22-arms/host-shared-log.ts`:
  `4b1daf4e1d62a2dddf17bea3511b1bef4d952b8f`
- `package/git-policy/cli/e2e/step-22-arms/measurement-arm.ts`:
  `4b1daf4e1d62a2dddf17bea3511b1bef4d952b8f`
- `package/git-policy/cli/e2e/step-22-arms/measurement-fixture.ts`:
  `4b1daf4e1d62a2dddf17bea3511b1bef4d952b8f`
- `package/git-policy/cli/e2e/step-22-arms/detached-step.unit.test.ts`:
  `b906bfcf4b91b417889c2d9bbeeb75a0fc34993b`

The capture ran with Node v26.15.1.

## Files

- `constants.json`:
  the measurement constants exported by `measurement-fixture.ts`:
  guest paths,
  pool names,
  log names,
  expected markers,
  timeouts and margins.
- `host_shared_log.json`:
  `sharedFile`,
  `lastLineWithText`,
  `pullSharedLog` and `discardSharedLog`
  on present,
  missing,
  empty,
  whitespace,
  trailing-newline and path-normalization inputs.
- `readers.json`:
  `readersOfOneRun` for the mounted `libvirt` backend and the
  guest-asking `ovh` backend,
  with the readers' answers,
  the recorded `mvm` calls,
  the pulled file and the shared file state after discard.
- `cli_cases.json`:
  the driver's command line cases.
  Every case records the input words,
  backend environment,
  scenario settings and expected result,
  exit status,
  standard output and error,
  recorded program calls,
  log folder entries with contents and modes,
  host shared and machine files,
  and the check-home folders when `CHECK_HOME` is set.
  The cases cover:
  - `create`,
    `prepare`,
    `destroy`,
    `run` and `all`;
  - default and explicit guest names and log folders;
  - default log folder resolution and `CHECK_HOME` folder creation;
  - duplicate and valueless flags,
  - unknown flags and unknown steps;
  - missing and unknown backends,
  - the backend flag and environment fallback;
  - recipe failures for create,
    prepare and destroy;
  - `all` destroy after a prepare refusal,
  - a work push refusal with the kept `.failed` log,
  - and the ignored `--keep-guest` flag;
  - full `run` on mounted and guest-asking backends,
  - a virtual provider record choosing the hostname;
  - missing arm markers,
    a `SKIP` line,
    missing holder-scan timing;
  - detached script statuses `1`,
    `DONE=x`,
    launcher status 3,
    and a failed shared-folder preparation.

## Determinism and normalization

The same capture ran twice in separate output directories,
and `diff -r` compared both directories byte for byte with no differences.
This included every rejection case.

Normalization applied before writing:

- Every occurrence of the disposable case root path is replaced by `<case>`.
- In the temporary capture copy only,
  the hard-wired recipe driver in `mvm-guest-recipe-step.ts` is replaced
  before execution by the inert literal `/step-22-capture-inert/run-fixture.ts`.
- The fixed child `PATH` begins with the case's own stand-in folder,
  followed by `/usr/bin:/bin`.
- The `mvm` stand-in writes pulled log files with owner-only `0600` mode,
  matching the mode TypeScript sets on its own logs,
  because the capture records log modes and must not depend on `mvm`.
- The `CHECK_HOME` runtime folder keeps its `0700` mode.
  Other `CHECK_HOME` folders omit modes because Node creates them through
  the process umask.
- Shared-folder and machine-file trees record names and contents only,
  not the stand-in's file modes.
- No timestamp,
  duration,
  process identifier,
  user,
  host or machine identifier appears in any file.
- No output field uses a live machine or provider value.

## Reproduction steps

At revision `6e6ed82e785153f75c33eebc1f583f51b9fa46b2`:

1.  Run Node v26.15.1 with a capture script kept outside the repository.
2.  For each case,
   create a disposable case root with a temporary copy of the TypeScript
   import closure under `package/git-policy/cli`,
   a symlink to the package's `node_modules`,
   and minimal placeholder files for every wrapper snapshot entry.
3.  Replace the recipe driver `resolve(...)` expression in the temporary copy
   of `package/git-policy/cli/bin/mvm-guest-recipe-step.ts` with the inert
   literal `/step-22-capture-inert/run-fixture.ts`.
4.  Create executable Node stand-ins named `node`,
    `mvm` and `tar` in the case's
   stand-in folder.
   The stand-ins only append JSON call records,
   return scripted statuses,
   and write logs or machine files inside the case root.
5.  Run the driver module in a Node child with the case's argv and an isolated
   environment carrying `HOME`,
   `CHECK_HOME` when requested,
   `MVM_BACKEND` when requested,
   and the fixed `PATH`.
   Catch the thrown error in the child wrapper and write its name and message.
6.  Normalize the recorded result as listed above,
   serialize every document with two-space JSON indentation and a final newline,
   and write the four files.
7.  Run the capture twice into separate output directories and compare with
   `diff -r`.

## Covered TypeScript tests

The corresponding TypeScript unit test is
`package/git-policy/cli/e2e/step-22-arms/detached-step.unit.test.ts`.
Its two backend arms are captured in `readers.json`:
the mounted backend reads the host share and makes no `mvm` call,
and the backend that keeps the folder in the guest asks `mvm` for the last
line,
pulls with `mvm pull`,
and discards with `mvm exec ... rm --force`.

The shared guest helper tests in
`package/git-policy/cli/e2e/` and `package/git-policy/cli/bin/`
remain the authority for the operations this driver imports.
`cli_cases.json` exercises those imported paths through the driver itself:
argument scanning,
backend resolution,
recipe arguments,
shared-folder preparation,
detached script files and launcher refusal,
host and guest log pull,
arm markers,
multiple failures and `CHECK_HOME` folders.

## Limitations

- The capture uses inert stand-ins only.
  It does not run a guest,
  VM,
  container,
  ZFS command,
  real `mvm`,
  real recipe or network action.
- Detached guest scripts are recorded as text in `log_dir` and pushed as
  arguments;
  the stand-in `mvm` writes their expected logs instead of executing them.
- The capture script is not committed.
- `CHECK_HOME` folder modes other than `runtime` are not captured because Node
  applies the process umask to them.
- Shared-folder and machine-file modes are not captured because the stand-in
  writes them.
- Git object IDs,
  source paths and commit hashes are fixed text in the inputs and metadata,
  not produced by a live repository or service in the cases.
