# Planted guard fixtures

## What this corpus fixes

These files hold the planted guard-removal tables,
the stale-target check,
the single-control runner and the serial control runner
captured from the TypeScript implementation at source commit
`879c2d54de180254dbb6ec76b9501a296f7b9bf3`.
Each case file names its captured source list,
the operations it covers and the normalizations applied.
The corpus fixes behavior without a mutation campaign,
a container build,
real Podman or any systemd action.
No expected value holds a wall-clock reading,
process id,
random identifier or disposable root path.

## Files

The corpus has these case files:

- `tables.json`:
  the entry,
  commit and landing control tables and their combined order,
  the stale-target check of the TypeScript unit test,
  and allowed and rejected synthetic stale-check cases.
- `run.json`:
  one planted control through `runPlantedControl`,
  including noticed,
  unnoticed,
  signal-ended and build-failed runs,
  occurrence refusals,
  command refusals,
  read and write refusals,
  cleanup,
  serial runs of all forty-five controls,
  and the results file written before an unnoticed or unbuilt removal fails.

No file holds a TypeScript generator.
Generators are not committed.

## Stand-ins and recorded behavior

The capture ran the TypeScript against a disposable `podman` stand-in under
`$HOME/temp/agent`.
The stand-in recorded every argument array and answered from each case's
`standIn` record:

- `create` returned sequential identifiers `standin-0`,
  `standin-1` and so on.
- `cp` served the case's recorded `imageFiles` map for a copy out of the image
  and accepted the planted text for a copy into the image.
- `start` returned the recorded response for the container's index.
- `rm` removed the stand-in container.

The Rust replay performs the same recorded stand-in behavior in a native test
host and compares the same calls,
files,
console lines,
results and errors.
No real container,
Podman command or campaign ran.

## Parsed versus accepted behavior

- A control table entry is accepted as the campaign table only with its exact
  `name`,
  `file`,
  `from`,
  `to` and `failing` text in the captured order.
- A stale-target check parses a package directory only through its `src/`
  regular files without following links.
  A missing file,
  a path outside `src/`,
  a match count other than one and a missing test function each report the
  captured sentence,
  in table order.
- A planted run result records the control fields,
  the optional exit status,
  `noticed`,
  and the optional build failure detail in that order.
  A results file is parsed only as the two-space indented JSON list with its
  final newline.
- The shared outcome judge rejects compiler-detail lines after the first eight
  and ignores a named failure on a passing or signal-ended run.

## Normalization limits

The capture applied only these replacements:

- The disposable case root in a path,
  call argument or error message became `<root>`.
- Node filesystem error detail after a Node code became `<runtime-error>`,
  while the error name and code stayed exact.

No timing,
process id or random identifier is part of any expected value.

## Limitations and gaps

- The capture did not exercise a body failure followed by a removal failure,
  whose JavaScript disposal reports a `SuppressedError`.
  The Rust port returns the body error or removal error through its existing
  typed refusal and does not claim that suppressed-error name.
- The capture uses recorded inert stand-ins.
  It does not prove an actual Podman start,
  a real image,
  a Rust compile or a nextest run against a planted source.
- The stale-target check reads the wrapper's source at test time.
  At the captured revision all forty-five entries match once and name an
  existing test function.
- The capture did not record the TypeScript test output as fixture bytes.
  The TypeScript unit test passed once before any Rust edit and its
  suite and test names are recorded in `tables.json`.

## Reproduction

See `REPRODUCE.md` for the capture and comparison steps.
The corpus was captured twice into separate disposable directories and compared
with `diff`,
which reported no differences.
