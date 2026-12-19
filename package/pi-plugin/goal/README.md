# @monochromatic-dev/pi-plugin-goal

Private repository-owned Pi extension that keeps one explicit objective active
until private independent review accepts finalized work.
It is a stop hook,
not a task list,
background worker,
interruption manager,
or unrelated-tool policy.

## Pi dependency trust

PJX:
Minimize Pi dependencies,
including in Pi and DSH integrations.
Pi's dependency hygiene and code quality have not been cleared for high trust.

## Command contract

Start or replace active objective:

```text
/goal <objective>
```

Clear current goal record:

```text
/goal clear
```

Bare `/goal` and removed `status`,
`edit`,
`pause`,
`resume`,
and `--tokens` forms return usage diagnostics.
Starting another objective immediately supersedes active or terminal state without confirmation.
Objectives are trimmed and limited to 4,000 characters.
Put longer instructions in file and reference its path from objective.

Goal completion is not a primary-model tool.
Primary model receives only exact user objective and actionable task-level remaining work.
It does not receive goal generation identifiers,
reviewer identity,
verdicts,
or stop-hook protocol.

## Persistence and settlement

Goal events are branch-local Pi custom entries outside model context.
Extension reconstructs state from selected active branch only.
Restoring or navigating into active state rotates private generation identifier
but does not automatically start work.

Task kickoff and continuation are extension-authored custom messages,
not human messages.
Their model-visible content contains only objective or direct remaining work.

After Pi fully settles,
extension starts at most one private review when exact generation remains active,
Pi is idle,
no human steering or follow-up is pending,
no live `@aliou/pi-processes` process is observed,
and run was not aborted.
Pi-owned retries and overflow compaction finish before this decision.
A live process leaves goal active but suppresses goal-owned review.
Process completion alerts retain their configured turn behavior,
so goal does not poll or override process notifications.

An explicit user stop suppresses goal-owned review and continuation
even when the stop lands after the last `agent_end`,
such as during retry backoff or overflow compaction.
When a stop lands while a settlement review waits,
its stop signal cancels the review and no verdict is applied.
The goal stays saved and active.
Background processes observed live at the stop are named to the user and left running.

Human decisions use Pi's `ask_user_question` tool inside primary run.
That tool blocks until user answers or cancels,
so settlement review does not need separate blocked-on-user state.
Reviewer prompt follows session mode:
only the terminal UI can reach a user,
so in RPC,
JSON,
and print sessions reviewer never directs primary model to ask a user.
In every mode,
hard,
unsolved,
or unfinished work gets one concrete next attempt that differs from attempts already shown,
never an instruction to stop,
explain impossibility,
or request another task.

## Private independent review

Primary model cannot approve its own finalized output.
Extension selects highest expected-cost authenticated model in effective Pi scope
after excluding active primary model.
Complete reviewer attempt uses forced structured output,
bounded direct-JSON retries,
a refusal for size answered by shorter evidence,
and ten-second timeout.
When candidate fails transport or contract validation,
up to two distinct fallback candidates run concurrently and first valid verdict wins.
A valid denial does not trigger another reviewer.

Review sends exact objective and active-branch session evidence recorded after current goal started
to another configured model provider.
This may incur provider cost and may disclose post-goal prompts,
assistant text,
and finalized tool results to that provider.
Extension does not send pre-goal history,
custom goal state entries,
or abandoned-branch history.
Oversized evidence is deterministically truncated and disclosed to reviewer.

Private verdict is binary:

- approval records terminal completion without another primary-model response
- denial injects only contracted task-level `remaining_work` and starts one guarded continuation

There is no arbitrary denial cap.
Goal continues until approval,
user abort,
or `/goal clear`.

Approval appends durable TUI-only `Goal complete` entry excluded from model context.
Expanded entry shows reviewer identity,
approval rationale,
attempted reviewer identities,
and evidence-truncation status.

When every configured reviewer attempt fails:

- TUI mode opens one combined `Accept` or `Reject [optional reason]` dialog.
  Escape does not settle it.
- RPC,
  JSON,
  and print modes terminate goal as `review_unavailable` without another turn.

## Reviewer budget read from its owners

The review reads its output reserve from the candidate model's own published cap,
and it reads its character budget from pi's own token estimator.
Both figures fall under rule `OLR`,
and the answer that placed them there is
`doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md`,
"Whether our own reserves count as typed limits".

- Output reserve and request limit:
  the candidate's `maxTokens` in the model record pi holds for it,
  which is `Model<Api>.maxTokens` in `@earendil-works/pi-ai` `dist/types.d.ts`.
  `buildBudgetedGoalReviewPrompt` reserves that many tokens of the window,
  and returns the same figure as `maxOutputTokens`.
  So the request asks for exactly the cap its own reserve was sized from.
- Token estimate:
  pi's own `estimateTextTokens`,
  from `@earendil-works/pi-ai` `dist/utils/estimate.js`.
  It counts UTF-16 code units,
  and rounds up once at its own figure of 3.5 characters per token.
  `maximumTextCharactersForTokens` reads the evidence budget from that estimator,
  through `@monochromatic-dev/agent-harness-shared-model-selection`.
  This package therefore holds no characters-per-token figure.
- Framing:
  counted,
  not reserved.
  The framing is the rubric,
  the objective claim line,
  and the forced verdict tool.
  `buildBudgetedGoalReviewPrompt` takes pi's `estimateTextTokens` of that text.
  It takes them off the candidate's window beside the cap.
  No figure is typed for it.
  Nothing is reserved for a provider's share of a request.
  The owner's answer of 2026-11-30 decided this,
  under the heading "The 256-token allowance of the goal reviewer and the advisor".
  The framing allowance it replaced is gone.

A candidate whose record publishes no positive finite cap is passed over.
So is one whose cap and counted framing leave no room.
Each pass-over writes one diagnostic line naming the candidate and the reason.
The next candidate is then tried.
The review never falls back to a typed reserve,
so a model whose cap fills its whole window cannot review at all.

## After a provider refuses a request for its size

A provider counts tokens with its own tokenizer,
and holds a window of its own,
so a request this plugin counted as fitting can still be refused for its size.
`src/review-refusal-shortening.ts` answers that refusal by shortening the evidence,
and asking the same candidate again.
That happens inside the attempt's single ten-second deadline:

- by the refusal's own figures,
  where it names a ceiling and the size it counted,
  read at the ratio that counted the request.
  The room those figures allow is then the room the next request takes.
- by the evidence's own oldest entry,
  where it names no figure the plugin can use.
  That is the same cut the transcript already discloses as an omitted entry.

Only evidence shrinks.
The rubric,
the objective,
and the claim line are copied from the refused request.
The transcript then says older evidence was left out.
Each shorter request must fit fewer tokens than the one refused,
so the asking again ends.
Either a provider accepts a request,
or no evidence is left.
The attempt's own no-room failure then names the model,
and what the provider answered.

Which refusal shapes this account's providers give,
with or without figures,
is recorded in `package/pi-plugin/rate-limit-fallback/doc/captures.md`.
It is recorded too in the planning page's entry for the two plugins' reserves.

The evidence room each candidate on this account had before this change,
and has after it,
in tokens and in characters,
stands in [the planning page's evidence][goal-budget-evidence].

[goal-budget-evidence]: ../../../doc/planning/every-typed-limit-someone-else-owns-in-the-pi-packages-and-how-each-would-be-read-from-its-owner-evidence/evidence-room-before-and-after-2026-11-30.md

## Local installation

Build and verify before changing global Pi settings:

```bash
pants --no-pantsd export-codegen //package/pi-plugin/goal:build
pants --no-pantsd export-codegen //package/pi-plugin/goal:lint.types
pants --no-pantsd export-codegen //package/pi-plugin/goal:lint.oxlint
pants --no-pantsd export-codegen //package/pi-plugin/goal:test.unit
pants --no-pantsd export-codegen //package/pi-plugin/goal:verify.extension
pants --no-pantsd export-codegen //package/pi-plugin/goal:verify.pi-runtime
```

Inspect global package settings before migration:

```bash
pi list
```

Retired source was already absent from observed global settings on 2026-07-17.
For that confirmed state,
skip removal and install only repository package.
Unreferenced package directory can remain under Pi global npm directory without being active.
Do not delete installed-package directories by hand.

If `npm:@narumitw/pi-goal` is listed on another machine,
close running Pi processes and back up `~/.pi/agent/settings.json` before replacement.
Remove only that source while Pi is stopped:

```bash
pi remove npm:@narumitw/pi-goal
```

Install globally from this checkout:

```bash
pi install /var/home/user/Monochromatic/package/pi-plugin/goal
```

Run `pi list` again.
Repository path must appear once,
`npm:@narumitw/pi-goal` must be absent,
and every unrelated package entry must remain unchanged.
Restart Pi after package settings change so no previous extension runtime remains loaded.

Do not use `pi install -l` or edit project-local `.pi/settings.json`.
All state-mutating verification uses disposable agent directories and session files.
See [`doc/troubleshooting/pi-goal-pending-completion-message-omission.md`][goal-troubleshooting]
for retired completion-tool failure and source trace.

## Rollback

Remove only repository package:

```bash
pi remove /var/home/user/Monochromatic/package/pi-plugin/goal
pi list
```

Restart Pi after removal.
For confirmed pre-migration state,
this restores package-free goal configuration while preserving unrelated global entries.
It does not restore retired command behavior.

Reinstalling `npm:@narumitw/pi-goal` restores package with goal-owned `tool_call` blocker
and is not supported rollback.
For isolated diagnosis only,
install it explicitly,
reproduce in disposable session,
then remove it again:

```bash
pi install npm:@narumitw/pi-goal
pi remove npm:@narumitw/pi-goal
```

[goal-troubleshooting]: ../../../doc/troubleshooting/pi-goal-pending-completion-message-omission.md
