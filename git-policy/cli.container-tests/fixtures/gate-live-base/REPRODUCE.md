# Reproducing the gate live base fixtures

Run from the repository root at revision `9d78fe0a37abd263bfef4b5f7e7d4f8239f4a0fb`
with Node that executes TypeScript source (the capture used Node v26.15.1).
The capture probes were disposable scripts outside the worktree and are not committed.

1. Create a disposable bin folder under `${HOME}/temp/agent` and symlink `node` to Node's executable there.
2. For each `cases/test-base-layers.json` case,
   import `package/git-policy/cli/bin/native-verification-process.ts`,
   map the recorded `programKind` to that symlink,
   the literal `node` with `PATH` set to the bin folder,
   or the missing name,
   and call `runCommand` with the recorded arguments,
   capture flag,
   explicit environment,
   deadline and `allowFailure`.
3. For each `cases/gate-command.json` case,
   import `package/git-policy/cli/bin/native-gate-run.ts`,
   map the program the same way,
   create a disposable directory for `<working-directory>` when recorded,
   and call `runGateCommand` or `runGateCommandOrThrow`.
4. For `cases/selection.json`,
   import `package/mutation-test/cli-cargo-mutants/src/campaign-files.ts` and
   `package/git-policy/cli/bin/native-pass-one.ts`.
   Call `selectTestsArguments` for `directCases`.
   Materialize `inputs/gate-live-base-crate/` by removing each `.fixture` suffix,
   then call `passOneFor` for `passOneCases`.
5. For `cases/context-cleanup.json`,
   import `package/git-policy/cli/bin/native-container-scratch.ts`,
   pass a disposable absent base and the recorded prefix to `createNativeContext`,
   record the existence booleans inside and after its `await using` scope,
   and throw inside the scope for `bodyThrows: true`.
6. Normalize only the fields listed in `README.md`,
   write each file with two-space JSON and a final newline,
   run the capture twice into separate output directories and compare with `diff -ru`.
   The capture produced no differences.

The replay in `tests/gate_live_base_reference_cases.rs` checks the committed corpus digests
and replays the same cases through the public `LiveBase` struct and native recording stand-in.
No Podman,
container,
image pull,
image build or external network action was started.
