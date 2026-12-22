# Assertion-control fixtures

These fixtures fix the current TypeScript behavior for the assertion gaps of issue 6360
in `package/git-policy/cli`.
They were captured from the TypeScript sources at `0b697af5a5f`
with disposable probes under `$HOME/temp/agent`.

## Files

- `pass-one-real-crate.json`:
  `passOneFor` on the real `package/git-policy/cli` crate for the three measured mutated modules
  and their named killer folders.
- `obligation-validation-writes-nothing.json`:
  `validatePlanted` on missing,
  no-field and deferred manifests with tree snapshots before and after.
- `obligation-attempt-protocol-v2.json`:
  a direct `validatePlanted` case whose attempt records protocol version 2.
- `planted-controls-record-sync-path.json`:
  `writePlantedControlsRecord` and `writeFileAtomically` with real missing,
  status-1 and stalled
  `sync` stand-ins on a closed `PATH`.

## Normalized fields

- The disposable root path is `<root>` in diagnostics and expected directories.
- A temporary record sibling name is `<temp>.tmp` in sync diagnostics.
- The pass-one tree paths are relative to the crate directory and hold no worktree path.
- No clock,
  process id or random value remains in any expected value.

## Limitations

- No contract,
  container,
  service manager,
  network or real git repository was started.
- The probe generator is not committed because it is a disposable Node script.
- The stalled sync expected diagnostic carries the current TypeScript
  `CommandStoppedAtItsDeadlineError` class name.
