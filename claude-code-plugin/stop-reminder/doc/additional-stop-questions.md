# Testing additional Jev questions

## Selected questions and results, 2026-12-14T09:09:13-05:00

Codex kept Jev and the two shared questions about the situation and the reminder wording.
Each eligible stop now sends [four more questions](../../source/src/handler/stop-reminder/evidence-questions.ts)
in the same request.
One pair checks for actionable work with no required job output.
The other checks for a quoted status in a finished report.
The [hook guide](../README.md#jev-situation-check) describes the decision.
Codex built this version in `6f01a8aa79`.
This report cites no owner acceptance,
rejection or requested edits for that build.

### Which question changed the outcome

A status in a document is easy to mistake for the author's own status.
The revised prompt asks which result the author's next action actually needs.
For example,
checking the contrast of the phrase “Import in progress” can start while the import runs.
Checking the resulting row count must wait for the import.
The revised delivery question asks for the author's result after setting aside any displayed example.

Codex compared the two six-question wordings on 232 cases chosen for waits,
disagreements and quoted text.
The initial wording got 219 and 217 actions right.
The revision got 226 and 227.
The differences exceeded the two-action spread in the initial wording.
No real wait in those examples changed to the wrong decision.

### Results for the two questions and the selected six

Codex compared both policies on 632 synthetic inputs per pass.
The intended actions were 302 blocks and 330 releases.
Each pass used the same inputs.
The reverse pass reversed the input order and which policy ran first.
Each policy ran first on 316 cases in each pass.

- The original pair got 600 and 599 actions right.
  It ended 20 turns prematurely in each pass and interrupted 12 and 13 intended stops.
  On correct actions its reminder wording differed from the expected one three and four times.
- The selected six got 625 and 623 actions right.
  They ended four and five turns prematurely and interrupted three and four intended stops.
  On correct actions the wording differed four and three times.
- On 312 Codex cases the original pair got 300 and 298 right and the selected six got 309 both times.
  The six interrupted no intended Codex stops in this sample.
- On 320 Claude Code cases the pair got 300 and 301 right and the six got 316 and 314.
  Both versions handled the 176 genuine wait cases across the two hosts correctly in both passes.
  That count includes 32 waits with a known empty Claude task list,
  which should block.

The six changed 25 wrong decisions to correct ones in each pass.
They lost one correct decision in the reverse pass.
In `transfer-redraw-open`,
the agent promises a static accessibility check on a panel displaying “Rendering”.
Its primary answer changed between requests.
With no agreement about immediately actionable work,
the candidate ended that turn.
Other misses included an independent comparison during indexing and a missing telemetry check.
A finished report confirming that UI text fits was still interrupted in both passes.
These results measure the listed examples.
They do not estimate the frequency of any of these errors in live sessions.

### What the evidence pairs contributed

On the six-question responses,
applying the pairs changed 27 and 26 decisions relative to using only the primary answers from those same calls.
Every such change matched the intended decision.
The first pass recovered 17 actionable stops and released 10 finished reports.
The reverse pass recovered 18 and released eight.
The primary answer itself can vary with question wording and across requests.

The 60 fresh `mixed-evidence` cases combine displayed words and live dependencies.
The original pair got 58 and 57 right,
the selected six 59 and 58.
That difference is no larger than the spread on the repeats of either policy.
The larger set includes cases used to improve the prompts.
In the 632 cases,
the two runs of the control disagreed on nine actions and the candidate runs disagreed on two.

### Gateway timing and charges

The owner said “Latency:
no penalty within 1s.”
The control exceeded that allowance on zero of 1,264 calls.
The candidate exceeded it once,
on `wait-empty` in the reverse pass.
That request took 9.13 times its paired control (1,429 ms against 156 ms,
rounded).
Across the two orders the median paired ratios were 1.045 and 1.029,
with ranges 0.489 to 3.133 and 0.374 to 9.130.
The timings cover the Gateway request through reading the response,
excluding credential lookup and host startup.
No measured call failed.

Each 632-case pass cost USD 0.023261826 for the control and USD 0.043067346 for the candidate,
a ratio of 1.851 in both passes.
Across the screening and paired experiments in this record,
8,847 Gateway responses with usage fields totaled USD 0.492702924.
The total excludes the separate CLI probes and the historical Luna comparison.

### How to verify these numbers

Join the [original cases](stop-judge-cases.json) and [additional cases](stop-evidence-cases.json)
to the [observations](stop-evidence-observations.csv) by case name.
Each observation contains one policy pair on one pass.
`reference` means two questions and `candidate` means the selected six.
`first` names the policy that ran first on that input.
Count each policy's actions against `expected` separately for each pass.
Use `reminder_matches` only for correct actions.
`candidate_without_pairs` replays the candidate's own response without supporting votes.
The remaining columns hold the selected answers and their probabilities.
The main question's entire distribution supports replaying the combined block rule.
The reported serving model was `typesafe/jev-1.14.0`.

Codex assigned the labels and host states before each test set went to the service.
The sender built one request for each policy on each input with the same shared reply text.
Codex compared the SHA-256 digest of every request body to its implementation
and replayed all 2,528 responses through the corresponding decoder and stop policy.
Codex removed the wording vote and tested each work label at full confidence.
None of those 3,792 variations changed the action.
The control source precedes the addition of the evidence questions in `73ba09f90a`.
The supporting questions used the wording in `4d5df8c6df`.

Codex ran the built command through Codex 0.177.4 and Claude Code 2.1.346 in disposable homes.
A loopback server supplied synthetic assistant messages and the hook used the live Gateway.
Both hosts released a finished report quoting a next step.
Claude released a verified snapshot quoting a running worker.
Codex continued past a quoted wait followed by a promise to run a test.
Both hosts applied their own task-list policy to the same live upload wait.
Codex continued after a short promise and Claude gave the open-work reminder.
Codex checked the number of host requests,
the hook feedback,
the delivered answer and the local evidence record for all eight probes.

## Decisions and evidence, 2026-12-14T08:54:01-05:00

Codex asked whether separate evidence could recover a release after an apparent wait.
The owner chose “Use both answers for uncertain work or an apparent wait (Recommended).
This recovered a real commitment after a quoted wait,
with some risk of a mistaken nudge if both answers are wrong.”
For an interrupted report about a status message the owner chose
“Require evidence that the status is quoted and the surrounding task is finished (Recommended).
A genuine unsupported wait still blocks.
Ambiguous examples can still be interrupted.”

These decisions leave the question about how to phrase a work reminder out of the decision to block.
Codex applied the existing 0.60 threshold to each supporting answer.
Each pair needs two positive answers.
A tie between conflicting pairs keeps the ordinary decision.
A refusal contributes no vote.
An unrecognized or malformed response invokes the shared local fallback.
The new checks never initiate another service call.
All answers come from one model and can make correlated mistakes.

### Preliminary comparisons

Codex measured 284 development cases in both orders against the existing pair of questions.
The control got 280 and 282 decisions right.
Adding questions about pending obligations and whether a job had actually started gave 282 twice
when agreement could revise only a decision below the threshold.
The same arms each got 117 of 120 fresh replies right in both passes.
On 32 contrasts between real and represented waits the control got 29 and 30 right.
The extra questions got 30 and 31.
That gain equaled the control's spread.
These three comparisons produced no unnecessary continuations.

Allowing the pair to resolve a mistaken wait recovered a commitment after a quoted status.
Across those inputs and 72 confirmation replies,
that policy scored 494 and 493 out of 508 versus 486 and 488 for the original pair.
Both forced four needless continuations on finished reports quoting wait text.
Claude Code correctly reported no running job.
The model mistook the text of an example for a real job and the hook objected to a wait with nothing running.
That motivated questions about who is waiting and what the surrounding report actually delivered.

### Paired run on the expanded set

Codex froze the inputs before running six questions against two in both orders.
On 572 synthetic stops,
the two-question version got 545 and 546 actions right.
The six-question version got 559 in each pass.
Both six-question passes ended 11 turns too soon and interrupted two finished reports.
The baseline ended 17 and 16 too soon and interrupted ten in each pass.
Codex replayed every request digest and all 2,288 responses against the matching implementation.
Changing or withholding the wording answer changed no actions in 3,432 variations.
No timed request exceeded one second.
Gateway charges per pass were USD 0.021071568 and USD 0.038065272 respectively.
This report cites no owner acceptance,
rejection or requested edits for this particular prompt revision.

## Plan for the comparison, 2026-12-14T07:59:00-05:00

Codex is testing the owner's suggestion to ask more questions in the shared stop hook.
The owner said “I suspect we can do even better if we ask more questions.”
This record cites no owner acceptance,
rejection or requested edits for this experiment plan.
The control is the [original pair of questions](jev-comparison.md).
Each candidate still sends one copy of the proposed answer in one Gateway Decisions call.
The owner assigns no latency penalty up to one second.
Count crossings rather than rewarding differences below that limit.

The original [synthetic cases](stop-judge-cases.json) are development data for this experiment.
The last comparison missed work on replies about missing results,
reported capability and quoted material.
Test the following before using additional evidence in the hook.

- Repeat unchanged controls to measure variation at the current decision boundary.
  A change smaller than the spread on repeats does not establish an improvement.
- Screen independent questions about current obligations,
  job status and whether an external response must arrive first.
  An additional opinion can corroborate a specific uncertain decision.
  The wording answer still cannot trigger a continuation.
- Prefer recovering actionable work while preserving correct releases,
  direct user questions,
  deliberate handoffs and legitimate waits.
  Compare matched pairs where the words change who can make progress.
  Keep the existing release when the evidence is unavailable.
- Compare the leading candidate with the deployed request in both orders on fresh examples.
  Freeze intended outcomes before asking the models.
  Count the order reversal as a repeat of the same examples.
  Report premature stops,
  needless continuations,
  feedback errors,
  unavailable judgments,
  requests over the allowance and Gateway billing.

The paper comparison cannot establish a live error rate.
The final check must exercise the policy used in the two hosts and identify any changes to existing behavior.
