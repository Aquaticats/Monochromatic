# Claude Code MCP advisor grilling

Purpose:
record the design interview for an MCP server that gives Claude Code an `advisor` tool,
with the facts measured for it and the decisions settled so far.
Status:
interview open.
The dependency round was put to the owner on 2026-12-20 and waits for answers.
Nothing is authorized to be built.

## Request

The owner's words on 2026-12-20:

> Make mcp advisor tool that works in Claude Code with claude -p

The owner's clarification the same day,
after the session first read `claude -p` as the session that hosts the server:

> No, I'm not saying the mcp server is under claude -p.
> I'm saying the mcp server probably should invoke claude -p in of itself.

## Settled decisions

- Reviewer runtime:
  the server's `advisor` tool starts `claude -p` itself and returns what that run answers.
  Source:
  the owner's clarification quoted under Request.
  The owner said "probably",
  so the dependency round asks whether the choice stands.

## Adopted without asking

Each entry follows a precedent in this repository,
and the dependency round invites a veto on the list.

- The server is built on `@monochromatic-dev/mcp-stdio`,
  as `package/mcp/mvm` and `package/search-fetch/mcp` are.
- The tool's input schema is written in `valibot`,
  which `@monochromatic-dev/mcp-stdio` turns into JSON Schema.
- Logging,
  caught values and thrown errors use `@monochromatic-dev/logger-core`,
  `@monochromatic-dev/caught-value-core` and `@monochromatic-dev/or-throw-core`.
- The reviewer is started with `node:child_process`,
  as `package/search-fetch/core/src/gh-process.ts` starts `gh`.
- The build and the tests follow `package/search-fetch/mcp`:
  `@monochromatic-dev/config-rolldown`,
  `@monochromatic-dev/config-typescript`,
  `@monochromatic-dev/test-harness-core`,
  and a Pants `BUILD` file with the same targets.
- The reviewer runs under the login the calling session uses.
  `claude --help` says `--bare` never reads OAuth,
  so a subscription login rules `--bare` out.
- The reviewer run cannot reach this server,
  which is the recursion guard that rule `SPG` in `AGENTS.md` requires.
  It starts with `--strict-mcp-config` and no built-in tools,
  and the server refuses a call made under a marker variable it sets for its reviewer.
- Not used:
  `@earendil-works/pi-ai` at run time,
  `@monochromatic-dev/agent-harness-shared-session-discovery`,
  and any Claude Code hook.
  Claude Code hands the server the session id itself.

## Facts the recommendations rest on

### The built-in advisor ends

- Claude Code's [advisor page][built-in-advisor-ends] says the built-in advisor is deprecated,
  and that it turns off on 2027-01-05 UTC for Claude subscriptions and Console accounts.
  The same notice says `CLAUDE_CODE_ENABLE_DEPRECATED_ADVISOR=1` keeps it on afterwards.
- The owner's user settings name `fable` as `advisorModel`
  (`jq .advisorModel` on the user settings file,
  read 2026-12-20).

### What this repository already has

- `package/agent-harness-shared/advisor` is the Advisor core the Pi and DSH advisors share.
  Its `README.md` names its ports:
  model resolution,
  transcript,
  theme.
  Its pipeline is typed on `@earendil-works/pi-ai` and picks a reviewer from a registry of provider models.
- `package/pi-plugin/advisor` and `package/dsh-plugin/advisor` are its adapters.
  Both read `pi-advisor.json` under the Pi settings folders.
- `package/mcp/mvm` and `package/search-fetch/mcp` are stdio MCP servers on `package/mcp/stdio`.
  Both are registered at user scope as `node` running the built `dist/final/node/index.mjs`.
- The `README.md` of each Pi-related package carries a rule to minimize Pi dependencies.

### What Claude Code gives the server

Measured on Claude Code `2.1.353`;
commands and results are in
[the probe record](claude-code-mcp-advisor-grilling-evidence/probes-of-the-server-environment-and-the-session-fork.md).

- A stdio MCP server's environment holds `CLAUDE_CODE_SESSION_ID`,
  the id of the session that started it,
  in a headless session and in an interactive one.
- Each `tools/call` request names its tool call in `_meta` under `claudecode/toolUseId`,
  and carries a `progressToken`.
- The session file is on disk while the tool runs.
  The `assistant` record that holds the tool call was missing one millisecond into the call,
  and present fifty-one milliseconds in.
- `claude -p --resume <session id> --fork-session --no-session-persistence`,
  started from inside the tool call,
  answered from the live session's conversation and left no session file behind.
- A Sonnet session forked with `--model opus` was answered by Opus,
  in 7 to 9 s for a conversation of a few turns.
- The fork saw the session's `CLAUDE.md` text with `--safe-mode` and without it.
- The fork describes the advisor call itself as an interrupted tool call with no result,
  so the reviewer's prompt has to say what that call is.
- The fork reused none of the calling session's prompt cache,
  so every call pays for the whole conversation at the reviewer model's price.
  The built-in advisor's page says the same of its own calls.
- The calling model reached the tool through `ToolSearch`.
  Claude Code's MCP page names an `alwaysLoad` field for a server entry;
  the passage that defines it has not been read yet.
- Claude Code's [MCP page][mcp-idle-limit] gives a stdio call with no progress thirty minutes,
  and a per-server `timeout` field caps a whole call.

### What is not known

The probe record lists what the probes did not cover.
The cases that bear on design are a compacted session,
a Fable caller with a Fable reviewer,
a session id made stale by `/clear` or a resume,
and a subagent caller.

## Who did what

The reading and the probes were done by the Claude Code session that held the interview (Fable 5.2),
on 2026-12-20.
No one has checked them.
A reviewer from another model vendor reads the design before the owner is asked to confirm shared understanding.
The owner has accepted or rejected nothing beyond the words quoted under Request.

## Questions asked and waiting

Dependency round,
asked 2026-12-20:

- Q1,
  how the reviewer gets the conversation:
  fork the live session with `--resume` and `--fork-session` (recommended),
  fork and also serialize for subagent callers,
  or serialize the session file into a fresh run.
- Q2,
  whether the server builds on `package/agent-harness-shared/advisor`:
  a thin package without it (recommended),
  import only its prompt text,
  or go through its ports.
- Q3,
  whether the list under "Adopted without asking" stands.

## Questions held for later rounds

These wait until the dependencies are chosen:

- what the tool is for once the built-in advisor ends,
  and whether the two run side by side until then;
- the reviewer's model,
  effort,
  and what happens when that model refuses or fails;
- whether the reviewer gets read-only tools or none;
- which isolation flags the reviewer starts with;
- what a subagent caller gets;
- the tool's parameters and the guidance that tells the calling model when to call it;
- the deadline for one call;
- the package's path and name,
  how it is registered,
  and which permission rule lets headless sessions call it;
- where its settings live;
- how the finished server is verified.

## Next step

Take the owner's answers to the dependency round,
record them under Settled decisions,
then ask the next round.

[built-in-advisor-ends]: https://code.claude.com/docs/en/advisor#:~:text=turns%20off%20on%20these%20dates
[mcp-idle-limit]: https://code.claude.com/docs/en/mcp#:~:text=fails%20after%2030%20minutes%20on%20stdio%20servers
