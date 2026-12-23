# Fuzz command reference fixtures

Status:
unapproved and non-final reference capture for issue 6360.
The owner has not accepted the Rust port or these fixtures.

## Boundary

This corpus freezes the TypeScript behavior of:

- `package/git-policy/cli.fuzz/bin/container.ts`
- `package/git-policy/cli.fuzz/bin/fuzz-build.ts`
- `package/git-policy/cli.fuzz/bin/fuzz-run.ts`

It covers option rejection,
the build-only and fuzz phases,
the generated Containerfiles,
the campaign manifest,
evidence files,
container cleanup
and the external command argument sequences.
It captures no real container,
no real fuzzing,
no download and no container image build.

## Captured revision

Captured from commit `392d0f685a746ea3fcd5407dd1d0f78d623cc1c1`.
The copied source files and their SHA-256 digests are recorded in `source.json`.

## Determinism and normalization

The capture ran twice in separate disposable project folders.
The two output directories were compared with `diff -r` and were byte-identical.
The transformations are the ones recorded under `normalization` in `fuzz-command.json`:

- disposable project,
  build context and evidence paths become `<root>`,
  `<context>` and `<evidence>`;
- host-dependent base image reference,
  image ID and resolution reason become `<base-image>`,
  `<base-id>` and `<reason>`;
- logger-core timestamped diagnostic lines are removed;
- trailing newlines are normalized and parallel target copies are sorted;
- Node stack frames and the Node version line are removed from stderr;
- `manifest.json` base image fields use the same placeholders;
- disk-weight arguments are disabled with `CONTAINER_LIMIT_DISK_WEIGHT=off`,
  because the host cgroup decides them;
- the nextest download and digest are a fixed stand-in,
  because downloads are prohibited and `copyNextest` is outside this capture boundary.

## Reproduction steps

1. Make a disposable scratch folder under `$HOME/temp/agent`.
2. Copy the listed TypeScript sources into a disposable project tree with the repository layout.
   Link the package-local `node_modules` and create a minimal fixture package tree for the wrapper snapshot.
3. Build the inert Rust stand-ins for `rustc`,
   `cargo`,
   `tar`,
   `podman` and `cargo-fuzz`,
   and put only their folder on `PATH`.
4. Run `node --import <preload> <project>/package/git-policy/cli.fuzz/bin/container.ts <args>`
   for every case listed in `fuzz-command.json`.
   The preload injects the loader report,
   the nextest fetch and its digest.
5. Record status,
   stdout,
   stderr,
   the evidence tree,
   the remaining build-context entries,
   the generated Containerfiles and every recorded invocation.
6. Repeat in a second run folder and compare the normalized output directories byte for byte.

The capture probe is not committed.

## Limitations and gaps

- The external commands are inert Rust stand-ins.
  The recorded invocations and files show what the TypeScript runner asks of them,
  not what real Podman,
  Cargo or libFuzzer answers.
- Pull and inspect deadline timeouts are not captured by this corpus,
  because each waits two minutes or one minute in the TypeScript implementation.
  The deadline constants and refusal paths stay for separate module controls.
- `copyNextest` downloads no release asset in this capture.
  Its cache path and digest check stay outside the captured command files.
- The base image reference,
  image ID and reason are host-dependent and normalized.
- Disk-weight arguments are covered by `fixtures/fuzz-plan-inputs/images.json`,
  not by this corpus.
