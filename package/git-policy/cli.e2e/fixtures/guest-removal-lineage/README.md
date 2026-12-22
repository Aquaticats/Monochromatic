# Guest removal-lineage reference fixtures

Status:
unapproved and non-final.
Captured from the live TypeScript before the Rust port;
open:
the Rust port and its tests.

## Boundary and source revision

These fixtures freeze the deterministic behavior of the removal-lineage
guest driver group at commit
`6e6ed82e785153f75c33eebc1f583f51b9fa46b2`.

Captured sources:

- `package/git-policy/cli/e2e/removal-lineage-proof-guest.ts`
- `package/git-policy/cli/e2e/removal-lineage-proof-guest-arm-scripts.ts`
- `package/git-policy/cli/e2e/removal-lineage-proof-guest-arms-fixture.ts`
- `package/git-policy/cli/e2e/removal-lineage-proof-guest-arms-fixture.unit.test.ts`

The TypeScript helpers of `package/git-policy/cli/bin/mvm-guest-*` were read
and exercised through the driver copy;
their own reference fixtures remain under
`package/git-policy/cli.container-tests/fixtures/`.

## Fixtures

- `arms.json`:
  the seven-arm table,
  both binary filtersets,
  both nextest command lines,
  the expected marker list,
  `armOutcomeIn` cases and `requireTheArmsLines` accepted and rejected logs.
- `arm-scripts.json`:
  the crate folder,
  arm log name,
  skip word,
  exact `buildScript` text and exact `armScript` texts for two guest names.
- `driver.json`:
  the real driver's CLI steps,
  options,
  environment fallback,
  command ordering,
  log folder and files,
  pulled and script paths,
  stdout and stderr lines,
  and single and multiple refusals,
  replayed with inert local stand-ins for `node`,
  `mvm` and `tar`.

## Normalization and limits

Each capture ran twice in separate disposable trees and output folders,
and `diff -rq` reported no differences.
Only these normalizations were applied:

- The disposable repository-shaped tree appears as `<repo>`.
- Each disposable case folder appears as `<case>`.
- The two stand-ins write pulled logs and the placeholder archive with mode
  `0644` explicitly,
  so the recorded file modes do not depend on the capture account's umask.
- `snapshot` is recorded as a directory with its mode;
  its recursive copied contents are not included in the fixture.
- Host absolute paths,
  process identifiers,
  timestamps and random values never appeared in an output.

The temporary copy of the capture tree replaced the hard-wired ZFS recipe
runner with an inert file and put inert local `node`,
`mvm` and `tar`
stand-ins alone on a fixed `PATH`.
No real guest,
VM,
container service,
ZFS tool,
network,
rental,
credential,
installer or system state was used.

## Reproduction

From the repository root,
run the same disposable Node capture program twice with two output folders
under `${HOME}/temp/agent` and compare the folders byte for byte.
The probe copied the needed TypeScript sources to a disposable tree,
symlinked only that package's existing `node_modules`,
made the tree a repository-shaped placeholder for the snapshot copy,
and started each driver case in a child Node process with an isolated
disposable home,
runtime folder,
temporary folder,
fixed `PATH` of inert stand-ins and no session bus address.
The probe was deleted with the run's scratch folder and is not committed.

```sh
diff -rq <run-a-output> <run-b-output>
```

## Limitations and gaps

- The driver's TypeScript CLI reads flags by its legacy word scan;
  the Rust CLI uses the shared `clap` parser and its shared `guest_options_*`
  conversions,
  so malformed flags follow the shared clap validation.
- Recipe steps and snapshot archiving run through the shared Rust bindings
  with the same `node` recipe path,
  `tar` and `mvm` argument arrays.
- Completion uses real wall-clock polling;
  every captured case returns an immediate `DONE=` line through its stand-in,
  so no clock value or poll delay appears in the corpus.
- The TypeScript snapshot copy copied placeholder crates in the disposable
  tree;
  the fixture checks the copy invocation and snapshot folder existence,
  not the wrapper source bytes.
