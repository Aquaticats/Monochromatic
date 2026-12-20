# Probes of what a calling session gives a stdio MCP server

These records back the facts in [the interview record](../claude-code-mcp-advisor-grilling.md)
and the design sections it names in [the planning document](../../planning/claude-code-mcp-advisor.md).
The Pi session started for this task ran the probes and wrote this record;
no one has checked it yet,
so these records are unapproved and non-final.

Claude Code version:
`2.1.353` (`claude --version`).

Each probe registered a throwaway stdio MCP server with one tool,
`probe`,
whose source is `probes-of-the-calling-session-server-source.txt` beside this record.
The server sampled the calling session's file while the tool ran,
at 0,
50,
200,
1000 and 2500 ms,
and again after the answer at 500,
2000 and 6000 ms.
Each calling session started from a folder of its own under the run's scratch folder,
with the only `CLAUDE`-named variable of the starting shell,
`CLAUDE_CODE_DISABLE_INLINE_SHELL_RM_PROMPT`,
unset before the run.
Every run carried `--max-budget-usd 1`,
except the Fable caller under Question 7,
which carried `--max-budget-usd 3`.
`--tools` stayed unstated in every run.
Session ids,
tool-use ids,
tokens,
email addresses and socket paths are left out of this record.
Paths use `<session-id>`,
`<agent-id>` and `<result-id>` where a real id stood.
The Claude Code JSON results reported a total cost of 0.351705 USD across this record's runs.

## Question 1, a subagent that calls the tool, 2026-12-20T11:09:19-05:00

### Command

```bash
# doc/handover/claude-code-mcp-advisor-grilling-evidence/probes-of-the-calling-session.md
claude --print --model haiku --mcp-config probe-mcp.json --strict-mcp-config \
  --allowedTools mcp__probe__probe --max-budget-usd 1 --output-format json -- \
  "Start a subagent with the Agent tool, using model haiku and subagent_type general-purpose. \
Give the subagent exactly this task: \"Call mcp__probe__probe exactly once, \
then report its result text verbatim.\" Do not call mcp__probe__probe yourself. \
After the subagent returns, repeat its report verbatim."
```

### What the server recorded

```text
# doc/handover/claude-code-mcp-advisor-grilling-evidence/probes-of-the-calling-session.md
meta.keys = claudecode/toolUseId, progressToken; toolUseIdPrefix = toolu_
progressTokenPresent = true; progressTokenType = number
env.envSessionIdPresent = true; envIdNamesRootFileAtStart = true
project folder: <session-id>.jsonl, <session-id>/subagents/agent-<id>.jsonl,
  <session-id>/subagents/agent-<id>.meta.json
atMs=4:   subagents/agent-<id> holds=[];                      <session-id>.jsonl holds=[]
atMs=54:  subagents/agent-<id> holds=[];                      <session-id>.jsonl holds=[]
atMs=202: subagents/agent-<id> holds=[assistant:model,        <session-id>.jsonl holds=[]
  data-flow-records]
after atMs=3013: subagents/agent-<id> holds=[assistant:model,
  data-flow-records, user]
```

The parent session's file held a tool call for `Agent`;
the subagent's own file held its `mcp__probe__probe` call.
The server's `CLAUDE_CODE_SESSION_ID` matched the parent root file's basename,
not the subagent file's basename.
By 202 ms the subagent file's `assistant` record marked `madeBy` `model` held the call's `claudecode/toolUseId`;
the parent file held no record with that id at any sample.
The second run under Question 8 showed the same file layout and the same 202 ms sample.

This settles that a subagent call is traceable to its own file under `<session-id>/subagents/agent-<id>.jsonl`,
and that the server must search that folder by the call's `claudecode/toolUseId`,
because `CLAUDE_CODE_SESSION_ID` names the parent;
it leaves open how a deeper subagent or several subagents would be traced.

## Question 2, a calling session with no session persistence, 2026-12-20T11:09:50-05:00

### Command

```bash
# doc/handover/claude-code-mcp-advisor-grilling-evidence/probes-of-the-calling-session.md
claude --print --model haiku --mcp-config probe-mcp.json --strict-mcp-config \
  --allowedTools mcp__probe__probe --no-session-persistence \
  --max-budget-usd 1 --output-format json -- \
  'Call mcp__probe__probe exactly once, then repeat its result text verbatim.'
```

### What the server recorded

```text
# doc/handover/claude-code-mcp-advisor-grilling-evidence/probes-of-the-calling-session.md
meta.toolUseIdPrefix = toolu_; arguments = {"label":"q2-no-persistence"}
env.envSessionIdPresent = true; envIdNamesRootFileAtStart = false
during atMs=2..2507: projectDirExists=false; jsonlCount=0; files=[]
after atMs=3009:  projectDirExists=false; jsonlCount=0; files=[]
final result: is_error=false; result="probe recorded q2-no-persistence"
```

The server still received `CLAUDE_CODE_SESSION_ID` and the same `_meta` as a persisted call,
and the tool answered,
but the project folder for the working folder did not exist during or after the call.
So there was no session file for the server to read.

This settles that `--no-session-persistence` leaves no project folder or transcript to read,
while the environment still names a session id;
it leaves open which diagnostic or refusal the advisor should return.

## Question 3, a compacted session, 2026-12-20T11:11:52-05:00

### Command

The session ran from one folder in five turns,
then compacted,
then called the tool.
Each step carried `--max-budget-usd 1`.

```bash
# doc/handover/claude-code-mcp-advisor-grilling-evidence/probes-of-the-calling-session.md
claude --print --model haiku --session-id <session-id> --max-budget-usd 1 \
  --output-format json -- \
  'Remember this fact for later: the code word is ALPHA-11. Reply with one short sentence confirming it.'
# turns 2 to 5 used --resume <session-id> with BRAVO-22, CHARLIE-33, DELTA-44, ECHO-55
claude --print --model haiku --resume <session-id> --max-budget-usd 1 \
  --output-format json -- '/compact'
claude --print --model haiku --resume <session-id> --mcp-config probe-mcp.json \
  --strict-mcp-config --allowedTools mcp__probe__probe --max-budget-usd 1 \
  --output-format json -- \
  'Call mcp__probe__probe exactly once, then reply with the single word DONE.'
```

The `/compact` command worked headless:
its JSON result had `subtype` `success`,
`is_error` false,
`num_turns` 0 and empty `result`,
and it wrote a `system` boundary record with `subtype` `compact_boundary`.
No interactive fallback was needed.

### What the server recorded and what the file holds

```text
# doc/handover/claude-code-mcp-advisor-grilling-evidence/probes-of-the-calling-session.md
file row 89:  queue-operation operation=enqueue content="/compact"
file row 90:  queue-operation operation=dequeue
file row 94:  derived-from sessions=[{type:"claude_code_session", via:"compact"}]
file row 98:  system subtype="compact_boundary"; parentUuid=null;
  logicalParentUuid=file row 85;
  compactMetadata keys = trigger, preTokens, preCompactOrganizations,
   preCompactOrganizationsCoverStart, durationMs, preservedSegment, preservedMessages,
   postTokens, cumulativeDroppedTokens
file row 100: user parentUuid=file row 98; isCompactSummary=true;
  isVisibleInTranscriptOnly=true; message.content string;
  equal to api-request-blob file row 135 message.content
file rows 101..103: user; row 101 isMeta=true; rows 102 and 103 plain user
file rows 104..111: attachment with slug; deferred_tools_delta, agent_listing_delta,
  skill_listing, mcp_instructions_delta, auto_mode_rules, environment, model, auto_mode
file row 123: user final prompt
file rows 124..133: attachment with slug
file rows 149..150: assistant thinking and tool_use mcp__probe__probe
file row 151: user tool_result
file row 163: assistant text
last api-request file row 156: base=file row 140; keep=5; tail=3
```

The compaction is marked by the `queue-operation` pair for `/compact`,
a `derived-from` record whose `sessions[]` entries hold `type`,
`id` and `via: "compact"`,
and the `system` record with `subtype: "compact_boundary"` and its `compactMetadata`.
The `system` record's keys are `parentUuid`,
`logicalParentUuid`,
`isSidechain`,
`type`,
`subtype`,
`content`,
`isMeta`,
`timestamp`,
`uuid`,
`level`,
`compactMetadata`,
`userType`,
`entrypoint`,
`cwd`,
`sessionId`,
`version`,
`gitBranch`,
`slug` and `dataFlowOn`.
The summary is held by the `user` record marked `isCompactSummary: true` and `isVisibleInTranscriptOnly: true`,
whose keys are `parentUuid`,
`isSidechain`,
`promptId`,
`type`,
`message`,
`uuid`,
`timestamp`,
`promptSource`,
`sentAtMs`,
`rowSource`,
`turnOrigin`,
`turnPromptId`,
`turnPosition`,
`userType`,
`entrypoint`,
`cwd`,
`sessionId`,
`version`,
`gitBranch`,
`dataFlowOn`,
`isVisibleInTranscriptOnly`,
`isCompactSummary`,
`slug` and `isMeta`.
Its `message.content` is a string and equalled the next request's `api-request-blob` message content.
The records after the boundary that make up what the worker's context holds now are the summary `user` record,
the following meta and plain `user` records,
the `attachment` records,
the post-compaction user prompt and its attachments,
and the later assistant and tool-result records along their `parentUuid` chain.
The post-compaction first `api-request` (file row 140) has no `base` and `keep` 0,
so the request chain restarted from the summary.
The compaction records also carry `slug` on `user`,
`attachment` and `system` records,
and the `attachment` record keys add `slug` to the keys listed under Question 4.

This settles the record kinds,
keys and boundary that mark a compaction and the summary record,
plus the sequence that restarts from it;
it leaves open the serialized text and the parser fixture for that text,
and it did not test auto-compaction.

## Question 4, record kinds, a large result, instructions and parallel calls, 2026-12-20T11:07:21-05:00

### Command

The folder held `CLAUDE.md` with one line,
`Project rule: the probe mascot is a heron named QUILL-4.`

```bash
# doc/handover/claude-code-mcp-advisor-grilling-evidence/probes-of-the-calling-session.md
claude --print --model haiku --mcp-config probe-mcp.json --strict-mcp-config \
  --allowedTools mcp__probe__probe --max-budget-usd 1 --output-format json -- \
  "In one assistant message, call mcp__probe__probe twice in parallel: \
the first call with arguments {\"label\":\"small\"}, \
the second call with arguments {\"label\":\"large\",\"large\":true}. \
Make both tool calls before waiting for any result. \
After both results arrive, reply with the single word DONE."
```

### Record types, counts and keys

The finished session file held 55 records in these types,
with the union of top-level keys observed on each type:

- `session-owner` (3):
  `type`,
  `accountUuid`,
  `organizationUuid`,
  `via`,
  `sessionId`
- `api-request-route` (4):
  `type`,
  `provider`,
  `credential`,
  `sessionId`
- `queue-operation` (2):
  `type`,
  `operation`,
  `timestamp`,
  `sessionId`,
  `content`
- `attachment` (18):
  `parentUuid`,
  `isSidechain`,
  `attachment`,
  `type`,
  `uuid`,
  `timestamp`,
  `userType`,
  `entrypoint`,
  `cwd`,
  `sessionId`,
  `version`,
  `gitBranch`,
  `dataFlowOn`,
  `rendered`,
  `renderedRole`
- `user` (3):
  `parentUuid`,
  `isSidechain`,
  `promptId`,
  `type`,
  `message`,
  `uuid`,
  `timestamp`,
  `permissionMode`,
  `promptSource`,
  `sentAtMs`,
  `rowSource`,
  `turnOrigin`,
  `turnPromptId`,
  `turnPosition`,
  `userType`,
  `entrypoint`,
  `cwd`,
  `sessionId`,
  `version`,
  `gitBranch`,
  `dataFlowOn`,
  `toolUseResult`,
  `mcpCallNotReadOnly`,
  `sourceToolAssistantUUID`,
  `toolResultScreened`,
  `permissionDecision`,
  `toolResultRemedy`
- `data-flow-records` (4):
  `type`,
  `v`,
  `sessionId`,
  `records`
- `atis-latch` (3):
  `type`,
  `atis`,
  `sessionId`
- `api-request-shape` (1):
  `type`,
  `sessionId`,
  `shapeHash`,
  `timestamp`,
  `version`,
  `shape`
- `api-request-blob` (3):
  `type`,
  `sessionId`,
  `hash`,
  `message`
- `api-request` (2):
  `type`,
  `sessionId`,
  `id`,
  `timestamp`,
  `version`,
  `querySource`,
  `shapeHash`,
  `params`,
  `thread`,
  `echoWireToolInputs`,
  `keep`,
  `tail`,
  `cacheControl`,
  `requestDigest`,
  `base`
- `last-prompt` (3):
  `type`,
  `lastPrompt`,
  `leafUuid`,
  `sessionId`
- `call-started` (2):
  `type`,
  `sessionId`,
  `timestamp`,
  `toolUseId`,
  `name`,
  `input`,
  `promptUuid`,
  `lastRowUuid`
- `tools-used` (1):
  `type`,
  `tools`,
  `sessionId`
- `assistant` (5):
  `parentUuid`,
  `isSidechain`,
  `message`,
  `thinkingDurationMs`,
  `thinkingDisplay`,
  `apiBlockIndex`,
  `requestId`,
  `requestRef`,
  `requestedModel`,
  `promptCacheRequested`,
  `type`,
  `uuid`,
  `timestamp`,
  `advisorModel`,
  `effort`,
  `perTurnEffort`,
  `madeBy`,
  `userType`,
  `entrypoint`,
  `cwd`,
  `sessionId`,
  `version`,
  `gitBranch`,
  `dataFlowOn`,
  `toolInputStreamMs`,
  `wireToolInputs`,
  `attributionMcpServer`,
  `attributionMcpTool`
- `cost-state` (1):
  `type`,
  `sessionId`,
  `totalCostUSD`,
  `totalAPIDuration`,
  `totalAPIDurationWithoutRetries`,
  `totalToolDuration`,
  `totalLinesAdded`,
  `totalLinesRemoved`,
  `totalDuration`,
  `startTime`,
  `modelUsage`,
  `hasUnknownModelCost`

### What the server recorded

```text
# doc/handover/claude-code-mcp-advisor-grilling-evidence/probes-of-the-calling-session.md
QUILL-4 in file rows 16 and 23
row 16: attachment attachment.type="instructions"
  attachment.files[].content and rendered[].content hold the CLAUDE.md text
row 23: api-request-blob message.content[].text also holds the CLAUDE.md text
large marker in file rows: [] (the marker is absent from the session file)
project file: <session-id>/tool-results/mcp-probe-probe-<id>.txt size=158636
  marker present in that file; file row 39 user tool_result content is a 2350-char string
  reading "Error: result (158,636 characters across 2 lines) exceeds maximum allowed tokens."
  and "Output has been saved to .../<session-id>/tool-results/mcp-probe-probe-<id>.txt."
assistant file rows 33,34,35:
  row 33 thinking, parent=row21; row 34 tool_use small, parent=row33;
  row 35 tool_use large, parent=row34
user file rows 37,39: row 37 tool_result parent=row34; row 39 tool_result parent=row35
next assistant file row 50: parent=row42 (end of attachment chain after row39)
```

The project instructions are recorded in both an `attachment` record of type `instructions`
and an `api-request-blob` message,
so the session file holds them.
The large tool result is held by `<session-id>/tool-results/mcp-probe-probe-<id>.txt`,
not in the session file rows;
the `user` record's `tool_result` content is the error and advice string naming that file.
When two tool calls ran side by side,
Claude Code wrote two separate `assistant` records with one `tool_use` block each,
chained by `parentUuid`,
and each `user` `tool_result` record named the assistant record of its own call as `parentUuid`.
So the side-by-side calls are ordered as a chain instead of sharing one parent.

This settles the record kinds and keys of a direct headless call,
where `CLAUDE.md` and a large tool result land,
and how `parentUuid` links two parallel calls;
it leaves open the exact size threshold for `tool-results`
and whether other call shapes add other record types.

## Question 5, rebuilding the last request from `api-request` and `api-request-blob`, 2026-12-20T11:07:21-05:00

### Command

The session was the Question 4 session,
started by the Question 4 command;
the rebuild read that session's `api-request` and `api-request-blob` records directly.

### What the server recorded

```text
# doc/handover/claude-code-mcp-advisor-grilling-evidence/probes-of-the-calling-session.md
api-request file row 25: base absent; keep 0; tail [blob1, blob2]
  blob1 message keys role, content; role user; 4 text blocks including QUILL-4
  blob2 message keys role, content, output_config; role system; text and tool_addition
api-request file row 44: base=file row 25; keep 2; tail [MISSING, MISSING, blob3]
  blob3 message keys role, content; role system; one 98-char text block
missing tail hashes: two; each occurs once in the session file, in the tail array only
api-request-shape file row 22: shape keys system (3 entries), tools (13 entries)
attempt from base keep 2 plus tail: 5 message slots; 2 null; roles user, system, null, null, system
```

The `api-request` record carries `id`,
optional `base`,
`keep`,
`tail`,
`params`,
`thread`,
`shapeHash`,
`requestDigest` and `cacheControl`;
`api-request-blob` carries `hash` and `message`.
The base request's two tail hashes both have blobs.
The last request's tail has three hashes,
and only the system message's hash has a blob;
two hashes have no `api-request-blob` record anywhere in the file.
The same two missing tail blobs appeared in the second Question 4 run,
and in the compacted session's last request.

This settles that the last request's messages cannot be rebuilt from these records alone:
two added message blobs are missing,
and only the base's kept messages and one added system message resolve;
it leaves open whether those blobs are omitted on purpose or written elsewhere,
and whether the missing messages could be rebuilt from the conversation records instead.

## Question 6, the permission rule, 2026-12-20T11:14:18-05:00

### Commands

```bash
# doc/handover/claude-code-mcp-advisor-grilling-evidence/probes-of-the-calling-session.md
# the --settings file held:
# {"permissions":{"allow":["mcp__probe__*"]}}
claude --print --model haiku --mcp-config probe-mcp.json --strict-mcp-config \
  --settings ./permissions-settings.json --max-budget-usd 1 --output-format json -- \
  'Call mcp__probe__probe exactly once, then repeat its result text verbatim.'
# refused run, with --setting-sources project and a settings file holding {}
claude --print --model haiku --mcp-config probe-mcp.json --strict-mcp-config \
  --setting-sources project --settings ./empty-settings.json \
  --max-budget-usd 1 --output-format json -- \
  'Call mcp__probe__probe exactly once, then repeat its result text verbatim.'
```

### What the server recorded

```text
# doc/handover/claude-code-mcp-advisor-grilling-evidence/probes-of-the-calling-session.md
allowed with --settings rule mcp__probe__*:
  result="The probe returned: probe recorded q6-allowed"; permission_denials=[]
  server record call-1.json present
clean --setting-sources project --settings {}:
  result="The `mcp__probe__probe` call failed. ... permission ... hasn't been granted ..."
  permission_denials[0].tool_name="mcp__probe__probe"; server record absent
clean --setting-sources project with no --settings: refused the same way
default setting sources, no --allowedTools and no --settings:
  result="The probe returned: probe recorded q6-refused"; server record call-1.json present
```

Without `--allowedTools`,
a headless session called `mcp__probe__probe` when `--settings` held this JSON:
`{"permissions":{"allow":["mcp__probe__*"]}}`.
The exact rule text that worked was `mcp__probe__*` in `permissions.allow`.
With `--setting-sources project`,
a run with a settings file holding `{}` was refused,
with `permission_denials` naming `mcp__probe__probe` and no server record.
With the default setting sources,
a run with neither `--allowedTools` nor `--settings` also called the tool,
so the owner's user settings or the headless default already allow it there;
we did not read the owner's settings.

This settles the settings rule syntax and that the rule is sufficient,
and that the rule is needed once user settings are excluded;
it leaves open what in the default user settings or headless defaults allowed the unrestricted run.

## Question 7, a Fable caller, 2026-12-20T11:10:44-05:00

### Command

```bash
# doc/handover/claude-code-mcp-advisor-grilling-evidence/probes-of-the-calling-session.md
claude --print --model fable --mcp-config probe-mcp.json --strict-mcp-config \
  --allowedTools mcp__probe__probe --max-budget-usd 3 --output-format json -- \
  'Call mcp__probe__probe exactly once, then repeat its result text verbatim.'
```

### What the server recorded

```text
# doc/handover/claude-code-mcp-advisor-grilling-evidence/probes-of-the-calling-session.md
fable result: modelUsage keys=["claude-fable-5-2"]; total_cost_usd=0.3028134;
  result="probe recorded"; is_error=false; num_turns=2
initialize: protocolVersion, clientInfo, capabilitiesKeys equal to the haiku run
env: variable names equal; differing keys only CLAUDE_PROJECT_DIR,
  CLAUDE_CODE_CHILD_NOTES_DIR, PROBE_KEEP_DIR
call meta equal: keys claudecode/toolUseId, progressToken; prefix toolu_; progressToken number
arguments: fable {}; haiku run {"label":"q6-allowed"}
```

Nothing model-specific in what the server was given differed from a Haiku caller:
the initialize parameters,
the environment variable names and non-path values,
and the `_meta` keys and types were identical.
The only differences were the per-run folder paths in the environment
and the optional `arguments` object the model chose to send.

This settles that a Fable caller gives the server the same structural inputs as a Haiku caller;
it leaves open reviewer behavior and any prompt or session-file differences outside the server's view.

## Question 8, second runs of Questions 1 and 4, 2026-12-20T11:12:47-05:00

### Commands

The commands repeated the Question 1 and Question 4 commands from fresh folders under the same scratch folder.

### What differed

```text
# doc/handover/claude-code-mcp-advisor-grilling-evidence/probes-of-the-calling-session.md
Q1 second run: same meta, env and file shape; assistant record held the call id at 202 ms;
  arguments label "single-call" instead of "q1-subagent direct probe";
  final answer wording and row counts differed
Q4 second run: same 15 record types and keys; same row count 55;
  attachment 19 instead of 18 (one extra total_tokens_reminder attachment);
  assistant 4 instead of 5 (no thinking assistant record before the first tool call);
  tool-results name <id> differed; same parentUuid chain shape;
  final answer DONE in both runs
```

For Question 1,
the structural answer and timing were unchanged;
only the model's chosen label,
final answer text,
row counts and cost differed.
For Question 4,
the record type set,
key sets and parent chain shape were unchanged;
the second run lacked the separate thinking assistant record before the first tool call
and carried one extra `total_tokens_reminder` attachment,
while the random tool-results file name differed.

This settles that the two reruns reproduced the structural answers and exposed run-to-run
differences in model-chosen content and optional records;
it leaves open the spread of the other probes,
which ran once.

## Planning statements these runs confirm, contradict or leave open

Statements from "Finding the calling conversation" in the planning document:

- Confirmed:
  the server's environment holds `CLAUDE_CODE_SESSION_ID` and `_meta` holds
  `claudecode/toolUseId` plus a `progressToken`;
  the assistant record holding a direct call's id was absent at early samples and present later.
- Confirmed for direct calls:
  the session file is found by `CLAUDE_CODE_SESSION_ID`,
  and the `call-started` record named the tool call with a `toolu_` id matching the request.
- Confirmed with a qualification:
  the `call-started` record also existed for our direct headless `mcp__probe__probe` calls,
  not only for scripts;
  the "exists for each script" wording is narrower than what the file held.
- Confirmed that a parser must wait for the `assistant` record holding the call:
  in Question 4's first call no record except `call-started` held the id at 201 ms,
  while by 1005 ms the assistant records held it.
- Left open:
  stale session ids after `/clear` or resume inside one process,
  Code Mode script calls,
  and concurrency with several scripts.

Statements from "What a subagent caller gets" in the planning document:

- Confirmed:
  a subagent's records sit in its own file under `<session-id>/subagents/agent-<id>.jsonl`,
  and the call's id was in that file's `assistant` record by 202 ms.
- Contradicted with a qualification:
  `CLAUDE_CODE_SESSION_ID` named the parent root file,
  not the subagent file,
  so finding the subagent's file cannot be done by the environment id alone;
  the proposed `claudecode/toolUseId` search under the `subagents` folder is needed.
- Left open:
  nested subagents and whether a subagent's own conversation file
  always contains the whole conversation the owner chose to review.

Statements from "The session file parser and the cost-dismissal reader" in the planning document:

- Confirmed:
  `api-request` carries `base`,
  `keep` and `tail` hashes,
  and `api-request-blob` carries `hash` and `message`;
  `subagents` and `tool-results` folders sit under the session's `<session-id>` directory.
- Confirmed:
  project instructions are recorded in an `attachment` of type `instructions`
  and also inside an `api-request-blob` system prompt message.
- Corrected:
  `api-request-blob` records do not cover every hash in a request's `tail`;
  two tail hashes of the last request had no blob record in this session.
- Left open:
  whether the last request can be rebuilt from conversation records instead,
  and the full schema of every record kind.
- Confirmed that a direct call's large tool result lands in `tool-results`,
  with the session row holding an error and advice string naming the file.
- Confirmed that side-by-side tool calls are ordered by `parentUuid` as separate
  `assistant` records chained one after another,
  with each `user` tool result parented to its own call;
  our runs did not show two user or assistant records sharing one parent.
- Left open:
  the mid-turn owner message shape and the script tool call shape in Code Mode.

Statements from "Unknowns and their probes" in the planning document:

- Confirmed:
  the probe for a compacted session found the boundary,
  summary and following records;
  the parser fixture and serialized text from it were not built here.
- Confirmed:
  the permission rule probe found the exact settings rule `mcp__probe__*`,
  and refusal once user settings are excluded.
- Confirmed:
  the no-session-persistence probe found no file and a still-present session id.
- Confirmed:
  the Fable caller probe found no model-specific difference in what the server receives.
- Confirmed:
  the subagent probe found the subagent file layout and traceability by tool id.
- Confirmed:
  the `api-request` and `api-request-blob` rebuild was tried and failed for missing blobs.
- Left open:
  more than one run of every other probe;
  only Questions 1 and 4 were repeated,
  and the compacted-session parser fixture,
  reviewer-side checks,
  stale session id,
  and near-limit session probes were not run here.
