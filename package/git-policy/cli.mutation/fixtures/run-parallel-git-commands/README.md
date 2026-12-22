# Parallel Git worker launch reference corpus

## What this corpus fixes

`cases.json` records the behavior of the actual TypeScript program
`package/git-policy/cli/bin/native-mutation-parallel.ts`
at source commit `b2d331183bd3312fb277dc2ac5c9ea1e42f05fec`.
It ran through Node v26.15.1 with built-in type stripping in disposable folders.
Every child program resolved through a closed fake `PATH` that held only inert
stand-ins for `podman`, `systemd-run` and `systemctl`.
No real Podman call,
image inspection,
systemd unit,
mutation campaign or host change ran.

The corpus fixes the concrete launcher flow,
the concrete shared launcher bindings and the executable output that the Rust port
`src/bin/launch_git_workers.rs` must reproduce.
It complements,
and does not duplicate,
`../git-mutation-options/parallel.json`,
which captured the prepared wrapper with injected launcher effects,
or `../planted-units/parallel-launch.json`,
which captured the planted-controls decision with injected image,
start and unit-state callbacks.

## Files

- `cases.json`:
  eleven executable cases with arguments,
  case files,
  initial fake image registry,
  inert stand-in configuration,
  expected status,
  standard output,
  standard error,
  ordered stand-in calls and observed directories.
  The cases cover:
  a full launch with the planted controls unit and campaign unit,
  a missing gate image,
  a timeout parser refusal before any child runs,
  an unexpected directory failure,
  a refused planted-controls unit start,
  a refused campaign unit start,
  an inactive controls unit,
  an ended controls unit with empty state,
  a tag that lands on another image,
  a failed `podman tag`,
  and a custom gate image tag.
- `REPRODUCE.md`:
  how the two capture runs were made and compared.

No TypeScript generator or stand-in program is committed.

## Captured stand-in protocol

The closed fake `PATH` held one executable per role,
each reading `$FAKE_DIR/config.json` and `$FAKE_DIR/images.json` and appending one JSON line
to `$FAKE_DIR/calls.jsonl`.
Each call line records `program`,
`args` and the complete sorted `environment` the child received.

- `podman` answers `image inspect <reference> --format {{.Id}}` from `images.json`
  and writes `Error: <reference>: image not known` with status 125 for a missing reference.
  `tag <source> <reference>` records the target image,
  or fails with `Error: tag denied`,
  or lands on the configured other image.
- `systemd-run` exits zero unless configured to refuse the planted unit or the campaign unit,
  in which case it writes the captured transient unit failure line with status 1.
- `systemctl` prints the configured `ActiveState` and `InvocationID` property lines.

The Rust tests use native inert stand-ins with the same protocol,
symlinked by role on a closed fake `PATH` holding no host directory.

## Normalization limits

The capture applied only these replacements:

- The disposable case root became `<root>` and the repository checkout became `<repo>`.
- The generated 32 lowercase hexadecimal launch token after `-planted-<12 hex>-` became
  `<launch-token>`.
- An unexpected Node failure kept only its first `Error: ...` line;
  Node stack frames,
  the internal preamble and the Node.js version line were omitted.

The capture ran twice into separate output and work folders,
and `diff --recursive` compared the two `cases.json` files byte for byte with no differences.
The corpus holds no wall clock reading,
process identifier,
host name or disposable root path.

## Limitations and missing flows

- The corpus captures no proof record written against the live TypeScript harness identity.
  The Rust launcher supplies the compiled identity from
  `planted_proof_identity::running_planted_harness_id()`,
  and its proof path is checked separately with the crate's own record builder.
- The corpus does not exercise a parser refusal whose message comes from clap,
  because the TypeScript parser and clap word unknown flags differently.
  Existing option fixtures cover parser classification.
- The shared unit inspector `planted_units_control_unit::inspect_unit` is a synchronous
  `std::process::Command` call that expects `systemctl` to start;
  the corpus exercises its successful answers through the closed fake `PATH`,
  not a missing `systemctl` binary.
- The shared Rust unit inspector passes `--no-ask-password` after `--user` to `systemctl show`,
  while the captured TypeScript inspector did not.
  The Rust replay asserts that one exact inserted flag and removes it before comparing the captured call.
- No real unit,
  Podman image,
  mutation container or campaign ran.
