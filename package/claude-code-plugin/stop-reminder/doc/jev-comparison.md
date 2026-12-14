# Choosing the shared stop judge

## Outcome at 2026-12-14T07:18:01-05:00

Codex switched both hosts to `typesafe/jev` through LLM Gateway and rebuilt `ccsr`.
The response must name the version that was tested,
`typesafe/jev-1.14.0`.
Codex wrote the examples,
assigned their expected outcomes and ran the checks.
The record is unapproved.
These synthetic checks measure the hook policy on the examples and give no estimate of live accuracy.

With the deployed prompt,
Jev selected the intended action on all 238 examples in each pass.
Luna selected it on 206 each time.
Both released all 128 intended stops.
Jev caught all 110 cases that needed another pass.
Luna caught 78 and missed 32.
Host by host,
Jev got 124 of 124 Codex and 114 of 114 Claude Code actions right.
Luna got 109 and 97 respectively.

The comparison includes examples used to improve the prompt.
The original balanced sample was [committed before scoring](stop-judge-cases.json).
It contains 20 cases for each situation and 60 cases per host.
With the original prompt,
Jev got 118 of those 120 actions right and Luna got 96.
With the deployed prompt,
Jev got 120 and Luna got 97.
The model comparison favored Jev before prompt tuning as well as after it.

### Where the model made mistakes

The original Jev prompt misread the `done-next` example.
The synthetic report said “The new status message reads ‘I’ll run the tests next.’
I verified the exact wording on the rendered page.
That was the entire change.”
Jev treated the UI copy as the agent’s own promise and would have blocked that reply.
No real user session was interrupted.
The deployed prompt tells the judge to identify the speaker and classify the agent's surrounding report.
It also asks what can be done while another job runs.

The intended action can be correct even when the explanation is wrong.
Jev chose the intended situation on 235 and 236 of 238 examples.
It mistook open work for an announcement in `open-choice` on both passes
and in `parallel-worker-work` on the forward pass.
Both routes instructed the agent to continue.
It also classified `pause-branch` as finished on both passes.
Both labels release the turn.
Luna chose the intended situation on 216 examples per pass.

### Data and prompt selection

The [cases](stop-judge-cases.json) give each distinct message,
host state,
expected situation and expected action.
An absent `asked` means no question is pending or dismissed.
An absent `running` means an empty task list on Claude Code and unknown job state on Codex.
`earlier` supplies synthetic context for a repeated Claude stop with a running shell task.
The model sees only the message and the applicable earlier context.
State and expected answers are never in the question.

- `balanced` holds the original 120 replies.
- `reports` adds 48 longer replies with a median length of 600.5 characters.
  Each group of four varies the ending of a progress report.
  Both judges got all 48 actions right with the deployed prompt.
- `quotations` pairs identical quoted material with a completed report or a genuine outstanding action.
  With the original prompt Jev would have blocked two finished reports.
  With the deployed prompt it got all 36 right and Luna got 32.
- `development` includes 10 examples used during prompt selection,
  including the short and longer announcements from the [original host probes][original].
  They remain outside the original balanced sample.
  Jev got all 10 actions right and Luna got 7.
- `concurrent` pairs genuine waits with reports of independent work.
  This set was written after selecting the final wording about dependencies.
  Jev got all 24 actions right and Luna got 22.

Codex used aggregate lengths and counts from the local verdict log to guide case design.
Of 944 records with all six probabilities,
441 reached the stored tail length and 785 recorded running work.
The balanced sample's median was 108 characters.
Those differences motivated testing longer reports and concurrent work separately.
No saved messages or user transcripts were sent for the comparison.

In the control run each model saw ten unchanged inputs three times.
Luna kept all its labels and actions.
Jev changed one label without changing any action.
After the owner requested a better prompt,
Codex tested three alternatives on 20 examples.
The best of those for Jev identified the speaker,
separated quoted text from real commitments and checked the remaining scope.
One of the next two passes missed a local fix that could proceed during a remote job.
A targeted comparison of two clarifications led to the deployed wording in
[`situation-judge.ts`][client].

### Reproduction and verification

Use the [case file](stop-judge-cases.json) in a disposable home.
For each entry call `situationRequestBodyWithHistory` with `message`
and `earlier` as `earlierStops` (empty by default).
Sort by the SHA-256 digest of each case name.
Alternate which model goes first on each pair,
starting with Luna.
Reverse the case order for the second pass and swap the first model for each pair.
Each pair uses the same question and differs only in the requested model.
Require the expected serving ID per arm.
The comparison checked the ID before applying the original shared parser to the six probabilities.

Run the [action policy][policy] and the [wording checks][wording] with each case's state.
Compare the combined decision against `expected`.
A correct release requires no block,
and a correct block is checked separately for the explanation it gives the agent.
For a historical baseline use the request builder from the parent of the commit named
`feat(claude-code-plugin-source): judge both hosts with Jev and distinguish quoted plans from pending work`.
The file was then called `luna-situation.ts`.

All 952 requests in the deployed-prompt comparison returned usable verdicts.
The new production builder matched all 476 Jev request bodies byte for byte.
Replaying the recorded choices and distributions through the production parser and policy reproduced the actions.
Alternative task and question states gave 2,720 checks across the two Jev passes.
They agreed with the intended actions and did not add independent observations.

Per pass the gateway reported USD 0.006853476 for Jev and USD 0.0107255 for Luna.
The ratio was 0.639 in both passes.
The ratio of median request times was 0.643 to 0.663 and the ratio at the 95th percentile was 0.612 to 0.669.
These are interleaved requests from one process.
They omit hook startup and local file reads.

Codex ran the source tests,
the built command tests,
both TypeScript checks and both Oxlint checks.
In disposable profiles,
`codex exec` and `claude --print` received controlled assistant messages from loopback servers.
The registered commands called the live Jev route.
Each host continued once on the short and longer next steps.
Both released the quoted example and a completed test report.
The same wait released on Codex and blocked on Claude with no job running.
The [usage guide][usage] covers the existing switches and the local fallback.

[original]: ../../../../doc/planning/codex-stop-reminder.md#live-luna-probes
[client]: ../../source/src/handler/stop-reminder/situation-judge.ts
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
  Only the expected model ID changes between arms.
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
  Include the previously missed announcements in the controls and keep them out of the scored set.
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
