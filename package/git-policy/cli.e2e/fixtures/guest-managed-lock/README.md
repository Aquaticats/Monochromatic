# Guest managed-lock reference fixtures

## Status

Unapproved and non-final reference capture for issue 6360.
It records the TypeScript behavior of the managed-Git-lock guest driver before its Rust port.
The owner has not accepted the Rust port or these fixtures.

## Boundary and source revision

These fixtures capture the CLI behavior of:

- `package/git-policy/cli/e2e/managed-git-lock-guest.ts`

The captured file was last changed at commit
`4b1daf4e1d62a2dddf17bea3511b1bef4d952b8f`.
The capture worktree started at commit
`6e6ed82e785153f75c33eebc1f583f51b9fa46b2`.
The capture ran with Node v26.15.1.

There is no TypeScript unit test file for this driver.
The imported `mvm-guest-*` helpers have their own reference fixtures in
`package/git-policy/cli.container-tests/fixtures/guest-control-words`,
`guest-execution` and `mvm-guest-options`;
this corpus covers what the driver itself chooses and outputs.

## Files

- `cli_cases.json`:
  the driver's command line,
  backend resolution,
  log-folder creation,
  recipe,
  pool,
  arm,
  pull and whole-run behavior on fixed inputs.
  Each case records its input and its expected exit code,
  standard output,
  standard error,
  stand-in calls in order and selected file records.
- `REPRODUCE.md`:
  the capture procedure,
  normalization limits and source commit.

## Cases

The corpus holds thirty-six cases:

- validation:
  missing backend,
  unknown backend from the environment or the flag,
  unknown step and missing step with the default log path;
- defaults:
  default guest name and default log folder from a temporary copy of the CLI package;
- recipe steps:
  `create` from the environment,
  `prepare` from the flag,
  a refused `prepare`,
  `destroy --keep-guest`,
  a refused `destroy`;
- pool:
  libvirt from the environment,
  OVH with root words,
  the virtual provider with a recorded libvirt provider,
  and a refused guest call;
- run:
  success with every log,
  a refused crate build,
  a refused arm,
  a pulled log missing a marker,
  a pulled log holding a `SKIP` line,
  a pulled log whose `SKIP` line precedes its missing marker,
  an empty pulled log,
  a failed pull whose guest probe reports the log absent,
  a failed pull whose guest probe reports the log held,
  a failed pull whose guest probe reports an unknown answer,
  and a virtual-provider machine whose hostname comes from its provider record;
- all:
  success,
  a refused create,
  a refused prepare followed by destruction,
  a refused pool after a successful crate build,
  refused work followed by successful destruction,
  refused work and refused destruction reported together,
  a refused destruction after successful work,
  kept guest after a refused create,
  kept guest after success,
  and kept guest after refused work.

## Normalizations and limits

- Every case ran in its own disposable directory under the run's scratch folder.
  Its absolute path is written as `<case>`.
- The driver ran from a temporary copy of `package/git-policy/cli`
  whose copied driver file had its shebang removed.
  The temporary copy root is written as `<repo>`,
  so the recipe path and the default log path read as if the copy were the repository.
- The temporary copy's package tree held one fixed `source` file for each wrapper snapshot entry,
  so `run` and `all` copied fixed inputs instead of the repository tree.
- The driver's children ran with a fixed `PATH` whose first folder held inert stand-ins named
  `mvm`,
  `tar` and `node`.
  Each stand-in only recorded its argument array and replayed its case answers.
  No guest,
  VM,
  container,
  ZFS tool,
  service manager,
  network or real user state was used.
- The Node launcher caught a top-level rejection and wrote `<name>: <message>` to standard error,
  omitting Node's source excerpt and stack frames.
  Standard output and child streams that the driver inherited are kept.
- File modes are recorded as `stat.mode & 0o777`,
  so `0700` is `448` and `0600` is `384`.
- No clock value,
  process identifier,
  user name,
  host name or machine address appears in the corpus.

## Limitations

- The cases observe the driver through inert stand-ins;
  they do not run a real guest,
  ZFS pool,
  OpenZFS mount or Git worktree lock arm.
  The guest-side arm is covered by the wrapper crate's own guest test.
- The TypeScript driver's legacy flag scan ignores unknown flags and reads the first occurrence of a flag.
  The Rust port uses the shared `clap` guest command grammar,
  which rejects unknown flags,
  duplicate flags,
  missing values and extra positional words and accepts flags before the step.
  The capture keeps the accepted flags and defaults;
  the Rust tests check the shared grammar's rejected inputs separately.
- The temporary copy's snapshot entries are fixed placeholder files,
  so the corpus records that the snapshot copy ran and which commands followed,
  not the repository snapshot's full contents.
- Signals,
  child timeouts,
  process-group cleanup and real shell scripts inside the guest are not captured here;
  the shared guest execution fixtures cover those terms.
