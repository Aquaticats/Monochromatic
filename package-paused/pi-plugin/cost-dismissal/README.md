# pi-plugin-cost-dismissal

> **Paused** since 2026-12-26.
> It is out of the workspace and gets no work until the owner brings it back.
> [What paused means](../../../doc/decision/when-a-package-is-active-quiet-paused-or-deprecated.md#paused).

**Recording is off.**
The default Pi extension registers no handlers.
The [owner decision](../../../doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md#the-cost-dismissal-hook-and-the-pi-extension-stay-off)
keeps the Pi and Claude Code writers disabled.
The writer is checked in disposable fixtures.

## Pi dependency trust

PJV:
Minimize Pi dependencies,
including in Pi and DSH integrations.
Pi's dependency hygiene and code quality have not been cleared for high trust.

## What the detector checks

Folds every finished assistant message
(thinking and visible text alike,
since the detector measures overall dismissals) for sentences that carry algorithmic cost together with a dismissal,
and records them at `tool_call`,
`tool_result`,
and `turn_end`:
the intended action,
the completed action,
and the turn that ends with no action.

Everything runs on this machine.
The record carries a block hash,
a sentence index,
a pattern id,
and on `tool_call` the tool name and call id,
and on `tool_result` the call id;
never reasoning text.

## Where records land

The shared log of the whole detector family:
`~/.local/state/monochromatic/cost-dismissal/shadow.jsonl`,
overridable with `MONOCHROMATIC_COST_DISMISSAL_LOG`
and written beside the Claude Code `cccd` hook of the same name.
A third package,
`package/dsh-plugin/cost-dismissal`,
holds a writer of the same file.
It is in no DSH profile and writes nothing today.

## What the writer appends

The writer appends a record only when it finds a new hit.
It counts a block,
sentence and pattern once per Pi session and hook event.
The same sentence on `tool_call` and `turn_end` counts separately.
A repeat in another session counts again,
even when the same writer handles both sessions.
The [owner's choice][session-count] applies to Pi and keeps both writers off.
Repeated observations can bring forward the trim of older records.

[session-count]: ../../../doc/decision/ownership-of-mvm-git-pi-chromapm-and-the-shadows.md

The record's own bytes are the only thing a hit adds:
every other field describes an event a later record overrides,
so an event whose every hit is already on record writes nothing.
The rule is the owner's,
answered on 2026-12-07
(`doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md`,
section "The shadow log keeps only records with a new hit,
under a size bound").

Under the log's lock the writer re-reads the log's tail into its per-process seen set before deduplicating,
so a hit another writer appended for that session and event is already on record,
and only one writer appends it.
A hit joins the seen set only after its record's bytes were written,
so an append that fails can be tried again with its hits intact,
while keys the process already saw stay in the set across calls,
including after a trim drops their record from the tail.

## The size bound

`src/shadow-log-trim.ts` holds the bound,
the trim that keeps it,
and the measurement both rest on;
the Claude Code handler of the same log holds the same numbers in its own `shadow-log-trim.ts`,
and each package's suite pins the two to each other.

- `SHADOW_LOG_MAX_BYTES` is 1,450,440 bytes:
  `MEASURED_HITS_ONLY_BYTES_PER_DAY` times `SHADOW_LOG_KEPT_DAYS + 1`.
- `MEASURED_HITS_ONLY_BYTES_PER_DAY` is 96,696,
  measured on 2026-12-07 by one pass over the set-aside log
  `shadow.jsonl.set-aside-2026-12-02T22-00-because-its-whole-read-took-846-mib-per-hook`:
  1,485,513 bytes of records that carry a hit,
  written over 15.362746 days between 2026-11-17T18:15:57.487Z and 2026-12-03T02:58:18.752Z.
- `SHADOW_LOG_KEPT_DAYS` is `DEFAULT_LOG_MAX_AGE_DAYS`,
  the two weeks the shared logger keeps its own log trees for
  (`package/logger/core/src/sink/file-retention-policy.ts`).

A trim leaves 1,353,744 bytes in place,
which is 14 days of hit records at the measured rate,
and the day of headroom above it makes the log hold 14 to 15 days and be
rewritten about once a day rather than on every append.
It keeps whole records:
the record its window cuts through goes entire,
a line the writer never finished goes too,
and the file is replaced by a rename of a whole temporary file.

The writer takes the lock of the Claude Code handler of the same log,
`package/claude-code-plugin/source/src/handler/cost-dismissal/log-lock.ts`,
which this package imports and its build carries.
The lock makes and removes `<log>.lock` beside the log.
So an append of either writer and a trim of either one serialize with each other,
and an append beside a trim loses nothing.
The lock directory carries an `owner.json` record naming the process that took
it,
and a lock is taken over only when that process is proven gone,
never on age;
a removal compares the entry's inode,
modification time and owner record with the one judged gone before discarding it,
so a live holder's lock is never deleted by a peer.
Should that lock time out,
both an append and a trim refuse to run rather than run unlocked,
so no writer can land between another trim's look at the path and its rename.
The trim still asks the path what it holds immediately before its rename,
in case a writer outside this repository changed it,
and stands down leaving the log exactly as that writer left it.

## What the writer reads back

Only a hit that the current writer has not already seen needs a replay.
An empty event or one containing only known hits still checks the trim under the same lock.

Each process keeps one seen set,
and reads the shared log's tail into it under the log's lock before each append:
the last 512 KiB.
That window holds the 512 records the Claude Code `cccd` handler of the same log reads back,
`package/claude-code-plugin/source/src/handler/cost-dismissal/shadow-record.ts` holds that handler,
and `src/shadow-log-tail.ts` holds the bound and the measurement that set it.
The handler lives in the workspace package `@monochromatic-dev/claude-code-plugin-source`,
declared as a workspace dependency so Pants carries its sources into the test sandbox.

The replay skips malformed JSON lines,
JSON values that are not shadow records,
records whose `hits` is not a list,
and individual hit entries with the wrong shape,
so valid hits in the same record and valid later records still replay.
Diagnostics name only the rejection reason and,
for an unparseable line,
the parse error's class name,
never the raw line text
(`doc/troubleshooting/node-json-error-privacy-canary.md`).

The window costs one thing:
a hit recorded before it is forgotten,
so an event that carries it again records it a second time.
The trim is what puts a record past the window in the first place:
it drops everything older than 14 to 15 days of hits,
so an old transcript scanned again records its hits again.

## Loading the package

Adding the package to Pi settings alone leaves recording off.
The validation target checks the inactive factory separately from the detector.

## Validation

Run package validation from the repository root:

```sh
pants --no-pantsd export-codegen //package/pi-plugin/cost-dismissal:build
pants --no-pantsd export-codegen //package/pi-plugin/cost-dismissal:lint
pants --no-pantsd export-codegen //package/pi-plugin/cost-dismissal:test.unit
pants --no-pantsd export-codegen //package/pi-plugin/cost-dismissal:verify.extension
```

`verify.extension` loads the built file through `@monochromatic-dev/pi-shared-extension-verification`,
which states the registrations the built factory makes:
none while the extension is off,
and the four events its `recordCostDismissals` export registers when the extension is on
(`src/verify-extension.ts`).
