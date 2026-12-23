# Claude Code MCP advisor grilling

> Moved 2026-12-20 by the advisor package move into `package/advisor`
> (`doc/planning/claude-code-mcp-advisor.md`);
> paths and names below this note are historical:
> `package/agent-harness-shared/advisor` is now `package/advisor/core`;
> `@monochromatic-dev/agent-harness-shared-advisor` is now `@monochromatic-dev/advisor-core`;
> `package/pi-plugin/advisor` is now `package/advisor/pi-plugin`;
> `@monochromatic-dev/pi-plugin-advisor` is now `@monochromatic-dev/advisor-pi-plugin`;
> `package/dsh-plugin/advisor` is now `package/advisor/dsh-plugin`;
> `@monochromatic-dev/dsh-plugin-advisor` is now `@monochromatic-dev/advisor-dsh-plugin`.

Purpose:
record the design interview for an MCP server that gives Claude Code an `advisor` tool,
with the facts measured for it and the decisions settled so far.
Status:
interview complete.
The owner confirmed shared understanding on 2026-12-20 (Q33 and Q34),
and the work is authorized and underway (Q38).
This file is also the working handover:
what is done,
what runs and what is next live under "Work underway".

## Request

The owner's words on 2026-12-20:

> Make mcp advisor tool that works in Claude Code with claude -p

The owner's clarification the same day,
after the session first read `claude -p` as the session that hosts the server:

> No,
> I'm not saying the mcp server is under claude -p.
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
  the owner chose "QPJ (Recommended),
  XPK (Recommended)" and left the draft named RBH out.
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
  "Setting only,
  default fable (Recommended)".
- Q9,
  a reviewer model that refuses or fails:
  the setting is an ordered list,
  `fable` then `opus` unless the owner changes it,
  and the result names the model that answered and why the first did not.
  The owner's answer:
  "Fall back,
  and say who answered (Recommended)".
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

  > ~/.config/monochromatic-dev,
  > no project file support.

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
  "User scope,
  every session (Recommended)".
- Q26,
  a conversation too large for the reviewer:
  whole messages are cut from the middle around a marker that says how much was left out,
  the server sends again after each refusal,
  and the result's last line says the review saw a cut conversation.
  The owner's answer:
  "Keep the head and the tail (Recommended)".
- Q27,
  the Fable reviewer beside the rules against Opus and Fable subagents:
  allowed,
  on Fable and on its Opus fallback,
  and the exception is named where the rule lives.
  The owner's answer:
  "Allowed,
  and name the exception (Recommended)".
  `doc/planning/claude-subagent-model-restrictions.md` carries the sentence,
  and Q31 settled what the owner's settings carry.
- Q28,
  a review that takes minutes:
  the owner's user settings get `CLAUDE_CODE_MCP_AUTO_BACKGROUND_MS` set to one minute,
  so a tool call of any MCP server that runs past a minute moves to a background task and the model carries on.
  The owner's answer:

  > Set CLAUDE_CODE_MCP_AUTO_BACKGROUND_MS to 1min.

  The session had recommended leaving the threshold alone.
  Claude Code's MCP page says of a lowered threshold that
  "calls from code in Code Mode still wait up to ten minutes",
  and the owner's sessions use Code Mode;
  the owner was told with Q30.
- Q29,
  several callers at once:
  each call gets its own reviewer run,
  with no queue and no limit of the server's own.
  The owner's answer:
  "Each call gets its own review (Recommended)".
- Q30,
  what the guidance says about a review that has moved to the background:
  nothing.
  The owner was told that the lowered threshold does not shorten the wait of a call made from a script in Code Mode,
  and that a review in the background lets the model go on without the advice.
  The owner's answer:
  "One minute,
  no waiting sentence",
  against the session's recommendation of a sentence telling the model to wait with the decision.
- Q31,
  where the Q27 exception stands beside the record:
  one sentence in `autoMode.allow` of the owner's user settings.
  The owner's answer:
  "An allow sentence in autoMode",
  against the session's recommendation to leave the settings alone.
  The sentence the owner saw:

  > Starting claude -p on Fable or Opus is allowed when the run is the advisor MCP server's reviewer,
  > or a measurement of it that the owner asked for.

  The sentence was added to the owner's user settings on 2026-12-20T10:30:02-05:00,
  and `jq` read it back as the last entry of `autoMode.allow`.

- Q32,
  the folder named `~` in the repository root:
  it stays.
  The owner's answer:

  > This is one of Claude Code's auto created sentinel files.
  > We have no choice but to deal with it.

  Two sessions,
  this one included,
  wrote scratch folders into it by pasting the filtered home path back as a path.
- Q33 and Q34,
  shared understanding:
  confirmed.
  The owner was shown the design in ten numbered points,
  led by the statement that a call made from a script in Code Mode is unmeasured,
  and answered "Confirmed (Recommended)" to each half.
  [The planning document](../planning/claude-code-mcp-advisor.md) holds the design.
- Q35,
  the folder the reviewer runs in:
  the caller's project folder.
  The owner's answer:
  "The caller's project folder",
  against the session's recommendation of an empty folder of the server's own.
  No probe has run a reviewer there yet.
- Q37,
  the time between 2027-01-05 and the day the server has passed its checks:
  no bridge.
  `CLAUDE_CODE_ENABLE_DEPRECATED_ADVISOR` is not set,
  and sessions run without an advisor in between.
  The owner's answer:
  "No bridge",
  against the session's recommendation to set the variable.
- Q38,
  the start of the work:
  now,
  in the planning document's order,
  asking the owner only where a step says the choice is the owner's.
  The owner's answer:
  "Start now,
  in that order (Recommended)".
- Q39 and Q40,
  the session's proposals:
  they stand,
  each of them.
  The owner's answer to both halves:
  "They stand (Recommended)".
  They are the items under "Proposals the owner accepted".
- Q41,
  how much of the plan's usage the measurement of the deadline may spend
  (asked 2026-12-20T16:01-05:00,
  after an asking two hours earlier ended with no answer):
  seven runs,
  about three million tokens.
  Three recorded conversations of about 140,000,
  500,000 and 750,000 tokens are each read by Fable at effort `xhigh`;
  the middle one is read twice more for the spread between runs and once at effort `high`;
  the short one is read once by Opus.
  The owner's answer:
  "Seven runs,
  about 3M tokens (Recommended)".
- Q42,
  how the cutter shares the room between the head and the tail of a conversation:
  as built,
  each next message goes to the end that so far holds fewer characters.
  The owner's answer:
  "Half and half,
  as built (Recommended)".
- Q43,
  whether one call has a money cap:
  none.
  The deadline is a call's only bound and the ledger records what each call used.
  The owner's answer:
  "No cap (Recommended)".
- Q44,
  step eleven,
  the change to the owner's user settings:
  apply all four.
  The server is registered at user scope,
  `CLAUDE_CODE_DISABLE_ADVISOR_TOOL` is `1`,
  `CLAUDE_CODE_MCP_AUTO_BACKGROUND_MS` is `60000`,
  and `mcp__advisor__*` is allowed.
  The owner's answer:
  "Apply all four (Recommended)".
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
  Its reply opened "I'm the Advisor,
  an independent reviewer for the primary agent.
  I don't do its task."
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
- A tool whose `tools/list` entry carries `"anthropic/alwaysLoad": true` in `_meta` was called directly,
  with no `ToolSearch` before it.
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
- A headless session given only the built `search-fetch` server,
  which sits on `@monochromatic-dev/mcp-stdio` as the advisor server will,
  listed both of that server's tools (probe five).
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

### What a long conversation costs

- The session of this interview,
  written as text by probe three's `jq` program,
  came to 834,817 bytes.
  A Fable reviewer at effort `xhigh` read it in 5 min 22 s:
  347,991 input tokens,
  29,945 output tokens of which 27,206 were thinking,
  and 4 min 58 s before the first word.
  Claude Code priced the run at 6.77 USD at list price.
- That is one run,
  on text from a program that drops much of the conversation,
  so no limit is set from it.

### What that reviewer reported from its own seat

The reviewer was asked whether the design was ready,
and its answer described its own context.
Each item is a report by a model about its prompt,
not yet checked against a recorded request.

- The built-in advisor's tool and guidance were in its prompt,
  although it ran with `--tools ''` and `--safe-mode`.
- The owner's auto-mode deny rules,
  the owner's email address,
  an additional working folder,
  an environment block and a line naming the Claude Agent SDK were in its prompt,
  so `--system-prompt` with `--safe-mode` does not make the prompt the server's alone.
- The serialized text held no message the owner sent in the middle of a turn and no answer to a question,
  held every tool call made from a script a second time with an empty result,
  held `[thinking]` where the thinking text should be,
  and held skill bodies and system reminders as if the owner had typed them.
- The headings `## Serialized conversation` and `## Focus question` occurred in the conversation itself,
  so a heading cannot mark where the conversation ends.

### What the session file holds in Code Mode

Read from this interview's own session file,
which ran in Code Mode,
on 2026-12-20.

- A `call-started` record exists for each script the model ran,
  and none for a tool call made inside a script.
- A tool call made inside a script is an `assistant` record marked `madeBy` `other`,
  with an id that starts `repl_`,
  and its timestamp is the moment the script ended.
  So the record of a call made from a script lands after the call is over,
  and a server cannot wait for it.
- Messages the owner sends in the middle of a turn are `queue-operation` records,
  not `user` records.
- Measured by probe six in an interactive Code Mode session:
  the server's `_meta` for a call made from a script holds an id that starts `repl_`,
  no record holds that id while the call runs,
  and two records hold it half a second after the answer.
  The script's own call is the newest `call-started` record while the call runs,
  and the `assistant` record that holds the script is already in the file 11 ms into the call.
- `api-request` records name a base request,
  a count of its messages to keep,
  and hashes of the messages added,
  and `api-request-blob` records hold a message for a hash.
  Whether the worker's last request can be rebuilt from them has not been tried.

### What the probes of step two measured

Two Pi runs wrote [the reviewer-run probes](claude-code-mcp-advisor-grilling-evidence/probes-of-the-reviewer-run.md)
and [the calling-session probes](claude-code-mcp-advisor-grilling-evidence/probes-of-the-calling-session.md)
on 2026-12-20.
Nobody has rerun them.

- The request a reviewer run sends was captured.
  With `--system-prompt`,
  `--tools ''` and `--safe-mode` it held the built-in advisor as a tool with its guidance,
  the owner's auto-mode rules,
  the owner's email address,
  an additional working folder,
  an environment block and a line naming the Claude Agent SDK,
  beside the reviewer prompt.
- `CLAUDE_CODE_DISABLE_ADVISOR_TOOL=1` removes the advisor tool and its guidance.
  `--setting-sources` with an empty list removes those,
  the auto-mode rules and the additional folder.
  Nothing tried removes the email address,
  the environment block or the SDK line.
- In a Git folder that holds a `CLAUDE.md`,
  under `--safe-mode`,
  the file's text does not reach the reviewer;
  only the folder's path and a line saying whether it is a Git repository differ.
- An answer cut by an output limit comes back with `is_error` true,
  `api_error` `max_output_tokens` and exit status 1,
  and `result` holds the error text,
  not the partial answer.
  One run with a larger limit reported success with a `result` that began in the middle of a sentence.
- `--fallback-model` does not say why the first model did not answer,
  in the JSON or on standard error,
  for an unknown model and for an overloaded one;
  a rate-limit answer made no fallback at all.
  A refusal for a plan limit was not produced.
- A subagent's call carries an id that starts `toolu_`.
  Its records are in `subagents/agent-<id>.jsonl` under the session's folder,
  the `assistant` record holding the call was there 202 ms into the call,
  the parent's file never holds it,
  and `CLAUDE_CODE_SESSION_ID` names the parent.
- A calling session started with `--no-session-persistence` leaves no file,
  and the server is called all the same.
- `/compact` works in a headless run.
  A compaction is marked by a `system` record with subtype `compact_boundary`,
  and the summary is a `user` record with `isCompactSummary` true.
- A session's `CLAUDE.md` text is recorded in an `attachment` record of type `instructions`.
  A large tool result sits in the session's `tool-results` folder,
  and the session record holds a line naming that file.
- The messages of a session's last request cannot be rebuilt from `api-request` and `api-request-blob` records:
  blobs were missing for some hashes in every session tried.
- A headless session called the tool with `mcp__probe__*` under `permissions.allow` in a settings file,
  and was refused without it when only project settings were read.
- A Fable caller gave the server nothing a Haiku caller did not.

### What can read a session file

- The Agent SDK's TypeScript reference documents `getSessionMessages(sessionId, options)`,
  which returns the user and assistant messages of a session,
  with compact boundaries on request and a parent id on subagent messages.
  `@anthropic-ai/claude-agent-sdk` is not in the workspace catalog and not installed.
  Its license and whether its source can be read have not been checked.
- The repository's own reader is the partial one named under "What this repository already has".

### What is not known

The probe record lists what the probes did not cover.
The cases that bear on design:

- a compacted session,
  and a session near the reviewer's context limit;
- a session id made stale by `/clear` or a resume;
- a subagent caller,
  and whether its call can be traced to its file;
- what `claude -p` prints when a plan limit refuses the first model,
  and whether `--fallback-model` acts on it;
- which flags or variables keep the owner's settings out of the reviewer's prompt;
- whether the pieces to split out of the advisor core import Pi types through other files;
- what the parser must read beside `user` and `assistant` records to hold what the worker's context holds.

Records of the Pi advisor that the tightened rule `EPR` asks to be weighed,
and that nobody has read for this design:
`doc/handover/pi-advisor-answer-substitution.md`,
`doc/planning/pi-advisor-prior-review-context.md`,
`doc/troubleshooting/pi-advisor-reasoning-output-exhaustion.md`,
`doc/troubleshooting/pi-advisor-tool-result-truncation.md`
and `doc/troubleshooting/pi-advisor-long-session-provider-failure.md`.

## The independent review and how it was weighed

A reviewer on Qwen 4 Max,
run through Pi as Q17 decided,
read the planning document,
this record,
the probe record and the source the design names.
Its review is [the independent review](../planning/claude-code-mcp-advisor-independent-review.md).
It found no statement presented as decided that this record does not hold as the owner's decision.
The planning document's writer was DeepSeek V4.1 Flash,
so the reviewer's vendor differs from the writer's and from the interviewing session's.

The interviewing session weighed each finding and took every one in,
with these readings of its own:

- The move breaks the owner's live Pi and DSH advisors unless the owner's own settings move with it.
  Confirmed:
  the owner's Pi settings name `package/pi-plugin/advisor` by path,
  and DSH profiles under the owner's home name the DSH adapter.
- "The server may never connect" is taken in part.
  `package/mcp/stdio/README.md` says Claude Code's connection inside a session asks `server/discover` first,
  and the two servers on that library were connected in the interview's own session;
  `claude mcp get` is the path that stays red.
  The design gains an early check in a real session and names what happens if it fails.
- Q28 and Q11 pull against each other:
  a review moved to the background lets the model go on without it.
  The owner was asked as Q30 and chose that the guidance says nothing about it.
- An interactive session's MCP server holds `CLAUDECODE`,
  `CLAUDE_CODE_SESSION_ID` and `CLAUDE_PROJECT_DIR`
  (names read from the environment of this session's own servers,
  2026-12-20).
- The remaining findings are corrections of wording,
  order,
  checks and inventory,
  and are taken as written.

## Who did what

The reading and the probes were done by the Claude Code session that held the interview (Fable 5.2),
on 2026-12-20.
The planning document was written and revised by Pi runs on DeepSeek V4.1 Flash.
A Fable reviewer read the whole interview as a long-conversation probe,
and a Qwen 4 Max reviewer read the design;
both are recorded here and in the probe record.
No one has rerun the probes.
The owner's answers so far are quoted under Settled decisions.

## Proposals the owner accepted

The owner saw these as Q39 and Q40 and answered that they stand.

- The server is named `advisor`,
  so the tool is `mcp__advisor__advisor`,
  and it asks Claude Code to load it without a tool search.
- The settings file is `~/.config/monochromatic-dev/advisor/claude-code.jsonc`,
  holding on or off and the ordered model list and nothing else.
- The server tries the models itself,
  one run after another,
  so it can say why the first did not answer,
  unless a probe shows `--fallback-model` reports the reason.
  An empty or cut-off answer counts as that model failing.
- Once a deadline exists,
  all attempts of one call share it.
- A kind of record the parser does not know is skipped,
  counted,
  logged and named in the answer's last line.
- The conversation reaches the reviewer in a data format,
  so text inside it cannot pass for the server's own headings.
- Earlier advisor answers in the conversation stay in the text the reviewer reads.
- A cancelled call ends its reviewer.
- The MCP library's additions are things a server asks for:
  the call's id and a cancel reaching a tool,
  a tool's `_meta`,
  and calls running side by side.
  `package/mcp/mvm` and `package/search-fetch/mcp` keep today's behaviour.
- The guidance text written for Pi moves from the shared core to the Pi adapter.
- The session makes the final edits to the owner's `~/.claude.json` and user settings and shows the diff.
- The other readers of session files in the repository each move onto the parser,
  or are left out with a reason,
  decided when the parser exists.

## Work underway

The order is the planning document's "Order of work".
The tracking issue is `gh issue list --search "advisor: an MCP server that gives Claude Code an advisor tool"`.
Started 2026-12-20.

### Landed on main

- Step one,
  the probe of a call made from a script in an interactive Code Mode session:
  probe six in the probe record,
  and "Finding the calling conversation" in the planning document holds what it measured.
  The session proposes there that the server serializes the conversation up to the newest record,
  once the newest `call-started` record's call has its `assistant` record,
  whichever way the tool was called.
- Step three,
  tests that pin the cost-dismissal reader's present output
  (`git log --grep="pin cost-dismissal transcript reader"` finds the commit).
  They pin that a user row's text is collected,
  that a tool result block contributes nothing,
  and that a row that is neither a user row nor an assistant row contributes its blocks.
- Step six,
  first half:
  a tool of `@monochromatic-dev/mcp-stdio` can carry `_meta`,
  and a tool that sets `receivesRequestMeta` gets the request's `_meta` as a second argument
  (`git log --grep="request _meta" -- package/mcp/stdio` finds the commit).
  A tool that asks and is sent no `_meta` object is refused with an invalid-parameters error.

- Step two,
  the probes that need no built server:
  the two records named under "What the probes of step two measured".

- Step six,
  second half:
  a tool that sets `receivesAbortSignal` gets an `AbortSignal` that a cancel of its running call aborts,
  and a tool that sets `runsConcurrently` has its calls start as they arrive
  (`git log --grep="cancel signals and side-by-side calls" -- package/mcp/stdio` finds the commit).
  Tools that ask for neither run one at a time and finish on a cancel,
  as before.
- Step four,
  the move:
  the three advisor packages are `package/advisor/core`,
  `package/advisor/pi-plugin` and `package/advisor/dsh-plugin`
  (`git log --grep="move to package/advisor/core"` finds the commit).
  The session then relinked dependencies in the main checkout,
  built the three packages at their new paths,
  and removed the three old folders by name,
  which held only ignored build output and dependency links,
  after `git clean --dry-run -d -X` listed them.
- The owner's settings that named the old paths,
  changed by the session on 2026-12-20 with the owner's confirmation of the design:
  the Pi settings' package list names `package/advisor/pi-plugin`;
  the DSH profiles `web` and `advisor-fixture-minimal` name `@monochromatic-dev/advisor-dsh-plugin`,
  with its new link path,
  their lockfiles were regenerated by `pnpm install`,
  and the `web` profile's compatibility record carries the new name.
  `pi list` names the new path and Pi starts with no message about the advisor.
  DSH resolves the adapter from the new path,
  and skips it as incompatible with the installed DSH version,
  as it skips every DSH plugin of this repository,
  the unmoved ones included
  (`gh issue list --search "engines.dsh"` finds the issue).
- Step four,
  the split:
  `package/advisor/reviewer-prompt` holds the reviewer's system prompt,
  `package/advisor/evidence-size` holds the code that fits a text to a reviewer's limit,
  and the guidance text written for Pi sits in the Pi adapter
  (`git log --grep="split the reviewer prompt and evidence sizing"` finds the commit).
  A test added before the split pins what the size handling returns,
  and it passes unchanged after it.
  Step four is done.
- Step five,
  the first two parts:
  `package/claude-code-plugin/session-transcript` reads a session file as typed records,
  and `readConversationContext` returns what a conversation holds as ordered messages
  (`git log --grep="session transcript record layer"` and
  `git log --grep="conversation layer over session records"` find the commits).
  Both parts pass their tests and the second is wrong on real interactive sessions;
  "Running" names the run that mends it.
- Two unit tests of `package/monorepo-task/core-exec` that the move and a handover note had turned red are mended
  (`git log --grep="two core-exec unit tests"` finds the commit).
- The mend of the conversation layer
  (`git log --grep="match the conversation layer to what an interactive session sent"` finds the commit),
  accepted on a real file and not on its tests:
  for the interview's own session it returns what the request log says the model was sent,
  at an early request,
  at the first after the compaction and at the latest.
  The probe record's section "The mended parser against the request log" holds the result.
  A build of the package in the main checkout first exited zero and left the built files of before the merge,
  so its tests failed until a build with `--no-local-cache`.
- The cutter of whole messages,
  `fitWholeMessages` and `shrinkWholeMessages` in `package/advisor/evidence-size`
  (`git log --grep="cut whole messages from the middle"` finds the commit).
  A step after a refusal that names no size leaves out one more message,
  so the server's own loop chooses larger cuts through `fitWholeMessages` for a conversation far too large.
  How the room is shared between head and tail is the run's proposal,
  which the owner has not decided:
  each next message goes to the end that holds fewer characters.
- Step seven,
  first piece:
  `package/advisor/claude-code-mcp` exists and `runReviewer` starts the reviewer and asks each model in turn
  (`git log --grep="start a Claude Code reviewer"` finds the commit).
  Run against the real `claude` on Haiku it answered as a reviewer,
  fell back from a model that does not exist and gave Claude Code's reason,
  returned an oversized text as too large in about a second at no cost,
  and ended the reviewer process on a cancel and on the deadline;
  `the-reviewer-piece-against-the-real-claude-program.txt` in the evidence folder holds the output.
  It removes every variable whose name starts `CLAUDE` from the reviewer's environment;
  whether a login kept under `CLAUDE_CONFIG_DIR` then still works is not checked.
- The planning document takes in the probe records
  (`git log --grep="take in the reviewer and calling-session probes"` finds the commit).
- Probes seven and eight,
  in the probe record:
  after `/clear` the id in the server's environment names a cleared conversation;
  every session file of that process carries that id as `session_id` on its records,
  and a `derived-from` record names only the file before it.
  The running finder was told of the second measurement through its inbox.
- The rest of step seven's pieces,
  each merged after a collision in the package README,
  manifest and lockfile was settled in its own worktree:
  the settings reader and the ledger
  (`git log --grep="read settings and append call ledger"`),
  the finder of the calling conversation
  (`git log --grep="find the calling conversation file and end record"`),
  and the writer of the text the reviewer reads
  (`git log --grep="serialize the conversation text the reviewer reads"`).
  The settings keys are `enabled` and `reviewerModels` and the ledger file is `calls.jsonl`,
  names the run chose.
  On the interview's own session the writer produced 736 items and about 1.7 million characters.
- The finder as first merged read session files whole and ran out of memory on this repository's session folder
  (the probe record,
  "The sizes of real session files,
  and what reading them whole costs").
  Its mend opens only files changed in the two minutes before the call and reads their ends
  (`git log --grep="read only recent session file ends"` finds the commit),
  and on the same folder it finds the interview's session file and the right end record in 11 to 14 ms,
  for a call given by its own id and for a script's call
  (the probe record,
  "The finder on the real session folder after its mend").
- Step five's last parts:
  the cost-dismissal reader reads through the parser,
  its pinned tests unchanged
  (`git log --grep="read cost-dismissal transcripts through the session parser"`);
  on its usual path it now leaves a last line that is still being written unread,
  as the parser does.
  And the comparison with the request log is a command of the parser's package,
  `session-transcript-check-against-request-log`
  (`git log --grep="check the conversation layer against a session"`),
  not yet run on a real file by the session.
- The conversation layer reads from the end of a file
  (`git log --grep="read conversation context backwards from the file end"` finds the commit),
  accepted on the owner's real files:
  the newest conversation of a 6.7 GB session file is read in 123 ms from its last 21 MB,
  and the request-log command agrees for the interview's session at all three requests.
  The probe record's section "The conversation layer reading from the end of real files" holds the figures.
  With it step five is done.
- The request-log command compared events with their delivery `nonce` and so reported every `Poll` result with events
  as different on a real session;
  the session mended that itself,
  with a test that failed before the change
  (`git log --grep="compares events without their delivery nonce"` finds the commit).
- Step seven is done:
  the server and its one tool join the pieces
  (`git log --grep="join the advisor MCP server"` finds the commit).
  A size refusal is answered by fitting to half the characters of the last fit,
  so the number of attempts does not grow with the number of messages.
  Two wordings were mended after real calls
  (`git log --grep="the last line names a failed model once"` finds the commit).
  The server carries a ten-minute deadline as a placeholder,
  `ADVISOR_CALL_DEADLINE_MS`,
  which step nine replaces;
  the owner chose measurement over that number in Q12,
  so it must not reach the owner's settings as it is.
- Step eight passed:
  a real headless session connected to the built server,
  called the tool and got a review whose last line names the model.
- Step ten,
  the cases run so far,
  each from a real session with the server given by `--mcp-config` and its settings and ledger in scratch:
  a first model that fails and a second that answers,
  the advisor turned off,
  a call from inside a reviewer,
  a caller that keeps no session file,
  an empty model list,
  a call with no question,
  and a call from a script in an interactive Code Mode session.
  Each did what the design says and wrote the matching ledger line;
  `the-built-server-called-from-real-sessions.txt` in the evidence folder holds what each session printed.
- Step ten is done but for one case.
  Run and recorded in `the-built-server-called-from-real-sessions.txt` since the cases named here:
  a subagent caller,
  whose own conversation was the one reviewed;
  a session never told of the advisor,
  which called it twice by itself;
  a conversation too large for the reviewer,
  cut to the room the refusal named and reviewed,
  with the last line saying how much was left out;
  a call from a script that ran past a minute and was waited for;
  a call cancelled with the Escape key,
  which ended the reviewer and wrote a ledger line saying so;
  and a call without Code Mode that Claude Code moved to the background after a minute.
  The case not seen is two calls at the same moment from a real session:
  asked for two in one message,
  the session made them one after the other.
  The package's own test makes two at once over the protocol.
- `claude --print` refuses an input that is too large in two shapes,
  and the server now knows both and uses the sizes the second names
  (`git log --grep="recognize both size refusal shapes"` finds the commit;
  `two-shapes-of-a-size-refusal-from-claude-print.txt` in the evidence folder holds the shapes).
- Step nine is done
  (`measurements-of-the-reviewer-on-recorded-long-sessions.md` in the evidence folder).
  Of the seven runs the owner chose,
  five answered and two were refused because the plan's Fable limit was reached.
  The deadline is twice the longest measured call,
  664.8 s;
  the effort stays `xhigh`,
  because the one comparison of efforts cannot be told from the spread between runs,
  which the refused repeats would have measured.
  The constants and their reasons are in `package/advisor/claude-code-mcp/src/index.ts`
  (`git log --grep="the measured deadline"` finds the commit),
  and the server passes the effort to every reviewer attempt
  (`git log --grep="pass an optional reviewer effort"`).
- The refusal for a plan limit,
  the last probe of that kind owed,
  is recorded in the same file.
- Step eleven is done,
  as the owner chose in Q44,
  on 2026-12-20T16:42-05:00.
  `claude mcp add --scope user advisor` registered the built entry in `~/.claude.json`,
  and `~/.claude/settings.json` gained the two environment variables and the permission rule;
  the session kept copies of both files from before the change in its scratch.
  A new headless session then listed `mcp__advisor__advisor` and no other tool named advisor,
  called it with nothing passed on its command line,
  and got a review from Opus,
  because Fable was at its limit,
  with the reason in the last line;
  the owner's ledger holds that call.
  This session's own harness announced that the built-in advisor tool was gone when the setting landed.
  The server runs from the built file in the main checkout,
  so a build of `package/advisor/claude-code-mcp` there changes the advisor of every session started after it.
- A refusal for a plan's limit is an outcome of its own whose reason names no reset time,
  and four record kinds of older session files are known
  (`git log --grep="classify plan-limit refusals apart"`).
- Step twelve is done:
  every new or moved package has its README,
  `//:check.files` passes,
  and five troubleshooting docs under `doc/troubleshooting/` record the Claude Code behaviors this work diagnosed:
  `claude-code-print-json-refusal-shapes.md`,
  `claude-code-mcp-session-id-stays-on-the-cleared-conversation-after-clear.md`,
  `claude-code-compaction-preserved-messages-are-off-the-parent-chain.md`,
  `claude-code-code-mode-session-records-differ-from-what-reaches-the-model.md`
  and `claude-code-session-request-log-cannot-rebuild-a-request.md`.
  Every step of "Order of work" is done.

### Running

Nothing.
When a merge collides,
the Git wrapper parks it and leaves `main` as it was:
merge `main` into the branch in the branch's own worktree,
settle it there,
regenerate the lockfile with `pnpm install --lockfile-only --offline`,
commit,
and merge again from the main checkout.
### Not started

- The two repeats of step nine that the plan limit refused,
  which would measure the spread between runs;
  try them again at the next measurement,
  not at a reset time.
- Probes still owed:
  a session id made stale by a resume inside one process
  (it needs a profile of its own,
  because the session picker could open one of the owner's real sessions),
  and several scripts at once in Code Mode.

### Waiting for the owner

Nothing.

[built-in-advisor-ends]: https://code.claude.com/docs/en/advisor#:~:text=turns%20off%20on%20these%20dates
[mcp-idle-limit]: https://code.claude.com/docs/en/mcp#:~:text=fails%20after%2030%20minutes%20on%20stdio%20servers
