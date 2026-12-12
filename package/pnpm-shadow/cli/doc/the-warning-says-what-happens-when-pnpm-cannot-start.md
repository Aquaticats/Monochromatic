# The manifest warning says what happens when pnpm cannot be found or started

Recorded 2026-12-11T21:16:29-05:00.
This record of the correction in the checkout is non-final and unapproved.
It says nothing about which release is installed.

## Symptom

The warning about a manifest that names a version outside the catalog promised two things
about a start that had not happened yet:

- its first line ended `pnpm runs anyway`;
- its closing line said `This is advice only: pnpm runs next with its own arguments and its own exit status`.

A run met both promises and then neither came true.
In a pnpm workspace whose `package.json` named `"left-pad": "1.3.0"` in `dependencies`,
with this shadow first on `PATH` and a folder that holds nothing behind it,
`pnpm install` printed the whole warning,
then `pnpm-shadow: no real pnpm found on PATH`,
and ended `127` with nothing of pnpm run.

The reported run's `PATH` held the shadow and an empty folder,
so the search passed over the shadow's own link and found no program at all:
the warning a person acts on was printed by a run that could not start pnpm.

## Cause

The two sentences were written as the shadow's promise rather than as a description of a start.
`render_report` in `src/report.rs` printed them whenever the scan had something to say,
and the scan runs before the `PATH` search chooses a program
(`src/shim.rs`:
the call to `warn_about_workspace` stands before the lookup),
so the warning can print and the command can still end without pnpm.

The scan,
the search,
the arguments handed to pnpm,
pnpm's own status and every refusal line stay as they were,
and this correction changes no behaviour:
it changes the words of the first line and of the closing paragraph,
and one unit control with two controls over the built binary.

## What the warning says now

The first line ends `the scan stops nothing`,
which is the one thing the scan does.

The closing paragraph states what a start gets and what ends a command that has none,
and names the two statuses so the promise is not read as unconditional:

```text
This is advice only, and it changes no argument. When the real pnpm is found and started, it runs next with the
caller's own arguments and its own exit status; when none can be found or started, nothing of pnpm runs and the
command ends 127 (no real pnpm found) or 126 (a pnpm that could not be started), not with a status of pnpm's own.
```

The numbers are the crate's own:
`NOT_FOUND_EXIT_CODE` and `EXEC_FAILED_EXIT_CODE` in `src/constants.rs`,
and the unit control builds its expectation from those constants,
so a warning that quotes a status the code does not exit with fails.
The warning lines still never name the wrapper (`src/report_tests.rs`,
`tests/shim.rs`).

## Evidence at 2026-12-11T21:16:29-05:00

Measured against the release binary built from this branch,
in a folder of the round's own with a `HOME`,
a `PATH` and an `XDG_RUNTIME_DIR` of its own,
with the workspace holding `packages: []` and the `left-pad` dependency in that manifest.

The reported state,
`PATH` holding the shadow's own link and then a folder that holds nothing:

```text
$ pnpm install
warning: 1 problem in the package manifests of the pnpm workspace at <the workspace>; the scan stops nothing.
warning: package.json: dependencies `left-pad` is "1.3.0"; move the version into the `catalog:` section of pnpm-workspace.yaml and write `catalog:`, or write `workspace:*` for a package of this workspace
warning: the repository allows `catalog:`, `catalog:<name>` or exactly `workspace:*` in dependencies, devDependencies and optionalDependencies, and `*`, `catalog:` or `catalog:<name>` in peerDependencies, and allows only package.json manifests. This is advice only, and it changes no argument. When the real pnpm is found and started, it runs next with the caller's own arguments and its own exit status; when none can be found or started, nothing of pnpm runs and the command ends 127 (no real pnpm found) or 126 (a pnpm that could not be started), not with a status of pnpm's own. The warning appears on every run of a command that resolves or changes dependencies or writes a package.json, and has no switch to turn it off; the way to silence it is to fix the manifests named above.
pnpm-shadow: no real pnpm found on PATH
pnpm-shadow: the search passed over 1 entry on PATH:
pnpm-shadow: "<the shadow's own link>" is this shadow's own program, which stands on PATH so that the shadow runs at all, and it is not the real pnpm: keep it, and put the folder that holds the real pnpm on PATH behind it
pnpm-shadow: a folder that holds no `pnpm` at all is left out of this list: it holds nothing named `pnpm`
$ echo $?
127
```

The same binary in the same workspace with a stand-in for the real pnpm behind the shadow's link
printed the same warning,
and the stand-in received the caller's words and its own status reached the caller:

```text
$ pnpm install --frozen-lockfile
<the same warning, unchanged>
stand-in-pnpm-ran install --frozen-lockfile
$ echo $?
9
```

The stand-in is a shell script written for this measurement,
not a capture of any pnpm;
`9` is the code that script exits with,
chosen so a pass-through is visible.

The binary built before the change printed the two promises before the same missing-tool line and the same `127`
(measured 2026-12-11T21:14:00-05:00 in the same fixture).

## The controls

`src/report_tests.rs`,
`the_report_ends_with_the_rule_and_promises_no_run_of_its_own`:
the report ends with the rule,
says the warning is advice,
contains neither promise,
and quotes the two statuses out of `NOT_FOUND_EXIT_CODE` and `EXEC_FAILED_EXIT_CODE`.

`tests/shim.rs`,
`the_warning_makes_no_promise_of_a_start_when_the_search_finds_no_pnpm`:
the reported state,
started through the built binary.
The warning names the finding,
promises no run,
names both statuses a command can end with when no real pnpm is found or started,
then prints the missing-tool line,
and the command ends `127` with an empty standard output.

`tests/shim.rs`,
`the_warning_says_what_a_started_pnpm_gets_and_pnpm_keeps_its_own_status`:
the normal state,
with the stand-in behind the shadow.
The warning says what a start gets,
never promises a run without naming when,
and the stand-in still receives the caller's arguments and its status still reaches the caller.
Without this arm a warning that promised nothing at all would pass the first arm.

The three controls failed on the merged text and pass with the correction.
The package suite passed 220 tests and skipped one helper run by another test
(`mise run //package/pnpm-shadow/cli:test`),
and `lint`,
`lint:clippy` and `format:rust -- --check` passed.

## Not changed

- The scan and its order:
  the warning is still printed before the `PATH` search.
- The search,
  the passed-over block and every refusal line,
  including the closing line that says a folder holding no `pnpm` is left out of the list
  (`doc/decision/owner-answers-of-2026-12-11-wrapper-and-shadow-review.md`,
  section "Explain the path search when pnpm is missing").
- The arguments pnpm receives,
  pnpm's own exit status,
  and the `127` and `126` endings.
- `doc/the-workspace-pnpm-selects-with-the-directory-option.md`
  says a warning is advisory and cannot prevent a command from running,
  which stayed true and is what the corrected first line now says in the warning itself.
