# Concurrent repository reference fixtures

## Status

Unapproved and non-final reference capture for issue 6360.
It records TypeScript behavior before the Rust port of the concurrent scenario repository modules.
The owner has not accepted the Rust port or these fixtures.

## Boundary

These files are the durable oracle for these modules of `package/git-policy/cli/e2e`:

- `repository-model-fixture.ts`
- `repository-fixture.ts`
- `repository-setup-fixture.ts`
- `real-git-fixture.ts`
- `wrapper-selection-fixture.ts`
- `wrapper-selection.unit.test.ts`

They capture repository creation on disposed directories,
repository options and returned field names,
installed program layout,
wrapper selection and real Git command failures.
They do not define Rust names,
crate layout,
task bindings,
shared interfaces or production rollout.
No live commit service,
host repository or network is used.
Every Git command ran in a disposable directory under the capture root with its own `HOME`,
`XDG_CONFIG_HOME`,
`XDG_RUNTIME_DIR`,
`GIT_CONFIG_NOSYSTEM=1`,
`LANG=C` and `LC_ALL=C`.
The service was an inert stand-in recording its `bind` call.

## Captured revision

Captured at the commit checked out before the fixture commit,
`5f58fa190e2fb2d4ac805d07f60001d7ca83aab9`,
whose TypeScript sources of the captured modules were unchanged.
The capture ran with Node v26.15.1,
Git 2.56.1 reported by the wrapper build,
and the workstation's `ssh-keygen`.
The capture driver stayed in the run's scratch folder and is not committed.

## Files

- `wrapper_selection.json`:
  `WRAPPER_BINS`,
  `parseWrapperKind` accepted and rejected texts,
  and `verifyWrapperExecutable` for an ELF `git`,
  a script `git`,
  an absent directory and a directory named `git`.
  Every rejected case records the exact error name and message.
- `repository_setup.json`:
  `createScenarioRepository` for five accepted option sets and one rejected seed input.
  Accepted cases cover main and linked worktrees,
  no hooks and config hooks with none,
  some and all four events,
  `lint-staged` hook mode,
  SSH signing,
  optional `editorTrailer` and `afterCommitRecords`,
  nested and binary seed files,
  repository field order,
  service bind call,
  local config keys and values,
  allowed-signers content,
  signing key presence,
  installed program names and modes,
  root tree shape,
  seed file bytes,
  status,
  refs,
  upstream,
  commit message and count,
  and reported Git directories.
- `real_git.json`:
  `realGit` stdout return,
  `cwd` override failure,
  non-zero exit rejection,
  `configure` sequential writes,
  and an invalid config key rejection.

## Determinism and normalization

Each capture ran twice into separate output folders and the two folders compared byte for byte with `diff -r`.
Output files are `JSON.stringify(value, null, 2)` plus one newline.

Only these fields were normalized:

- Every occurrence of a case's root directory is `<root>`.
- In `allowed-signers`,
  the generated public key's base64 text is `<base64>`.
  Private and public key bytes are not recorded.
- Signing key files record only kind and nonzero size.
- Installed tool program bytes are excluded.
  Their names,
  kinds and modes are recorded because the Rust port installs native helper executables.
- Local config rows are sorted by text.
  Hook command values keep their exact argument words after path normalization.
- Environment maps are sorted by variable name.
- Ref captures record ref names only,
  not commit IDs or signatures,
  because the signing key and commit time vary.
- Directory walks sort entry names and exclude `.git`,
  `remote.git` and tool program bytes while recording their presence.

No timestamp,
duration,
process ID,
host or machine identifier appears in a fixture.
The TypeScript installs Node programs named `e2e-hook.cjs`,
`holding-editor.cjs` and `scripted-editor.cjs`;
the Rust port keeps the relative tools layout and executable modes with its own helper names,
as the commit helper capture documents.

On this workstation the `ssh-keygen` AppArmor profile permits key creation only under a
path matching `@{HOME}/temp/agent/**` followed by
`process-[0-9]*/native-unit-[0-9]*-commit-preparation-gitdir-signing/signing-key{,.pub}`.
The capture therefore placed each disposable case root at that path shape.
No AppArmor rule was edited.
The Rust fixtures need no key-generation path with that shape unless they call `ssh-keygen` themselves.

## Reproduction steps

The capture driver was a Node v26.15.1 script kept outside the repository and is not committed.
To reproduce from the repository root:

1. Create an isolated scratch folder and set `HOME` and `XDG_RUNTIME_DIR` to disposable folders under it.
2. Import the five named TypeScript modules with Node's type stripping.
3. Place each signing case root under the AppArmor path shape named above.
4. Call `parseWrapperKind` and `verifyWrapperExecutable` on the recorded ELF,
   script,
   absent and directory layouts.
5. Call `createScenarioRepository` with the recorded options and an inert service whose `runtime` is
   `<root>/service-runtime` and whose `bind` records its `gitDir`.
6. Inspect the returned object,
   local Git config,
   refs,
   status,
   seed files,
   tools directory,
   allowed-signers and signing key facts,
   applying the normalization rules above.
7. Call `realGit` and `configure` on a new disposable repository for the recorded accepted and rejected cases.
8. Serialize each document with two-space JSON indentation and a final newline.
9. Run steps 1 to 8 twice into separate output folders and compare both folders with `diff -r`.

## Limitations

- The fixtures cover the five repository modules and the wrapper selection unit test,
  not the whole concurrent suite.
- Signing key bytes and commit IDs are not pinned because the key and commit time vary.
- Tool executable bytes and names differ in the Rust port because the helpers are native binaries;
  names are recorded from the TypeScript capture and the mode and relative layout stay the same.
- The rejected `empty-seed` case records the exact TypeScript `FixtureCommandError` text,
  including Git's message on the host's Git version.
- The `wrapper_selection.json` directory case records Node's `EISDIR` message text.
  The Rust port reports a read failure with the same path and reason through its own error message.
- The AppArmor-limited key path is a capture environment constraint,
  not a behavior of the repository modules.
