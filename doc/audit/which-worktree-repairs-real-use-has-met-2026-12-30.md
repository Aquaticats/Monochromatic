# Which worktree repairs real use has met, 2026-12-30

**Written by Claude**.
Unapproved and non-final.
Read only:
no case was provoked,
no service was started or stopped,
nothing in `.git` was changed,
and no issue was closed or commented on.

## Sources and version times

- `monochromatic-git-policy-cli-worktree-add-timing.jsonl` and its 20 rotations were read,
  from the first row at `2026-11-03T08:55:46.633Z` to the last at `2026-12-30T10:02:52.891Z`.
- The user journal was read with `journalctl --user --since 2026-12-26 --no-pager --output=json`,
  filtered to `SYSLOG_IDENTIFIER` `monochromatic-git-policy-cli` or `monochromatic-git-policy-cli-service`,
  the filter for `monochromatic-git-policy-cli`.
  Its rows run from `2026-12-26T05:00:02.186434Z` to `2026-12-30T10:04:47.317575Z`.
  `--output cat` prints the message alone;
  JSON gave the time.
- The other files starting `monochromatic-git-policy-cli` in `.git` were included in searches.
- Install times are the commits touching `chromapm.lock.json`,
  converted to UTC.
  Up to `0.6.1-alpha.150` their subjects read `chore(toolchain): monochromatic-git-policy-cli <version>`;
  later subjects read `chore(chromapm.lock.json): Git wrapper <version>`.
- `0.6.1-alpha.141`:
  commit `b41da69a550`,
  `2026-12-24T15:11:37Z`.
- `0.6.1-alpha.142`:
  commit `1aa36b60a6e`,
  `2026-12-24T21:17:41Z`.
- `0.6.1-alpha.143`:
  commit `9ea675eab30`,
  `2026-12-25T05:37:47Z`.
- `0.6.1-alpha.144`:
  commit `60b37513530`,
  `2026-12-25T10:34:30Z`.
- `0.6.1-alpha.145`:
  commit `e7af0ea6677`,
  `2026-12-25T23:50:57Z`.
- `0.6.1-alpha.146`:
  commit `31b5c97f1da`,
  `2026-12-26T02:34:38Z`.
- `0.6.1-alpha.147`:
  commit `f5d76e09836`,
  `2026-12-26T11:55:44Z`.
- `0.6.1-alpha.148`:
  commit `83aa7ad8f4b`,
  `2026-12-26T23:59:23Z`.
- `0.6.1-alpha.149`:
  commit `8bed57f3e89`,
  `2026-12-27T09:40:10Z`.
- `0.6.1-alpha.150`:
  commit `ddd5358b4c1`,
  `2026-12-28T12:59:49Z`.

## How long the adds of each version took

Read from the same timing record,
finished adds only.

- `0.6.1-alpha.144`:
  132 adds,
  median 214.6 s,
  slowest 3,912.5 s,
  104 over a minute.
- `0.6.1-alpha.146`:
  153 adds,
  median 75.0 s,
  slowest 1,237.8 s,
  89 over a minute.
- `0.6.1-alpha.148`:
  245 adds,
  median 65.5 s,
  slowest 1,060.7 s,
  133 over a minute.
- `0.6.1-alpha.149`:
  322 adds,
  median 19.6 s,
  slowest 972.3 s,
  103 over a minute.
- `0.6.1-alpha.150`:
  116 adds,
  median 8.4 s,
  slowest 589.5 s,
  21 over a minute.
- `0.6.1-alpha.151`:
  105 adds,
  median 6.5 s,
  slowest 61.2 s,
  one over a minute.
- `0.6.1-alpha.152`:
  43 adds,
  median 6.1 s,
  slowest 13.9 s.
- `0.6.1-alpha.153`:
  4 adds,
  median 4.0 s,
  slowest 5.0 s.

## Issue 7264: met and went wrong first, then better, and not met since 2026-12-27

The repair in `0.6.1-alpha.144` (`71a8b8689ce`,
merged by `8aee3d700fe`) asked the pool which objects changed before walking change times.
The timing record at `2026-12-25T13:03:10.908Z`,
installed `0.6.1-alpha.144`,
had `"exitCode":0`,
`"totalMs":1255734.093`,
`"zfsProofChangedObjects":{"ms":34.509,"calls":1}` and `"zfsProofChangeTimes":{"ms":686010.098,"calls":1}`.
Its `"zfsProofObjectsUnavailable"` said:
`the pool refused a temporary snapshot of the copy (Operation not permitted (os error 1))`.
A restarted add therefore took 20.9 minutes,
not seconds.
Every restarted add up to `2026-12-26T00:51:24` says the same.

The account got the missing `diff` permission in that night.
From `2026-12-26T01:07:13` on,
no restarted add names the refusal and none walks the change times;
asking the pool took between 0.1 and 72.4 s.
The last restarted add of the record is `2026-12-27T06:19:04`,
`0.6.1-alpha.148`,
143.8 s in all,
of which asking the pool took 0.1 s.
No add of a later version had to start again,
so a restart in seconds has not been shown.

## Issue 7276: met and went well

The repair in `0.6.1-alpha.143` (`27a334baf5a`) added the daily lock-holder sweep.
The journal at `2026-12-26T06:47:18.554571Z`,
installed `0.6.1-alpha.146`,
reads `lock-holder records of ended processes removed: 0, records read: 53`.
At `2026-12-26T06:47:24.449891Z`,
same sweep and version,
it says
`lock-holder records kept because no command can judge them: 2 of boot <id>; if that boot is over, add the line <id>`,
followed by lines naming 22 and 8 records of two other boots,
with the file `cli-git-lock-holder-boots-that-are-over` in the common Git directory.
At `2026-12-27T06:03:13.137140Z`,
installed `0.6.1-alpha.148`,
it reads `lock-holder records of ended processes removed: 7, records read: 7`.
The daily sweep at `2026-12-27T06:47:20.247797Z`,
installed `0.6.1-alpha.148`,
reads `lock-holder records of ended processes removed: 0, records read: 55`.

## Issue 7291: met and went well

The repair in `0.6.1-alpha.145` (`6d6963d7212` and `d6dca2bd2e0`) left one service trying.
The journal at `2026-12-26T06:08:15.844181Z`,
installed `0.6.1-alpha.146`,
reads `the unfinished add settle: process <pid> is trying the unfinished adds, so this pass does not`.
At `2026-12-26T11:55:45.851731Z`,
installed `0.6.1-alpha.147`,
the service reads `the unfinished add settle: <slot>: removed the cut-off add record of <slot>:
no clone, no snapshot, no registration, no mount and no folder is left`.

## Issue 7292: not met

The repair in `0.6.1-alpha.144` (`0662864ff74`,
`bb664051835`) read every add option
and made a plain add say why,
what and how much it would copy.
A search for `--no-track` in the log files matched nothing.
A search in the journal for `not made as a clone`,
`will copy` and `copies the ignored files` matched nothing.
The timing log has no plain-route record after the install.
The positive control is the plain records before it:
`2026-12-24T18:08:29.801Z`,
`0.6.1-alpha.141`,
`"route":"plain"`,
`"whyPlain":"because the command's form is not one the wrapper reads"`,
and `2026-12-25T01:32:18.371Z`,
`0.6.1-alpha.142`,
`"totalMs":506136.506`,
same `whyPlain`.
No log names an add option,
so neither option reading nor the plain notice is shown.

## Issue 7294: met and went well

The repair in `0.6.1-alpha.144` (`6efab86ba40`,
`df48465bc86`,
`8be7c4159f1`) kept leftover registrations from holding other removals and let the service finish cut-off removals.
The journal at `2026-12-26T11:10:47.829357Z`,
installed `0.6.1-alpha.146`,
reads `the removal plan pass: Finished the interrupted removal of the slot <slot>` and
`The claim is released again, and nothing else was touched.`
The same line also appears at `2026-12-27T13:04:59.710925Z`,
installed `0.6.1-alpha.148`.
The search for `leftover-said` and `names no folder` matched nothing in the journal window.

## Issue 7300: not met

The repair in `0.6.1-alpha.145` (`941e2bf16b5`,
`23ffbb0a144`) refuses a command in a worktree still being made.
A search of the journal for `still being made`,
`cut off` and `settling it` matched nothing.
The known fault is recorded in the timing log at `2026-12-25T05:00:09.634Z`,
`0.6.1-alpha.142`,
`"exitCode":1`,
`"totalMs":549212.448`,
but that log carries no message text,
and the journal starts after that run.
I could not show the message search over the fault's own time.

## Issue 7301: not met

The repair in `0.6.1-alpha.145` (`ce2f3789a75`,
`d0780f67f81`) makes an add wait for a holder of a copy it throws away.
A search of the journal for `the add waits`,
`holder of the clone`,
`waived`,
`unmount-held`,
`Device or resource busy` and `processes that use the copy` matched nothing.
The positive control is the fault's own timing record at `2026-12-25T05:00:09.634Z`,
`0.6.1-alpha.142`,
`"exitCode":1`,
`"totalMs":549212.448`,
the issue's 00:00:09 end.
No add timing record after `0.6.1-alpha.145` carries a holder wait or notice.

## Issue 7305: not met

The repair in `0.6.1-alpha.145` (`e32e68d1abd`,
`8fea3b265ca`) lets a ZFS add go on
when a tracked link is missing or changed in the main checkout.
A search of the journal for `link in the index`,
`absent on disk` and `tracked path` matched nothing.
The timing log has refusals under `0.6.1-alpha.143` in the fault's hour,
for example `2026-12-25T06:39:30.098Z`,
`"exitCode":1`,
`"totalMs":215703.281`,
whose steps end at `zfsSnapshot`;
that log has no message text,
and the journal starts after that hour.
I could not show the message search over the fault's own time.

## Issue 7309: not met

The repair in `0.6.1-alpha.145` (`d0afc8216ba`,
`fe2fda160c7`) waits for a late account companion instead of leaving the ZFS route.
A search of the journal for `account companion`,
`managed add refused` and `still waiting` matched nothing.
I could not show a positive control:
the reported run happened on 2026-12-25 with `0.6.1-alpha.143`,
before the journal begins,
it was ended by hand,
and no timing record holds its reported 2695 seconds.
No timing record after the install names a late companion.

## Issue 7310: met and went well

The repair in `0.6.1-alpha.145` (`f881be98010`,
`2429a5f3028`) sets a refused clone aside instead of comparing every entry while the person waits.
The timing record at `2026-12-26T00:51:24.077Z`,
installed `0.6.1-alpha.145`,
had `"exitCode":0`,
`"totalMs":39284.298`,
and its `"zfsCompareReason"` ends `and every entry is not read while you wait`.
The old case had a record at `2026-12-25T08:27:14.250Z`,
`0.6.1-alpha.143`,
with `"totalMs":3915335.263` and `zfsProofCompare` at `1881215.222` ms.
Later the service at `2026-12-27T00:07:32.946967Z`,
installed `0.6.1-alpha.148`,
read
`the proof-refused clone settle: removed the records and origin snapshot of the set-aside clone <name>, which nobody had written into`.
At `2026-12-27T06:36:53.812420Z`,
same version,
one set-aside copy was kept because the add could not prove its worktree unchanged.

## Issue 7332: not met

The repair in `0.6.1-alpha.150` (`f7fe637d602`) remembers ignored-file comparisons in the
service process and asks the reasons that need no file content before comparing copied files.
No service journal line after the install names a remembered comparison,
comparison memory or reuse;
`remembered` appears there only in merge output.
The positive control is the same search in the fault window:
`2026-12-28T02:44:33.658070Z`,
installed `0.6.1-alpha.149`,
reads
`forbidden-strings.append.local.txt differs from the one in <checkout> and was not changed in the worktree <worktree> since the add, so it keeps nothing`.
The same comparison lines appear after the install,
for example `2026-12-28T13:01:56.998502Z`,
installed `0.6.1-alpha.150`,
but none records reuse.
No log line shows this repair.
