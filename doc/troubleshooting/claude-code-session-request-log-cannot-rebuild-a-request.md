# Claude Code 2.1.353 session request logs cannot rebuild a request, and event nonces differ on delivery

Unapproved and non-final.
Written 2026-12-20T17:00:00-05:00 by one Pi run from the 2026-12-20 handover records and the package source.
No independent reviewer checked it,
and the owner has not accepted it.
What was checked:
the named unit tests passed,
and the handover records that measured real session files.
What is open is listed under "What the package leaves open".
Evidence citations name records in `doc/handover/claude-code-mcp-advisor-grilling-evidence/` by file name;
package source citations use the full path at first mention and the file name after.

## Symptom

A session file logs each request to the model:
an `api-request` record names how many earlier messages it keeps (`keep`) and the hashes of the ones it adds (`tail`),
and an `api-request-blob` record holds one message under its hash
(`doc/handover/claude-code-mcp-advisor-grilling-evidence/probes-of-the-server-environment-and-the-session-fork.md`
lines 442-445;
`package/claude-code-plugin/session-transcript/src/api-request-log-reading.ts:1-4`).
Replaying `keep` and `tail` in file order gives each request's message list.

The log is not complete:
some hashes the requests name have no blob record in the file,
each the user message of its request's tail,
and most replayed requests hold at least one missing hash
(`probes-of-the-server-environment-and-the-session-fork.md:447-452`).
A reader therefore cannot rebuild every request from the log.

The package's command `session-transcript-check-against-request-log` compares the conversation layer with one request.
On its first run over a session with `Poll` results and events it reported every such result as different:
the lines it could not find were the opening tags of events,
whose `nonce` attribute is stamped anew at each delivery and kept by no record
(`probes-of-the-server-environment-and-the-session-fork.md:604-612`).
A disagreement sets `status` to `disagreement` and exits with status 1
(`package/claude-code-plugin/session-transcript/src/check-session-transcript-against-request-log.ts:24-29`,
`package/claude-code-plugin/session-transcript/src/conversation-against-request-log.ts:262-264`).
When no request can be compared the command returns one of two statuses with a fixed message:

```ts
// package/claude-code-plugin/session-transcript/src/conversation-against-request-log.ts:137-145
  if (requests.length === 0) {
    return {
      status: 'no-request-log',
      selector,
      message: 'No request of the session file can be compared: the file holds no api-request records.',
      apiRequestCount: 0,
      comparableRequestCount,
    };
  }
```

The other status is `no-comparable-request`,
whose message says
`every replayed request names a message hash with no api-request-blob record.`
(`conversation-against-request-log.ts:161-171`).
Exit status is 2 for either no-comparable status and for wrong arguments
(`check-session-transcript-against-request-log.ts:27-29`,
`:78-84`).

## Root cause

Claude Code 2.1.353 is distributed as a compiled ELF binary at `~/.local/share/claude/versions/2.1.353`;
its source is not published,
and no hosted selection link exists for the local binary.
The field names appear in its bundled string table
(`grep -abo 'api-request-blob' ~/.local/share/claude/versions/2.1.353` finds one at byte 99347351),
and the record shapes and request log in this section come from real session files written by that version.

The prior comparison,
that event text in a request could be matched line for line against the record,
was wrong:
the `nonce` attribute on the `<event>` tag is stamped at each delivery and kept by no record
(`probes-of-the-server-environment-and-the-session-fork.md:608-611`).

### The request log replay loses messages with no blob

An `api-request` record carries `keep`,
`tail`,
`thread` and other request fields,
and an `api-request-blob` record carries `hash` and `message`.
The shape record gives them at lines 11-99 of
`doc/handover/claude-code-mcp-advisor-grilling-evidence/shapes-of-the-records-in-an-interactive-code-mode-session.txt`.
The package maps each blob hash to its message,
keeping the last record with a hash,
and skips records whose hash or message is missing
(`package/claude-code-plugin/session-transcript/src/api-request-log-reading.ts:156-181`).
Replay keeps the first `keep` hashes of the previous list and appends the new `tail` hashes
(`api-request-log-reading.ts:242-253`).
It resolves each hash against the blob map and marks the request complete only when every hash resolved
(`api-request-log-reading.ts:258-271`):

```ts
// package/claude-code-plugin/session-transcript/src/api-request-log-reading.ts:257-271
    const messages: SessionMessage[] = [];
    for (const hash of hashes) {
      /**
       Message blob for this hash, or undefined when absent.
       */
      const message = blobs.get(hash,);
      if (message !== undefined) messages.push(message,);
    }
    state.requests
      .push({
        line: lineRecord.line,
        hashes,
        messages,
        complete: messages.length === hashes.length,
      },);
```

When a request has a hash with no blob,
the replay produces a list with a hole and `complete` is false.
The recorded session shows this is common:
some hashes the requests name have no blob record,
each the user message of its request's tail,
and most replayed requests hold at least one missing hash
(`probes-of-the-server-environment-and-the-session-fork.md:447-452`).
So the log cannot be the parser's source;
the package uses it only as a check on requests whose blobs are all present.

### An event's nonce is stamped at each delivery

The harness stamps a `nonce` attribute on an event each time it delivers it,
so the event text a session record holds and the same event in a request carry different values
(`package/claude-code-plugin/session-transcript/src/request-log-text-matching.ts:36-41`):

```ts
// package/claude-code-plugin/session-transcript/src/request-log-text-matching.ts:35-41
/**
 Start of the attribute the harness stamps on an event each time it delivers it.

 Its value differs between the event text a session record holds and the same
 event in a request, so texts are compared with the attribute removed.
 */
const EVENT_NONCE_ATTRIBUTE_OPEN = ' nonce="';
```

The package removes the `nonce` attribute from every event tag before comparing text
(`request-log-text-matching.ts:248-286`):

```ts
// package/claude-code-plugin/session-transcript/src/request-log-text-matching.ts:263-286
function withoutEventNonces({ text, }: {
  readonly text: string;
},): string {
  /**
   The text before the first nonce attribute, then the text after each attribute opener.
   */
  const [
    beforeFirst = '',
    ...afterOpeners
  ] = text.split(EVENT_NONCE_ATTRIBUTE_OPEN,);
  /**
   Each later piece without its attribute's value and closing quote.
   */
  const withoutValues = afterOpeners.map(function dropValue(piece,) {
    /**
     Offset of the quote that closes this attribute's value.
     */
    const close = piece.indexOf('"',);
    return (close === (-1))
      ? `${EVENT_NONCE_ATTRIBUTE_OPEN}${piece}`
      : piece.slice(close + 1,);
  },);
  return `${beforeFirst}${withoutValues.join('',)}`;
}
```

It applies that removal to both the request text and the returned texts
(`request-log-text-matching.ts:304-324`,
`request-log-text-matching.ts:415-444`).
The recorded session's command first reported every `Poll` result with events as different
because the opening tags of events differed in that attribute
(`probes-of-the-server-environment-and-the-session-fork.md:608-611`).
The change is found by `git log --grep="compares events without their delivery nonce"`
(`probes-of-the-server-environment-and-the-session-fork.md:611-612`).

A queued notice is recorded without the `<event ...>` frame around it,
so after the nonce is removed a whole line can still differ from the event text.
The comparison therefore looks for the whole line,
then for the text after the opening event tag when that line starts with `<event `
(`request-log-text-matching.ts:43-49`,
`request-log-text-matching.ts:337-362`):

```ts
// package/claude-code-plugin/session-transcript/src/request-log-text-matching.ts:337-362
function isLineInReturnedText({
  line,
  returnedLines,
  returnedText,
}: {
  readonly line: string;
  readonly returnedLines: ReadonlySet<string>;
  readonly returnedText: string;
}): boolean {
  if (returnedLines.has(line,)) return true;
  if (returnedText.includes(line,)) return true;
  if (!line.startsWith(EVENT_TAG_OPEN,)) return false;
  /**
   Offset of the end of the event's opening tag.
   */
  const tagEnd = line.indexOf('>',);
  if (tagEnd === (-1)) return false;
  /**
   Text after the opening tag, which a queued notice holds without its event frame.
   */
  const afterTag = line.slice(tagEnd + 1,)
    .trim();
  return (afterTag.length === 0)
    || returnedLines.has(afterTag,)
    || returnedText.includes(afterTag,);
}
```

### What the comparison does with both facts

The comparison reads the session file's known records in file order,
replays the requests,
and selects only a request whose every hash has a blob
(`package/claude-code-plugin/session-transcript/src/api-request-log-reading.ts:119-153`,
`api-request-log-reading.ts:200-273`,
`api-request-log-reading.ts:341-391`).
`early` selects the last complete request before the first request with a missing blob,
`first-after-latest-compaction` selects the first complete request after the latest boundary,
and `latest` selects the last complete request
(`api-request-log-reading.ts:322-326`,
`api-request-log-reading.ts:341-391`).

It finds the newest conversation record written before the chosen request
(`api-request-log-reading.ts:407-439`),
runs `readConversationContext` up to that record
(`package/claude-code-plugin/session-transcript/src/conversation-against-request-log.ts:172-193`),
and compares tool calls,
results,
thinking,
model text,
user- and system-role texts,
extra returned texts,
owner provenance and layer skips
(`conversation-against-request-log.ts:194-286`).
The verdict is `agreement` only when `disagreementKinds` is empty
(`conversation-against-request-log.ts:262-264`).
For a `Poll` result whose record text differs from the request,
the result counts as held beside the result when every substantive line of the request text
is found in the layer's texts or attached poll events
(`package/claude-code-plugin/session-transcript/src/request-log-tool-results-comparison.ts:258-287`;
`request-log-text-matching.ts:364-401`):

```ts
// package/claude-code-plugin/session-transcript/src/request-log-tool-results-comparison.ts:258-269
    /**
     Whether the call is a Poll call whose request text may be held beside the record text.
     */
    const isPoll = call.name === 'Poll';
    if (isPoll && areResultTextLinesHeld({
      text: wanted,
      returnedLines: returnedIndex.returnedLines,
      returnedText: returnedIndex.returnedText,
    },)) {
      counts.eventsAndNotices += 1;
      continue;
    }
```

A result whose request text appears inside the returned result payload also counts as held beside the result;
anything else increments `different` and adds the disagreement kind `tool-result-different`
(`request-log-tool-results-comparison.ts:270-294`).

### Reading from the end of a file

Real session files reach gigabytes:
one session folder measured on 2026-12-20 held files up to 6.7 GB,
and a reader that loaded a file whole ran out of a 4 GB heap
(`doc/handover/claude-code-mcp-advisor-grilling-evidence/probes-of-the-server-environment-and-the-session-fork.md`
lines 537-561).
The conversation layer the check reads from works backwards from the end of the file in bounded blocks
(`package/claude-code-plugin/session-transcript/src/read-complete-lines-from-end.ts:14-31`;
`package/claude-code-plugin/session-transcript/src/read-conversation-records-from-end.ts:126-185`).
The check command itself replays the log in file order because `keep` and `tail` name earlier requests,
so its own read is file-wide
(`api-request-log-reading.ts:119-153`).
It is a check run on a session file,
not the live conversation reader
(`conversation-against-request-log.ts:1-6`).

## Verification

Version under test:
Claude Code 2.1.353 (`claude --version` on 2026-12-20),
installed at `~/.local/share/claude/versions/2.1.353`,
and `@monochromatic-dev/claude-code-plugin-session-transcript` 0.0.6
(`package/claude-code-plugin/session-transcript/package.json`).
The record evidence was read from real sessions of Claude Code on 2026-12-20;
no saved Claude Code session was opened in this run.

Harness:
build the package and check one session file at the three request selectors:

```sh
# doc/troubleshooting/claude-code-session-request-log-cannot-rebuild-a-request.md
pants --no-pantsd export-codegen //package/claude-code-plugin/session-transcript:build
node package/claude-code-plugin/session-transcript/dist/final/node/cli.mjs \
  --request early /path/to/session.jsonl
node package/claude-code-plugin/session-transcript/dist/final/node/cli.mjs \
  --request first-after-latest-compaction /path/to/session.jsonl
node package/claude-code-plugin/session-transcript/dist/final/node/cli.mjs \
  --request latest /path/to/session.jsonl
```

Exit status 0 is agreement,
1 is disagreement,
and 2 is no comparable request or wrong arguments
(`package/claude-code-plugin/session-transcript/src/check-session-transcript-against-request-log.ts:19-29`,
`check-session-transcript-against-request-log.ts:78-84`).
The output holds counts,
kinds,
booleans and fixed messages only,
never session text
(`package/claude-code-plugin/session-transcript/src/check-session-transcript-against-request-log.ts:86-108`).

Unit suite for the package:

```sh
# doc/troubleshooting/claude-code-session-request-log-cannot-rebuild-a-request.md
pants --no-pantsd export-codegen //package/claude-code-plugin/session-transcript:test.unit
```

### Patterns that work cleanly

- A hand-built fixture agrees and the report carries no session text.
  Unit test "agrees on a hand-built fixture and keeps session text out of the report" passes
  (`package/claude-code-plugin/session-transcript/src/check-conversation-against-request-log.unit.test.ts:455`).
- Poll event text held beside the result is accepted,
  and a harness-added `Poll` call is handled.
  Unit test "accepts poll event text held beside the result and a harness-added Poll call" passes
  (`check-conversation-against-request-log.unit.test.ts:698`).
- A request text assembled from several returned texts and a result text held inside the returned payload
  are matched.
  Unit test "matches assembled system text and result text held inside the returned payload" passes
  (`check-conversation-against-request-log.unit.test.ts:849`).
- The three selectors and the no-request and no-comparable statuses are covered by the tests at
  `check-conversation-against-request-log.unit.test.ts:971`,
  `:1078` and `:1120`.
- On the recorded session the command reported agreement at the early request,
  at the first request after the compaction and at the latest request
  (`probes-of-the-server-environment-and-the-session-fork.md:604-607`).
- In the mended-parser report every compared result with events was marked held beside the result
  and none was marked different:
  `"different": 0` and `"requestTextIsTheEventsAndNoticesTheParserHolds"` is nonzero
  (`doc/handover/claude-code-mcp-advisor-grilling-evidence/the-mended-parser-compared-with-the-request-log.txt:76-80`,
  `the-mended-parser-compared-with-the-request-log.txt:123-127`).

### Patterns that fail

- Comparing event text byte for byte against the record fails on the `nonce` attribute:
  the recorded command first reported every `Poll` result with events as different
  (`probes-of-the-server-environment-and-the-session-fork.md:608-611`).
- Requiring the whole `<event ...>` line fails for a queued notice,
  which holds the event text without the event frame
  (`request-log-text-matching.ts:43-49`,
  `request-log-text-matching.ts:337-362`).
- Rebuilding requests from the log loses every request that names a hash with no blob
  (`probes-of-the-server-environment-and-the-session-fork.md:447-452`).
- Comparing only message counts fails because the layer splits one request message's blocks
  into separate messages:
  at the first request after the compaction the report's message counts differ
  (`the-mended-parser-compared-with-the-request-log.txt:62-63`).
- Reading the session file whole for a live conversation ran out of a 4 GB heap on a real folder
  (`probes-of-the-server-environment-and-the-session-fork.md:539-542`).

## Verified workarounds

The package's check command and library are the workaround:

- `compareSessionTranscriptAgainstRequestLog` replays `keep` and `tail`,
  selects only a request whose every hash has a blob,
  and returns `no-request-log` or `no-comparable-request` when no comparison can run
  (`package/claude-code-plugin/session-transcript/src/api-request-log-reading.ts:200-391`;
  `conversation-against-request-log.ts:137-171`).
- The comparison removes the `nonce` attribute from event tags on both sides
  and looks after the event opening tag when a whole line is not found
  (`package/claude-code-plugin/session-transcript/src/request-log-text-matching.ts:248-286`,
  `request-log-text-matching.ts:337-362`).
- A `Poll` result counts as held beside the result when every substantive line of its request text
  occurs in returned text or attached poll events
  (`request-log-tool-results-comparison.ts:258-287`;
  `request-log-text-matching.ts:364-401`).
- A request text may be assembled from returned texts of at least the minimum piece length,
  and a result text inside the returned payload is accepted
  (`request-log-text-matching.ts:8-15`,
  `request-log-text-matching.ts:175-222`;
  `request-log-tool-results-comparison.ts:270-287`).
- The report compares owner provenance:
  a `user` record with `origin.kind: human`,
  and a rendered `queued_command` attachment with `origin.kind: human`,
  are counted in the request context against messages the layer names the owner's
  (`package/claude-code-plugin/session-transcript/src/request-log-owner-comparison.ts:51-70`,
  `request-log-owner-comparison.ts:169-220`).

Tradeoffs:

- Only a request whose every hash has a blob can be compared;
  an incomplete request is not checked,
  and if none is complete the command exits 2.
- Nonce differences are ignored everywhere in event tags.
  That is intended for a delivery stamp,
  and a difference that lies only in a nonce value is not flagged.
- When a result text has a line of the substantive length,
  shorter lines are not checked;
  a difference in a short line is missed when longer lines match
  (`request-log-text-matching.ts:289-324`).
- A `Poll` result is checked by line membership anywhere in the returned texts,
  not by line order,
  and a result text inside the returned payload is accepted by substring containment
  (`request-log-tool-results-comparison.ts:270-287`,
  `request-log-text-matching.ts:337-401`).
- A system-role text assembled from returned pieces needs pieces of at least the minimum assembled length;
  a genuine assembled text with a shorter piece is not recognized
  (`request-log-text-matching.ts:8-15`,
  `request-log-text-matching.ts:175-222`).
- The check command reads the whole log in file order,
  unlike the conversation layer's read from the end;
  its cost is file-wide (`api-request-log-reading.ts:119-153`).

## What does not work

- Using the request log as the parser's source loses every request with a missing blob
  (`probes-of-the-server-environment-and-the-session-fork.md:447-452`).
- Comparing event opening tags literally fails on the restamped `nonce`
  (`probes-of-the-server-environment-and-the-session-fork.md:608-611`).
- Requiring the whole event line fails for a queued notice without the event frame
  (`request-log-text-matching.ts:43-49`).
- Comparing message counts alone fails because the layer's message granularity differs
  (`the-mended-parser-compared-with-the-request-log.txt:62-63`).
- Reading the session file whole for a live conversation ran out of a 4 GB heap
  (`probes-of-the-server-environment-and-the-session-fork.md:539-542`).
- Checking a request with a missing blob is refused as `no-comparable-request`;
  the log carries no message to compare for that request
  (`conversation-against-request-log.ts:161-171`).

## Upstream filing decision

Exempt:
`.out-of-scope/claude-code-upstream-bugs.md` says this project does not file or track Claude Code bugs upstream.
Walking the checks anyway:

1.  Upstream's fault:
    the missing blobs and the delivery-stamped nonce are Claude Code's internal logging choices,
    and the nonce exists to mark a delivery that no record keeps.
    This is not a defect in the product.
2.  Upstream could record a blob for every tail message or keep the delivery nonce,
    but the reader does not require it.
3.  No documentation covers this use case.
4.  Not checked,
    because the exemption applies.
5.  The exemption records that Claude Code issue reports go unanswered.
6.  No prototype is possible against the compiled binary without patching it.

Nothing to file.

## What the package leaves open

- Requests with any missing blob cannot be compared;
  the log cannot rebuild them.
- The nonce removal,
  the substantive-line length and the minimum assembled-piece length
  are matching rules taken from the recorded evidence;
  a different message shape could need another rule.
- The replay ignores the `thread` field and `previous_message_id`,
  and follows only `keep` and `tail`;
  the recorded session held `create`,
  `continue` and `none` thread shapes
  (`doc/handover/claude-code-mcp-advisor-grilling-evidence/the-first-request-after-a-compaction-mapped-to-the-session-records.txt:2`).
- The comparison reads the whole log in file order and holds the line records in memory;
  it is a check,
  not the live conversation reader.
- One session was compared,
  with one compaction
  (`probes-of-the-server-environment-and-the-session-fork.md:532-533`).
