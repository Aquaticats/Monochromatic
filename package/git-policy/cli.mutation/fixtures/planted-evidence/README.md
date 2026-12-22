# Planted evidence fixtures

## What this corpus fixes

These files hold reference inputs and expected outputs for the pure planted-controls evidence layer of the Git wrapper.
They were captured from the TypeScript implementation at source commit `392d0f685a746ea3f5407dd1d0f78d623cc1c1`.
Each file names its own captured source list,
the operations it covers and the normalizations applied.
The corpus fixes behavior for the Rust port without a mutation campaign,
a container build or any systemd unit.
No expected value holds a wall-clock reading,
process id,
random identifier or disposable root path.

## Files

The corpus has these case files:

- `outcome.json`:
  `judgePlantedRun` verdicts for noticed,
  unnoticed and build-failed runs,
  including rejected and edge line shapes.
- `key-parts.json`:
  campaign key parts and rejected memory sizes.
- `record.json`:
  control digest and key ordering,
  passed record shape,
  atomic write and sync rejection paths,
  and the exported record constants.
- `manifest.json`:
  obligation parsing,
  obligation identity,
  manifested obligation records and start evidence states.
- `proof.json`:
  accepted and rejected planted-controls proof records,
  including mismatched,
  torn,
  incomplete and foreign records.
- `obligation.json`:
  directory and two-pass validation,
  before-and-after record lookups,
  descriptions and finalization failures.
- `ensure.json`:
  skip,
  defer,
  prove,
  run and publish decisions,
  including rejected and concurrent cases.

No file holds a TypeScript generator.
Generators are not committed.

## Parsed versus accepted as evidence

- A planted-controls record is parsed only when it is a JSON object.
  It is accepted as proof only when the passed flag is true,
  the image matches,
  the control digest and sorted control names match,
  the harness identity matches,
  the limits are readable runner-written bounds,
  and the campaign limits are at least the recorded bounds.
- A manifest obligation is parsed only when every required field has the expected type,
  the controls key is complete and the memory and process bounds are valid.
  Nothing is dropped or coerced.
  A malformed obligation makes the manifest invalid.
- Start evidence is `started` when any marker,
  outcome list or single-pass exit record shows a run,
  `not-started` only where every attempt records the started-marker protocol,
  and `unknown` otherwise.
- The execution-limit reader is reused from `git-policy-cli-container-tests`.
  Its rejection decisions and the proof's own log lines are captured.
  Stderr lines written directly by that shared reader and by the shared gate record reader are not recaptured here;
  their module's own fixtures cover those lines.

## Normalization limits

The capture applied only these replacements:

- The disposable scratch root in a path or message became `<root>`.
- A temporary record sibling name became `<target>.<temp>.tmp`.
- The runtime detail of a JSON parse refusal became `<runtime-error>`.
- Node filesystem error detail for a missing or directory path became `<runtime-error>`,
  while the error name and Node code stayed exact.
- Captured stdout lines from the concurrent proof lookup were sorted.
- Non-throwing stderr lines from reused container limit and record readers were omitted as described above.

No timing or machine-dependent field is part of any expected value.

## Limitations and gaps

- The actual planted-control tables,
  the harness digest module,
  unit inspection and the container runner are outside this corpus step.
  The fixtures supply small control tables and inject the harness identity,
  unit inspector and control runner.
- No mutation campaign,
  container run,
  systemd unit or real Git operation was performed.
- The generator that produced the files is not committed.
  A later regeneration must use a disposable Node script under `$HOME/temp/agent`,
  import the captured source commit,
  and run twice into separate directories for a byte comparison.
- The temporary sibling name uses a process id and random identifier in the TypeScript reference.
  The fixture compares the path shape and the `--data --` arguments,
  not the random identifier.

## Reproduction

See `REPRODUCE.md` for the capture and comparison steps.
The corpus was captured twice into separate disposable directories and compared with `diff --recursive`, which reported no differences.
