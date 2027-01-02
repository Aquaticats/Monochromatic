# Rented machine controls reference fixtures

Status:
unapproved and non-final.
Captured from the live TypeScript before any Rust edit.
Open:
owner acceptance and final module bindings.

## Boundary and revision

`cases.json` freezes the behavior of the native-rented-machine TypeScript modules at commit
`9f34c2218c4869e9604c78d8e259c06ed90975a5`.
The module and test paths are listed in `sourceFiles` and `sourceTestFiles`.

The cases cover the terms of these source files:

- `package/git-policy/cli/bin/native-rented-machine.ts`:
  options,
  `main` refusal paths and orchestration wiring.
- `package/git-policy/cli/bin/native-rented-machine-the-machine-steps.ts`:
  steps,
  constants,
  `rentedOptionsOf` and `asTheAccount`.
- `package/git-policy/cli/bin/native-rented-machine-command.ts`
  and `native-rented-machine-command-the-action-words.ts`:
  action words,
  scripts,
  tree manifests,
  memory samples,
  log page and tail lines,
  `peakMemoryOfSamples` and the sidecar lines.
- `package/git-policy/cli/bin/native-rented-machine-create-of-the-round.ts`:
  create cases with disposable fake `mvm` and `node` stand-ins.
- `package/git-policy/cli/bin/native-rented-machine-destroy-of-the-round.ts`:
  destroy cases with listing refusals,
  surviving machines,
  failed steps and other prefixes.
- `package/git-policy/cli/bin/native-rented-machine-listing.ts`
  and `native-rented-machine-machines-of-a-round.ts`:
  listing answers,
  prefix checks and printed sentences.
- `package/git-policy/cli/bin/native-rented-machine-log-names.ts`
  and `native-rented-machine-log-follow.ts`:
  log names,
  log pages and follow results.
- `package/git-policy/cli/bin/native-rented-machine-peak-memory.ts`
  and `native-rented-machine-pins.ts`:
  peak memory answers and pinned releases.
- `package/git-policy/cli/bin/native-rented-machine-interrupt-notice.ts`:
  deletion request text.

The source files are byte-identical at the branch HEAD when the corpus was captured and at the recorded capture commit.

## Fixture shape

`cases.json` holds one document with:

- `schemaVersion` and `about`;
- `captureCommit`;
- `sourceFiles` and `sourceTestFiles`,
  each repository-relative;
- `normalizedFields`,
  which is empty;
- `cases`,
  each with `id`,
  `group`,
  `sourceTest`,
  `operation`,
  `input` and `expected`.

A successful operation records `{"kind":"ok","value":...}`.
A refusal records `{"kind":"error","name":"...","message":"..."}`.
Orchestration values record the operation result plus the recorded `mvm` and recipe calls.
No fixture holds a clock reading,
temporary path,
host name or machine identifier.

## Reproduction

The disposable generator ran under Node `v26.15.1` from the repository top level,
with `HOME` and `XDG_RUNTIME_DIR` in disposable folders and `DBUS_SESSION_BUS_ADDRESS` unset.
It imported the TypeScript modules with Node's built-in type stripping,
ran each case over inert inputs and disposable fake `mvm` and `node` programs,
and wrote the document with `JSON.stringify(document, null, 2)` plus one newline.
The generator was not committed.

Two complete runs wrote `capture-one-final/cases.json` and `capture-two-final/cases.json`.
`diff --unified --text` reported no difference,
and both files had SHA-256 `01854d2029c7c52674a92c2cd3998d4dc068c97c2660b0fa2590b10429ffd4d6`.
The logs are `keep/capture-run-one-final.log` and `keep/capture-run-two-final.log`.

## Rust binding

`tests/remote_machine_reference_corpus.rs` replays every committed case.
The `remote_machine_` modules under `src/` hold the Rust port,
and `src/bin/manage_remote_machine.rs` is the CLI entry.

## Normalization and limits

No field was rewritten or injected,
so `normalizedFields` is empty.
The `callTokenOf` case records only its length,
hex alphabet and distinctness.
The default log folder and worktree root cases record relations and suffixes rather than the checkout's absolute path.
`logPageOf` and `followGuestLog` cases use injected pages;
the multi-page case waits the real follow interval once.
The pins cases use fixture lock text under a fixed relative path.
The invalid JSON refusal records Node `v26.15.1`'s parser text.
`main` cases cover refusal paths only,
so no real machine,
provider,
guest,
unit or network was reached.
The preparation and worktree-snapshot modules are outside this corpus.

On 2027-01-02 the expected action scripts in `cases.json` were edited over the parsed JSON,
not recaptured:
`CLI_GIT_OPENSSH_DIRECTORY` is gone.
