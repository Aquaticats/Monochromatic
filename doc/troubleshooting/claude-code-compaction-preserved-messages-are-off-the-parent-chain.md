# Claude Code 2.1.353 compaction keeps messages that a parentUuid walk from the newest record never reaches

Unapproved and non-final.
Written 2026-12-20T16:56:00-05:00 by one Pi run from the 2026-12-20 handover records and the package source.
No independent reviewer checked it,
and the owner has not accepted it.
What was checked:
the named unit tests passed,
and the handover records that measured real session files.
What is open is listed under "What the package leaves open".
Evidence citations name records in `doc/handover/claude-code-mcp-advisor-grilling-evidence/` by file name;
package source citations use the full path at first mention and the file name after.

## Symptom

A reader that walks `parentUuid` from the newest record of a compacted session stops at the `compact_boundary` record.
It returns the compaction summary and what follows the summary,
without the kept messages that the worker still receives.

In the recorded session,
a walk of `parentUuid` from the newest record with a uuid ends at the boundary and visits no preserved record
(`doc/handover/claude-code-mcp-advisor-grilling-evidence/linkage-of-the-records-around-a-compaction-in-an-interactive-session.txt:73`).
The conversation layer of `readConversationContext` before its mend returned
lines 413-414 of the probe record:

```text
# doc/handover/claude-code-mcp-advisor-grilling-evidence/probes-of-the-server-environment-and-the-session-fork.md
  the summary and what followed it,
  without the kept messages the worker still sees.
```

No error is raised:
the walk stops at the boundary because its `parentUuid` is null
(`linkage-of-the-records-around-a-compaction-in-an-interactive-session.txt:2`).
The records the worker receives are named only out of line in `compactMetadata.preservedMessages.uuids`
(`linkage-of-the-records-around-a-compaction-in-an-interactive-session.txt:5-6`).
When a named preserved record is absent from the file,
the package reports a skip with reason `missing-preserved-record`
(`package/claude-code-plugin/session-transcript/src/conversation-chain.ts:355-362`).

## Root cause

### What Claude Code writes at a compaction

Claude Code 2.1.353 is distributed as a compiled ELF binary at `~/.local/share/claude/versions/2.1.353`;
its source is not published,
and no hosted selection link exists for the local binary.
The field names appear in its bundled string table
(`grep -abo 'preservedMessages' ~/.local/share/claude/versions/2.1.353` finds one at byte 99591840),
and the record shapes in this section come from real session files written by that version.

The boundary is a `system` record with subtype `compact_boundary`.
Its `parentUuid` is null,
its `logicalParentUuid` names the last record written before the compaction,
and `compactMetadata` carries `preservedSegment` and `preservedMessages`.
The shape record gives the whole boundary at lines 1974-1996 of
`doc/handover/claude-code-mcp-advisor-grilling-evidence/shapes-of-the-records-in-an-interactive-code-mode-session.txt`;
the `compactMetadata` excerpt at lines 1989-1996 is:

```text
# doc/handover/claude-code-mcp-advisor-grilling-evidence/shapes-of-the-records-in-an-interactive-code-mode-session.txt
  "preservedSegment": {
   "headUuid": "<string of 36 characters>",
   "anchorUuid": "<string of 36 characters>",
   "tailUuid": "<string of 36 characters>"
  },
  "preservedMessages": {
   "anchorUuid": "<string of 36 characters>",
   "uuids": [
```

The `preservedMessages.uuids` list names the records written before the boundary that the worker still receives.
It is not in line order
(`linkage-of-the-records-around-a-compaction-in-an-interactive-session.txt:6`).
The records between the head and the tail that the list leaves out are a script's tool calls
(`assistant` records with `madeBy` `other`) and their results
(`linkage-of-the-records-around-a-compaction-in-an-interactive-session.txt:8`).
The first request after the compaction is the measured answer to what the worker holds:
it starts a new thread,
keeps nothing,
and holds the kept records in rising line order between the first user message and the final system message
(`doc/handover/claude-code-mcp-advisor-grilling-evidence/probes-of-the-server-environment-and-the-session-fork.md`
lines 453-476;
`doc/handover/claude-code-mcp-advisor-grilling-evidence/the-first-request-after-a-compaction-mapped-to-the-session-records.txt:171`).
The summary is a `user` record with `isCompactSummary` and `isVisibleInTranscriptOnly` both true,
and the request sends it
(`probes-of-the-server-environment-and-the-session-fork.md:468-469`;
`shapes-of-the-records-in-an-interactive-code-mode-session.txt:2063-2097`).

### Why a parentUuid walk misses the kept records

A reader that treats the conversation as the `parentUuid` chain from the newest record walks into the boundary,
sees a null `parentUuid`,
and ends there.
It never reads `compactMetadata.preservedMessages.uuids`,
so every kept record is missing.
That was the prior reading,
and the recorded walk and conversation result disproved it
(`linkage-of-the-records-around-a-compaction-in-an-interactive-session.txt:73`;
`probes-of-the-server-environment-and-the-session-fork.md:411-414`).

### What the package does instead

`readConversationContext` starts at the named or newest record and follows `parentUuid` back to the start
or to the latest compaction boundary,
whichever comes first
(`package/claude-code-plugin/session-transcript/src/read-conversation-context.ts:41-52`,
`package/claude-code-plugin/session-transcript/src/conversation-chain.ts:266-313`).
At a boundary it stops the walk and does not follow `logicalParentUuid`
(`conversation-chain.ts:281-284`):

```ts
// package/claude-code-plugin/session-transcript/src/conversation-chain.ts:281-284
    if (isCompactBoundaryRecord(record,)) {
      boundary.index = walk.index;
      break;
    }
```

It reads only `compactMetadata.preservedMessages.uuids`
(`package/claude-code-plugin/session-transcript/src/conversation-record-reading.ts:189-225`):

```ts
// package/claude-code-plugin/session-transcript/src/conversation-record-reading.ts:201-217
function compactBoundaryPreservedUuidsOf(record: KnownSessionRecord,): readonly string[] {
  if (!isCompactBoundaryRecord(record,)) return [];
  /**
   Compaction metadata of the boundary record, unknown until checked.
   */
  const metadata: unknown = (record as Readonly<Record<string, unknown>>).compactMetadata;
  if (!isRecord(metadata,)) return [];
  /**
   Preserved message descriptor, unknown until checked.
   */
  const preserved: unknown = metadata.preservedMessages;
  if (!isRecord(preserved,)) return [];
  /**
   Preserved identifier list, unknown until checked.
   */
  const { uuids, } = preserved;
  if (!Array.isArray(uuids,)) return [];
```

It maps each named identifier to its file index and orders the kept records by file line
between the summary and the records after the summary
(`conversation-chain.ts:347-405`):

```ts
// package/claude-code-plugin/session-transcript/src/conversation-chain.ts:400-405
    orderedIndexes.push(...ascendingIndexes(beforeSummary,),);
    if (summary.index !== undefined) orderedIndexes.push(summary.index,);
    orderedIndexes.push(
      ...ascendingIndexes(keptIndexes,),
      ...ascendingIndexes(afterSummary,),
    );
```

A named identifier the file does not hold is reported with the skip reason `missing-preserved-record`
(`conversation-chain.ts:355-362`):

```ts
// package/claude-code-plugin/session-transcript/src/conversation-chain.ts:355-363
      if (keptIndex === undefined) {
        if (!missingPreserved.has(preservedUuid,)) {
          log.warn(`compact boundary names a preserved record the file does not hold: ${preservedUuid}`,);
          walkSkips.push({
            reason: 'missing-preserved-record',
            preservedUuid,
          },);
          missingPreserved.add(preservedUuid,);
        }
```

### Reading from the end of a file

Real session files reach gigabytes:
on 2026-12-20 one session folder held a 6.7 GB file,
and a finder that read files whole ran out of a 4 GB heap within 24 seconds
(`doc/handover/claude-code-mcp-advisor-grilling-evidence/probes-of-the-server-environment-and-the-session-fork.md`
lines 537-561).
The conversation layer therefore reads a file backwards from its end in blocks
and does not parse the whole file
(`package/claude-code-plugin/session-transcript/src/read-conversation-records-from-end.ts:126-185`).
The first block is 1 MiB and each later block doubles up to 16 MiB
(`package/claude-code-plugin/session-transcript/src/read-complete-lines-from-end.ts:14-31`).
At a boundary the backward scan enters a preserved phase and stops once every preserved identifier is met,
so it reads back only to the earliest kept record
(`package/claude-code-plugin/session-transcript/src/conversation-backward-scan.ts:201-230`,
`package/claude-code-plugin/session-transcript/src/conversation-backward-scan.ts:392-406`):

```ts
// package/claude-code-plugin/session-transcript/src/conversation-backward-scan.ts:392-406
  if ((state.phase === 'preserved')
    && (uuid !== NO_RECORD_UUID)
    && state.preservedUuidSet
      .has(uuid,)
    && (!state.resolvedPreserved
      .has(uuid,))) {
    retainRecord({
      state,
      record,
      startByte,
    },);
    state.resolvedPreserved
      .add(uuid,);
    if (hasResolvedAllPreserved(state,)) state.phase = 'done';
  }
```

A kept record far before the boundary still costs the blocks back to it;
an uncompacted conversation still costs the blocks back to its start.

## Verification

Version under test:
Claude Code 2.1.353 (`claude --version` on 2026-12-20),
installed at `~/.local/share/claude/versions/2.1.353`,
and `@monochromatic-dev/claude-code-plugin-session-transcript` 0.0.6
(`package/claude-code-plugin/session-transcript/package.json`).
The record evidence was read from real sessions of Claude Code on 2026-12-20;
no saved Claude Code session was opened in this run.

Harness:
build the package and compare the conversation layer with the first request after the latest compaction
of one session file:

```sh
# doc/troubleshooting/claude-code-compaction-preserved-messages-are-off-the-parent-chain.md
pants --no-pantsd export-codegen //package/claude-code-plugin/session-transcript:build
node package/claude-code-plugin/session-transcript/dist/final/node/cli.mjs \
  --request first-after-latest-compaction /path/to/session.jsonl
```

The command prints a JSON report of counts and kinds only,
never session text
(`package/claude-code-plugin/session-transcript/src/cli.ts:28-42`).
Its `status` is `agreement` or `disagreement`;
disagreement kinds include `tool-call-missing`,
`tool-call-order` and `context-text-missing`
(`package/claude-code-plugin/session-transcript/src/request-log-comparison-types.ts:13-24`).

### Patterns that work cleanly

- `readConversationContext` returns kept records in file order between the boundary attachments,
  the summary and the records after the summary.
  Unit test "orders kept messages after the summary in file order between boundary attachments and later records"
  passes (`package/claude-code-plugin/session-transcript/src/read-conversation-context.unit.test.ts:1713`).
- A preserved identifier the file does not hold is reported with reason `missing-preserved-record`
  while the rest are kept.
  Unit test "reports a preserved record the file does not hold and keeps the rest" passes
  (`read-conversation-context.unit.test.ts:1860`).
- The backward read stops at the earliest kept line.
  Unit test "finds kept records before the boundary and stops at the earliest kept line" passes
  (`read-conversation-context.unit.test.ts:2291`).
- On the recorded session the package command reported agreement at the early request,
  at the first request after the compaction and at the latest request
  (`probes-of-the-server-environment-and-the-session-fork.md:604-607`).

### Patterns that fail

- A walk of `parentUuid` alone ends at the boundary and visits no preserved record
  (`linkage-of-the-records-around-a-compaction-in-an-interactive-session.txt:73`).
- Before the mend,
  at the first request after the compaction,
  the layer returned none of the request's tool calls,
  thinking blocks or model texts
  (`doc/handover/claude-code-mcp-advisor-grilling-evidence/the-mended-parser-compared-with-the-request-log.txt:7-8`).
- Ordering kept messages by the order of `preservedMessages.uuids` replays a list that is not in line order
  (`linkage-of-the-records-around-a-compaction-in-an-interactive-session.txt:6`),
  while the request holds them in rising line order
  (`the-first-request-after-a-compaction-mapped-to-the-session-records.txt:171`).

## Verified workarounds

The package's conversation layer is the workaround:

- `selectConversationChain` stops the parent walk at the boundary and reads
  `compactMetadata.preservedMessages.uuids`,
  mapping each identifier to its file index
  (`package/claude-code-plugin/session-transcript/src/conversation-chain.ts:281-405`).
- The backward scan reads only until every preserved identifier is met
  (`package/claude-code-plugin/session-transcript/src/conversation-backward-scan.ts:201-230`,
  `conversation-backward-scan.ts:392-406`).
- The summary record becomes a `compaction-summary` message whatever `isVisibleInTranscriptOnly` says
  (`package/claude-code-plugin/session-transcript/src/conversation-user-messages.ts:199-210`).
- A missing preserved identifier is reported as the skip `missing-preserved-record`
  (`conversation-chain.ts:355-362`).

Tradeoffs:

- The list's own order is ignored;
  kept records are returned in file line order.
- Only `uuids` is read;
  `allUuids` was equal in the observed session,
  so whether it can differ is open.
- The boundary's `logicalParentUuid` is not followed;
  a boundary that names no preserved identifier
  ends the conversation at the boundary.
- A missing named record cannot be recovered;
  it is skipped and reported.
- A kept record far before the boundary costs a backward read to that record.
- Where kept messages sit among attachments written after the summary is not settled by the file;
  the layer follows the placement measured from the request log
  (`probes-of-the-server-environment-and-the-session-fork.md:470-476`).

## What does not work

- Walking `parentUuid` from the newest record misses every kept record
  (`linkage-of-the-records-around-a-compaction-in-an-interactive-session.txt:73`).
- Taking every record between `preservedSegment.headUuid` and `tailUuid` as kept includes
  the script's tool calls and their results,
  which the list leaves out
  (`linkage-of-the-records-around-a-compaction-in-an-interactive-session.txt:8`;
  `probes-of-the-server-environment-and-the-session-fork.md:415-418`).
- Returning records in the order of `preservedMessages.uuids` scrambles line order
  (`linkage-of-the-records-around-a-compaction-in-an-interactive-session.txt:6`).
- Skipping the summary because `isVisibleInTranscriptOnly` is true is wrong:
  the measured request holds the summary
  (`probes-of-the-server-environment-and-the-session-fork.md:468-469`).
- Reading a session file whole is not safe:
  a whole-file finder ran out of a 4 GB heap on a real session folder
  (`probes-of-the-server-environment-and-the-session-fork.md:539-542`).

## Upstream filing decision

Exempt:
`.out-of-scope/claude-code-upstream-bugs.md` says this project does not file or track Claude Code bugs upstream.
Walking the checks anyway:

1.  Upstream's fault:
    the record layout is Claude Code's own internal format,
    and the preserved list exists and named every kept record in the observed session.
    A reader that assumes the parent chain is not an upstream defect.
2.  Upstream could add a parent link to the kept records,
    but the list already provides them and is complete in the observed session.
3.  No documentation covers reading session files or this walk.
4.  Not checked,
    because the exemption applies.
5.  The exemption records that Claude Code issue reports go unanswered.
6.  No prototype is possible against the compiled binary without patching it.

Nothing to file.

## What the package leaves open

- What `isVisibleInTranscriptOnly: true` on the compaction summary means for a request.
  The measured request held the summary,
  so the layer sends it.
- Whether `compactMetadata.preservedMessages.allUuids` can differ from `uuids`.
  The observed session held the same list twice,
  and the layer reads `uuids` only.
- Where the kept messages sit among attachments written after the summary.
  The request log placed kept records before those attachments,
  and the layer follows that placement.
- One session was compared,
  with one compaction
  (`probes-of-the-server-environment-and-the-session-fork.md:532-533`).
- A preserved identifier the file does not hold is reported,
  not recovered.
