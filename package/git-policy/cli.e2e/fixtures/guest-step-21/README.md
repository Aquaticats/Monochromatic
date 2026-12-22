# ZFS step 21 guest driver reference fixtures

## Status

Unapproved and non-final reference capture for issue 6360.
It records the TypeScript behavior before the Rust port of the step 21 guest driver and its arm steps.
The owner has not accepted the Rust port or these fixtures.

## Boundary

These fixtures are the durable oracle for the `cli.e2e` module ported from:

- `package/git-policy/cli/e2e/zfs-step-21-guest.ts`
- `package/git-policy/cli/e2e/step-21-arms/arms.ts`
- `package/git-policy/cli/e2e/step-21-arms/crate-build.ts`
- `package/git-policy/cli/e2e/step-21-arms/guest-tools.ts`
- `package/git-policy/cli/e2e/step-21-arms/step-21-fixture.ts`

The capture ran the driver with disposable stand-ins on a fixed `PATH` for `node`,
`mvm` and `tar`.
It also imported the step 21 fixtures module and the child environment helper directly.
No guest,
VM,
container,
ZFS tool,
network,
credential,
installer or real user state was touched.

## Captured revision

Captured at commit `6e6ed82e785153f75c33eebc1f583f51b9fa46b2`.

The shared helpers these sources import were inspected for their command inputs and environment rules:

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
- `package/git-policy/cli/bin/mvm-guest-shared-folder.ts`
- `package/git-policy/cli/bin/mvm-guest-step-command.ts`
- `package/git-policy/cli/bin/mvm-guest-step-command-the-step-ending.ts`
- `package/git-policy/cli/bin/mvm-guest-whole-run.ts`

## Fixtures

- `step-21-fixture.json`:
  guest paths,
  pool name,
  variables,
  log names,
  step bounds,
  margin and expected `STEP21` markers.
- `child-environment.json`:
  the guest driver's child environment with `CHECK_HOME` unset and set,
  including the directories it creates and the session places it removes.
- `driver-cases.json`:
  driver step outcomes for all steps,
  default flags and environment backend,
  recipe success and failure,
  unknown step,
  missing and unknown backend,
  tool install,
  detached script creation and completion,
  archive build,
  pool and arms ordering,
  arm marker and `SKIP` rejections,
  the whole run lifecycle and multiple failures.
  Each case records the argv,
  environment,
  scripted stand-in answers,
  optional precreated files,
  and the resulting exit status,
  thrown error name and message,
  console streams,
  ordered program calls,
  log path,
  and log tree with modes and text content.

## Normalization and limits

Each capture ran twice in the same disposable work area shape and the two output directories were byte-identical.

Only these normalizations were applied:

- Each case folder appears as `<case>`.
- The temporary copy of the repository layout appears as `<repo>`.
- Any other capture work path appears as `<work>`.
- Node stack frames are excluded;
  a thrown error is stored as its `name` and `message`.
- Standard error holds only console error lines;
  the thrown error is recorded separately.
- The snapshot directory contents are not copied into the fixture;
  only the directory entry and its mode are recorded.
- `subject.tar.gz` is inert ASCII stand-in content,
  not a real archive,
  so its SHA-256 is deterministic.
- Detached script answers supply `DONE=` on the first status poll,
  so no clock or sleep value appears in the record.
- The driver runs in a disposable copy with its shebang removed and its recipe path resolving inside that copy;
  no real recipe runner exists there and `node` on the fixed `PATH` is an inert stand-in.

## Reproduction

The capture probe was a disposable TypeScript program kept outside the repository.
Run it twice from the repository root with two output directories under a scratch folder,
then compare the two directories byte for byte.

```sh
# repository root; scratch only
REPO_ROOT="$PWD" CAPTURE_WORK="$HOME/temp/agent/guest-step-21-work" \
  CAPTURE_OUT="$HOME/temp/agent/guest-step-21-a" node --no-warnings capture.ts
REPO_ROOT="$PWD" CAPTURE_WORK="$HOME/temp/agent/guest-step-21-work" \
  CAPTURE_OUT="$HOME/temp/agent/guest-step-21-b" node --no-warnings capture.ts
diff -rq "$HOME/temp/agent/guest-step-21-a" "$HOME/temp/agent/guest-step-21-b"
```

The TypeScript generator is not committed.
The three JSON files and this record are the durable corpus.

## Limitations

- Operating-system error wording for a missing archive or unreadable file is not captured,
  because Rust and Node spell those sentences differently.
- The live step signal watch and process-group stop in the TypeScript step executor are ported by the shared container test crate;
  this corpus records their external command and file effects only.
- Timing values are captured as constants and scripted answers;
  no elapsed time is recorded.
