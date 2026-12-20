# @monochromatic-dev/claude-code-plugin-session-transcript

Record layer for Claude Code session files.

Status:
unapproved and non-final.
Written and checked by one Pi run, with no independent review.
The record shapes come from the probe records named under "Known record kinds".
The unit tests use hand-written fixtures built from those shapes and hold no text from a real session.
The package's build, type check, lint and unit tests passed on 2026-12-20.
What is open:
putting records in conversation order,
the compaction boundary,
subagent files,
the `tool-results` folder,
and moving the cost-dismissal transcript reader onto this package.

## What it does

The package reads a Claude Code session JSONL file, or a tail window of one, as complete lines:

- A last line with no newline is left unread, because a live session is still writing it.
- A tail window drops its first line, which the window may have cut.
- Memory holds the longest line seen, not the file.

Each complete non-blank line becomes one of three entries:

- a known-kind record, typed by the keys the probe records show for its kind;
- an unknown-kind record, kept with its raw `type` string and parsed object;
- an unreadable line, with a reason and the line text.

The reader counts unknown kinds by raw `type` string and counts unreadable lines,
reports both counts to its caller, and logs warnings through
`@monochromatic-dev/logger-core`.

This layer makes no promise about conversation order.

## Known record kinds

The known kinds and their keys come from
`doc/handover/claude-code-mcp-advisor-grilling-evidence/probes-of-the-calling-session.md`
and
`probes-of-the-server-environment-and-the-session-fork.md`:

- `assistant`
- `user`
- `attachment`
- `queue-operation`
- `session-owner`
- `api-request-route`
- `data-flow-records`
- `atis-latch`
- `api-request-shape`
- `api-request-blob`
- `api-request`
- `last-prompt`
- `call-started`
- `tools-used`
- `cost-state`
- `system`
- `derived-from`

## Usage

```ts
import {
  readSessionTranscript,
  type TranscriptEntry,
} from '@monochromatic-dev/claude-code-plugin-session-transcript/ts';

const entries: TranscriptEntry[] = [];
const summary = await readSessionTranscript({
  transcriptPath: '/path/to/session.jsonl',
  tailBytes: 262_144,
  onEntry: function collect(entry) {
    entries.push(entry);
  },
});

summary.unknownKindCounts;
summary.unreadableLineCount;
```

`parseTranscriptLine` classifies one complete line without touching the filesystem.
`readCompleteTranscriptLines` yields complete lines alone for a caller that reads
them for another purpose.

## Validation

Run package validation from the repository root:

```sh
pants --no-pantsd export-codegen //package/claude-code-plugin/session-transcript:build
pants --no-pantsd export-codegen //package/claude-code-plugin/session-transcript:test.unit
pants --no-pantsd export-codegen //package/claude-code-plugin/session-transcript:lint
pants --no-pantsd export-codegen //package/claude-code-plugin/session-transcript:lint.types
```
