# Probes of what Claude Code gives a stdio MCP server and of forking the calling session

These records back the facts in [the interview record](../claude-code-mcp-advisor-grilling.md).
Each probe registered a throwaway stdio MCP server with one tool,
started a headless Claude Code session in an empty scratch folder,
and had that session call the tool.
Inside the tool call the server recorded what it was given,
then started `claude -p` itself against the session that was calling it.
The server sources are `probe-one-server-source.txt` and `probe-two-server-source.txt` in this folder.
Session ids,
tool-use ids,
socket paths and tokens are left out of this record.

Who ran them:
the Claude Code session that held the interview (Fable 5.2).
Who checked them:
no one yet.

## Probe one, a Haiku session forked with Haiku, 2026-12-20T08:52:40-05:00

Claude Code version:
`2.1.353` (`claude --version`).

The outer command,
run with every `CLAUDE` variable of the starting shell unset first:

```bash
# doc/handover/claude-code-mcp-advisor-grilling-evidence/probes-of-the-server-environment-and-the-session-fork.md
claude --print --model haiku --mcp-config probe-mcp.json --strict-mcp-config \
  --allowedTools mcp__probe__probe --output-format json --max-budget-usd 1 \
  'The secret word is PLOVER-7. Call the probe tool exactly once, then repeat its result text verbatim.'
```

The command the server ran inside the tool call:

```bash
# doc/handover/claude-code-mcp-advisor-grilling-evidence/probes-of-the-server-environment-and-the-session-fork.md
claude --print --resume "${CLAUDE_CODE_SESSION_ID}" --fork-session --no-session-persistence \
  --safe-mode --strict-mcp-config --tools '' --model haiku --output-format json \
  'Advisor probe. Use no tools. In plain text: (1) quote the first user message verbatim; ...'
```

What it showed:

- The server's environment held `CLAUDE_CODE_SESSION_ID`,
  and its value equalled the `session_id` the outer run printed.
  It also held `CLAUDE_PROJECT_DIR` and `CLAUDECODE`.
- The `tools/call` request carried `_meta` with `claudecode/toolUseId` and `progressToken`.
- The `initialize` request named the client `claude-code` with protocol version `2025-11-25`.
- The session file existed under the user's Claude Code projects folder,
  named after the session id.
- When the call started,
  the last record in that file was a `call-started` record naming this tool call.
  The `assistant` record holding the tool call sat later in the finished file.
- The fork exited with status zero after 3.6 s,
  quoted the first user message word for word,
  named the probe call as the last tool call,
  and described it as interrupted with no result.
- After the run the projects folder held only the calling session's file,
  so `--no-session-persistence` kept the fork off disk.
- The fork read 1,559 cached input tokens and wrote 7,390,
  so it did not reuse the calling session's prompt cache.
- The outer model reached the tool through `ToolSearch` first.

## Probe two, a Sonnet session forked with Opus, 2026-12-20T08:59:03-05:00

The scratch folder held a `CLAUDE.md` with one line,
`Project rule: the mascot is a heron named QUILL-9.`
The outer command was probe one's with `--model sonnet` and this prompt:

```text
# doc/handover/claude-code-mcp-advisor-grilling-evidence/probes-of-the-server-environment-and-the-session-fork.md
First, in your reply text, write one sentence containing the code word ZEBRA-3.
Then, in that same reply, call the probe tool exactly once.
After its result arrives, repeat the result text verbatim and stop.
```

Inside the tool call the server first read the session file at intervals,
looking for the `assistant` record that holds this tool call,
then ran two forks with `--model opus` one after the other:
one with `--safe-mode`,
one with `--settings '{"disableAllHooks":true}' --disable-slash-commands` in its place.

What it showed:

- One millisecond after the call started,
  the session file had no `assistant` record for the call.
  Fifty-one milliseconds after,
  it had one.
- Both forks exited with status zero and answered as `claude-opus-5-5`,
  the safe-mode one after 8.4 s and the other after 7.3 s.
- Both quoted the sentence the Sonnet session wrote before its tool calls.
- Both quoted the `CLAUDE.md` rule.
  The safe-mode fork added that a newer system message said the file was no longer present.
- Both described the probe call as interrupted with no result.

## The interactive session, 2026-12-20T08:57:09-05:00

The interview ran in an interactive Claude Code session,
with stdio MCP servers registered at user scope.
For each child of that session's process,
`/proc/<pid>/environ` held `CLAUDE_CODE_SESSION_ID` equal to the session's own id.

## What these probes did not cover

- A long session,
  or one that Claude Code has compacted.
- A calling session on Fable,
  and a Fable reviewer.
- Whether the id in the server's environment still names the conversation after `/clear`,
  or after a resume inside one process.
- A subagent that calls the tool.
- A calling session started with `--no-session-persistence`.
- More than one run of each probe.
