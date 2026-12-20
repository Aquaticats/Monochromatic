# Claude Code MCP advisor grilling

Purpose:
record the design interview for an MCP server that gives Claude Code an `advisor` tool,
with the facts measured for it and the decisions settled so far.
Status:
interview open.
Five rounds were answered on 2026-12-20.
The planning document is written and waits for the later answers to be worked in,
then for a design review,
then the owner is asked to confirm.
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
  Both are in `AGENTS.md`,
  with their reasons in `doc/philosophy/agents.md`
  (`git log --grep=QPJ -- AGENTS.md` finds the commit).
- Q6,
  pace:
  the interview goes on.
  The owner's answer:
  "Continue while it runs (Recommended)".
- Q7,
  the tool beside the built-in advisor:
  it replaces it.
  Once the tool has passed its checks in a real session,
  `CLAUDE_CODE_DISABLE_ADVISOR_TOOL=1` goes into the owner's user settings.
  The owner's answer:
  "Replace the built-in one (Recommended)".
- Q8,
  the reviewer's model:
  one setting,
  `fable` unless the owner changes it,
  and no model parameter on the tool.
  The owner's answer:
  "Setting only, default fable (Recommended)".
- Q9,
  a reviewer model that refuses or fails:
  the setting is an ordered list,
  `fable` then `opus` unless the owner changes it,
  and the result names the model that answered and why the first did not.
  The owner's answer:
  "Fall back, and say who answered (Recommended)".
- Q10,
  reviewer tools:
  none.
  The owner's answer:
  "No tools (Recommended)".
- Q11,
  when the calling model is told to call the tool:
  before committing to an approach,
  when an error keeps recurring,
  and before declaring the task done.
  The owner's answer:
  "At three decision points (Recommended)".
- Q12,
  the deadline for one call:
  no number ships until the reviewer has been run over recorded long sessions and the limit is set from those runs.
  The owner's answer:
  "Measure first",
  against the session's recommendation of ten minutes.
- Q13,
  the items carried over from the Pi advisor and the existing MCP servers:
  the owner answered only

  > Settings obviously shouldn't live in pi?

  So the settings do not live in the Pi folders,
  and where they live was asked again as Q14.
  The other items of Q13 were not answered by that,
  and each was asked again by itself as Q20 to Q26.
- Q14,
  where the server's settings live:
  one global file under `~/.config/monochromatic-dev`,
  and no project file.
  The owner's answer:

  > ~/.config/monochromatic-dev, no project file support.

- Q15,
  where the advisor packages go:
  a `package/advisor` family now.
  The MCP server is `package/advisor/claude-code-mcp`,
  the split pieces are `package/advisor/reviewer-prompt` and `package/advisor/evidence-size`,
  and in the same series the core becomes `package/advisor/core`,
  the Pi adapter `package/advisor/pi-plugin` and the DSH adapter `package/advisor/dsh-plugin`,
  folder,
  name and consumers together.
  The owner's answer:
  "Whole family now",
  against the session's recommendation to move the existing three later.
- Q16,
  where the parser of Claude Code session files goes:
  `package/claude-code-plugin/session-transcript`.
  The owner's answer:
  "package/claude-code-plugin (Recommended)".
- Q17,
  who reviews the design before the owner confirms it:
  a reviewer from another vendor,
  run through Pi on the review pool the `pi-as-subagent` skill names.
  The owner's answer:
  "Another vendor through Pi (Recommended)".
- Q18,
  a rule about carrying a precedent to a new case:
  no new rule;
  rule `EPR` is tightened to say it.
  The owner's answer:

  > Prefer tightening existing rules.

  The owner then accepted this text for `EPR`,
  as Q19:

  > Research precedent before offering options;
  > if the repo runs one,
  > read its full docs and config;
  > adopt unasked answers whose reason holds.
  > "Think in X":
  > list all of X's features and ask which to omit.

  A Pi run applies it as user unit `pi-agents-md-epr-tightened`.
- Q20,
  a record of each review:
  one ledger line per call under `~/.local/state/monochromatic-dev/advisor`,
  holding the time,
  the calling session's id and the tool call's id,
  the model that answered and any fallback reason,
  the size of the serialized text,
  tokens,
  seconds and how the call ended.
  It holds neither the conversation nor the advice,
  and the reviewer's own run is not kept.
  The owner's answer:
  "One ledger line per call (Recommended)".
- Q21,
  what the reviewer reads after a compaction:
  the latest compaction summary and everything after it.
  The owner's answer:
  "What the worker sees now (Recommended)".
- Q22,
  the worker's thinking:
  included in the serialized text.
  The owner's answer:
  "Include it (Recommended)".
- Q23,
  a subagent caller:
  its own conversation is reviewed,
  and the tool refuses with the reason when the call cannot be traced to a file.
  The owner's answer:
  "Its own conversation (Recommended)".
- Q24,
  the tool's parameters:
  one optional `question`.
  The owner's answer:
  "An optional question (Recommended)".
- Q25,
  registration:
  user scope,
  with a permission rule in the owner's user settings that lets headless sessions call the tool.
  The owner's answer:
  "User scope, every session (Recommended)".
- Q26,
  a conversation too large for the reviewer:
  whole messages are cut from the middle around a marker that says how much was left out,
  the server sends again after each refusal,
  and the result's last line says the review saw a cut conversation.
  The owner's answer:
  "Keep the head and the tail (Recommended)".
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
  and the reader in `package/claude-code-plugin/source`,
  `src/handler/cost-dismissal/transcript-read.ts`,
  moves onto it where the two overlap.
  This follows the owner's answer to Q2.

## Decided by measurement, not yet measured

- Reviewer effort.
  The Pi advisor uses the highest level below `max` because `max` calls time out there;
  whether that holds for `claude -p` is measured with the deadline,
  on the same recorded sessions.
- The deadline for one call (Q12).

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
- With the owner's settings as they are,
  a session asked to consult the advisor called the built-in advisor and never the MCP tool of the same name.
  With `CLAUDE_CODE_DISABLE_ADVISOR_TOOL=1` in that session's environment it called the MCP tool.
- A tool whose `tools/list` entry carries `"anthropic/alwaysLoad": true` in `_meta` was called with no `ToolSearch` before it.
  Claude Code's MCP page documents the field under "Mark a tool to load upfront or stay deferred".
- The whole path ran once from inside a live session:
  the server,
  holding the caller's `CLAUDE_CODE` variables,
  waited for the call's record,
  serialized the conversation,
  and started `claude -p --model fable --fallback-model opus`;
  Fable answered as a reviewer in 37 s,
  and the caller took some of the advice and declined some with reasons.
- A reviewer run without `CLAUDE_CODE_DISABLE_ADVISOR_TOOL=1` has the built-in advisor attached,
  since the owner's `advisorModel` setting reaches it;
  the reviewer's environment has to carry that variable.
- A model name Claude Code does not know,
  with `--fallback-model`,
  was answered by the fallback model.
  The JSON names the model that answered under `modelUsage`,
  and standard error carried a line tagged `claude-code:unrecognized_model`.
  What a refusal for a plan limit prints has not been seen.
- Nine megabytes on standard input were refused in half a second at no cost:
  `result` "Prompt is too long",
  `terminal_reason` `blocking_limit`,
  exit status 1,
  and no sizes.
- Claude Code's MCP page,
  "Automatic backgrounding of long tool calls":
  a call in the main conversation that runs past two minutes moves to a background task,
  ten minutes when the call comes from code in Code Mode,
  and never in a headless session or from a subagent.
  `CLAUDE_CODE_MCP_AUTO_BACKGROUND_MS` changes the threshold for every server.
- Claude Code's headless page says `--bare` "will become the default for `-p` in a future release",
  and `--bare` never reads OAuth.
  The page names no flag that turns it off.
- In a session file,
  user and assistant records each name a parent record,
  and some records share one parent,
  so file order is not the conversation's order.
  A subagent's records sit in their own file under the session's `subagents` folder,
  and large tool outputs sit in its `tool-results` folder.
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

## Still to do before the design is confirmed

- One question to the owner about calls that Claude Code moves to the background,
  once the measurement of a long conversation has ended.
- The planning document `doc/planning/claude-code-mcp-advisor.md` takes in Q20 to Q26 and the facts of probe four.
  Its writer's Pi session is resumed for that.
- The design review Q17 decided,
  of that document,
  this record and the probe record.
- The probes of the cases listed under "What is not known",
  which run when the parser exists.

## Next step

Read the long-conversation measurement,
ask the owner about background calls,
have the planning document revised and reviewed,
then ask the owner to confirm shared understanding.

[built-in-advisor-ends]: https://code.claude.com/docs/en/advisor#:~:text=turns%20off%20on%20these%20dates
[mcp-idle-limit]: https://code.claude.com/docs/en/mcp#:~:text=fails%20after%2030%20minutes%20on%20stdio%20servers
