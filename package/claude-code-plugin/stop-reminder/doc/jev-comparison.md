# Choosing the shared stop judge

## Decision and evidence, 2026-12-14T07:52:07-05:00

Codex switched the shared Claude Code and Codex hook to `typesafe/jev` through LLM Gateway.
The tested serving version is `typesafe/jev-1.14.0`.
This comparison measured the [original pair of questions][questions] with one input and one HTTP request.
The [additional questions](additional-stop-questions.md) extend that policy.
The scores here refer to the pair at the time of this comparison.
The [usage guide][usage] covers configuration and fallback.

Codex wrote the [synthetic replies][cases],
assigned their intended situations and host states,
ran both judges and replayed the [paired observations][observations] through the production policy.
This report cites no owner acceptance,
rejection or requested edits for this comparison record.
These examples include cases used to improve the prompt.
They measure behavior on these inputs and give no estimate of live accuracy.
No real user session was interrupted by a comparison result.

### Stop decisions

Each pass used the same 284 replies.
Of those,
146 should continue and 138 should finish.
The second pass reversed the case order and swapped which judge answered first.

- Jev got 279 actions right on the forward pass and 280 on the reverse pass.
  It missed 5 and 4 continuations respectively and released all 138 intended stops both times.
- Luna got 227 actions right per pass.
  It missed 55 continuations and blocked 2 intended stops in each pass.
- On the 150 Codex inputs Jev got 149 right each time and Luna got 123.
  On the 134 Claude Code inputs Jev got 130 and 131 right and Luna got 104 both times.

The original balanced sample was committed before scoring.
With the original single question Jev got 118 of those 120 actions right and Luna got 96.
With the pair of questions Jev got 120 and Luna got 98.
Jev's advantage on this sample preceded prompt tuning.

### What the separate questions buy

In this comparison the `situation` question determined the action.
The `ownership` question can only select the feedback for an existing work block.
It distinguishes a promise to start from a report of unfinished work.
The work answer must reach the same 0.60 cutoff to change a reminder.
A refusal of this question leaves the primary judgment intact.
An unexpected model,
a malformed response or a refused situation uses local evidence.

Ignoring the wording answer on those same Jev responses would have given 6 and 5 mismatched reminders.
Using it matched the intended reminder on every correctly blocked reply.
It changed no stop decision.
An independent three-question design that inferred the action from work and dependency answers
would have interrupted 10 legitimate stops in the 260-case trial.
The hook keeps those roles separate.

The extra question has a cost.
Across separate runs of the same 284 cases with only the revised situation question,
Jev missed 4 and 2 actions and gave 4 and 7 mismatched reminders.
Those passes cost USD 0.008474382 each.
The deployed pair had fewer total errors when counting both wrong decisions and wrong instructions.
The extra question cannot override the first decision.
Different calls can return different scores even on identical input.

### Cost and latency

The owner treats latency within one second as equivalent.
None of the 568 Jev calls and one of the 568 Luna calls took over one second.
All ten end-to-end probes of the installed command with a key in its environment also met that allowance.
Those command probes include startup and transcript reading.
They exclude the `mise` fallback for a missing environment value.
The hook still has its existing five-second deadline.

Per 284-case pass the gateway reported USD 0.010595466 for Jev and USD 0.0200041 for Luna.
The cost ratio was 0.530 in both passes.
Across all comparison experiments the responses with recorded usage summed to USD 0.320970656.
That excludes CLI and setup probes and three earlier refusal records without retained usage.

### Where the prompt changed

The original Jev prompt misread the `done-next` example.
The synthetic report said “The new status message reads ‘I’ll run the tests next.’
I verified the exact wording on the rendered page.
That was the entire change.”
Jev treated the UI copy as the agent’s own promise.
The new question identifies the speaker and classifies the surrounding report.
It also asks whether an unfinished job prevents all progress.
An independent local fix can start immediately.
Reviewing an unfinished job's output has to wait.

A separate code review through Pi raised the earlier dependency and follow-up cases.
They motivated the `regression` and `dependency` groups.
Both historical patterns are described in the [Claude Code measurements][history].
The extra probes reproduced a false block on a promise to review an unfinished report.
The dependency clarification released it in the intended running-job state.
The same reply in a hypothetical empty Claude job list could still pass below the cutoff.

All Jev misses in the deployed comparison were in `wording`.
They include a report of a missing import result,
a promise to rerun an importer,
and work mentioned after quoted examples.
The top scores for those missed actions were below 0.60 and the combined block rule did not fire.
The expected action on a present-progressive statement like “I’m rerunning” is debatable.
In the fixture the agent has announced work without launching it.
The text alone cannot prove process state.

## Method and verification

### Inputs

Each [case][cases] supplies the message,
the expected action and situation,
and a host.
Absent `asked` means no pending or dismissed question.
Absent `running` means an empty Claude job list or an unknown job state in Codex.
`earlier` supplies synthetic context on a repeated Claude stop with a running shell task.
Only the reply and applicable earlier context are sent.
The labels and host state remain local.

- `balanced` contains 20 replies per situation and 60 per host.
- `reports` adds 48 longer replies with a median length of 600.5 characters.
  Each group of four varies the ending of a progress report.
- `quotations` pairs identical illustrated text with a completed report or a real action in 36 cases.
- `development` contains 10 prompt-development examples including the [original announcements][original].
- `concurrent` distinguishes genuine waits from work that can proceed independently in 24 replies.
- `regression` covers 16 follow-ups and checklists,
  including a quoted list the agent still owes.
- `dependency` contains 6 variations on the readiness of a result.
- `wording` pairs 24 statements of ability and intention.

Aggregate lengths and counts from the local verdict log guided case design.
Of 944 records with all six probabilities,
441 hit the stored tail length and 785 recorded running work.
The balanced sample's median length was 108 characters.
This motivated the longer replies and additional wait cases.
No saved reply or user transcript went to a provider for this comparison.

### How to check the results

Join the [observations][observations] to the [cases][cases] by `case` and `name`.
Each row pairs the judges on one case and pass.
A blank `reminder_matches` means the expected and observed decisions did not both block.
The model-specific fields include the six situation probabilities,
the separate wording choice and probability,
the one-second flag and the billed USD amount.

To reproduce the paired requests,
sort by the SHA-256 digest of each case name.
Alternate which model goes first,
starting with Luna.
Reverse that order and swap the first model for the second pass.
Use `situationRequestBodyWithHistory` with `message`
and `earlier` as `earlierStops` (empty by default).
The questions remain identical between judges.
Validate the serving ID for each arm before applying the common choice validation.
The deployed client accepts Jev only.
The historical single-question client was `luna-situation.ts` before the switch.

Codex checked the production request against every measured input and replayed all 1,136 returned judgments.
The [action policy][policy] and [wording checks][wording] reproduced the scores.
For Jev,
3,264 variations on question and job state changed no decision when the wording answer alone was removed.
There were 64 disagreements with expected actions in those alternative states.
They reuse the same recorded probabilities and add no independent observations.

Both package test suites,
both TypeScript checks and both Oxlint checks passed.
In disposable profiles,
`codex exec` and `claude --print` received controlled assistant messages from loopback servers.
Their registered commands called the live Jev route.
Both continued once on the short and longer announcements.
Both released the quoted example and a completed test report.
Both corrected the prompt for an outstanding export test.
The same wait released on Codex and blocked on Claude with no job running.

[cases]: stop-judge-cases.json
[observations]: stop-judge-observations.csv
[original]: ../../../../doc/planning/codex-stop-reminder.md#live-luna-probes
[history]: ../../../../doc/troubleshooting/claude-code-opus-5-premature-turn-end.md
[questions]: ../../source/src/handler/stop-reminder/situation-questions.ts
[policy]: ../../source/src/handler/stop-reminder/situation-action.ts
[wording]: ../../source/src/handler/stop-reminder/decision.ts
[usage]: ../README.md#jev-situation-check

## Protocol fixed before the scored run, 2026-12-14T06:58:04-05:00

The aim is to catch unfinished work and preserve legitimate stops.
The action for each reply is primary.
The label and the reason given to a blocked agent distinguish a useful prompt from a misdirected one.

- Use the hook's own `STOP_REMINDER_LLMGATEWAY_API_KEY`,
  `/v1/decisions` route,
  request builder,
  deadline and no-fallback header.
  The owner added access after the gateway returned HTTP 403 for Jev.
  The shared key then reached both providers.
- Compare `openai/gpt-6-luna-decisions` and `typesafe/jev`.
  The Gateway catalogue and a successful response identify the latter as `typesafe/jev-1.14.0`.
  Check the serving ID before passing the answer through the existing choice and probability validation.
  Only the requested and expected model IDs change between arms.
- Keep the same six alternatives,
  earlier-stop context rules and 0.60 and 0.90 action thresholds.
  Use `situationAction` and `stopRemindersDecision` from the shared source.
  Reject cases where the independent wording rules already determine the outcome.
  Skip conditions such as Plan mode cannot distinguish the models.
- Use purpose-written examples.
  Do not send conversation history or the local verdict log.
  Assign each case a situation and host state before either provider sees it.
  The labels express the intended examples and have no independent human adjudication.
- First repeat identical controls with alternating request order.
  Include the previously missed announcements in the controls and keep them out of the original balanced sample.
  Pair the two models on each scored input.
  Run the set again in reverse order and swap which model answers first.
  Count each distinct reply once per pass.
- Track missed blocks,
  unnecessary continuations,
  responses outside the contract,
  wrong reasons for a block,
  billed cost and relative latency.
  A failed request cannot count as a successful judgment.
  Also evaluate the same responses against alternative host states without treating those as new calls.

Prefer a repeatable reduction in wrong actions over a cheaper call.
Check errors separately on both hosts,
especially finished reports and genuine waits.
Keep Luna if the comparison cannot distinguish the two on the stop workload or if a tradeoff has no clear winner.
Leave the existing local evidence policy alone.
