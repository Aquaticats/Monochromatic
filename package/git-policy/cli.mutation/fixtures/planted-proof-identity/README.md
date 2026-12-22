# Planted proof identity fixtures

## What this corpus fixes

These files hold reference inputs and expected outputs for the bytewise identity of the host-side code
that runs and judges planted controls.
They were captured from the TypeScript implementation at source commit `e33bbf2bff6febea2a49a0867d0d7f13f4990df0`.
Each case names the files it materializes and the file list its digest selects.
The corpus fixes the calculation without a mutation campaign,
a container build or any systemd unit.
No expected value holds a wall-clock reading,
process id,
random identifier or disposable root path.

## Files

- `identity.json`:
  digest cases for same sources,
  single changed bytes in runner and judge,
  reversed and shortened lists,
  unselected and added files,
  renamed files,
  empty and duplicate lists,
  non UTF-8 bytes,
  JSON-escaped file names,
  missing,
  directory and parent-file rejections,
  and supplied Rust harness samples in both orders.
- `sample-harness/native_planted_controls_runner.rs.fixture`:
  sample Rust harness runner bytes materialized as `native_planted_controls_runner.rs`.
- `sample-harness/native_planted_controls_outcome.rs.fixture`:
  sample Rust harness judge bytes materialized as `native_planted_controls_outcome.rs`.

No file holds a TypeScript generator.
Generators are not committed.

## Parsed versus accepted as evidence

- The identity operation reads every selected file as raw bytes and fails when one cannot be read.
- A case result is a digest only when every selected file is readable.
- A case result is an error descriptor with the JavaScript error name and Node code when a file is missing,
  a directory or below a regular file.
- The sample Rust harness files are inert inputs to the identity calculation.
  They do not name or equate the final Rust planted controls identity with the TypeScript identity.

## Normalization limits

The capture applied only these replacements:

- Node filesystem error detail after a Node code became `<runtime-error>`,
  while the error name and Node code stayed exact.
- Disposable source directories were created below the capture output directory and removed after each case.

No timing or machine-dependent field is part of any expected value.

## Limitations and gaps

- The capture supplies synthetic harness sources and sample Rust harness files.
  It does not read the final Rust planted controls sources,
  which do not exist at the capture commit.
- The reusable Rust operation accepts any supplied list of Rust harness files and their directory,
  so a later integration can bind the final identity literal.
- The live TypeScript literal-versus-source proof belongs to the Rust tests while the old TypeScript files remain.
  This corpus records only the pure calculation.
- No mutation campaign,
  container run,
  systemd unit or real Git operation was performed.
- The generator that produced `identity.json` is not committed.
  A later regeneration must use a disposable Node script under `$HOME/temp/agent`,
  import the captured source commit,
  and run twice into separate directories for a byte comparison.

## Reproduction

See `REPRODUCE.md` for the capture and comparison steps.
The corpus was captured twice into separate disposable directories and compared with `diff --recursive`,
which reported no differences.
