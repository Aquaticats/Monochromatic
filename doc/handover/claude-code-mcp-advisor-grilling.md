# Claude Code MCP advisor grilling

Purpose:
record the design interview for an MCP server that gives Claude Code an `advisor` tool,
with the facts measured for it and the decisions settled so far.
Status:
interview open.
Two rounds were answered on 2026-12-20,
and every dependency is chosen.
A third round waits for answers.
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
  the owner's clarification quoted under Request,
  and the owner's acceptance of the dependency list on 2026-12-20.
- Q1,
  how the reviewer gets the conversation:
  always serialize.
  The server turns the calling session's file into text and gives it to a fresh `claude -p` run.
  The owner's answer:

  > Fork the live session can't work because the model WILL get confused.
  > Always serialize.
  > How did you miss that?

  Rejected:
  forking the live session with `--resume` and `--fork-session`,
  alone or with serializing kept for subagent callers.
- Q2,
  reuse of `package/agent-harness-shared/advisor`:
  a piece the server can use that sits entangled in an existing package is split out of that package,
  and both sides import the split piece.
  The owner's answer:

  > You're supposed to split up even existing packages when you see a const could be useful but is entangled.

  Rejected:
  writing the reviewer prompt a second time,
  and taking the whole core with its `@earendil-works/pi-ai` peer dependency for one constant.
- Q4,
  what reads the session file:
  a parser of our own.
  The owner's answer,
  to a question about who should search for an existing reader:

  > Write our own parser.

  No search for an existing reader is run,
  and the Agent SDK's `getSessionMessages()` is not used.
- Q5,
  rules for `AGENTS.md`:
  the owner chose "QPJ (Recommended), XPK (Recommended)" and left the draft named RBH out.
  QPJ tells a session to read a probe's output for the job before ranking on it.
  XPK tells a session to split a piece it can use out of a package whose dependencies it should not take.
  A Pi run adds both on branch `docs/agents-md-rules-on-reading-probe-output-and-splitting-entangled-pieces`,
  as user unit `pi-agents-md-rules-qpj-xpk`.
- Q6,
  pace:
  the interview goes on.
  The owner's answer:
  "Continue while it runs (Recommended)".
- Q3,
  the dependency list under "Dependencies the owner accepted":
  accepted as written.
  The owner's answer:
  "Accept the list (Recommended)".

## The recommendation the owner rejected, and what it missed

The session recommended forking the live session and ranked it first for being the least code.
That ranking is withdrawn.

- The fork answers as the worker,
  not as a reviewer.
  The probe record quotes its replies:
  "The only sentence I wrote was",
  and "I couldn't repeat the probe result word for word as the original task asked".
  The session had those replies before it ranked,
  and read them as a wording problem the reviewer's prompt could fix.
- Less code to write was the stated reason for first place.
  Rule `RBE` in `AGENTS.md` ranks options by how well each does the job.
- A fresh run given the serialized conversation and a reviewer system prompt answered as a reviewer.
  Its reply opened "I'm the Advisor, an independent reviewer for the primary agent. I don't do its task."
  The probe record holds the command.

## Dependencies the owner accepted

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
- Not used:
  `@earendil-works/pi-ai` at run time,
  `@monochromatic-dev/agent-harness-shared-session-discovery`,
  and any Claude Code hook.
  Claude Code hands the server the session id itself.

## Adopted without asking

- The reviewer run cannot reach this server,
  which is the recursion guard that rule `SPG` in `AGENTS.md` requires.
  It starts with `--strict-mcp-config` and no built-in tools,
  and the server refuses a call made under a marker variable it sets for its reviewer.
- The parser of session files is a package of its own,
  and `package/claude-code-plugin/source/src/handler/cost-dismissal/transcript-read.ts` moves onto it where the two overlap.
  This follows the owner's answer to Q2.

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
- `src/constants.ts` of that core holds the reviewer's system prompt as `ADVISOR_SYSTEM_PROMPT`,
  the truncation marker and the guidance text for the calling model.
  The file imports nothing from Pi,
  but one of its types comes from `src/operation-types.ts`,
  which does.
- Other files of that core that import nothing from Pi include `evidence-shrink.ts`,
  `size-refusal-numbers.ts`,
  `advisor-deadline.ts`,
  `config.ts` and `config-schemas.ts`
  (an `rg` for `@earendil-works` over `src`,
  2026-12-20).
- `package/pi-plugin/advisor` and `package/dsh-plugin/advisor` are its adapters.
  Both read `pi-advisor.json` under the Pi settings folders.
- `package/mcp/mvm` and `package/search-fetch/mcp` are stdio MCP servers on `package/mcp/stdio`.
  Both are registered at user scope as `node` running the built `dist/final/node/index.mjs`.
- `package/claude-code-plugin/source/src/handler/cost-dismissal/transcript-read.ts` reads Claude Code session files,
  but only their tail and only the assistant's text.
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
  and present fifty-one milliseconds in,
  so the server has to wait for that record before it reads.
- A fresh `claude -p --model opus` run,
  given a reviewer system prompt with `--system-prompt` and the serialized conversation on standard input,
  answered as a reviewer in 13.5 s.
  It ran with `--tools ''`,
  `--safe-mode`,
  `--strict-mcp-config` and `--no-session-persistence`.
- That run named its working folder in its answer,
  so Claude Code tells the reviewer where it runs even under `--system-prompt`.
- `/export` answers "isn't available in this environment" in a headless run,
  so Claude Code's own export cannot write the text.
- The calling model reached the tool through `ToolSearch`.
  Claude Code's MCP page names an `alwaysLoad` field for a server entry;
  the passage that defines it has not been read yet.
- Claude Code's [MCP page][mcp-idle-limit] gives a stdio call with no progress thirty minutes,
  and a per-server `timeout` field caps a whole call.

### What can read a session file

- The Agent SDK's TypeScript reference documents `getSessionMessages(sessionId, options)`,
  which returns the user and assistant messages of a session,
  with compact boundaries on request and a parent id on subagent messages.
  `@anthropic-ai/claude-agent-sdk` is not in the workspace catalog and not installed.
  Its license and whether its source can be read have not been checked.
- The repository's own reader is the partial one named under "What this repository already has".

### What is not known

The probe record lists what the probes did not cover.
The cases that bear on design are a compacted session,
a session near the reviewer's context limit,
a Fable caller with a Fable reviewer,
a session id made stale by `/clear` or a resume,
and a subagent caller.

## Who did what

The reading and the probes were done by the Claude Code session that held the interview (Fable 5.2),
on 2026-12-20.
No one has checked them.
A reviewer from another model vendor reads the design before the owner is asked to confirm shared understanding.
The owner's answers so far are quoted under Settled decisions.

## Questions asked and waiting

Third round,
asked 2026-12-20:

- Q7,
  what the tool is for beside the built-in advisor:
  replace it,
  run both until it turns off,
  or keep both.
- Q8,
  the reviewer's model and who may change it for one call.
- Q9,
  what happens when the reviewer's model refuses or fails.
- Q10,
  whether the reviewer gets read-only tools or none.
- Q11,
  when the calling model is told to call the tool.
- Q12,
  the deadline for one call.
- Q13,
  where the server's settings live.

## Questions held for later rounds

- the reviewer's effort;
- which isolation flags the reviewer starts with,
  and which folder it runs in;
- what the serialized text holds:
  thinking,
  tool results in full or cut,
  what came before a compaction;
- what happens when the text is larger than the reviewer's context;
- which pieces are split out of `package/agent-harness-shared/advisor`,
  and the name and path of the package that receives them;
- what a subagent caller gets;
- the names and paths of the server package and the parser package,
  how the server is registered,
  and which permission rule lets headless sessions call it;
- how the finished server is verified.

## Next step

Take the owner's answers to the third round.
When unit `pi-agents-md-rules-qpj-xpk` ends,
read its report in its run folder's `summary.json`,
merge its branch into `main` and remove its worktree.

[built-in-advisor-ends]: https://code.claude.com/docs/en/advisor#:~:text=turns%20off%20on%20these%20dates
[mcp-idle-limit]: https://code.claude.com/docs/en/mcp#:~:text=fails%20after%2030%20minutes%20on%20stdio%20servers
