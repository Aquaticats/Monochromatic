# Guest ZFS doctor reference fixtures

## Status

Unapproved and non-final reference capture for issue 6360.
It records the TypeScript behavior before the Rust port of the ZFS doctor guest driver.
The owner has not accepted the Rust port or these fixtures.

## Boundary

These fixtures are the durable oracle for the `cli.e2e` modules ported from:

- `package/git-policy/cli/e2e/doctor-zfs-route-guest.ts`
- `package/git-policy/cli/e2e/doctor-guest-private-mounts.ts`
- `package/git-policy/cli/e2e/doctor-zfs-route-guest-required-log-lines.ts`

They freeze the CLI options,
environment defaults,
validation order,
command ordering,
guest and log paths,
errors including multiple failures,
generated script text,
child environments and output.
They define no Rust names,
crate layout,
task bindings,
shared interfaces or production rollout.

## Captured revision

Captured at commit `4a41056d5f0927d0543cc1a8cdb0cb0249f04242`
before any TypeScript or Rust source edit of this task.
The captured TypeScript sources are unchanged at that commit.
The capture ran with Node v26.15.1.
No TypeScript generator is committed.

The captured driver files are the three listed under Boundary.
The shared modules inspected for their command inputs and environment rules are:

- `package/git-policy/cli/bin/mvm-guest-backend.ts`
- `package/git-policy/cli/bin/mvm-guest-bounds.ts`
- `package/git-policy/cli/bin/mvm-guest-command-line.ts`
- `package/git-policy/cli/bin/mvm-guest-detached-script.ts`
- `package/git-policy/cli/bin/mvm-guest-detached-script-the-guest-log-files.ts`
- `package/git-policy/cli/bin/mvm-guest-arm-log.ts`
- `package/git-policy/cli/bin/mvm-guest-error.ts`
- `package/git-policy/cli/bin/mvm-guest-guest-facts.ts`
- `package/git-policy/cli/bin/mvm-guest-host-command.ts`
- `package/git-policy/cli/bin/mvm-guest-listing.ts`
- `package/git-policy/cli/bin/mvm-guest-options.ts`
- `package/git-policy/cli/bin/mvm-guest-recipe-step.ts`
- `package/git-policy/cli/bin/mvm-guest-script.ts`
- `package/git-policy/cli/bin/mvm-guest-shared-folder.ts`
- `package/git-policy/cli/bin/mvm-guest-step-command.ts`
- `package/git-policy/cli/bin/mvm-guest-step-command-the-step-ending.ts`
- `package/git-policy/cli/bin/mvm-guest-whole-run.ts`
- `package/git-policy/cli/bin/native-rented-machine-listing.ts`
- `package/git-policy/cli/bin/native-wrapper-snapshot.ts`
- `package/git-policy/cli/bin/native-verification-process.ts`
- `package/git-policy/cli/bin/native-gate-run.ts`
- `package/git-policy/cli/bin/native-gate-error.ts`
- `package/git-policy/cli/bin/native-release-host-control-requirements.ts`
- `package/git-policy/cli/bin/the-home-a-check-gives-its-children-for-tests.ts`
- `package/git-policy/cli/bin/fixture-git-environment-for-tests.ts`
- `package/git-policy/cli/bin/command-deadline.ts`
- `package/git-policy/cli/bin/process-group-stop.ts`
- `package/git-policy/cli/bin/mvm-guest-live-steps.ts`
- `package/git-policy/cli/e2e/adoption-guest-arms/adoption-fixture.ts`

## Files

- `cases.json`:
  forty cases recording input and expected output.
  Each case records its argv,
  environment,
  scripted stand-in answers,
  optional provider record,
  optional stale snapshot and default log folder flag,
  together with exit status,
  standard output and error,
  ordered calls with their selected child environment,
  the log folder record,
  log entries with modes and contents,
  snapshot existence,
  stale-file removal,
  the driver home tree and the check-home tree when one is named.
- `constants.json`:
  the exact `inDoctorMounts` string and the thirty-two `GREEN_MARKERS` lines.
- `REPRODUCE.md`:
  how the corpus was produced and how to repeat it.

## Terms covered by the TypeScript tests

`e2e/guest-drivers-ask-whether-their-guest-is-listed.unit.test.ts`
covers the doctor driver's `create` step:

- an unreadable listing refuses with the listing command,
  what the provider said and that the same call may run again,
  and creates no guest,
  covered by `create-listing-unreadable-provider-500` and
  `create-listing-unreadable-empty`;
- a listing naming the guest refuses the name and creates nothing,
  covered by `create-listing-listed`;
- a listing read and naming another guest asks the recipe for the guest,
  covered by `create-listing-other`;
- the doctor driver throws plain `Error` for its own refusals,
  covered by every refusal's `Error: ` prefix.

`e2e/a-check-gives-its-children-a-home.unit.test.ts`
covers the doctor driver started with `CHECK_HOME`:
the first child receives the check home's variables,
the recipe create writes beneath the check home,
and the driver's account home holds nothing the child wrote,
covered by `create-check-home`.

`e2e/guest-driver-commands-name-env-local-json.unit.test.ts`
covers the driver's printed usage command as source text.
The Rust port has no printed usage command,
so this source-text term is not captured here.

`bin/mvm-guest-whole-run.unit.test.ts`
covers the shared `all` lifecycle through the doctor driver:
create,
prepare,
work and destroy order,
creation refusal without destruction,
destruction after a prepare or work refusal,
`--keep-guest` without destruction,
and a destruction that also refused beside the first refusal,
covered by the `all-*` cases.

`bin/mvm-guest-options.unit.test.ts`
covers the shared word scan through the driver:
default guest name and default log folder,
first-occurrence flag values,
empty flag values,
a flag as last word,
unknown flags,
and flags before the step,
covered by the `destroy-keep-guest-*` and `unknown-step-*` cases.

`bin/mvm-guest-arm-log.unit.test.ts`
covers the arm log checks through the driver:
a line beginning with `SKIP`,
missing markers in their listed order,
and markers inside longer lines,
covered by `arm-missing-markers` and `arm-skip-line`.

`bin/mvm-guest-listing.unit.test.ts`
covers the listing name matching behind `create-listing-listed` and
`create-listing-other`.

The capture also fixes these doctor-specific terms:

- all six steps and unknown step validation after the log folder is made;
- missing and unknown backend refusals before any log folder is made;
- recipe prepare and destroy success and failure;
- build snapshot replacement,
  `--exclude=target` and `--exclude=node_modules`,
  shared folder preparation for the remote backend,
  detached build script text,
  build and arm log paths and modes;
- arm success,
  marker refusal,
  skip refusal,
  launcher refusal,
  nonzero script ending,
  and the printed claim count;
- virtual provider hostname lookup from a home record,
  from the provider records override,
  and the cloud fallback when no record exists;
- multiple failures of `all` on standard error.

## Normalization and limits

Each capture ran twice in separate work and output folders,
and `diff -rq` compared both output folders byte for byte.
Both files matched.

Only these normalizations are applied:

- the disposable case folder appears as `<case>`;
- the temporary repository copy root appears as `<repo>`;
- the default log folder appears as `<default-log-dir>`;
- the temporary copy's hard-wired recipe driver expression is replaced
  before execution by the inert literal
  `/step-doctor-capture-inert/run-fixture.ts`;
- an uncaught driver error is recorded by a wrapper as
  `Name: message` with exit status one,
  without Node stack frames;
- file modes are recorded as four octal digits;
- the `snapshot/` subtree children are excluded from file records,
  while the `snapshot` directory entry and its mode remain;
- check-home trees record names and directory flags,
  not modes that depend on the process umask.

No clock,
process identifier,
user,
host,
machine address or provider value appears in any file.
No output field uses live machine or provider state.

Limitations:

- The capture never ran a real guest,
  VM,
  container runtime,
  ZFS tool,
  network request,
  credential,
  installer or host service.
- The temporary capture tree had a fixed `PATH` holding only inert local
  Node stand-ins named `mvm`,
  `node` and `tar`,
  each recording its call and answering from the case's scripted answers.
- The recipe path in the temporary copy was inert and no real recipe ran.
- A detached script's own shell is not executed.
  Its exact `.step.sh` and `.launch.sh` bytes are recorded,
  and its waited status is supplied by scripted answers.
- The snapshot subtree holds minimal placeholder bytes and is not recorded.
- Operating-system error wording outside the captured paths is not pinned.
- Real timeouts,
  signal delivery,
  process groups and live-step interruption are shared infrastructure
  reached through the container test crate's controls rather than this corpus.
