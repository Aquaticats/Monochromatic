# Planted reports command reference fixtures

## What this corpus fixes

`reconcile.json` holds the captured behavior of
`package/git-policy/cli/bin/native-planted-controls-reconcile.ts`
at source commit `e33bbf2bff6febea2a49a0867d0d7f13f4990df0`.
The source list,
its SHA-256 digests and byte sizes,
and the capture Node release are recorded in the file's `sources` and `captureNode` fields.

The corpus fixes the command's own boundary:
recognized campaign directories and ignored names,
stdout line content and order,
the empty-evidence line,
absent and unreadable evidence roots,
pending and unvalidated obligations,
validated proof records,
invalid manifests,
corrupted proof records,
and the exit status rules.

Obligation parsing,
record acceptance and description wording below that boundary come from the
`planted_evidence_*` modules and are fixed by
`fixtures/planted-evidence/`.
The command reuses `validate_planted_into` and `describe_validation` from that layer.

No campaign,
container,
systemd unit or real verification tree was read or changed.
A disposable Node stand-in answering
`systemctl --user show --property=ActiveState --property=InvocationID`
was first on `PATH` for the capture,
so no host unit was asked.

## Cases

Each case in `reconcile.json` holds:

- `name`:
  the scenario name.
- `operation`:
  always `reconcile-planted-controls`.
- `input`:
  directories and files materialized under the disposable case root,
  optional `unreadable` directories made mode `000` for the run,
  and the stand-in's unit-state map keyed by unit name.
- `expected`:
  the exit status,
  normalized stdout text and normalized stderr text.

The case names cover:

- empty and absent evidence roots,
- unreadable evidence root permissions,
- recognized campaign directories,
  ignored directory names and a non-directory-campaign name,
- UTF-16 code-unit order of campaign directories and root before `pass-1`,
- pending,
  validated and unvalidated obligations,
- reused unit name with another invocation,
- torn and malformed manifests,
  and a missing manifest after a started container,
- torn proof JSON,
  proof with another control set,
  and proof with limits larger than the campaign's,
- a mixed-status campaign set and an all-validated set.

## Normalization limits

The capture applied only these transformations:

- The disposable case root in stdout and stderr became `<root>`.
- A non-empty JSON parse refusal inside a manifest invalid reason became `<runtime-error>`.
- An uncaught filesystem rejection from the evidence root kept its first error line,
  with the detail after the Node code replaced by `<runtime-error>`;
  stack frames and Node housekeeping lines were omitted.
- Diagnostic stderr lines written directly by the reused gate record reader
  were omitted,
  as in the planted-evidence fixtures.

No clock,
process identifier,
random value or host path appears in any expected value.

## Reproduction

The capture generator is not committed because the task forbids committing TypeScript generators.
A disposable Node script under `$HOME/temp/agent` did the following for each case:

1. Create a fresh disposable root with `target/verification` materialized from the case input.
2. Write the Node `systemctl` stand-in first on `PATH`
   and pass the case's unit-state map through `FAKE_SYSTEMCTL_MAP`.
3. Run `node package/git-policy/cli/bin/native-planted-controls-reconcile.ts`
   with that root as `current_dir`,
   an isolated `HOME` and `XDG_RUNTIME_DIR`,
   and no `DBUS_SESSION_BUS_ADDRESS`.
4. Normalize only the fields named above and write two-space indented JSON with one final newline.

Run the script twice into two different output directories:

```sh
# package/git-policy/cli.mutation/fixtures/planted-reports-command/README.md
node /path/to/disposable-capture.mjs <scratch>/capture-work-one <scratch>/capture-one
node /path/to/disposable-capture.mjs <scratch>/capture-work-two <scratch>/capture-two
diff --recursive <scratch>/capture-one <scratch>/capture-two
```

Both captures produced byte-identical `reconcile.json`.
The captured commands used Node `v26.15.1`.
The disposable roots and stand-in were removed after capture.

The Rust replay test runs with:

```sh
# package/git-policy/cli.mutation/fixtures/planted-reports-command/README.md
pants --no-pantsd export-codegen //package/git-policy/cli.mutation:test.selected -- planted_reports_command
```

## Limitations and gaps

- The Node capture exercised the script with a stand-in unit inspector.
  The Rust reusable operation takes the inspector as a callback,
  and the Rust binary uses the shared unit inspector when a real obligation has no proof.
- The absent and unreadable root cases stop at the first error line after normalization;
  Node stack frames are not reproduced by the Rust program.
- Corrupted proof cases omit diagnostic stderr lines emitted directly by the shared gate record reader,
  whose own tests fix those lines.
- No real campaign,
  container,
  mutation run or systemd unit was started.
