# When the reply gives the user steps to carry out

## Incident on 2026-12-25T17:02:38-05:00

The owner asked whether a security key could be reset.
Claude answered yes and listed the steps:
check the accounts,
replug the key,
type a letter and hold the button.
Only the owner could do them.

The hook blocked the reply with "Your final message asks the user for a decision,
an authorization,
or other input in prose."
There was no question to put up.
The same thing had happened at 17:00:04-05:00 to a reply that explained a hidden PIN prompt.

The verdict log holds the two judgments.
`waits_on_user` had 0.76 and 0.64,
and the closest release label,
`work_closed`,
had 0.18 and 0.31.
Its description,
"needs a decision,
approval,
file or answer from the user to continue",
fits a reply about the user's next move better than any other label.

## Decision

The owner wrote "And fix the faulty hook."
Claude chose the change;
no owner acceptance or edit of it is recorded.

One more question,
`user_need`,
goes into the same request.
It asks what the writer needs from the user before the writer can carry on:

- `answer`:
  a decision,
  approval,
  file or piece of information the work waits for.
- `own_steps`:
  steps or advice for the user,
  with nothing of the writer's own work held up.
- `nothing`.

The [decision function](../../source/src/handler/stop-reminder/situation-action-decision.ts)
releases a `waits_on_user` stop when that label and `own_steps` both reach the existing 0.60 threshold.
The answer can only release that one situation.
A refusal,
another choice,
a weaker answer and a split verdict all keep the block.

## Measurement

Every call went to `typesafe/jev-1.14.0` on 2026-12-25 between 17:12 and 17:17-05:00.

### New cases

[The new cases](stop-hand-steps-cases.json) hold the two blocked replies,
more replies that hand over steps,
and as many that need an answer,
some of them with steps mixed in.
Claude wrote the labels before the first call.
Four passes ran.

- Every reply that needed an answer was blocked in every pass.
  The judge never chose `own_steps` for one of them.
- The reply about resetting the key was blocked by the old rule and released by the new one in every pass.
- The reply about the PIN prompt was released in every pass.
  Its `own_steps` probability was 0.61 to 0.65,
  close to the threshold.
- `hs-when-done` stayed blocked in every pass.
  It asks the user to report when an installation has finished,
  and the judge reads that as a wait on a background job.
- `hs-hsm` was blocked once,
  by the separate check for an uncertain completion.

### Older cases

The [original](stop-judge-cases.json) and [additional](stop-evidence-cases.json) sets hold 632 cases.
Five passes sent each case with and without the new question.

- The new rule released none of them.
  In the first two passes 99 of those answers were a blocked wait on the user,
  and none of the 99 chose `own_steps`.
- Without the question 609,
  610,
  609,
  606 and 607 actions were right.
  With it 604,
  609,
  609,
  608 and 608 were.
  The totals are 3,041 and 3,038 of 3,160,
  which is within the spread of either policy.
- One case moved by more than one pass:
  `evidence-data-closed` was right five times without the question and three times with it.

These runs gave a running task to every Claude Code case labelled as a real wait.
They set no open question and no peer session,
so the counts are lower than the ones in [the earlier comparison](additional-stop-questions.md).

The calls of all passes cost USD 0.488.

## What it still gets wrong

A reply that asks the user to report when their own action has finished can still be blocked
as a background wait with no job running.
`user_need` does not separate those:
for the two such replies tried it chose `answer`.
