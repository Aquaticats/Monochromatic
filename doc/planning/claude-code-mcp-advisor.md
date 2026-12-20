# Planning: a Claude Code MCP advisor tool

Unapproved and not final.
Written 2026-12-20T10:05:00-05:00 by a Pi run from the design interview record
[`doc/handover/claude-code-mcp-advisor-grilling.md`](../handover/claude-code-mcp-advisor-grilling.md) and its
[probe record][probe-record].
Status:
this is a proposal.
It waits for the design review that Q17 decided and for the owner's confirmation.
Nothing in it is authorized to be built.

The owner's request,
quoted from the interview record:

> Make mcp advisor tool that works in Claude Code with claude -p

The owner's clarification,
quoted the same way:

> No,
> I'm not saying the mcp server is under claude -p.
> I'm saying the mcp server probably should invoke claude -p in of itself.

## How sources are marked

Every design decision below carries one source label:

- `(settled, Qn)`:
  a decision from the interview record's "Settled decisions",
  with its question number.
- `(accepted)`:
  a dependency from "Dependencies the owner accepted".
- `(adopted)`:
  an item from "Adopted without asking".
- `(carried)`:
  an item from "Carried over and standing".
- `(proposal)`:
  an idea of the coordinating session that wrote this brief,
  or of this document's author,
  not an owner decision.
  Suggestions from the brief are named as such.
- `(record fact)`:
  a measured fact the interview record or the probe record states,
  with the file named when it matters.

## Status and what is not authorized

This page is a planning document under `doc/planning/`.
No package is moved,
no product code is written,
no settings file is changed,
and no Claude Code configuration is edited by this page or by the run that wrote it.
The owner's confirmation comes after a review by another vendor through Pi,
as Q17 settled:

> Another vendor through Pi (Recommended)

Rule `EPR` tightened to carry a precedent to a new case is also still to be put to the owner;
Q18 decided only the form,
not the applied text:

> Prefer tightening existing rules.

## What gets built

The work creates a `package/advisor` family (settled,
Q15,
"Whole family now"),
following the product-category decision in
[`doc/planning/generic-category-elimination.md`](generic-category-elimination.md),
"Product versus host":
pieces of one product that share code belong to one product category.
Package names follow their folder paths under rule `SGD`.

New packages:

- `package/advisor/claude-code-mcp`,
  name `@monochromatic-dev/advisor-claude-code-mcp`.
  This is the stdio MCP server that exposes the `advisor` tool to Claude Code
  (settled,
  Q15).
- `package/advisor/reviewer-prompt`,
  name `@monochromatic-dev/advisor-reviewer-prompt`.
  Holds the reviewer system prompt and the calling model's guidance text split out of the advisor core (settled,
  Q15;
  split reason settled,
  Q2).
- `package/advisor/evidence-size`,
  name `@monochromatic-dev/advisor-evidence-size`.
  Holds the size-refusal and evidence-shortening code split out of the advisor core
  (settled,
  Q15;
  carried,
  "When that text is too large").
- `package/claude-code-plugin/session-transcript`,
  name `@monochromatic-dev/claude-code-plugin-session-transcript`.
  This is the parser of Claude Code session files (settled,
  Q16,
  "package/claude-code-plugin (Recommended)").

Moved packages (settled,
Q15;
ledger under "The move of the advisor packages"):

- `package/agent-harness-shared/advisor` becomes `package/advisor/core`,
  name `@monochromatic-dev/advisor-core`.
- `package/pi-plugin/advisor` becomes `package/advisor/pi-plugin`,
  name `@monochromatic-dev/advisor-pi-plugin`.
- `package/dsh-plugin/advisor` becomes `package/advisor/dsh-plugin`,
  name `@monochromatic-dev/advisor-dsh-plugin`.

Only one MCP server is new.
The Pi adapter,
the DSH adapter and the MCP server are three host surfaces over the advisor core,
as `package/search-fetch` has its core,
CLI,
Pi adapter,
DSH adapter and MCP server
(proposal,
following [`doc/planning/search-fetch-cli.md`](search-fetch-cli.md)).
Workspace packages import each other through the `/ts` subpath
([`doc/decision/workspace-ts-source-imports.md`](../decision/workspace-ts-source-imports.md)).

The server is built on `@monochromatic-dev/mcp-stdio`
(accepted),
in the shape of `package/mcp/mvm` and `package/search-fetch/mcp`.
Its tool input schema is written in `valibot` (accepted),
which `@monochromatic-dev/mcp-stdio` turns into JSON Schema.
Logging,
caught values and thrown errors use `@monochromatic-dev/logger-core`,
`@monochromatic-dev/caught-value-core` and `@monochromatic-dev/or-throw-core` (accepted).
The reviewer is started with `node:child_process` (accepted),
as `package/search-fetch/core/src/gh-process.ts` starts `gh`.
The build and tests follow `package/search-fetch/mcp` (accepted):
`@monochromatic-dev/config-rolldown`,
`@monochromatic-dev/config-typescript`,
`@monochromatic-dev/test-harness-core`,
and a Pants `BUILD` file with the same targets.
Not used (accepted):
`@monochromatic-dev/agent-harness-shared-session-discovery`
and any Claude Code hook.

## The tool contract

The server's MCP name is `advisor`,
so Claude Code names the tool `mcp__advisor__advisor` (proposal from the brief).
The server config carries the same name in `createMcpServer` (proposal).
A package `bin` name is needed for the registration command;
`advisor-mcp` is the proposal,
matching `search-fetch-mcp`.

The tool takes one optional `question` string (proposal from the brief).
The reviewer's model is not a tool parameter:
it is a setting only
(settled,
Q8,
"Setting only,
default fable (Recommended)"),
so the schema has no `model` field and a call that sends one is rejected by the `valibot` schema before dispatch.

The `tools/list` entry asks Claude Code to load the tool without a tool search
by setting `"anthropic/alwaysLoad": true` in the tool entry's `_meta`
(proposal from the brief).
The probe record measured that the calling model reached the probe tool through `ToolSearch`
(record fact),
and the interview record says the passage defining `alwaysLoad` has not been read yet.
The exact field location and key are therefore a proposal with an open probe (see "Unknowns and their probes").
`@monochromatic-dev/mcp-stdio` today has no `_meta` field on a tool definition,
so this needs an extension of that package (recorded from `src/protocol-tool.ts` and `src/server-types.ts`).

One call runs at a time (proposal from the brief).
`@monochromatic-dev/mcp-stdio` already runs tool handlers one at a time in arrival order,
as its README states,
so the serial rule is the framework's existing behavior rather than a new queue.

A cancelled call ends the reviewer's process (proposal from the brief).
`@monochromatic-dev/mcp-stdio` today lets an already-running call finish and withholds its reply,
and passes no cancellation signal to a tool handler
(recorded from `package/mcp/stdio/README.md` and `src/server-tool-call.ts`).
This proposal therefore requires an extension of that package,
or its rejection with a stated reason;
the design review settles it.

## One call from the tool call to the answer

This sequence is the design.
The source labels say which steps are fixed decisions and which are proposals.

1.  Claude Code starts the stdio server as a child process.
    Its environment holds `CLAUDE_CODE_SESSION_ID`,
    `CLAUDE_PROJECT_DIR` and `CLAUDECODE` in both headless and interactive sessions (record fact,
    probe one and the interactive-session probe).
2.  Claude Code sends `tools/call` for `advisor`.
    The request carries `_meta` with `claudecode/toolUseId` and a `progressToken`
    (record fact,
    probe one).
    `@monochromatic-dev/mcp-stdio` validates the arguments against the advertised schema,
    then dispatches the handler (record fact,
    `package/mcp/stdio/README.md`).
    The handler must receive the request `_meta` and a cancellation signal;
    `package/mcp/stdio/src/server-tool-call.ts` passes only the validated arguments today
    (recorded from the source),
    so this is a required extension (proposal,
    open).
3.  The server checks the settings file (settled location,
    Q14;
    keys under "Settings"),
    refuses when the tool is off or the settings are invalid,
    and refuses when the recursion marker variable is present in its own environment
    (adopted,
    recursion guard).
4.  The server finds the calling conversation file (settled method,
    Q1;
    details under "Finding the calling conversation"),
    confirms that the call's `claudecode/toolUseId` appears in it,
    and waits for the record of the call when it does not yet.
5.  The server parses that file into the serialized conversation text
    (settled parser,
    Q4;
    contents under "What the serialized text holds").
6.  The server composes the reviewer request:
    the reviewer system prompt from `@monochromatic-dev/advisor-reviewer-prompt`
    (settled split,
    Q2 and Q15),
    the serialized conversation,
    the optional focus question,
    and any extra reviewer instructions from settings (proposal).
    The probe that answered as a reviewer put the serialized conversation under a heading
    and a focus question after it (record fact,
    probe three).
7.  The server fits the text to the reviewer's limit under "When the text is too large",
    shortening and asking again on a size refusal (carried).
8.  The server starts `claude -p` with the flags under "Starting the reviewer",
    in the caller's project folder (carried),
    with the serialized text on standard input (proposal,
    following probe three).
    It sets the recursion marker variable in the child environment only (adopted).
9.  On a refusal or failure,
    the server tries the next model in the ordered setting list
    (settled,
    Q9),
    keeping one call's deadline across the attempts (proposal).
10. The server reads the JSON result,
    renders the advice,
    then one last line naming the reviewer model,
    the time taken and the tokens used
    (carried).
    On a fallback,
    the result also names why the earlier model did not answer (settled,
    Q9).
    A proposal extends that last line with any unknown record kinds the parser skipped.
11. The server returns the text as a text content block
    (`@monochromatic-dev/mcp-stdio` turns handler output into a result;
    record fact).
    A handler failure comes back as a result with `isError: true`,
    as `package/mcp/stdio/README.md` describes.

## Finding the calling conversation

Always serialize,
and never fork the live session (settled,
Q1).
The owner's answer:

> Fork the live session can't work because the model WILL get confused.
> Always serialize.
> How did you miss that?

The rejected alternative was forking the live session with `--resume` and `--fork-session`,
alone or with serializing kept for subagent callers (settled,
Q1).

The server finds the conversation by `CLAUDE_CODE_SESSION_ID` (record fact,
probe one;
proposal from the brief for the lookup order).
The probe found the session file by looking across the Claude Code projects folder
for a `.jsonl` named after the session id (record fact,
`probe-two-server-source.txt`).
The server then confirms the file by finding the call's `claudecode/toolUseId` in it
(proposal from the brief).
When the id is not in that file,
it searches the project's other session files and subagent files for that id (proposal from the brief).

The server waits for the record of the call before it reads,
because the session file is still being written while the tool runs.
One millisecond into the call the `assistant` record holding the tool call was absent;
fifty-one milliseconds in it was present (record fact,
probe two).
Reading before that record exists would serialize a prefix that lacks the call itself,
and would also fail the toolUseId confirmation.
The wait is a bounded poll on the file named by the session id (proposal).
The bound is a shipped resource limit under rule `LQM`,
so no number is typed here before a measurement or an owner decision (proposal).

A stale session id after `/clear` or a resume is one of the unprobed cases
(record fact,
"What is not known");
the toolUseId search across the project's files is the proposed way to survive it (proposal),
and a probe settles the file layout.

## What the serialized text holds

The serialized text holds what the worker's context holds now (carried):

- after a compaction,
  the summary and what came after it;
- tool results in full;
- thinking where the session file has it;
- the project instructions the session loaded.

The parser of session files is a package of our own (settled,
Q4,
"Write our own parser.").
No search for an existing reader was run in the interview,
and the Agent SDK's `getSessionMessages()` is not used (settled,
Q4).
Its package path is `package/claude-code-plugin/session-transcript` (settled,
Q16).
Details of what it reads are under "The session file parser and the cost-dismissal reader".

A record kind the parser does not know is skipped,
counted,
logged,
and named in the result's last line,
so nothing is dropped silently
(proposal from the brief).
The record kind's name is the parser's own closed name for it;
an unrecognized `type` field is named as the raw type string when printable,
and the count goes into the log record and the last line (proposal).

## When the text is too large

When the serialized text is too large for the reviewer,
the head and the tail are kept around an omission marker,
and a size refusal shortens the text and asks again (carried).
That code is split out of `package/agent-harness-shared/advisor` into `package/advisor/evidence-size` (carried;
settled package,
Q15).

The core's existing behavior is the starting point:
`evidence-shrink.ts` reads the sizes a refusal states through `size-refusal-numbers.ts`
and shrinks the evidence,
inserting `CONTEXT_TRUNCATION_MARKER` (recorded from those source files and the core README).
That code currently imports `truncateContext` from `context.ts`,
which imports `@earendil-works/pi-ai` types,
so the head-and-tail truncation helper and the marker also move into `evidence-size`
to free the shared piece from the Pi dependency (proposal,
following the split reason in Q2).
Both `package/advisor/core` and `package/advisor/claude-code-mcp` then import
`@monochromatic-dev/advisor-evidence-size/ts` (proposal).

The reviewer's context window is read from what `claude -p --output-format json` reports under `modelUsage`,
never typed as a number (proposal from the brief;
rule `OLR`).
Before the first run ever reports it,
the server has no typed window,
so it sends the text and uses a size refusal as the first size it learns (proposal).
Whether a refused run's JSON result still carries `modelUsage`,
and where the context window appears inside it,
is a probe (see "Unknowns and their probes").

The retry after a refusal shares the call's deadline (proposal),
as the core's size-refusal retry keeps the same deadline (recorded from the core README).

## Starting the reviewer

The server starts the reviewer with `claude -p` itself and returns what that run answers
(settled reviewer runtime;
the owner's request and clarification quote `claude -p`).
It runs under the login the calling session uses;
`claude --help` says `--bare` never reads OAuth,
so a subscription login rules `--bare` out (accepted).

Every flag and what it is for:

- `--print`:
  one non-interactive run that prints one answer and exits (record fact,
  probe commands).
- `--model <model>`:
  the reviewer model for this attempt,
  from the ordered setting list (settled,
  Q8 and Q9;
  probe commands).
- `--system-prompt <text>`:
  the reviewer system prompt from `@monochromatic-dev/advisor-reviewer-prompt`
  (carried:
  its own system prompt;
  probe three).
- `--tools ''`:
  no tools for the reviewer (settled,
  Q10,
  "No tools (Recommended)").
- `--safe-mode`:
  carried reviewer start flag (probe two used it).
- `--strict-mcp-config`:
  carried reviewer start flag;
  it keeps the reviewer from loading MCP servers,
  which is part of the recursion guard (adopted;
  probe one,
  two and three).
- `--no-session-persistence`:
  carried reviewer start flag;
  the probe showed the reviewer run left no file in the projects folder (record fact,
  probe one).
- `--output-format json`:
  proposal;
  the probe commands used it and its result carries the answer,
  `modelUsage`,
  timing and token figures (record fact,
  `probe-two-server-source.txt`).

Not flags of the design:

- `--resume` and `--fork-session`:
  rejected with the fork option (settled,
  Q1).
- `--bare`:
  ruled out by the subscription-login dependency (accepted).
- `--max-budget-usd`:
  the probes passed it as their own safety cap;
  no per-call money cap is decided,
  and whether to have one is an owner question (proposal).

The reviewer runs in the caller's project folder (carried),
which the server takes from `CLAUDE_PROJECT_DIR` with the server's working directory as fallback (proposal;
the environment variable is a record fact from probe one).
The serialized text goes on standard input,
as probe three passed it (proposal).
The reviewer answers with its own working folder named in its reply,
so Claude Code tells it where it runs even under `--system-prompt`
(record fact,
probe three).

Reviewer effort is the highest level below `max`,
as the Pi advisor's README gives for its own reviewers (carried).
The mechanism that sets that level on `claude -p` (an option or a settings key)
has not been read from the installed CLI;
reading it and probing it is an open item (proposal).

The recursion guard (adopted) has two parts,
as rule `SPG` requires:

- the reviewer runs with `--strict-mcp-config` and no built-in tools,
  so it cannot call this server again,
  and
- the server sets a marker variable in the reviewer's environment and refuses a call made under that marker.
  The variable name is a proposal;
  its exact spelling is not settled.

## Model choice, fallback and the answer text

The reviewer's model is one setting,
`fable` unless the owner changes it,
and the tool has no model parameter (settled,
Q8).

When a reviewer model refuses or fails,
the setting is an ordered list,
`fable` then `opus` unless the owner changes it,
and the result names the model that answered and why the first did not
(settled,
Q9,
"Fall back,
and say who answered (Recommended)").
Both default names are the owner's values from the interview record;
the probe's `--model opus` answered as `claude-opus-5-5`
(record fact,
probe two),
and the exact alias-to-model reporting is part of the output probe.

The result is the advice,
then one line naming the reviewer model,
the time taken and the tokens used (carried).
With a fallback,
that last line also says why an earlier model did not answer (settled,
Q9).
The proposal about unknown record kinds adds their names and counts to that last line.
The model name comes from the result's `modelUsage` key or the CLI's own reported model;
the exact field is a probe (proposal).

## When the calling model is told to call the tool

The calling model is told to call the tool at three decision points (settled,
Q11,
"At three decision points (Recommended)"):

- before committing to an approach;
- when an error keeps recurring;
- before declaring the task done.

No Claude Code hook is used (accepted:
not used,
any Claude Code hook),
so the server cannot append to the system prompt the way the Pi adapter appends `MAIN_MODEL_GUIDANCE_PREFIX`.
The three points go into the tool description and the server's MCP `instructions`
(the proposal for where;
`@monochromatic-dev/mcp-stdio` supports `instructions` in its server config,
recorded from its README).
The `"anthropic/alwaysLoad"` entry is the proposal for making the tool visible without a
tool search (proposal from the brief).

## Settings

The settings live in one global file under `~/.config/monochromatic-dev`,
and there is no project file (settled,
Q14):

> ~/.config/monochromatic-dev,
> no project file support.

They do not live in the Pi folders (settled,
Q13,
the owner's question "Settings obviously shouldn't live in pi?"),
so `pi-advisor.json` and the Pi settings folders are not read by this server.
The interview record says the other carried items stand but a veto on any of them is still open.

The proposed path is `~/.config/monochromatic-dev/advisor/claude-code.jsonc`
(proposal from the brief;
the directory is the owner's decision,
the file name is not).
Registration is Claude Code's own user-scope server entry,
not this settings file;
it follows `package/mcp/mvm` and `package/search-fetch/mcp` (carried,
with the permission rule that lets headless sessions call it).

Proposed keys:

- `enabled`:
  on or off for the tool (proposal from the brief).
- `reviewerModels`:
  the ordered reviewer model list,
  default `["fable", "opus"]`
  (the list order and defaults are settled,
  Q8 and Q9;
  the key name is a proposal).
- `extraInstructions`:
  extra reviewer instructions appended to the reviewer prompt
  (proposal from the brief).

No deadline key with a number ships until the measurement under "The deadline" is done
(settled,
Q12;
rules `LQM` and `OLR`).
Whether the settings carry a deadline at all,
or the server computes one from the measured value,
is a design-review question (open).
Settings validation uses `valibot`,
as the core's config schemas do (proposal,
following the accepted dependency list's `valibot`).

## What a subagent caller gets

A subagent that calls the tool gets its own conversation reviewed (carried).
The server finds the subagent's conversation by the same `claudecode/toolUseId`
search across the project's session and subagent files (proposal from the brief).
The file layout of a subagent conversation,
whether it sits in the parent session file with `isSidechain` or in its own file,
is an unprobed case (record fact,
"What is not known").
The subagent gets the same tool result shape:
advice and the last line,
and the same refusal rules when settings are off or the recursion marker is present (proposal).

## Pieces split out of the advisor core

`package/agent-harness-shared/advisor` is the shared Advisor core;
its README names its ports (model resolution,
transcript,
theme),
and its pipeline is typed on `@earendil-works/pi-ai` and picks reviewers from a provider registry
(record fact,
core README).
`src/constants.ts` holds `ADVISOR_SYSTEM_PROMPT`,
the truncation marker and the calling model's guidance text;
it imports nothing from Pi,
but one of its types comes from `src/operation-types.ts`,
which does (record fact,
interview record).
Other Pi-free files include `evidence-shrink.ts`,
`size-refusal-numbers.ts`,
`advisor-deadline.ts`,
`config.ts` and `config-schemas.ts`
(record fact,
an `rg` over `src` on 2026-12-20).

Q2 settled the split principle:

> You're supposed to split up even existing packages when you see a const could be useful but is entangled.

This follows rule `XPK` in `AGENTS.md`.
The rejected alternatives were writing the reviewer prompt a second time,
and taking the whole core with its `@earendil-works/pi-ai` peer dependency for one constant
(settled,
Q2).

Two new packages (settled,
Q15):

- `package/advisor/reviewer-prompt`,
  `@monochromatic-dev/advisor-reviewer-prompt`:
  holds the reviewer system prompt and the calling model guidance text from `constants.ts`
  (proposal for the exact file split).
  Imported afterwards by `package/advisor/core` (its operation prompts) and by
  `package/advisor/claude-code-mcp` (its `--system-prompt` argument and its tool description) (proposal,
  from Q2's both-sides rule).
- `package/advisor/evidence-size`,
  `@monochromatic-dev/advisor-evidence-size`:
  holds `evidence-shrink`,
  `size-refusal-numbers`,
  the truncation marker,
  and the head-and-tail truncation helper taken out of `context.ts`
  (proposal for the exact file split,
  from the carried truncation item).
  Imported afterwards by `package/advisor/core` and `package/advisor/claude-code-mcp`
  (proposal).

The Pi and DSH adapters then import `@monochromatic-dev/advisor-core/ts` and the two split
packages only where they need them (proposal).
The core keeps its `@earendil-works/pi-ai` peer dependency for its pipeline;
the MCP server takes neither the core package nor `@earendil-works/pi-ai` at run time
(accepted:
`@earendil-works/pi-ai` is not used at run time).

## The move of the advisor packages

The `search-fetch` move in [`doc/planning/search-fetch-cli.md`](search-fetch-cli.md),
"Layout and rename ledger",
is the pattern:
folder,
package name and consumers move together in one change,
and every generated or hand-maintained place that names the old path moves with them.

The rename ledger (settled,
Q15):

- `package/agent-harness-shared/advisor`,
  `@monochromatic-dev/agent-harness-shared-advisor` becomes `package/advisor/core`,
  `@monochromatic-dev/advisor-core`.
- `package/pi-plugin/advisor`,
  `@monochromatic-dev/pi-plugin-advisor` becomes `package/advisor/pi-plugin`,
  `@monochromatic-dev/advisor-pi-plugin`.
- `package/dsh-plugin/advisor`,
  `@monochromatic-dev/dsh-plugin-advisor` becomes `package/advisor/dsh-plugin`,
  `@monochromatic-dev/advisor-dsh-plugin`.

The tree was searched on 2026-12-20 for the three package names and the three folder paths with:

```sh
rg -l 'agent-harness-shared-advisor|pi-plugin-advisor|dsh-plugin-advisor' .
rg -l 'agent-harness-shared/advisor|pi-plugin/advisor|dsh-plugin/advisor' .
```

It finds the following places outside `doc/`,
each of which changes in the move:

- each moved package's `package.json` (`name`,
  `repository.directory`,
  `homepage`),
  and the two adapter manifests' workspace dependency key on the core package;
- every import of `@monochromatic-dev/agent-harness-shared-advisor/ts` in `package/pi-plugin/advisor/src`
  (eleven files:
  `command-message.ts`,
  `commands.ts`,
  `index.ts`,
  `operation-failure-accounting.ts`,
  `rendering.ts`,
  `run-context.ts`,
  `status.ts`,
  `tool.ts`,
  `types.ts`,
  `verify-host-progress.ts`,
  `verify-host.ts`) and in `package/dsh-plugin/advisor/src`
  (nineteen files:
  `catalog.ts`,
  `command.ts`,
  `config-state.ts`,
  `index.ts`,
  `message-map.ts`,
  `ranking-policy.ts`,
  `ranking-policy.unit.test.ts`,
  `run-context.ts`,
  `run-review.ts`,
  `run-review.unit.test.ts`,
  `session-event.ts`,
  `status.ts`,
  `status.unit.test.ts`,
  `theme.ts`,
  `tool.ts`,
  `tool-value.ts`,
  `tool-value.unit.test.ts`,
  `transcript.ts`,
  `types.ts`);
- `package/dsh-plugin/advisor/cordis.patch.yml`:
  the package row's `name` and the comments naming the package;
- the three package READMEs
  (`package/agent-harness-shared/advisor/README.md` with its name,
  provenance paths,
  moved-module paths and task commands;
  `package/pi-plugin/advisor/README.md` with its name,
  extension paths and task commands;
  `package/dsh-plugin/advisor/README.md` with its name,
  core path and task commands),
  and `package/pi-plugin/advisor/lint-boundaries.md`;
- each moved package's `BUILD` file and the root `BUILD`,
  whose `workspace_invalidation_sources` and `execution_dependencies` list the old
  `//package/...` paths and old relative dependency folders;
- `package/config/pnpr/config.yaml`,
  which lists the three package names and is generated by
  `pants --no-pantsd export-codegen //package/config/pnpr:generate.config`
  (recorded from that package's README;
  never hand-edited);
- `sandbox-deps.json`,
  generated from `pnpm-lock.yaml` by
  `pants --no-pantsd export-codegen //package/monorepo-task/pants-build:write.sandbox-deps`;
- `pnpm-lock.yaml`,
  regenerated with `pnpm install --lockfile-only` after the moves
  and the new manifests,
  with its diff inspected and unrelated drift reported separately;
  the `pnpm-workspace.yaml` `package/*/*` glob already covers `package/advisor/*`;
- `slopo.ignore.txt`,
  whose comment names `pi-plugin/advisor/src/tool-params.ts`;
- `package/pi-shared/extension-verification/src/the-plugin-verifications-that-fake-pi-by-hand.ts`
  and its `README.md` and `doc/` records naming `package/pi-plugin/advisor/src/...` paths;
- package docs naming old paths:
  `package/oxlint-plugin/no-restricted-syntax/doc/lint-suppression-boundaries.md`,
  `package/repository-move/cli/doc/lint/sequential-awaits.md`,
  `package/pi-plugin/rate-limit-fallback/doc/captures.md` (a capture record;
  give it a top-of-record note rather than rewriting the captured text),
  `package/ssg/aquati.cat/TODO.generalize-ssg.draft.md`,
  and `package/linter/monochromatic-lint/doc/a-survey-of-line-breaks-at-no-semantic-boundary/files.txt`
  (a survey input;
  leave it byte-stable and note the move if it is a kept record);
- documentation under `doc/` in these families:
  `doc/planning/` (including `package-category-rebalance.md`,
  the advisor planning pages and their evidence folders),
  `doc/troubleshooting/`,
  `doc/handover/`,
  `doc/decision/`,
  `doc/migration/`,
  `doc/agent/`,
  `doc/research/`,
  `doc/todo/`,
  `doc/audit/` and `doc/artifact/`.

Current docs among these get their paths and package names updated.
Historical records keep their original text and receive a top-of-record note naming the
current value and the move date,
as the move precedent in `doc/planning/search-fetch-cli.md` records;
JSON and JSONL evidence files stay byte-stable.
The interview record and probe record are historical records for path text;
the planning document itself names the new paths.
After the move the same `rg` command must find no old path or name outside those noted records,
which is the check for this step.

## The session file parser and the cost-dismissal reader

`package/claude-code-plugin/session-transcript` is the parser of Claude Code session files
(settled,
Q16).
It reads the JSONL records a Claude Code session writes:
message records,
tool calls and tool results,
thinking blocks where the file has them,
compaction summaries and what follows them,
and the project instructions the session loaded
(carried list for the serialized text;
the parser's job is to make that text).
The exact record schema,
every record kind,
and where the project instructions sit in the file are not established by the interview record;
they are read from installed Claude Code or measured on sessions created for the purpose
(probe,
see "Unknowns and their probes").
The parser must be one linear pass over the file,
with bounded memory per line (proposal,
from rule `RG2` for unbounded input).
An unknown record kind is not silently discarded:
it is skipped,
counted,
logged,
and reported under rule `PP8` (proposal from the brief).

`package/claude-code-plugin/source/src/handler/cost-dismissal/transcript-read.ts`
reads Claude Code session files today,
but only the last 262,144 bytes (`TAIL_BYTES` in that file) and only the assistant's text
and thinking units (record fact,
interview record and the file).
It supports two dialects:
Claude Code message rows and Codex response-item rollouts,
and returns assistant text units plus the rows examined (`readTextUnits`,
`TextScan`).
Under the adopted parser decision,
that reader moves onto `@monochromatic-dev/claude-code-plugin-session-transcript/ts`
where the two overlap:
the JSONL row split,
the tail window drop of a partial leading row,
the non-JSON skip,
and Claude Code message text and thinking extraction (proposal).
The Codex dialect stays in the cost-dismissal reader or moves behind the parser's own dialect boundary;
that choice is a design-review item (proposal,
open).
The cost-dismissal hook's current tests for tail reading and both dialects must keep passing
after the move (proposal;
rule `PKG`).

A second existing Claude Code transcript reader was found while searching the tree:
`package/pi-shared/subagent-driver/src/a-claude-transcript-read-as-the-answers-it-holds.ts`
reads only assistant usage fields from a transcript and deliberately reads no message text.
It is not named in the interview record,
which says no search for an existing reader was run.
Whether it also moves onto the parser's row model is a design-review item (proposal,
open).

## Replacing the built-in advisor

The tool replaces Claude Code's built-in advisor (settled,
Q7,
"Replace the built-in one (Recommended)").
After the tool has passed its checks in a real session,
`CLAUDE_CODE_DISABLE_ADVISOR_TOOL=1` goes into the owner's user settings
(settled,
Q7).
The owner's user settings currently name `fable` as `advisorModel`
(record fact,
a `jq .advisorModel` read on 2026-12-20),
which matches the new default reviewer model (settled,
Q8).

Two dated facts from Claude Code's [advisor page][built-in-advisor-ends] (record fact,
quoted in the interview record):
the built-in advisor is deprecated and turns off on 2027-01-05 UTC for Claude subscriptions
and Console accounts,
and `CLAUDE_CODE_ENABLE_DEPRECATED_ADVISOR=1` keeps it on afterwards.
The new server is therefore the replacement before that date,
and the owner's confirmation settles when the setting is applied (proposal:
after the real-session verification below,
on the owner's decision).

Replacement is verified at the user boundary in a throwaway profile,
not by editing the owner's settings first (proposal,
rule `THR`):
with the disable variable set,
the built-in advisor is absent and `mcp__advisor__advisor` answers (probe,
see "Verification at the user boundary").

## The deadline

No deadline number ships until the reviewer has been run over recorded long sessions and the
limit is set from those runs (settled,
Q12,
"Measure first").
The session had recommended ten minutes,
and the owner chose measurement instead
(record fact,
Q12).

The measurement plan (proposal):

- record long sessions in throwaway profiles,
  covering lengths that reach a compaction summary and lengths that fill the reviewer's window,
  without opening the owner's saved sessions;
  if the owner offers their own recorded sessions,
  an explicit owner decision covers their use;
- run the real reviewer command over each recorded session across the default reviewer models,
  interleaving runs with a same-shape control and reporting the spread before ranking them
  (rules `QNB` and `TVC`);
- record wall-clock time from spawn to JSON result,
  including any size-refusal retry,
  and choose the deadline from the measured spread with the margin stated beside the number,
  as rule `LQM` requires.

Until that number exists,
the server has no shipped deadline of its own (proposal),
and the outer bound is Claude Code's:
its MCP page gives a stdio call with no progress thirty minutes,
and a per-server `timeout` field caps a whole call (record fact,
interview record).
The server's deadline must stay below whatever per-server `timeout` the owner registers
(proposal).

## Verification at the user boundary

Rules `VUB`,
`VB1` and `THR` in `AGENTS.md` govern the checks.

Built-artifact checks (proposal,
following `package/search-fetch/mcp` and `package/mcp/mvm`):
unit tests drive the built `dist/final/node/index.mjs` through its dispatch surface,
covering tool listing,
argument validation,
settings parsing,
recursion refusal,
handle-not-received,
the toolUseId wait,
parser fixtures,
truncation,
size-refusal retry,
model fallback,
the last line,
cancellation,
and a session file that cannot be read.
A test suite for the parser covers every record kind,
compaction,
thinking blocks,
tool results in full,
project instructions,
unknown kinds and the cost-dismissal tail reader.
`pants` tasks run each package's tests and lint;
a package is complete only with its README,
zero lint errors and passing tests over every exported path (rule `PKG`).

At the user boundary (rules `VUB` and `VB1`),
after building and registering the server:
in a throwaway `HOME` with copy-made Claude Code settings and a throwaway project folder,
register the built entry at user scope as `package/mcp/mvm` and `package/search-fetch/mcp` are registered (carried),
with the permission rule that lets headless sessions call it (carried).
Run real `claude` sessions with that profile through the turns before the reported problem:
a headless session that calls `mcp__advisor__advisor` before committing to an approach,
on a recurring error,
and before declaring the task done.
Check the returned text and its last line against the real session's own conversation,
including a call on a compacted session and a subagent call,
and a call with the first model configured to fail so the fallback answer names both models.
Also check a call made under the recursion marker is refused,
and a call with the tool disabled is refused.
Trigger the real host connection rather than only importing the handler;
check responses,
not server startup,
and read the tool list to see whether the tool arrives without a tool search.
`claude mcp list` and `claude mcp get` may report a modern-only server as failed because
of Claude Code's protocol negotiation gate
(`package/mcp/stdio/README.md` and `doc/troubleshooting/claude-code-mcp-protocol-negotiation.md`),
so a healthy check drives the host session itself.

Every state-changing check uses disposable fixtures,
a temporary `HOME` and a throwaway project folder,
never the owner's real sessions,
settings or profile (rule `THR`).
Rejected cases get their own fixtures:
a malformed settings file,
a missing session file,
a missing toolUseId,
and the recursion marker.
Only after those checks pass does the owner's user settings get `CLAUDE_CODE_DISABLE_ADVISOR_TOOL=1`,
and that replacement is then rechecked in the same throwaway way if possible (proposal).

A probe of the MCP connection is needed before any of this:
the probe record's throwaway server saw an `initialize` request naming `claude-code` and protocol version `2025-11-25`,
while `@monochromatic-dev/mcp-stdio` implements only revision 2026-07-28.
The package README and `doc/troubleshooting/claude-code-mcp-protocol-negotiation.md`
disagree about whether Claude Code's in-session connection probes `server/discover` first;
a real session against this server settles it (open probe).

## Unknowns and their probes

Each item states what is unknown and the probe that settles it.
All probes run in throwaway profiles and with sessions created for the purpose (rule `THR`).

- A compacted session:
  what records hold the summary and what followed,
  and whether the serialized text keeps the worker's current context.
  Probe:
  create a long throwaway session,
  trigger compaction,
  capture its file shape,
  turn it into a parser fixture and check the serialized text.
- A session near the reviewer's context limit:
  how truncation,
  the omission marker,
  the size refusal,
  the retry and `modelUsage` behave.
  Probe:
  construct sessions of increasing size and run the reviewer command;
  read the JSON result's `modelUsage` and any refusal text,
  and record the shape of each.
- A Fable caller with a Fable reviewer:
  whether the `fable` alias resolves on this login and what `modelUsage` names it.
  Probe:
  a throwaway session on the Fable model calling the tool with the default list,
  then with the first model made unavailable to see the fallback and its reason.
- A session id made stale by `/clear` or a resume inside one process:
  whether `CLAUDE_CODE_SESSION_ID` still names the file with the call,
  and whether the toolUseId search finds the right file.
  Probe:
  a throwaway interactive and headless session that runs `/clear` and resumes,
  calls the tool,
  and records the environment id and the file holding the call.
- A subagent caller:
  where its conversation is written,
  whether it is in the same file with `isSidechain`
  or a separate subagent file,
  and what its tool call carries.
  Probe:
  a throwaway session whose subagent calls the tool and records the file layout.
- A calling session started with `--no-session-persistence`:
  whether any file exists to read and what the server should return.
  Probe:
  such a session calls the tool;
  the design then chooses a clear diagnostic or refusal instead of silently reading nothing.
- More than one run of every probe:
  run-to-run spread on unchanged input,
  per rule `QNB`.
  Probe:
  repeat each probe and record the spread.
- The MCP protocol connection:
  whether Claude Code's in-session connection reaches this revision 2026-07-28 server through `server/discover`.
  Probe:
  register the built server in a throwaway profile and run a real session.
- Request `_meta` and cancellation delivery:
  `package/mcp/stdio` passes neither today.
  Probe:
  a stdio test against the extended handler checks `claudecode/toolUseId` reaches it,
  and a `notifications/cancelled` stops the spawned reviewer process.
- The `alwaysLoad` field:
  the interview record says the passage defining it has not been read.
  Probe:
  read Claude Code's MCP page section,
  then run a throwaway session and check whether the tool is available without `ToolSearch`.
- Reviewer effort:
  which CLI option or setting carries the highest level below `max`.
  Probe:
  read the installed `claude --help` and its settings schema,
  then run one call and confirm the level from the result.
- Project instructions in the session file:
  whether the session file records them as attachment or system records,
  or whether the server must read the project files itself.
  Probe:
  a throwaway project with `CLAUDE.md`,
  an ancestor instructions file and a tool call;
  inspect the session file and the serialized text.
- The permission rule that lets headless sessions call the tool:
  its exact Claude Code settings syntax.
  Probe:
  a throwaway settings file and a headless session that is allowed to call the tool
  and one that is not.
- The built-in advisor disable switch:
  that `CLAUDE_CODE_DISABLE_ADVISOR_TOOL=1` in the throwaway user settings hides the built-in
  tool in the installed version.
  Probe:
  compare a throwaway session's tool list with and without the variable.
- The deadline:
  measured over recorded long sessions before any number ships (settled,
  Q12).
  Probe:
  the measurement plan under "The deadline".
- A cost cap:
  no decision exists;
  the probes' `--max-budget-usd` was probe-only.
  This is an owner question,
  not a probe.

## Order of work

This order is a proposal.
Each step has one check that shows it done (rule `TKP`).

1.  Move the three advisor packages into `package/advisor` and split `reviewer-prompt` and
    `evidence-size` out of the core,
    updating every place in the move ledger together.
    Check:
    the family's and consumers' build,
    type and unit tests pass,
    `pnpm install --lockfile-only` has run,
    generated files are regenerated,
    and the ledger's `rg` finds no old path or name outside noted records.
2.  Build `package/claude-code-plugin/session-transcript` and move the cost-dismissal
    reader's overlapping code onto it.
    Check:
    the parser's and cost-dismissal's tests pass over both dialects,
    tail edge cases,
    compaction,
    unknown kinds and a partial first row.
3.  Extend `@monochromatic-dev/mcp-stdio` so a tool handler receives request `_meta`
    and cancellation,
    and so a tool definition can carry its `_meta`;
    or record why the design does without either.
    Check:
    its own tests drive a call whose `_meta` reaches the handler and a cancelled call
    that stops work.
4.  Build `package/advisor/claude-code-mcp`:
    settings reader,
    conversation finder,
    serializer composition,
    reviewer spawn boundary,
    model fallback,
    result formatting,
    recursion guard.
    Check:
    its built-artifact tests cover every branch and pass.
5.  Run the environment probes under "Unknowns and their probes" that do not need the built server first:
    session record shapes,
    `modelUsage`,
    effort,
    `alwaysLoad`,
    protocol negotiation,
    permission rule,
    disable switch,
    subagent and compaction shapes.
    Check:
    each probe has a recorded answer and the parser's fixtures and server code reflect it.
6.  Measure the deadline over recorded long sessions.
    Check:
    the measurement record states the spread and the chosen deadline with its margin,
    or the deadline stays unset and the open owner question is recorded.
7.  Verify the built server at the user boundary in a throwaway profile,
    registered at user scope with the permission rule,
    through real sessions:
    three decision points,
    fallback,
    subagent,
    cancellation,
    recursion refusal,
    disabled refusal and unreadable session.
    Check:
    each case's recorded output and last line match the design,
    and `claude mcp get` is not used as the pass criterion.
8.  Apply replacement:
    add `CLAUDE_CODE_DISABLE_ADVISOR_TOOL=1` to the owner's user settings
    on the owner's confirmation after step 7 passes;
    recheck that the built-in advisor is gone and the new tool answers.
    Check:
    a real session lists no built-in advisor and a call to the new tool returns its advice with the last line.
9.  Finish package documentation and the repository checks.
    Check:
    each new or moved package has its README,
    `//:check.files` passes,
    and the affected docs name the new paths.

## Who did what and what remains open

The interview and its probes were done by the Claude Code session that held the interview
(Fable 5.2) on 2026-12-20.
No one has checked them,
as both records state.
The owner's answers are quoted in the interview record;
the design review by another vendor through Pi (settled,
Q17) has not run.
No package has been built or moved and no settings were changed.

This planning document was written by a Pi run on 2026-12-20 from those two records,
with the tree searches and source reads listed in its steps.
It has not been reviewed by anyone.

What remains open before the owner confirms:

- the design review Q17 decided,
  of this document;
- the owner's veto on the carried items Q13 left open;
- the tightened text of rule `EPR` under Q18;
- every probe listed under "Unknowns and their probes",
  including the protocol-negotiation
  and `mcp/stdio` request-context findings;
- the measurement Q12 requires before a deadline number ships;
- the owner's choices on open design items named above (settings key names,
  the settings file name,
  a cost cap,
  and whether the Codex dialect or the subagent-driver reader also moves onto the parser).

[built-in-advisor-ends]: https://code.claude.com/docs/en/advisor#:~:text=turns%20off%20on%20these%20dates
[probe-record]: ../handover/claude-code-mcp-advisor-grilling-evidence/probes-of-the-server-environment-and-the-session-fork.md
