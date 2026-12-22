# Planted controls command reference fixtures

## What this corpus fixes

`command.json` holds the captured behavior of
`package/git-policy/cli/bin/native-planted-controls-only.ts`
at source commit `b2d331183bd3312fb277dc2ac5c9ea1e42f05fec`.
Each case names its inputs,
its inert Podman stand-in scenario,
and the expected exit status,
normalized streams,
workspace tree,
file texts and recorded Podman argument arrays.
The captured Node release and source file digests are in the file's `captureNode` and `sources` fields.

This corpus covers the command boundary:
container limit parsing and refusal,
the image option grammar and refusal,
gate image tag reading,
Podman image inspection and its failure,
evidence root and random evidence directory creation,
freshness of an existing proof record against image,
control table,
harness identity and limits,
proof reuse from a campaign directory and its pass-one directory,
the run decision line,
a passing run that writes the results list and proof record,
and a refused control run that leaves no proof.
The decision and record rules below that boundary come from the
`planted_evidence_*`, `planted_guards_*` and `planted_units_*` modules and their own fixtures.

The capture used inert offline stand-ins in a named disposable workspace.
No real Podman,
container,
mutation campaign,
control run or systemd unit ran.
The fixed `PATH` carried by the Node command and every child it started held the disposable
`podman` stand-in first and `/usr/bin:/bin` after it.
The capture set `CONTAINER_LIMIT_DISK_WEIGHT=off`,
isolated `HOME`,
`XDG_RUNTIME_DIR` and `TMPDIR` inside the disposable workspace,
and unset `DBUS_SESSION_BUS_ADDRESS`.

## Cases

Each case in `command.json` holds:

- `name`: the scenario name.
- `operation`: always `check-planted-controls`.
- `input.argv`: the words after the program name.
- `input.environment`: extra environment entries for the command.
- `input.directories`, `input.files`, `input.unreadable`: the workspace materialized under the case root.
- `input.standIn`: the inert Podman answers for image inspection and the control loop.
- `expected.status`: the exit status.
- `expected.stdout` and `expected.stderr`: normalized streams.
- `expected.tree`: normalized relative entry paths, directories with a trailing slash.
- `expected.files`: normalized file texts keyed by normalized relative path.
- `expected.calls`: normalized Podman argument arrays in call order.

The files hold these terms:

- Default limits,
  limit overrides and equivalent memory bytes:
  `given-image-and-larger-command-limits-reuse-proof-with-equal-bytes`
  and the passing run case.
- Malformed limit values,
  missing values,
  attached option text and extra or short image options:
  the rejected limit and option cases.
- Image inspection with the default or environment tag,
  trimming the inspected ID,
  and inspection failure:
  the passing run case,
  `rejected-image-inspect-command-fails`
  and `rejected-image-inspect-uses-tag-from-environment`.
- Proof reuse without a Podman call from a campaign directory and a pass-one directory:
  `given-image-and-matching-proof-in-campaign-skips-without-podman`
  and `given-image-and-matching-proof-in-pass-one-skips`.
- Proof freshness against another image,
  another controls set,
  another harness,
  larger recorded limits and directory name order:
  the stale harness,
  larger limits,
  another image,
  another controls set
  and stale-first-directory cases.
- Passing run artifacts,
  control logs,
  results list and proof record:
  `all-controls-noticed-with-image-inspect-and-new-record`.
- Refused container creation,
  its caught failure line and empty evidence directory:
  the proof freshness cases that run the controls.
- Evidence root creation failures:
  `given-image-evidence-root-is-a-file`
  and `given-image-unwritable-evidence-root`.

## Normalization limits

The capture applied only these transformations:

- The disposable case root became `<root>` in streams,
  file texts and calls.
- A disposable context path ending in
  `/monochromatic-git-policy-cli-planted-<suffix>` became `<context>`.
- The random suffix after `native-mutation-planted-` became `<random>` in paths,
  files and calls.
- The captured TypeScript harness identity became `<harness>` in expected values.
  Input proof records use `<harness>`,
  which the capture filled with the capturing implementation identity before the run.
- An uncaught Node error kept its first error line and omitted stack frames and code frames.
- Node filesystem error detail after its code became `<runtime-error>`.

No clock,
process identifier,
host name,
home path or random value appears in an expected value.

## Reproduction

See [REPRODUCE.md](REPRODUCE.md).
The Rust replay test runs with:

```sh
# package/git-policy/cli.mutation/fixtures/planted-controls-command/README.md
pants --no-pantsd export-codegen //package/git-policy/cli.mutation:test.selected -- planted_controls_command
```

## Limitations and open points

- The stand-in answered every Podman command from a disposable script.
  It proves command argument order,
  file artifacts and stream text,
  not a real container,
  a compiled planted source or a real nextest outcome.
- The passing case uses the real captured control table in a stand-in,
  so its expected logs and results list match the current table.
  A table edit changes that case's expected files.
- The TypeScript command has no dedicated unit test file.
  Its imported modules have the TypeScript tests recorded in their own fixtures.
- The capture ran with the disk weight switch off,
  so the expected limits omit the disk weight arguments.
  The production adapter reads the switch from its process environment as TypeScript does.
- This document and corpus are unapproved and non-final.
  Capture and byte-equality comparison were done;
  Rust replay and the planted-defect proof are open at capture time.
