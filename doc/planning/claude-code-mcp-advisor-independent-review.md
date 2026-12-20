# Independent review of the Claude Code MCP advisor design

> Moved 2026-12-20 by the advisor package move into `package/advisor`
> (`doc/planning/claude-code-mcp-advisor.md`);
> paths and names below this note are historical:
> `package/agent-harness-shared/advisor` is now `package/advisor/core`;
> `@monochromatic-dev/agent-harness-shared-advisor` is now `@monochromatic-dev/advisor-core`;
> `package/pi-plugin/advisor` is now `package/advisor/pi-plugin`;
> `@monochromatic-dev/pi-plugin-advisor` is now `@monochromatic-dev/advisor-pi-plugin`;
> `package/dsh-plugin/advisor` is now `package/advisor/dsh-plugin`;
> `@monochromatic-dev/dsh-plugin-advisor` is now `@monochromatic-dev/advisor-dsh-plugin`.

Unapproved and non-final.
This is a review,
not a rewrite,
and it authorizes nothing.
It covers the design [`doc/planning/claude-code-mcp-advisor.md`](claude-code-mcp-advisor.md),
the interview record
[`doc/handover/claude-code-mcp-advisor-grilling.md`](../handover/claude-code-mcp-advisor-grilling.md),
and the probe record
[`probes-of-the-server-environment-and-the-session-fork.md`](../handover/claude-code-mcp-advisor-grilling-evidence/probes-of-the-server-environment-and-the-session-fork.md).
Label:
independent review of the Claude Code MCP advisor design,
2026-12-20T10:18:35-05:00.

## Who reviewed, and how

Reviewed by Qwen4 Max (`qwen-token-plan-individual/qwen4-max`),
a different vendor from the Claude Code session (Fable 5.2,
Anthropic) that held the interview and ran the probes,
which is the independence the owner's Q17 asked for.
No one has checked this review.

What I did:
read the tree with read-only commands,
and ran the repository's Markdown lint and forbidden-strings checks on this file.
I did not run the design,
build anything,
start any model,
or rerun any probe that costs model usage.
Every claim in the findings rests on a file and line I read,
or on a probe or interview record as written;
where a record's own evidence is weaker than its assertion,
I say so.

What I read whole:
the design,
the interview record,
the probe record,
`probe-one-server-source.txt` and `probe-two-server-source.txt` beside it,
the advisor core `README.md`,
`constants.ts`,
`context.ts`,
`evidence-shrink.ts`,
`size-refusal-numbers.ts` and `operation-types.ts`,
the `mcp/stdio` `README.md` and the dispatch sources it names,
`package/search-fetch/mcp/src`,
`package/claude-code-plugin/source/src/handler/cost-dismissal/transcript-read.ts`,
and the three planning documents `generic-category-elimination.md`,
`search-fetch-cli.md` and `claude-subagent-model-restrictions.md`.

What I did not read whole:
the full Pi and DSH adapter sources (I read their READMEs,
manifests,
`cordis.patch.yml` and import lists),
the five Pi advisor precedent records the design weighs (I spot-checked the two owner decisions it leans on),
and the owner's saved sessions,
which the run rules forbid opening.
I read the owner's live Pi and DSH host configuration only for lines naming the advisor packages.

Findings are ordered by how much each would hurt if left.
Each gives where,
what is wrong,
why it matters,
and what would settle it.

## Findings, worst first

### 1. The package move breaks the live Pi and DSH advisors

Where:
the design's rename ledger and step 2 check
(`claude-code-mcp-advisor.md`,
"The move of the advisor packages" and "Order of work" step 2),
against the owner's live host configuration.

The ledger moves `package/pi-plugin/advisor` to `package/advisor/pi-plugin`
and `package/dsh-plugin/advisor` to `package/advisor/dsh-plugin`,
and renames both packages,
but it lists only files inside the repository.
The owner's running hosts point at the old paths and names:

- `/home/user/.pi/agent/settings.json:8` registers the extension as
  `/home/user/Monochromatic/package/pi-plugin/advisor`.
- `/home/user/.dsh/profiles/advisor-fixture-minimal/package.json:5` links `@monochromatic-dev/dsh-plugin-advisor` to
  `link:/home/user/Monochromatic/package/dsh-plugin/advisor`,
  and its bundle patch list names the old package.
- `/home/user/.dsh/profiles/web/pnpm-lock.yaml:12` and `compatibility.json` carry the same old name and link path.

After the move,
Pi loads no extension from the old path and the DSH profiles link a folder that is gone,
so the Pi advisor and the DSH advisor,
which work today,
stop loading.
The step 2 check (family and consumer build,
type and unit tests pass) cannot see this,
because no repository test loads the owner's host configuration.
The precedent the design follows is explicit about this class:
`search-fetch-cli.md`,
"Layout and rename ledger",
migrates
"External host configuration that invokes the old absolute artifact path ... in the same landed change and reported."
The advisor ledger drops that whole class.

What would settle it:
add the owner's Pi settings and DSH profiles to the rename ledger as a coordinated step,
and make the step 2 check load the Pi extension and mount a DSH profile from the new paths before it passes.
The host-config edit is the owner's to approve;
the design should name it,
not leave it implicit.

### 2. The designed server is modern-only, but every probe used a legacy-handshake server

Where:
the design's "The tool contract" and "Unknowns and their probes" (`claude-code-mcp-advisor.md:1625`),
`package/mcp/stdio/README.md` ("Clients this serves"),
and `doc/troubleshooting/claude-code-mcp-protocol-negotiation.md` ("Root cause").

The server is built on `@monochromatic-dev/mcp-stdio`,
which implements only revision 2026-07-28
and refuses `initialize` with `-32601` (`README.md`,
"Clients this serves").
The troubleshooting doc,
extracted from the Claude Code binary,
shows the stdio client defaults to the legacy handshake:
it probes `server/discover` only while the remote gate `tengu_mcp_protocol_negotiation_stdio` is on,
and that gate defaults to off.
With the gate off,
the client opens with `initialize`,
which this server refuses,
so the tool never connects.

The probes' hand-written MCP servers answered `initialize`
(`probe-one-server-source.txt` handles `initialize`;
the probe record,
probe one,
line 49,
records an `initialize` request).
None of them was the modern-only `mcp-stdio` server the design mandates.
So probe four's "whole path ran once from inside a live session" validated a legacy-era hand-written server,
not the framework server that would refuse `initialize`.
The design lists the in-session connection as an unknown with a probe,
but it does not name the gate or its default-off,
offers no contingency (serve both eras versus confirm the gate is on for the owner),
and places the probe at step 6 and step 8,
after the server is built.
Whether the gate is on for the owner is unprobed;
the design must not assume the probes' connectivity transfers.

What would settle it:
move the protocol-connection probe to the first step,
run it with the built modern-only server in a throwaway profile,
name the gate and its default,
and record the decision the repo already faced for `mvm`
(`claude-code-mcp-protocol-negotiation.md`,
"Verified workarounds"):
stay modern-only,
or serve both eras.
The owner's existing modern-only servers connecting in-session would be evidence the gate is on,
but it can flip.

### 3. Q28 backgrounding defeats the advisor's decision-point gating in the main conversation

Where:
the design's "Settings" (`claude-code-mcp-advisor.md:736`) and "The deadline" (`claude-code-mcp-advisor.md:1411`),
against Q11 and Q28 in the interview record.

Q28 sets `CLAUDE_CODE_MCP_AUTO_BACKGROUND_MS` to one minute,
so "a tool call of any MCP server that runs past a minute moves to a background task and the model carries on"
(`claude-code-mcp-advisor.md:740`).
Q11 tells the calling model to call the advisor before committing to an approach,
on a recurring error,
and before declaring done.
For a main-conversation call,
a review that runs past one minute is backgrounded and the model proceeds without the advice,
so the decision point is not gated.
The measured long run took 5 min 22 s (interview record,
"What a long conversation costs"),
so real reviews will routinely exceed one minute.
The design states the Code Mode caveat (code calls wait up to ten minutes) and that the owner has not been told,
but it never states what a backgrounded advisor call means for the advisor's own gating,
and its step 8 verification uses headless sessions,
which never background,
so it cannot observe this.

This is a tension between two settled decisions,
not a reason to relitigate Q28.
What would settle it:
state the calling model's behaviour when an advisor call is backgrounded,
probe one interactive main-conversation call that runs past a minute,
and tell the owner this consequence alongside the Code Mode caveat the record already flags.

### 4. The mcp-stdio extensions risk the serial and cancellation guarantees other servers rely on

Where:
the design's "The tool contract" and "Order of work" step 4 (`claude-code-mcp-advisor.md:1694`),
against `package/mcp/stdio/README.md:169` and `:178` and `src/transport-queue.ts:123`.

To meet Q29 (each call its own reviewer run) and the cancellation proposal,
the design extends `@monochromatic-dev/mcp-stdio` with concurrent dispatch and abort-on-cancel.
But that framework is shared by `package/mcp/mvm` and `package/search-fetch/mcp`.
Its README documents that handlers "run one at a time ... so two handlers can never interleave against a shared backend"
(`README.md:169`),
and that a cancelled running call "is allowed to finish and its reply is withheld" (`README.md:178`),
with the reason "aborting a half-created VM is worse than completing it" (`transport-queue.ts:123`).
`search-fetch/mcp` keeps a bounded `response-store` that the serial queue protects.
A global switch to concurrent dispatch and abort-on-cancel would reverse those guarantees for every server,
including killing an `mvm` VM creation mid-flight on cancellation.
The design does not say the new behaviour is opt-in per server or tool,
and step 4's check tests only the new behaviour;
nothing in the order of work reruns the `mvm` and `search-fetch` tests.

What would settle it:
make concurrency and abort-on-cancel opt-in,
preserving the serial and finish-on-cancel defaults for existing servers,
and add the `mvm` and `search-fetch` suites to the step 4 check.

### 5. Parser and finder behaviours are built and checked before the probes that reveal their record shapes

Where:
the design's "Order of work" steps 3,
5 and 6 (`claude-code-mcp-advisor.md:1683`,
`:1714`),
against "Unknowns and their probes".

Step 3 builds the parser and its check includes "compaction" (`claude-code-mcp-advisor.md:1691`),
and step 5 builds the conversation finder including the subagent file lookup.
But the probes that reveal what a compacted session's records look like,
the subagent file layout,
and the `queue-operation` / `api-request` shapes are listed under "Unknowns and their probes" and run at step 6,
after the build.
The step 3 and step 5 checks can pass on invented fixtures while the real record shapes are still unknown.
The Code Mode probe is correctly first (step 1);
the compaction,
subagent and record-shape probes are not.

What would settle it:
run the record-shape probes before or inside the parser build,
or require the step 3 and step 5 checks to use fixtures derived from those probes,
so a green check reflects real records.

### 6. The interactive-session environment claim overreaches the probe

Where:
the design's "One call" step 1 (`claude-code-mcp-advisor.md:207`),
against the probe record's interactive-session section (line 97 to line 102).

Step 1 states the server's environment holds `CLAUDE_CODE_SESSION_ID`,
`CLAUDE_PROJECT_DIR` and `CLAUDECODE` "in both headless and interactive sessions (record fact,
probe one and the interactive-session probe)".
Probe one measured all three in a headless session.
The interactive-session probe measured only `CLAUDE_CODE_SESSION_ID` in the session's children
(probe record line 102);
it did not measure `CLAUDE_PROJECT_DIR` or `CLAUDECODE` interactively.
The design leans on `CLAUDE_PROJECT_DIR` for the reviewer's working folder (`claude-code-mcp-advisor.md:531`).
The cwd fallback covers a missing variable,
so the mechanism survives,
but the stated fact is broader than the probe showed.

What would settle it:
probe the interactive server environment for all three variables,
or correct the claim to session-id-only for interactive
and rely on the stated cwd fallback.

### 7. The built-in-advisor attachment claim rests on an unverified self-report

Where:
the design's "One call" step 8 and "Starting the reviewer" (`claude-code-mcp-advisor.md:264` and `:541`),
against the interview record's "What that reviewer reported from its own seat" and the probe record line 187.

The design labels it a record fact:
a reviewer run without `CLAUDE_CODE_DISABLE_ADVISOR_TOOL=1` has the built-in advisor attached.
The probe record's only direct measurement is the disabled side:
standard error said "Advisor disabled" (line 187).
The attached side comes from the long run's reviewer describing its own prompt,
which the interview record explicitly labels "a report by a model about its prompt,
not yet checked against a recorded request".
The design acknowledges that caveat for the settings leak,
but still presents the attachment claim as a measured fact in step 8.

What would settle it:
capture the reviewer's actual tool list or prompt with and without the variable in a throwaway profile
(the design's prompt-leak probe can carry this),
and label the claim unverified until that capture exists.

### 8. The cost-dismissal reader is not assistant-only, so the move can change what the hook reads

Where:
the design's "The cost-dismissal reader moving onto it",
against `package/claude-code-plugin/source/src/handler/cost-dismissal/transcript-read.ts:167`.

The design (and the interview record) describe the reader as reading "only the assistant's text and thinking units".
But `claudeUnitsOf` (`transcript-read.ts:167`) applies no `type` or `role` filter:
it collects `.thinking` and `.text` from any row whose `message.content` is an array,
including user rows.
Moving this extraction onto a role-aware parser could silently drop text the hook reads today.
The design's check is that the existing tests keep passing,
but `transcript-read.unit.test.ts` uses only assistant thinking rows and malformed rows,
with no user-row fixture,
so that check cannot catch the behaviour change.

What would settle it:
add user-row and non-assistant fixtures to the cost-dismissal tests before the move,
and decide whether the current role-less collection is intended or a defect to fix separately.

### 9. The move check uses a plain rg that skips hidden directories

Where:
the design's rename ledger check (`claude-code-mcp-advisor.md:1220`),
against `search-fetch-cli.md`,
"Verification plan" post-move gates.

The check is "the same `rg` command must find no old path or name",
and the command is a plain `rg -l ... .`.
Plain `rg` skips hidden directories such as `.github`.
The precedent it follows requires "a hidden-aware search for old names and paths (plain `rg` skips `.github`)".
I verified that today no hidden file outside `.git` names the advisor packages
(a hidden-aware search and the plain search return the same files),
so this is a latent robustness gap,
not a missed file now.
A workflow added between now and the move would be missed by the check.

What would settle it:
make the step 2 check hidden-aware,
matching the precedent it cites.

### 10. The toolUseId confirmation can match a partially written record

Where:
the design's "Finding the calling conversation" (`claude-code-mcp-advisor.md:309`),
against `probe-two-server-source.txt` (`hasAssistantCall`).

The session file is still being written while the tool runs.
The probe's `hasAssistantCall` confirms the call by substring inclusion on raw lines
(`line.includes(toolUseId) && line.includes('"type":"assistant"')`).
A partially written line can contain both substrings before it is complete JSON.
If confirmation is substring-based,
it can pass on a partial line that the parser then skips as non-JSON,
serializing a conversation that lacks the call itself.
The design does not specify that confirmation requires a fully parsed record.

What would settle it:
require a complete,
parseable assistant record for confirmation,
and add a partial-trailing-line fixture.

### 11. The evidence-size split leaves the Pi core's behaviour and the existing part-removal unclear

Where:
the design's "When the text is too large" (`claude-code-mcp-advisor.md:428` to `:429`),
against `package/agent-harness-shared/advisor/src/evidence-shrink.ts`.

The design says `evidence-size` needs a message-level cutter "beside or in place of the character slice",
and that "The Pi core keeps working through whatever it imports from the split package".
"In place of" would change the Pi core's current character-level shrink,
which is settled behaviour,
without an owner decision;
the design should state that Pi's behaviour is preserved unless the owner decides otherwise.
The design also frames the existing code as "only a starting point",
but `evidence-shrink.ts` already removes one whole middle part per size-less refusal (`removablePartChars`),
so Q26's whole-message cutter can build on that rather than start from nothing.

What would settle it:
state that the Pi core's character-level behaviour is preserved by the split,
and build the Q26 cutter on the existing part-removal,
with a characterization test pinning Pi's current output.

### 12. The JSON timing claim cites a probe source that captures no timing fields

Where:
the design's "Starting the reviewer" (`claude-code-mcp-advisor.md:513`),
against `probe-two-server-source.txt` and the interview record's long-run figures.

The design says the JSON result "carries the answer,
`modelUsage`,
timing and token figures (record fact,
probe four and `probe-two-server-source.txt`)".
`probe-two-server-source.txt` captures `usage`,
`modelUsage`,
`total_cost_usd` and `num_turns`,
but no JSON timing field;
its `ms` is wall time the server measured itself.
The long run's 5 min 22 s and 4 min 58 s figures imply the JSON carries timing,
but that run's raw result is not preserved.

What would settle it:
preserve one real `claude -p --output-format json` result's keys,
or capture them in a probe,
before relying on JSON timing.

### 13. The reader inventory misses the stop-reminder transcript reader

Where:
the design's "The session file parser and the cost-dismissal reader" (`claude-code-mcp-advisor.md:1317`).

The design names two existing Claude Code transcript readers (cost-dismissal and the subagent-driver reader)
and leaves their consolidation open.
A third reads the same rows:
`package/claude-code-plugin/source/src/handler/stop-reminder/continuation-depth.ts`,
which the subagent-driver reader's own module doc names.
If the parser package is to become the canonical reader,
the inventory should include it or scope it out explicitly.

What would settle it:
enumerate `continuation-depth.ts` (and the statusline usage readers its doc names) in the consolidation decision.

### 14. The Pi guidance text is Pi-specific and must not become Claude Code guidance

Where:
the design's "Pieces split out of the advisor core",
against `package/agent-harness-shared/advisor/src/constants.ts:110`.

`MAIN_MODEL_GUIDANCE_PREFIX` tells the caller to use `advisor({})`,
to add a `model` argument,
and that requested models outside the eligible scoped set fail.
The Claude Code tool has no `model` parameter (Q8) and a strict schema rejects one.
The design writes new guidance into the tool description and MCP instructions,
which is right,
but it should state that `MAIN_MODEL_GUIDANCE_PREFIX` stays Pi-only,
so it is not reused as Claude Code guidance.

What would settle it:
note in the split that the guidance prefix is Pi-specific and the Claude Code surface uses its own guidance.

## Headings with no finding

Mapping each "What to look for" heading to the findings:

- A statement presented as decided that the record does not hold as the owner's decision:
  no finding.
  I checked every `(settled, Qn)` label against the interview record's "Settled decisions";
  each matches.
- A mechanism that cannot work as described:
  findings 2 and 10 (and 8 for the reader move).
- A probe result read more favourably than the record showed:
  findings 6,
  7 and 12,
  and the probe-era aspect of finding 2.
- A risk to something that works today from the move,
  splits or settings:
  findings 1,
  4 and 8.
- A step with no check,
  or a check that could pass while broken:
  findings 5 and 9,
  and the check gaps named in findings 1,
  3 and 4.
- A contradiction inside the design,
  or between design and record:
  finding 3,
  and the record tension in finding 7.
- Something the design needs and does not mention:
  the contingency and gate in finding 2,
  the host-config migration in finding 1,
  and findings 13 and 14.

## What remains open

This review is one reviewer's reading;
no one has checked it.
It does not resolve the open design items the design itself lists,
and it does not run the probes it recommends.
The owner's confirmation,
and the design review's other findings,
decide what is taken in.
