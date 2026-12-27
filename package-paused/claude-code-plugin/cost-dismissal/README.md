# cost-dismissal

> **Paused** since 2026-12-26.
> It is out of the workspace and gets no work until the owner brings it back.
> [What paused means](../../../doc/decision/when-a-package-is-active-quiet-paused-or-deprecated.md#paused).

Claude Code hook that shadow-records cost dismissals found in the session's thinking blocks and visible replies,
at `PreToolUse`,
`PostToolUse`,
and `Stop` from one handler.

## Why three hook events

Each event sees a part of the turn the others miss,
so one dismissal can be observed from three angles:

- `PreToolUse` names the action a dismissal led to before it runs,
  and it is where a graduated gate could demand a proof first.
- `PostToolUse` proves the action actually ran,
  since a denial at `PreToolUse` never produces one.
- `Stop` is the only event that sees a turn's last thinking and reply,
  with no tool call after them.

Each observation is tagged with its event
and kept once per event type,
so the log holds the intent view,
the completion view,
and the residual view of the same hit,
joinable on the block hash.

## What it does

Reads the tail of the session transcript at each event,
looks at the sentences of each thinking block and each visible text block,
and flags the ones that carry algorithmic cost and a dismissal together
(for example a quadratic scan waved away because the input is short).

Everything runs on this machine.
The record carries a block hash,
a sentence index,
a pattern id,
and on the tool events the tool name and call id;
never the text it scanned,
because the log must stay safe to keep and read back.

The hook only records.
It never denies a tool call,
never injects context,
and never contacts a provider.

## Where records land

One JSONL line per recorded hit at `~/.local/state/monochromatic/cost-dismissal/shadow.jsonl`,
overridable with `MONOCHROMATIC_COST_DISMISSAL_LOG` for tests.
Two writers resolve that path in a function named `shadowLogPath`:
`package/claude-code-plugin/source/src/handler/cost-dismissal/shadow-record.ts:157`
which joins `homedir()`,
`.local`,
`state`,
`monochromatic`,
`cost-dismissal`,
and `shadow.jsonl`,
and the same function in the Pi extension:
`package/pi-plugin/cost-dismissal/src/shadow-writer.ts:101`
which joins the same six parts.

### What writes it

Two writers append to that file,
and `main` holds the source of both.

- The Claude Code handler writes from `appendShadowRecord`
  (`package/claude-code-plugin/source/src/handler/cost-dismissal/shadow-record.ts:357`),
  which `mkdir`s the folder at `:366`,
  `appendFile`s one line at `:411` only when a hit in it is new,
  trims the log at `:418`,
  and runs under the cross-process lock of `log-lock.ts` in the same folder.
  `package/claude-code-plugin/source/src/handler/cost-dismissal/index.ts:186`
  which calls it for every event the handler is given.
  `CostDismissalInput` at `:68` names the three events:
  `PreToolUse`,
  `PostToolUse` and `Stop`,
  and each record carries the event that produced it (`:172`).
- The Pi extension writes from `createShadowWriter`'s `append`
  (`package/pi-plugin/cost-dismissal/src/shadow-writer.ts:200`),
  which `mkdir`s at `:202`,
  `appendFile`s at `:223` only when a hit in it is new,
  and trims at `:232`.
  Its event wiring is `package/pi-plugin/cost-dismissal/src/index.ts`,
  which records `tool_call` at `:151`,
  `tool_result` at `:166`,
  and `turn_end` at `:180`,
  where `message_end` at `:110` folds a finished message's prose and writes nothing.

Claude Code reaches those events itself.
When the hook is on,
the plugin's manifest names the entry file once for each of the three events,
with `async: true`,
so a session's own tool calls and turn ends start the writer,
and nothing has to force an event.
The manifest now holds `"hooks": {}`,
because `06267488ab` turned the hook off on 2026-12-02 by the owner's word,
so no event starts the Claude Code writer on this machine today.
Pi reaches the Pi events the same way:
`recordCostDismissals`
(`package/pi-plugin/cost-dismissal/src/index.ts:48`) registers four handlers:
one on `message_end`,
which folds a message into the session's state and writes nothing,
and three that write a record,
on `tool_call`,
`tool_result` and `turn_end`.
Pi fires them on the session's own messages,
tool calls and turn end.
Its default export `piCostDismissal` at `:213` registers nothing today,
so turning that writer on is calling `recordCostDismissals` from it.

A third package holds a writer of the same file,
`package/dsh-plugin/cost-dismissal`,
which is in no DSH profile and writes nothing today.
Its tracked `index.js` reads the log's tail and takes the same
`<log>.lock` around every append;
neither log counted below holds a record of
its events.

All three writers use the same lock protocol.
The lock directory holds an `owner.json` record naming the process that took it,
and a lock is taken over only when that recorded process is proven gone,
never because its age passed a bound.
A removal renames the lock directory aside and compares its inode,
modification time and owner record with the one judged gone before discarding it,
so a peer's freshly taken
lock is put back rather than deleted.
The modification time is compared because a file system such as ext4 gives a new directory
the inode number of one just removed,
and a lock that has no owner record yet then reads as the removed one.
The Claude Code handler and the Pi writer run one module,
`package/claude-code-plugin/source/src/handler/cost-dismissal/log-lock.ts`.
The DeepSeek Harness plugin is loaded without a build and holds its own copy.

### What one record costs

Measured on 2026-12-04 by the program below,
over two logs this machine holds:
the one at the path,
and the one a session renamed aside by hand on 2026-12-02,
which the incident page's "What was done" records:
`shadow.jsonl.set-aside-2026-12-02T22-00-because-its-whole-read-took-846-mib-per-hook`,
which this record calls the set-aside log from here on.

```sh
# run from any folder: the two logs this machine holds, as arguments
node --input-type=module -e '
import { createReadStream, statSync } from "node:fs";
import { createInterface } from "node:readline";
const WRITERS = new Map([
  ["PreToolUse", "claude-code"], ["PostToolUse", "claude-code"], ["Stop", "claude-code"],
  ["tool_call", "pi"], ["tool_result", "pi"], ["turn_end", "pi"],
  ["tools/pre-execute", "deepseek-harness"], ["tools/result", "deepseek-harness"],
  ["agent/turn-stopping", "deepseek-harness"],
]);
for (const path of process.argv.slice(1)) {
  const fileBytes = statSync(path).size;
  const counted = { count: 0, bytes: 0, smallest: Infinity, largest: 0,
    withAHit: 0, bytesWithAHit: 0, withNoHit: 0, bytesWithNoHit: 0 };
  const byWriter = new Map([["claude-code", 0], ["pi", 0], ["deepseek-harness", 0], ["unrecognised", 0]]);
  const byEvent = new Map();
  const sessions = new Set();
  let earliest = null, latest = null;
  for await (const line of createInterface({ input: createReadStream(path), crlfDelay: Infinity })) {
    const size = Buffer.byteLength(line) + 1;
    counted.count += 1;
    counted.bytes += size;
    counted.smallest = Math.min(counted.smallest, size);
    counted.largest = Math.max(counted.largest, size);
    const record = JSON.parse(line);
    byEvent.set(record.hookEvent, (byEvent.get(record.hookEvent) ?? 0) + 1);
    const writer = WRITERS.get(record.hookEvent) ?? "unrecognised";
    byWriter.set(writer, byWriter.get(writer) + 1);
    if (typeof record.sessionId === "string") sessions.add(record.sessionId);
    if (typeof record.time === "string") {
      earliest = earliest === null || record.time < earliest ? record.time : earliest;
      latest = latest === null || record.time > latest ? record.time : latest;
    }
    if (Array.isArray(record.hits) && record.hits.length > 0) {
      counted.withAHit += 1;
      counted.bytesWithAHit += size;
    } else {
      counted.withNoHit += 1;
      counted.bytesWithNoHit += size;
    }
  }
  console.log(JSON.stringify({ path, measuredNow: new Date().toISOString(), fileBytes, ...counted,
    bytesPerRecord: Math.round((10 * counted.bytes) / counted.count) / 10,
    percentOfBytesWithAHit: Math.round((10000 * counted.bytesWithAHit) / fileBytes) / 100,
    percentOfBytesWithNoHit: Math.round((10000 * counted.bytesWithNoHit) / fileBytes) / 100,
    bytesPerRecordWithAHit: Math.round((10 * counted.bytesWithAHit) / counted.withAHit) / 10,
    bytesPerRecordWithNoHit: Math.round((10 * counted.bytesWithNoHit) / counted.withNoHit) / 10,
    distinctSessions: sessions.size, earliestRecordTime: earliest, latestRecordTime: latest,
    recordsByWriter: Object.fromEntries(byWriter), recordsByEvent: Object.fromEntries(byEvent),
  }, null, 2));
}
' \
  ~/.local/state/monochromatic/cost-dismissal/shadow.jsonl \
  ~/.local/state/monochromatic/cost-dismissal/shadow.jsonl.set-aside-2026-12-02T22-00-because-its-whole-read-took-846-mib-per-hook
```

- The set-aside log holds 1,597,436 records in 318,906,348 bytes,
  199.6 bytes a record on average,
  135 the smallest and 917 the largest,
  written between 2026-11-17T18:15:57.487Z and 2026-12-03T02:58:18.752Z,
  by 1,786 sessions.
- 1,592,019 of those records carry no hit and hold 317,420,835 bytes:
  99.53 percent of the file's bytes,
  at 199.4 bytes a record.
  The 5,417 records that carry a hit hold 1,485,513 bytes,
  0.47 percent,
  at 274.2 bytes a record.
- By writer the Claude Code handler appended 276,771 records:
  `PreToolUse` 141,405,
  `PostToolUse` 133,707,
  and `Stop` 1,659.
  The Pi extension appended 1,320,665:
  `tool_call` 446,650,
  `tool_result` 446,229,
  and `turn_end` 427,786.
  The DeepSeek Harness plugin appended none.
- The log at the path,
  counted in the same run,
  holds 8,095 records in 1,473,163 bytes at 182.0 bytes a record,
  135 the smallest and 357 the largest,
  from 2026-12-03T02:58:18.170Z to 2026-12-03T07:09:12.848Z.
  Of those 26 carry a hit in 6,954 bytes,
  and 8,069 carry none in 1,466,209 bytes,
  99.53 percent of its bytes.

### What the log keeps

Each writer appends a record only when at least one hit in it is new after its
check against the log's last 512 records.
The rule is the owner's,
answered on 2026-12-07
(`doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md`,
section "The shadow log keeps only records with a new hit,
under a size bound").
The record's own bytes are the only thing a hit adds:
every other field describes an event that a later record overrides,
and 1,592,019 of the set-aside log's 1,597,436 records carried no hit
while holding 99.53 percent of its bytes.
So hits only writes about a hundredth of what the log took before.

Every append also trims the log once it passes its size bound,
and nothing else writes,
removes or renames the log:

```sh
# run from the repository root
rg --line-number --no-heading \
  'appendFile\(|mkdir\(|unlink\(|rename\(|truncate\(|copyFile\(|rmdir\(|writeFile\(' \
  package/claude-code-plugin/source/src/handler/cost-dismissal/shadow-record.ts \
  package/claude-code-plugin/source/src/handler/cost-dismissal/shadow-log-trim.ts \
  package/claude-code-plugin/source/src/handler/cost-dismissal/log-lock.ts \
  package/pi-plugin/cost-dismissal/src/index.ts \
  package/pi-plugin/cost-dismissal/src/shadow-log-trim.ts
```

Every hit finds a writer's `mkdir` of the folder and its `appendFile` of one line,
and each trim writes a temporary file with `writeFile` and puts it in place with `rename`,
or removes it with `unlink` when the log changed under the trim;
the lock modules only create and remove `<log>.lock`,
its owner and takeover
records,
and private aside files used to compare an entry before removal.
The bound is in `package/claude-code-plugin/source/src/handler/cost-dismissal/shadow-log-trim.ts`:

- `SHADOW_LOG_MAX_BYTES` is 1,450,440 bytes:
  `MEASURED_HITS_ONLY_BYTES_PER_DAY` times `SHADOW_LOG_KEPT_DAYS + 1`.
- `MEASURED_HITS_ONLY_BYTES_PER_DAY` is 96,696,
  measured on 2026-12-07 by one pass over the set-aside log:
  1,485,513 bytes of records that carry a hit,
  written over 15.362746 days between 2026-11-17T18:15:57.487Z and 2026-12-03T02:58:18.752Z.
- `SHADOW_LOG_KEPT_DAYS` is `DEFAULT_LOG_MAX_AGE_DAYS`,
  the two weeks the shared logger keeps its own log trees for
  (`package/logger/core/src/sink/file-retention-policy.ts`),
  so one retention rule covers every log this project writes.

A trim leaves 1,353,744 bytes in place,
which is 14 days of hit records at the measured rate,
and the day of headroom above it makes the log hold 14 to 15 days
and be rewritten about once a day rather than on every append.
It keeps whole records:
the record its window cuts through goes entire,
a line the writer never finished goes too,
and the file is replaced by a rename of a whole temporary file.
It runs under the lock the appends take,
so an append beside a trim is serialized with it and neither loses the other's record.
Should that lock time out,
both an append and a trim refuse to run rather than run unlocked,
so no writer can land between another trim's look at the path and its rename.
The trim still asks the path what it holds immediately before its rename,
in case a writer outside this repository changed it,
and stands down leaving the log exactly as that writer left it.
What it gives up is the log's history past 14 to 15 days:
the intent,
completion and residual views of a hit older than the bound are gone,
and an event carrying a hit the log no longer holds records it again.

### What the bound costs, measured

The bound's two numbers come from the counts the choice was made on,
which also say what the rule gives up:

- Retired:
  a line for every event,
  the shape before this rule,
  which put 99.53 percent of the file's bytes in 1,592,019 records carrying no
  hit that nothing reads past the last 512.
- Kept:
  a line for hits only,
  which leaves 5,417 records holding 1,485,513 bytes,
  0.47 percent of the set-aside file,
  and loses the 1,592,019 events that carried no hit,
  which is the count that says what share of events carries one.
- Kept,
  bounded:
  the trim drops records older than 14 to 15 days at the measured rate,
  where the file reached 318,906,348 bytes over 1,597,436 records between
  2026-11-17T18:15:57.487Z and 2026-12-03T02:58:18.752Z.

No reader reads a record older than the last 512,
so the trim costs the hook no de-duplication key:
`package/claude-code-plugin/source/src/handler/cost-dismissal/shadow-record.ts`:
`SHADOW_TAIL_BYTES` at `:62` is one MiB,
`SEEN_LOG_LINES` at `:52` is 512,
and `:322` takes the last `SEEN_LOG_LINES` of the lines the tail gave.
The Pi seed keeps the log's last `SEEN_LOG_BYTES`,
which `package/pi-plugin/cost-dismissal/src/shadow-log-tail.ts:33` declares to hold that same window.

## Pattern

`size-dismissal`:
one sentence carrying a cost term and a dismissal term together.
The vocabularies are calibrated against the two known dismissal blocks of
session `73f0639e` and an 11-transcript negative sample
(2 of 2 positives caught,
128 of 48,252 negative blocks flagged),
recorded in `doc/handover/superlinear-cost-dismissal-gate.md` under `Local calibration, 2026-10-29`.
