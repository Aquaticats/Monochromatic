# Concurrent scenario service reference

## Status

Unapproved and non-final reference capture for issue 6360.
It records the TypeScript behavior before the Rust port of the scenario service fixture.
The owner has not accepted the Rust port or these fixtures.
What was done,
checked and what stays open is stated in this file.

## Boundary

These files are the durable oracle for
`service-model-fixture.ts`,
`service-connection-fixture.ts`,
`service-launch-fixture.ts` and
`service-fixture.ts`
of `package/git-policy/cli/e2e`.
They cover:

- `scenarioRuntimeDirectory` for absolute,
  relative,
  trailing-slash and Unicode roots;
- `instanceOf` for an absent path,
  existing paths in several spellings and a symlink loop;
- `SERVICE_MODE_WORDS`;
- `isAbsent` and the connection probe `listening` for absent,
  live,
  regular-file,
  directory,
  stale-socket and too-long paths;
- the `ScenarioService` lifecycle: initial state,
  `bind`,
  `ensureRunning`,
  `stall`,
  `resume`,
  `kill`,
  `restart` with and without a fault,
  `restartAfterExit`,
  disposal and startup failure.

They do not define Rust names,
crate layout or task bindings.
No live wrapper service,
Git repository,
network or host state is used.
The lifecycle capture binds a private mount namespace over `/opt` and runs a
stand-in service program there,
so the real TypeScript fixture code spawns it unchanged.
The stand-in only records its start,
listens on the socket,
records stopping and exits.

## Captured revision

The capture ran on the commit checked out in this worktree,
`5f58fa190e2fb2d4ac805d07f60001d7ca83aab9`,
with the TypeScript sources of `package/git-policy/cli/e2e` at that commit:

- `package/git-policy/cli/e2e/service-model-fixture.ts`
- `package/git-policy/cli/e2e/service-connection-fixture.ts`
- `package/git-policy/cli/e2e/service-launch-fixture.ts`
- `package/git-policy/cli/e2e/service-fixture.ts`

The capture ran on Node `v26.15.1`.
The `/usr/bin/git` path was passed to the stand-in service and was never executed.

## Fixture files

- `service_model_cases.json`:
  `SERVICE_MODE_WORDS`,
  `scenarioRuntimeDirectory` rows,
  `instanceOf` rows and one symlink-loop error row.
- `service_connection_cases.json`:
  `isAbsent` rows and `listening` rows,
  including the too-long-path rejection.
- `service_lifecycle_cases.json`:
  the `ScenarioService` observation sequence,
  one startup-failure bind rejection and one first-process fault.

Every JSON document has a trailing newline and was written with
`JSON.stringify(value, null, 2)`.

## Determinism and normalization

Each document was produced twice in separate Node processes and the two output
folders matched with `diff -r` byte for byte.
Only these values were normalized:

- The lifecycle roots were `/opt/cs/lifecycle`,
  `/opt/cs/startup-failure` and `/opt/cs/initial-fault`.
  Each root is written as `<root>`,
  its runtime directory as `<runtime>` and each launched process ID as
  `<pidN>` in first-seen order.
- Helper environment records keep only
  `CONCURRENT_SERVICE_HELPER_FAIL_START`,
  `CONCURRENT_SERVICE_HELPER_RECORD_DIR`,
  `HOME` and `PATH`,
  sorted by name.
  The host environment is not recorded.
- The lifecycle capture waits, with a five-second bound,
  until the expected helper stderr and helper JSONL events exist before
  snapshotting a log or event list.
  This removes Node child-stream delivery timing from the snapshot.
- The startup-failure stand-in waits 20 ms after writing its refusal so the
  TypeScript launch detects the exited process after its stderr arrived.
- In the symlink-loop row,
  `instanceOf` runs on the relative path `loop` from the loop's parent so the
  captured instance depends only on that path text;
  the operating system's error text after `Cannot resolve loop: ` is normalized
  to `<OS error>`.
- The too-long-path listening error drops Node's trailing
  ` - Local (undefined:undefined)` suffix.
  The error code and the `connect <CODE> <path>` prefix stay exact.

No timestamp,
duration,
temporary path,
user,
host or machine identifier appears in a fixture.

## Reproduction steps

The capture drivers were Node scripts kept outside the repository and are not
committed.
To reproduce a family from the repository root:

1. Import the named TypeScript module from `package/git-policy/cli/e2e` with
   Node's type stripping,
   or run the lifecycle only inside
   `unshare --user --map-root-user --mount --propagation private` after binding
   a temporary directory over `/opt` that holds
   `/opt/native/monochromatic-git-policy-cli` as an executable stand-in with
   the `monochromatic-git-policy-cli service run` interface.
2. For the lifecycle,
   start each case under a short root such as `/opt/cs/<case>` with a minimal
   environment holding `PATH`, `HOME` and
   `CONCURRENT_SERVICE_HELPER_RECORD_DIR`,
   and remove any inherited
   `CLI_GIT_TEST_ONLY_SERVICE_FAULT` and
   `CONCURRENT_SERVICE_HELPER_FAIL_START`.
3. Drive `startScenarioService`,
   `bind` to `/usr/bin`,
   and the documented methods in order.
4. Normalize the values named above.
5. Serialize with `JSON.stringify(value, null, 2)` and a trailing newline.
6. Run the capture twice in separate processes and compare both outputs.

## Limitations

- The lifecycle uses a stand-in service program,
  not the wrapper executable.
  It exercises the TypeScript fixture's spawn arguments,
  environment,
  socket path,
  signal control and log accumulation,
  not the real service protocol,
  journal recovery,
  claim lease or after-commit work.
- `waitForServiceWork` and the scenario-level workloads are outside this
  reference.
- The symlink-loop row pins FNV-1a of the relative path text,
  not the Node error message detail.
- The listening fixture does not capture an `EACCES` refusal because the
  private mount namespace ran Node as the mapped root user,
  which bypassed the directory permission.
