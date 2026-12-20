# Claude Code 2.1.353 keeps an MCP server's session id on the cleared conversation after /clear

Unapproved and non-final.
Written 2026-12-20T16:48:32-05:00 by the documentation run
`troubleshooting-claude-print-refusals-and-session-id-after-clear`.
No one has checked this document yet,
and it cites no owner acceptance.
Open:
a resume inside one process was not probed,
a subagent caller was not probed for this,
a calling session started with `--no-session-persistence` was not probed,
and Claude Code's own source was not read.

## Symptom

A stdio MCP server started by an interactive Claude Code session receives `CLAUDE_CODE_SESSION_ID` in its environment.
After `/clear`,
the server process keeps running,
and the next call reaches that same process with the same environment value.
The value still names the conversation that was cleared,
while the new conversation is written to a different session file.

[The fork probe record][fork record],
Probe seven,
measured this with a probe server that recorded each call:
both calls reached one server process,
the environment's id stayed the value it was started with,
and the second call's id was in another session file.
The file the environment names did not change after `/clear`.

Probe seven also found the ids in the new file:

```text
// doc/handover/claude-code-mcp-advisor-grilling-evidence/probes-of-the-server-environment-and-the-session-fork.md, Probe seven
The file written after `/clear` names the old one.
It holds a `derived-from` record whose `sessions` list holds the old id,
and its `assistant`,
`user` and `attachment` records carry two ids:
`sessionId` is the new file's own name,
and `session_id` is the old id,
the one the server's environment holds.
The old file names the new one nowhere.
```

## Root cause

Claude Code's own source was not read for this document,
so each root-cause step names the probe record or recorded server output that shows it.

### `/clear` does not restart the MCP server process

Probe seven's server recorded `callIndexInThisServerProcess` 1 and then 2,
with `serverAgeMs` rising from 9641 to 41352,
so both calls reached one process
(`doc/handover/claude-code-mcp-advisor-grilling-evidence/probe-seven-what-the-server-recorded.txt`).
Probe eight's server recorded calls 1,
2 and 3 in one process,
with `serverAgeMs` 7614,
38815 and 74584
(`doc/handover/claude-code-mcp-advisor-grilling-evidence/probe-eight-what-the-server-recorded.txt`).
A process environment is set when the process starts,
so the server kept the `CLAUDE_CODE_SESSION_ID` of its first conversation across every `/clear`.

The probe record states the consequence:
the id in the environment says which process the caller is,
not which conversation
([the fork probe record][fork record],
Probe seven).

### Each conversation has its own file, and records carry the environment id as `session_id`

After `/clear`,
each call landed in a file of its own.
The environment-named file stopped changing:
Probe seven's second-call sample shows the environment-named file without the call's id,
18 seconds after its last change,
while the new file changed in the moment of the call and holds the call's id
(`probe-seven-what-the-server-recorded.txt`).
Probe eight's third call shows the same split,
with the environment-named file 61 seconds unchanged and the newest file holding the call
(`probe-eight-what-the-server-recorded.txt`).

In the new file,
`sessionId` is the new file's own name,
and `session_id` is the old id the server's environment holds
([the fork probe record][fork record],
Probe seven).
Probe eight measured that in all three files the `assistant`,
`user` and `attachment` records carry the environment's id as `session_id` and no other value,
while a `derived-from` record names only the conversation just cleared
([the fork probe record][fork record],
Probe eight).

### Why a file found by name or by `derived-from` is not the current file

After `/clear`,
the file named by `<environment id>.jsonl` is the cleared conversation's file,
and it does not change again for that process.
The `derived-from` record points one step back from each new file:
after one `/clear` it names the environment's id,
and after a second `/clear` it names only the conversation just cleared,
which is not the environment's id
([the fork probe record][fork record],
Probe eight).
Because the old file names the new one nowhere,
no pointer runs forward from the cleared file.
Only the `session_id` field on the records of every file ties all conversations of the process to the environment id.
The finder therefore has to consider every session file whose records carry that id,
and pick the file written last.

## Verification

Version under test:
Claude Code 2.1.353 (`claude --version`),
on 2026-12-20.
Probes seven and eight ran an interactive Haiku session in the repository's folder,
driven through a pseudo-terminal by a script as its own user unit
([the fork probe record][fork record],
Probe seven and Probe eight).
These observations are the recorded probe results;
this document did not re-run them.

### Harness

The harness is the throwaway stdio MCP server in
`doc/handover/claude-code-mcp-advisor-grilling-evidence/probe-seven-server-source.txt`
and `probe-eight-server-source.txt`,
registered as `probe` with one tool named `probe`.
On each tool call it sends a short reply,
then samples the recent session files of the project folder and writes what it read under `PROBE_KEEP_DIR`.
Probe seven's session sends one prompt that asks for one `mcp__probe__probe` call,
then `/clear`,
then the same prompt again;
probe eight does that with two `/clear`s.

```sh
# doc/troubleshooting/claude-code-mcp-session-id-stays-on-the-cleared-conversation-after-clear.md
# Save the probe source beside the MCP config as probe-seven-server.ts; Claude Code starts it over stdio.
PROBE_KEEP_DIR="$SCRATCH/recordings" node probe-seven-server.ts
```

The server sources print the environment id presence and the file facts without printing the id itself.

### Patterns that work cleanly

- A call in a process's first conversation:
  the file named `<environment id>.jsonl` exists,
  holds the call's id,
  and its records carry the environment id as `session_id`
  (`probe-eight-what-the-server-recorded.txt`,
  call 1;
  `probe-seven-what-the-server-recorded.txt`,
  call 1),
  and probe eight's call 1 sample records no `derived-from` record.
- After `/clear`,
  a newly written session file's records carry the environment's id as `session_id`
  and its `sessionId` equals its own file name
  ([the fork probe record][fork record],
  Probe seven;
  `probe-seven-what-the-server-recorded.txt`,
  "How the two session files of that run name each other").
- The project's session folder name is the project folder with every character
  that is not a letter or digit replaced by a hyphen,
  as the probe server's source uses and the finder implements
  (`probe-seven-server-source.txt`;
  `package/advisor/claude-code-mcp/src/session-file-discovery.ts:5-8`).

### Patterns that fail: assuming the environment-named file is current

- After one `/clear`,
  the environment-named file holds no id of the second call and had not changed,
  while the new file holds the call and a `/clear` command record
  (`probe-seven-what-the-server-recorded.txt`,
  call 2).
- After a second `/clear`,
  the environment-named file still holds no id of the third call,
  and the newest file holds it
  (`probe-eight-what-the-server-recorded.txt`,
  call 3).

### Patterns that fail: assuming `derived-from` names the environment id

- After one `/clear`,
  the new file's `derived-from` record lists one session and it names the environment's id
  (`probe-seven-what-the-server-recorded.txt`,
  "How the two session files of that run name each other";
  `probe-eight-what-the-server-recorded.txt`,
  call 2).
- After a second `/clear`,
  the newest file's `derived-from` record lists one session and does not name the environment's id,
  while its records still carry that id as `session_id`
  (`probe-eight-what-the-server-recorded.txt`,
  call 3).

### Patterns that fail: assuming `/clear` restarts the server

- Probe seven's both calls and probe eight's three calls reached one server process,
  with rising `serverAgeMs`
  (`probe-seven-what-the-server-recorded.txt`;
  `probe-eight-what-the-server-recorded.txt`).

### Patterns that fail: reading session files whole

The finder of the calling conversation first read session files whole and ran out of memory
on a 4 GB heap after 24 seconds,
finding nothing
([the fork probe record][fork record],
"The sizes of real session files,
and what reading them whole costs").
That project's session folder held 170 files and 17,927,777,321 bytes together,
with the largest file 6,748,290,863 bytes.
A program that only split the largest file into lines took 9.9 s.

## Verified workarounds

### Find every file whose records carry the environment id, newest last

`package/advisor/claude-code-mcp/src/session-file-discovery.ts` makes candidates of the file the environment's id names
and every `.jsonl` file whose records carry that id as `session_id`,
then sorts them newest modification time first:

```ts
// package/advisor/claude-code-mcp/src/session-file-discovery.ts:7-8
 Candidates are the file the environment's id names and every file whose records
 carry that id as `session_id`, newest modification time first.
```

For each listed file,
the environment-named file is a candidate by its name,
and every other file is checked through the record reader:

```ts
// package/advisor/claude-code-mcp/src/session-file-discovery.ts:557-589
    const namedByEnvironment = basename(rootPath,) === environmentFileName;
    if (namedByEnvironment) {
      candidates.push({
        rootPath,
        foundIn: 'environment-named-file',
        mtimeMs: metadata.mtimeMs,
      },);
      continue;
    }
    /**
     Bounded tail read of this file used to check its `session_id` fields;
     a stale file returns without being opened.
     */
    /* oxlint-disable-next-line eslint/no-await-in-loop -- one tail read per recent file, sequential so the cache fills in file order. */
    const membership = await reader.sessionIdMembership({
      transcriptPath: rootPath,
      metadata,
    },);
    if ((membership.kind === 'present') && membership.reachedSearchLimit) {
      return {
        kind: 'session-file-search-bound-reached',
        sessionFolder,
        transcriptPath: rootPath,
        searchedBytes: membership.searchedBytes,
      };
    }
    if ((membership.kind === 'present') && membership.names) {
      candidates.push({
        rootPath,
        foundIn: 'environment-naming-file',
        mtimeMs: metadata.mtimeMs,
      },);
    }
```

`newestCandidateFirst` puts the newest modification time first
(`session-file-discovery.ts:462-480`,
`:597-600`).
Record membership reads the top-level `session_id` field only
(`package/advisor/claude-code-mcp/src/session-file-records.ts:147-155`),
so the `derived-from` record is not consulted for membership.

The record reader opens only recent files and reads each from its end,
growing the window until a `session_id` decides membership or the search limit is reached
(`package/advisor/claude-code-mcp/src/session-file-tail-reading.ts:93-97`,
`:112-171`;
bounds in `package/advisor/claude-code-mcp/src/session-file-tail-bounds.ts:14-48`).
When a recent file reaches the tail search limit without a deciding `session_id`,
the finder returns a refusal naming the file and the searched bytes rather than reading the whole file
(`package/advisor/claude-code-mcp/src/find-calling-conversation.ts:349-357`).

Tradeoffs:
The finder relies on Claude Code continuing to stamp `session_id` on records;
a file tied to the process only by `derived-from` would be missed.
Files not modified within the recent-file window are skipped as stale,
unless the environment's id names them by file name.
A recent file whose last bytes hold no `session_id` and whose size exceeds the tail search bound
ends the call with a refusal.
The finder lists the project's session folder and reads the tails of its recent files,
which costs bounded reads rather than reading every file whole.

## What does not work

- **Finding the current conversation as `<environment id>.jsonl`.**
  After `/clear` that file is the cleared conversation,
  it does not change,
  and it does not hold the new call's id
  (`probe-seven-what-the-server-recorded.txt`,
  call 2;
  `probe-eight-what-the-server-recorded.txt`,
  call 3).
- **Following `derived-from` to match the environment id.**
  After the second `/clear`,
  the newest file's `derived-from` record names only the conversation just cleared and not the environment's id,
  while its records still carry the environment's id as `session_id`
  (`probe-eight-what-the-server-recorded.txt`,
  call 3).
- **Waiting for the server to restart after `/clear`.**
  One server process served every call of probes seven and eight,
  with a rising server age
  ([the fork probe record][fork record],
  Probe seven and Probe eight).
- **Comparing the environment id with `sessionId`.**
  In the new file `sessionId` is the new file's own name,
  while the environment id is `session_id`
  ([the fork probe record][fork record],
  Probe seven).
- **Reading every session file of the project folder whole.**
  That exhausted a 4 GB heap after 24 seconds on the measured folder,
  which held 170 files totaling 17,927,777,321 bytes
  ([the fork probe record][fork record],
  "The sizes of real session files,
  and what reading them whole costs").
- **Reading every recently changed session file of every project.**
  Probe seven's first run recorded nothing because the server read those files and stopped on a large one
  ([the fork probe record][fork record],
  Probe seven).

## Upstream filing decision

`.out-of-scope/claude-code-upstream-bugs.md` covers this tool.
It says "This project does not file or track Claude Code bugs as GitHub issues",
and its prescribed handling is to document the defect in `doc/troubleshooting/<topic>.md`
and skip a GitHub tracking issue.
So the six-constraint check is not run,
and no draft issue is kept.
This document records the session-file shapes after `/clear`,
the finder's handling,
and the probes left open.

[fork record]: ../handover/claude-code-mcp-advisor-grilling-evidence/probes-of-the-server-environment-and-the-session-fork.md
