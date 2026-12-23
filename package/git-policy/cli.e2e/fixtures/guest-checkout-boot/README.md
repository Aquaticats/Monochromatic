# Checkout boot guest driver reference fixtures

## Status

Unapproved and non-final reference capture for issue 6360.
It records TypeScript behavior before the Rust port of
`package/git-policy/cli/e2e/zfs-step-19-guest.ts`,
the whole `package/git-policy/cli/e2e/step-19-guest-arms/` directory,
and the shared guest helpers they import.
The owner has not accepted the Rust port or these fixtures.

## Boundary

These files are the durable oracle for the step 19 guest driver and its arms:
its command line,
defaults,
backend resolution,
recipe steps,
arm order,
migration steps,
detached scripts,
error sentences and multiple-failure lines.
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

## The changeover arm

The recording held one arm more,
`changeover`:
it rehearsed the change of the installed root copy from release 0.6.1-alpha.106 to 0.6.1-alpha.110,
which this machine made in December 2026.
That change is finished and tests here cover current releases only,
so the arm,
its cases and its calls in the two whole runs were taken out by hand on 2026-12-22.

A run of that day had stopped in the arm,
which says nothing about either release:
the shutdown arm before it had left a parent folder record without the checkout's dataset ID,
and the build of that day refused the same record after a reboot that changed the checkout's device number.
With the dataset ID added to that record,
that build started and attached every clone.
The shutdown arm writes the record as the release does since then.

## Captured revision

Captured from the checked-out tree at commit
`4a41056d5f0927d0543cc1a8cdb0cb0249f04242`.
The captured TypeScript sources are unchanged at that commit:

- `package/git-policy/cli/e2e/zfs-step-19-guest.ts`
- `package/git-policy/cli/e2e/step-19-guest-arms/arms.ts`
- `package/git-policy/cli/e2e/step-19-guest-arms/boot-answer.ts`
- `package/git-policy/cli/e2e/step-19-guest-arms/boot-the-boot-steps.ts`
- `package/git-policy/cli/e2e/step-19-guest-arms/boot.ts`
- `package/git-policy/cli/e2e/step-19-guest-arms/build.ts`
- `package/git-policy/cli/e2e/step-19-guest-arms/changeover.ts`
- `package/git-policy/cli/e2e/step-19-guest-arms/enclosed-unit.ts`
- `package/git-policy/cli/e2e/step-19-guest-arms/fixture.ts`
- `package/git-policy/cli/e2e/step-19-guest-arms/guest-test-run.ts`
- `package/git-policy/cli/e2e/step-19-guest-arms/layout.ts`
- `package/git-policy/cli/e2e/step-19-guest-arms/migration-boot-plan.ts`
- `package/git-policy/cli/e2e/step-19-guest-arms/migration-checkout-switch.ts`
- `package/git-policy/cli/e2e/step-19-guest-arms/migration-doctor-report.ts`
- `package/git-policy/cli/e2e/step-19-guest-arms/migration-layout-names.ts`
- `package/git-policy/cli/e2e/step-19-guest-arms/migration-step.ts`
- `package/git-policy/cli/e2e/step-19-guest-arms/migration-the-migration-steps.ts`
- `package/git-policy/cli/e2e/step-19-guest-arms/migration-unmounted-entry.ts`
- `package/git-policy/cli/e2e/step-19-guest-arms/migration.ts`
- `package/git-policy/cli/e2e/step-19-guest-arms/refused-removal.ts`
- `package/git-policy/cli/e2e/step-19-guest-arms/run-every-arm.ts`
- `package/git-policy/cli/e2e/step-19-guest-arms/shutdown.ts`
- `package/git-policy/cli/e2e/step-19-guest-arms/steps.ts`
- `package/git-policy/cli/e2e/step-19-guest-arms/the-built-removal-arm.ts`
- `package/git-policy/cli/e2e/step-19-guest-arms/the-claim-owner-control.ts`
- `package/git-policy/cli/e2e/adoption-guest-arms/detached-step.ts`

The shared helpers imported by those modules were inspected for their
commands,
environment and failure lines:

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
- `package/git-policy/cli/bin/mvm-guest-reboot-request.ts`
- `package/git-policy/cli/bin/mvm-guest-recipe-step.ts`
- `package/git-policy/cli/bin/mvm-guest-script.ts`
- `package/git-policy/cli/bin/mvm-guest-shared-folder.ts`
- `package/git-policy/cli/bin/mvm-guest-step-command.ts`
- `package/git-policy/cli/bin/mvm-guest-step-command-the-step-ending.ts`
- `package/git-policy/cli/bin/mvm-guest-whole-run.ts`

The capture ran with Node v26.15.1.

## Files

- `module-data.json`:
  the exported constants of `fixture.ts`,
  `layout.ts` and `migration-layout-names.ts`;
  the migration table,
  shell header and loaded-checkout lines;
  the default doctor report step and unmounted-entry step;
  the doctor faults
  `the-configuration-names-the-boot-checkout`,
  `the-record-is-taken-away` and `one-check-line-is-dropped`;
  and the unmounted fault `the-flag-is-cleared`.
- `cli_cases.json`:
  every driver step
  (`create`,
  `prepare`,
  `destroy`,
  `layout`,
  `build`,
  `rebuild`,
  `harness`,
  `record`,
  `units`,
  `refusals`,
  `underlay`,
  `snapdir`,
  `boot`,
  `boot-install`,
  `boot-clone`,
  `boot-reboot`,
  `boot-read`,
  `boot-read-failed`,
  `migration`,
  `shutdown`,
  `refused-removal`,
  `enclosed-unit`,
  `claim-owner`,
  `built-removal`,
  `remove`,
  `all` and `all --keep-guest`),
  plus rejection cases for:
  unknown steps,
  missing and unknown backends,
  duplicate flags where the first occurrence wins,
  an ignored unknown flag,
  a trailing flag without a value,
  recipe create,
  prepare and destroy failures,
  an `all` create failure,
  an `all` prepare-and-destroy double failure,
  a retried guest exec failure,
  missing markers for units,
  underlay and snapdir,
  `SKIPPED` lines and missing test names for the enclosed-unit and
  refused-removal arms,
  detached script statuses `7`,
  empty log and log without status,
  launcher statuses `3` and `1`,
  shared-folder failures with and without an answer,
  tar failure,
  a boot-read clone query failure,
  a boot-id query failure,
  and unknown doctor and unmounted fault names.
  Each case records argv,
  environment,
  exit status,
  stdout,
  stderr,
  thrown error name and message,
  ordered program calls,
  log-folder entries with modes and text,
  and guest-shared entry names.

## Determinism and normalization

The capture ran twice into separate work and output directories,
and `diff -r` compared both output directories byte for byte with no differences,
including every rejection case.

Normalization applied before writing:

- Every occurrence of the disposable case root path is replaced by `<case>`.
- In the temporary capture copy only,
  the hard-wired recipe driver in `mvm-guest-recipe-step.ts` is replaced
  before execution by the inert literal `/step-19-capture-inert/run-fixture.ts`.
- The fixed child `PATH` begins with the case's own stand-in folder,
  followed by `/usr/bin:/bin`.
- The inert `node` stand-in creates the `--log-dir` folder its recipe step is given,
  as the real recipe's `create` step does.
- The inert `mvm` stand-in writes pulled logs with owner-only `0600` mode
  and models boot ids from a deterministic reboot counter.
- The inert `tar` stand-in writes inert ASCII archive content
  with mode `0644` and never creates a real archive.
- The log folder's `snapshot` directory records only its name,
  kind and mode;
  its placeholder tree is not copied into the fixture.
- Guest-shared entries record names,
  kinds and modes only,
  not their text.
- No timestamp,
  duration,
  process identifier,
  user,
  host or machine identifier appears in any file.

## Reproduction steps

At revision `4a41056d5f0927d0543cc1a8cdb0cb0249f04242`:

1.  Run Node v26.15.1 with a capture program kept outside the repository.
2.  For each case,
    create a disposable case root holding a temporary copy of
    `package/git-policy/cli/bin` without unit tests,
    `e2e/zfs-step-19-guest.ts`,
    `e2e/step-19-guest-arms`,
    `e2e/adoption-guest-arms`,
    and `package.json`,
    with a link to the package's `node_modules`
    and minimal placeholder files for every wrapper snapshot entry.
3.  Replace the recipe-driver `resolve(...)` expression in the temporary copy
    of `package/git-policy/cli/bin/mvm-guest-recipe-step.ts`
    with the inert literal `/step-19-capture-inert/run-fixture.ts`.
4.  Create executable inert Node stand-ins named `node`,
    `mvm` and `tar` in the case's stand-in folder.
5.  Run the driver module in a Node child with the case's argv and an isolated
    environment carrying `HOME`,
    the fixed `PATH`,
    the selected backend variable and any scenario variable.
   Catch the thrown error in the child and record its name and message.
6.  Normalize as listed above,
   serialize both JSON documents with two-space indentation and a final newline,
   and write both files.
7.  Run the capture twice into separate output directories and compare with
   `diff -r`.

The TypeScript generator is not committed.
The two JSON files and this record are the durable corpus.

## Covered TypeScript tests

No dedicated unit test file exists for the step 19 guest driver or its arms
at the captured revision.
The corresponding TypeScript coverage of the shared helper behavior lives in:

- `package/git-policy/cli/bin/mvm-guest-arm-log.unit.test.ts`
- `package/git-policy/cli/bin/mvm-guest-backend.unit.test.ts`
- `package/git-policy/cli/bin/mvm-guest-command-line.unit.test.ts`
- `package/git-policy/cli/bin/mvm-guest-detached-script.unit.test.ts`
- `package/git-policy/cli/bin/mvm-guest-listing.unit.test.ts`
- `package/git-policy/cli/bin/mvm-guest-options.unit.test.ts`
- `package/git-policy/cli/bin/mvm-guest-reboot-request.unit.test.ts`
- `package/git-policy/cli/bin/mvm-guest-recipe-step.unit.test.ts`
- `package/git-policy/cli/bin/mvm-guest-shared-folder.unit.test.ts`
- `package/git-policy/cli/bin/mvm-guest-step-command.unit.test.ts`
- `package/git-policy/cli/bin/mvm-guest-whole-run.unit.test.ts`

The driver cases exercise those imported paths through the real driver:
argument scanning,
backend resolution,
recipe arguments,
guest script command lines,
detached scripts and launcher refusals,
host and guest log pulls,
arm marker checks,
`SKIPPED` checks,
missing test names,
multiple failures and boot-id queries.

## Limitations

- The capture uses inert stand-ins only.
  It does not run a guest,
  VM,
  container,
  ZFS command,
  real `mvm`,
  real recipe or network action.
- Guest scripts are recorded as exact argument text and as detached script
  files;
  the stand-in `mvm` returns the shared marker text instead of executing them.
- A `boot-reboot` case with the same boot id after the reboot is not captured,
  because the TypeScript wait would poll until its ten-minute reboot bound.
- No `CHECK_HOME` case is captured for this driver.
- The `all` success case relies on the inert `node` stand-in creating the log
  folder its recipe `create` step is given,
  as the real recipe does.
- Shared-folder and guest-shared entry text and modes are not captured.
