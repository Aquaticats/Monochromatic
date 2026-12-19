# Measurement record for the Rust cli-fy proposal

This folder holds the harness and raw output for the measurements recorded in
[`../rust-cli-fy-calls-any-crate-function-design.md`](../rust-cli-fy-calls-any-crate-function-design.md).

- `measure-rust-cli-fy.ts`:
  the harness.
  It writes its work directories and generated packages under the folder named on its command line.
  It measures repository facts,
  rustdoc JSON coverage,
  lock copying and Cargo freshness,
  stable autoref output handling,
  metadata and source-hash timing,
  and the end-to-end call path of the two Cargo mechanisms.
- `measurement-output.json`:
  the raw output of the run on 2026-12-19.
  Filesystem identity values in printed results are replaced with `<identity>` in the recorded output,
  and nothing else is rewritten.

## Command

Run from the repository root,
inside a bounded scope,
with a scratch work folder:

```sh
# doc/planning/rust-cli-fy-measurement-2026-12-19
systemd-run --user --scope --slice=agent-work.slice --expand-environment=no \
  -p MemoryMax=6G -p TasksMax=2048 -p CPUQuota=400% \
  -- timeout 300 node \
  doc/planning/rust-cli-fy-measurement-2026-12-19/measure-rust-cli-fy.ts \
  <scratch-work-dir>
```

The raw output file was copied byte for byte from the harness run's `rust-cli-fy-measurement-output.json`.
The harness's prototype tool and generated packages are not committed.
