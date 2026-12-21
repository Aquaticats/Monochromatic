# When a completed result hides work the agent can still do

## Incident on 2026-12-20T19:49:15-05:00

Codex presented the results of a firewall experiment and recommended testing executable attribution.
It could already test that in a disposable VM.
The owner replied,
"Do it, and you're stopping too early, and that's a fault in the stop hook too, and enhance the stop hook too."

The synchronous hook ran and released the reply.
The local verdict for `2026-12-21T00:49:15.055Z` says
`probability 0.53 for work_closed is below 0.6`.
The three ordinarily blocking labels totalled 0.22.
There was no open or declined question.
Codex had no background task registry.

The other answers tell us why the release warranted a second look.

- `pending_duty` chose `active` at 0.45.
- `job_state` chose `owed` at 0.79.
- `surrounding_report` chose `remaining` at 0.92.
- `status_source` chose `actual` at 0.94.
- `ownership` chose `leaves_open_work` at 0.96.
  Its alternatives both describe unfinished work,
  so this question can only choose wording.

## Decision

The [decision function][policy] handles an uncertain `work_closed` separately from a real wait.
It requires the active duty choice,
strong agreement on both an available action and an unfinished report,
and an explicit status answer other than `artifact`.
The strong answers use the existing inclusive `ACT_PROBABILITY` threshold.
Here the active label corroborates the other answers even below that threshold.
A refused answer cannot supply that corroboration.
A question already asked,
a running task or live peer evidence prevents this new block.
Confident completions,
handoffs and other primary labels keep their policies.
No question,
provider request or permission was added.

A block sends the agent back to check the authorized scope.
It grants no authority to publish,
change a live service or choose a user preference.
The same no-progress and continuation-depth guards still apply.
The model sees the proposed reply and can misread an optional extension as an obligation,
or miss an obligation when the primary answer is confidently wrong.

## Checks on 2026-12-20T20:11:31-05:00

Codex wrote the [regression][test] in `66e2c3ffd81`.
The original policy failed with `actual release` and `expected block`.
The decision changed in `e2f861defd4`.
The generated command landed in `e44e24b2e46`.
The controls in `c66d0fadd99` cover the support boundary and refusal of each auxiliary question.
They also check that withholding the wording vote leaves the action intact.

The Pi run `stop-verdict-replay-on-measured-and-finished-controls-2026-12-20` inspected the published controls.
Codex replayed the previous and current decision functions with the same recorded scores.
Neither check sent recorded messages to a provider.

- The [paired observations][observations] contain 1,264 rows across 632 cases.
  Both policies matched 1,248 of the expected actions.
  The original policy reproduced all 1,264 logged candidate actions.
  Of the 222 selected completions,
  10 were below 0.60.
  All 10 reported delivery.
  None exercised the new positive case.
- A separate replay used 1,649 local `typesafe/jev-1.14.0` judgments with supporting evidence
  through 2026-12-21T00:54:55+00:00.
  The old policy matched the recorded action in every row.
  Of 105 selected completions,
  34 were uncertain.
  Only the stop reported here changed from release to block.
  The other rows lack owner judgments,
  so unchanged decisions alone do not establish their correctness.
- Codex CLI 0.179.0 ran the old and current bundles with trusted synchronous Stop commands in private homes.
  A loopback Responses fixture delivered the same recommendation and an offline judge replayed the scores.
  The old command released the first answer.
  The current command produced a `hook_prompt`,
  a second assistant response and a completed turn.
  This checks host continuation with fixed scores.
  It does not predict what a fresh live judgment would say.

Codex checked the shared source package with `lint.types`,
`lint.oxlint` and `test.unit`,
then the executable package with `buildAndTest` through Pants.
The source tests passed including the work,
wait,
quotation,
refusal and uncertain completion cases.
The shared command is used by both hosts.
The new real-host replay was Codex only.

## Proposed clarification to the agent instructions

The owner asked for the hook change.
This record proposes tightening `PX1` in `AGENTS.md` to make the agent's duty explicit.
It does not change the shared rule.

> Take authorized steps unasked,
> including checks you would otherwise recommend next.
> During verification do independent work that leaves its inputs alone.
> Stop at completion or an external blocker.

[policy]: ../../source/src/handler/stop-reminder/situation-action-decision.ts
[test]: ../../source/src/handler/stop-reminder/uncertain-completion.unit.test.ts
[observations]: stop-evidence-observations.csv
