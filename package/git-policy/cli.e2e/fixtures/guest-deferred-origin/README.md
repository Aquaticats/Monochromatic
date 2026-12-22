# Deferred-origin guest driver reference fixtures

## Status

Unapproved and non-final reference capture for issue 6360.
It records the TypeScript driver's behavior before the Rust port of
`package/git-policy/cli/e2e/deferred-origin-check-guest.ts`.
The owner has not accepted the Rust port or these fixtures.
What was done,
checked and what stays open is stated in this file.

## Boundary

These fixtures are the durable oracle for the deferred-origin guest driver.
They capture the current TypeScript process behavior on fixed,
disposable cases.
They do not define Rust names,
crate layout,
task bindings,
shared interfaces or production rollout.
All fixture input paths are placeholders resolved by the test.

The capture read these TypeScript sources:

- `package/git-policy/cli/e2e/deferred-origin-check-guest.ts`
- `package/git-policy/cli/bin/mvm-guest-backend.ts`
- `package/git-policy/cli/bin/mvm-guest-shared-folder.ts`
- `package/git-policy/cli/bin/native-wrapper-snapshot.ts`
- `package/git-policy/cli/bin/mvm-guest-host-command.ts`
- `package/git-policy/cli/bin/mvm-guest-script.ts`
- `package/git-policy/cli/bin/mvm-guest-whole-run.ts`
- `package/git-policy/cli/bin/mvm-guest-options.ts`
- `package/git-policy/cli/bin/mvm-guest-bounds.ts`
- `package/git-policy/cli/bin/mvm-guest-arm-log.ts`
- `package/git-policy/cli/bin/mvm-guest-command-line.ts`

The driver also reaches its imported helpers through those files.
No guest,
VM,
container service,
ZFS tool,
network,
rental,
credential,
installer or real user state was used.

## Captured revision

Captured at commit
`6e6ed82e785153f75c33eebc1f583f51b9fa46b2`.
The TypeScript sources read by the capture were unchanged by the capture commit.
The capture ran with Node v26.15.1.

## Fixtures

- `cli-cases.json`:
  step dispatch,
  recipe argument order for create,
  prepare and destroy,
  backend precedence between `--backend` and `MVM_BACKEND`,
  default guest name and log folder,
  unknown step,
  missing backend,
  unknown backend,
  no step,
  and create refusal without destruction.
- `run-cases.json`:
  full create,
  prepare,
  run and destroy ordering,
  guest scripts for every backend,
  virtual-provider record hostname lookup,
  shared-folder preparation on a backend without a mount,
  `--keep-guest` on success and on a refused arm,
  marker order and missing marker refusals,
  `SKIPPED` line detection and near misses,
  build,
  shared-folder,
  tar,
  push and pull failures,
  a missing pulled log,
  prepare refusal with destruction,
  work refusal with destruction,
  and a refused destruction reported beside a refused arm.

Each case records the normalized process exit code,
standard output,
standard error,
every child call in order,
the log folder record,
every log file record,
and the snapshot folder facts.

## Determinism and normalization

The capture ran twice in separate disposable work trees,
and `diff -rq` reported no differences.
Only these normalizations were applied:

- Each disposable case directory appears as `<case>` in inputs and expected values.
- The default log folder appears as `<default-log-dir>`.
- The capture mirror root appears as `<capture-root>` where a path remained.
- The temporary capture copy replaces the resolved ZFS recipe runner path with
  the literal `<recipe-driver>` before execution,
  so no hard-wired external runner path exists in that copy.
  The Rust comparison normalizes its resolved recipe path to the same word.
- Node's uncaught-error source echo,
  internal-file preamble and stack frames are removed.
  Emitted standard-error lines stay before the `ErrorName: message` block.
- The snapshot folder is checked by existence,
  mode and presence of the wrapper manifest and this driver's source,
  never by storing the copied tree.
- The pulled arm log is written by a stand-in with mode `0600`,
  so its mode does not depend on the capture machine's umask.
- The missing pulled log case keeps the Node sentence
  `ENOENT: no such file or directory, open '<case>/logs/deferred-origin-arm.log'`.
  The Rust port is expected to answer the same name and sentence.

## Reproduction

The capture probe was a disposable Node module under the run's scratch folder,
kept with the run report and never committed to the repository.
From the repository root,
run the same probe twice with two output and work directories:

```sh
# run from the repository root; probe path is the kept copy in the run report
node capture_deferred_origin.mjs --repo "$PWD" --output "$HOME/temp/agent/guest-deferred-origin-a/output" --work "$HOME/temp/agent/guest-deferred-origin-a/work"
node capture_deferred_origin.mjs --repo "$PWD" --output "$HOME/temp/agent/guest-deferred-origin-b/output" --work "$HOME/temp/agent/guest-deferred-origin-b/work"
diff -rq "$HOME/temp/agent/guest-deferred-origin-a/output" "$HOME/temp/agent/guest-deferred-origin-b/output"
```

The probe copies the needed TypeScript files into its disposable work tree,
removes the hard-wired recipe runner from that copy,
writes inert local stand-ins for `node`,
`mvm` and `tar` in one fixed `PATH`,
and starts each driver case with a disposable `HOME`,
`XDG_RUNTIME_DIR` and `CHECK_HOME`.
It removes each case folder after reading its record.

## Limitations and gaps

- The Rust CLI uses `clap` for its documented flags.
  The reference cases invoke the documented flags after the step word.
  Unknown flags,
  missing flag values and flags placed before the step word are
  CLI-grammar differences of the Rust port and are covered by Rust CLI tests,
  not by this TypeScript capture.
- The temporary capture copy replaces the recipe runner path with
  `<recipe-driver>`.
  No real recipe driver runs in either the capture or the Rust checks.
- The TypeScript subject has no dedicated unit test file of its own.
  The helper modules it imports have TypeScript tests whose Rust ports and
  captured cases already live in `git_policy_cli_container_tests`.
- Snapshot copy contents and modes are not stored as fixtures;
  only the snapshot folder facts listed above are compared.
- A missing pulled log is the only case whose sentence comes from Node's
  filesystem error spelling rather than a typed guest refusal.
