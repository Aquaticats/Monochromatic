# The end mark a check that fails writes, 2026-12-04

Unapproved and non-final:
the owner declares completion.

## What a round met

The checks call a round runs on a fresh rented machine
(`checksScriptOf`,
in `package/git-policy/cli/bin/native-rented-gate-script.ts`)
started three checks and wrote an end mark for two of them.
The merge `ead116ba5e` of 2026-12-04 made one real call of it,
and the call's log holds `CHECKS-END: lint:types 0` and `CHECKS-END: test:unit 0`,
`lint:oxlint` red for four warnings,
and no line for `lint:oxlint` at all.
The call's own summary prints one line per mark it finds
(`checkLinesOf`,
`package/git-policy/cli/bin/native-rented-gate-summary.ts`),
so it named two checks of three.
The call's exit status was red either way:
only the failing check's name was lost.

## Why

Each check is started as one subshell line,
built by `checksStartLinesOf`
(`package/git-policy/cli/bin/native-rented-gate-script.ts:299`):

```sh
( set -o pipefail; <the check> 2>&1 | <stamp> | tee --append <the checks' log>;
  printf '\n%s %s %s %s\n' "$(date +%s)" 'CHECKS-END:' '<the check>' "$?" | tee --append <the checks' log > /dev/null ) &
```

The subshell sets `pipefail` itself
and inherits the script's `set -eu`
(`checksScriptOf`'s first line at `:437`,
the gate's own at `:330`).
The pipeline is therefore the subshell's last command,
a check that fails ends that pipeline nonzero,
and `set -e` ends the subshell there,
before the `printf` that writes the mark.
A check that passes writes its mark with status 0.

## The mend

The check's status is caught into a variable and printed from it,
so nothing ends the subshell before the mark:

```sh
( set -o pipefail; check_status=0; <the check> 2>&1 | <stamp> | tee --append <the log> || check_status=$?;
  printf '\n%s %s %s %s\n' "$(date +%s)" 'CHECKS-END:' '<the check>' "$check_status" | tee --append <the log> > /dev/null ) &
```

`|| check_status=$?` is what keeps the `set -eu` the rest of the script runs under:
the failing pipeline is a case the line expects,
and the status it ended with is what the record is for.
A `cd` into the tree that fails is caught the same way,
and the mark then carries that status rather than a pass.

Both callers get the mend,
because both build their lines here:
the checks call (`checksScriptOf`,
`:461`) and the gate's own script (`gateScriptOf`,
`:372`).
The gate's script now prints a line for a red check too,
with that check's status,
where before it printed nothing for it.

The checks call's read-back is unchanged
and still ends the call red:
it greps each check's mark for a status of 0,
and a mark with any other status leaves `checks_failed` at 1
(`:476`).

## Where the control is

`package/git-policy/cli/bin/native-rented-gate-script.unit.test.ts`,
case `writes every check's own end mark with the status it ended with, a red check's included`.
It runs the script's own check lines rather than reading them:
the lines,
in a folder of the control's own,
with each check's command replaced by a stand-in the control writes
(one passing,
one failing with 7,
and one failing with 1,
which is the status `lint:oxlint` answered that machine with).
It then reads the fixture's log through `checkLinesOf`,
which is the reader the call's summary uses.

The case was committed before the mend (`32aaf86280`),
and its red line on the text before it is

```text
AssertionError: expected [ 'check lint:types: exit 0' ] to deeply equal [ 'check lint:oxlint: exit 1', …(2) ]
```

Two things it does not measure,
each held by the cases beside it:
the account's own words,
which are asserted in the script's text
(`hands the account its own tree, its dependencies and the three checks, as the gate's own script does`),
because `runuser` needs root a workstation has not,
and the machine's own absolute paths,
which the control points at its own folder.
