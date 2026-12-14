# Testing additional Jev questions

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
The control is the [installed pair of questions](jev-comparison.md).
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
