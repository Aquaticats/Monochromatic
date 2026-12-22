# Guest option helper reference fixtures

Status:
unapproved and non-final.
Captured from the live TypeScript helpers;
open:
the Rust port and its tests.

## Boundary

These fixtures freeze the pure options,
values and argument building of these
files at commit `a7c5042df5536aaa9debc6f8c26679c8d3376b61`:

- `package/git-policy/cli/bin/mvm-guest-bounds.ts`
- `package/git-policy/cli/bin/mvm-guest-options.ts`
- `package/git-policy/cli/bin/mvm-guest-listing.ts`
- `package/git-policy/cli/bin/mvm-guest-backend.ts`
- `package/git-policy/cli/bin/mvm-guest-command-line.ts`
- `package/git-policy/cli/bin/mvm-guest-recipe-step.ts`
- `package/git-policy/cli/bin/mvm-guest-guest-facts.ts`
- `package/git-policy/cli/bin/mvm-guest-reboot-request.ts`
- `package/git-policy/cli/bin/mvm-guest-error.ts`

The corpus freezes constants,
option scans,
listing lookups,
backend facts and resolution,
virtual provider record reads,
shell quoting,
timeout arithmetic,
guest command lines,
detached script text,
status parsing,
recipe path and argument words,
reboot and boot-id lines,
boot-id checks and refusals,
and error wrapping.

Actual process control is outside this corpus:

- `runVisibleStepCommand` and the recipe's process execution
- `guestBackend()` reading this process's own command line and environment
- the TypeScript driver spawn checks,
  `BUILD` target scans and `e2e/` source scans of the old package

The recipe argument words were captured with an inert stand-in `node` program
that only recorded its argument array and exited with the requested status.
No guest,
`mvm` or service manager was called.

## Fixtures

- `constants.json`:
  bounds,
  modes,
  environment variable name,
  status constant and boot-id constants.
- `options.json`:
  `runArguments`,
  `flagWord` and `guestDriverOptions` cases.
- `listing.json`:
  `holdsGuestName` and `namesOfThePrefixInAListing` cases.
- `backend.json`:
  each backend's facts,
  `isGuestBackendKind`,
  `resolveGuestBackend`,
  `guestBackendWordOf`,
  `virtualGuestHostnameOf`,
  `recordedProviderOf` and `machineProviderNameOf`.
- `command-line.json`:
  `secondsOf`,
  `shellQuote`,
  `guestSecondsOf`,
  `guestCommandLine`,
  `stepStartRecordPathOf`,
  `detachedScriptFiles`,
  `endedLineHolds`,
  `doneStatusOf` and the two `sh` cases.
- `recipe-step.json`:
  `guestRecipePath`,
  `runGuestRecipeStep` argument words,
  the nonzero exit refusal and `recipeStepOf` argument words.
- `reboot-request.json`:
  `rebootRequestLine`,
  `bootIdReadLine`,
  `bootIdIn`,
  `shownBootId`,
  `bootIdChanged` and `sameBootRefusal`.
- `error.json`:
  `GuestDriverError` naming and `refusalOf` over errors and non-error values.

## Normalization

Each fixture was captured twice in separate disposable directories,
and the two outputs were byte-identical.
No timing or machine identifier appears in any expected value.

Only these normalizations were applied:

- In `recipe-step.json`,
  each argument word starting with the repository root is written with
  the prefix `<repo>` instead of the absolute repository path.
- Fixed synthetic paths such as `/repo/logs` and `/logs` are inputs or
  outputs stated by the probe,
  not host paths.
- `recordedProviderOf` and `machineProviderNameOf` fixture records are
  written to disposable directories under the run's scratch folder;
  only file names and contents appear in the fixture.
- A malformed provider record's diagnostic line to standard error is not
  captured,
  because it names the disposable record path.
  Its returned provider word is captured.
- The recipe driver is resolved from the repository and its existing file
  is recorded as a repository-relative path and an existence fact.

No clock,
random source or host process identifier is part of any captured output.

## Reproduction

Run the shell block inside
`package/git-policy/cli.container-tests/fixtures/mvm-guest-options/REPRODUCE.md`
from the repository root.
It feeds the inline TypeScript program to Node with type stripping,
reads only repository and fixture files,
and compares every case against the TypeScript modules.
The program writes its disposable fixtures under `${HOME}/temp/agent`
and removes its own folder when it finishes.

The disposable capture probe is not committed.
It imported the TypeScript files directly with Node's type stripping,
materialized provider records and the inert recipe stand-in in a disposable
scratch folder,
and wrote the eight JSON files twice for byte comparison.

## Limitations and gaps

- `namesOfThePrefixInAListing` has no TypeScript unit test;
  its cases are captured behavior from the exported function.
- `mvm-guest-bounds.ts`,
  `mvm-guest-guest-facts.ts` and `mvm-guest-error.ts` have no TypeScript
  unit tests;
  their exported constants and values are captured where they appear.
- The `sh` shell cases depend on a POSIX `sh` and Node on `PATH`.
- The TypeScript tests that spawn guest drivers or read the old package's
  `BUILD` and `e2e/` files are outside this pure boundary and are not
  captured.
- `guestBackend()` reads process state in TypeScript;
  the Rust port takes its command line and environment explicitly.
- `refusalOf` preserves the original JavaScript error object;
  the Rust port models an existing error and a non-error caught text
  through typed values.
