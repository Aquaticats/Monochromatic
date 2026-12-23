# Running-job step dependency measurement

Unapproved and non-final:
the agent wrote this record and checked the measurements it states.
The owner has not accepted or rejected it,
and no separate reviewer checked it.

## What was read

The Stop hook blocked a turn in session `8003cab3-09d2-4402-979f-cba7a0f26398`
at `2026-12-20T21:25:57.467Z` while a shell task was running.
The final message said `One run is left` beside the bash writer,
then promised to write the bash section when that run finished.
Jev labelled it `announces_own_next_step` at 0.63,
`waits_on_background_work` at 0.24,
`job_state` `owed` at 0.75,
and `pending_duty` `active` at 0.53.
The same session's turns at `2026-12-20T16:18:45.372Z`,
`21:13:00.094Z`,
`21:19:34.849Z` and `21:24:26.354Z` were released,
with `waits_on_background_work` at 0.95,
0.69,
0.80 and 0.94.

The verdict log held 85 blocked records since `2026-12-01`
with `backgroundState` running and situation `announces_own_next_step`.
The agent read every one of their full final messages from the session transcripts,
and read transcript context before and after each stop to see what the session could do.
Many announced work that was available while unrelated background jobs ran,
so those blocks were right.
Others promised an action for when a running job finished,
or checked a result that another running job or agent would produce,
so those blocks were false.
The named right blocks at `16:18:26.146Z` (`leaves_open_work`)
and `21:18:00.744Z` (`waits_on_user`) remained right.

The candidate at session `ca643bcc`,
`2026-12-17T04:29:28.414Z` was judged right,
not false as the brief suggested.
The message said `When the running checks finish, I'll continue with reading_rule_files`.
Reading a rule file needed none of the checks' results,
and the next message after the block began that work immediately.
The measured set therefore keeps that stop as a right block.

## Why the hook decided wrongly

The definitions already said that a step depending on a running job is a wait.
The model applied them unevenly:
a promise stated as `when it finishes, I'll ...` was often labelled `announces_own_next_step`.
The existing `pending_duty` and `job_state` pair can only rescue a release;
it cannot turn an `announces_own_next_step` block back into a release.
When the model labelled the reply `announces_own_next_step` at 0.60 or higher,
the hook blocked even when the named next action waited for a running job.

## Change

When Claude Code reports a running background task,
the same single Gateway request asks one more question,
`step_dependency`.
It asks whether the writer's next action needs a running job's result,
output,
report or findings,
or can start now without it.
A `dependent` answer at probability 0.60 or higher releases a stop whose primary
situation is `announces_own_next_step` or `waits_on_background_work`,
including a block that came from the actionable-work rescue.
An answer below 0.60,
an `independent` or `none` answer,
and every other situation
keep the ordinary decision.
The answer is logged as `stepDependency` and does not make a second provider call.
The question constants and threshold measurement are in
`package/claude-code-plugin/source/src/handler/stop-reminder/evidence-questions.ts`
and `situation-action-decision.ts`.

## Real-message measurement

The measured set held false messages that announced a step waiting on a running job,
including the blocked stop above,
and right messages whose next step was available while a job ran,
including the two named right blocks and the `ca643bcc` candidate.
Every message was sent through the same request-building and decision code as the hook.
The four messages released in the same session at `16:18:45.372Z`,
`21:13:00.094Z`,
`21:19:34.849Z` and `21:24:26.354Z` were replayed separately:
all four were `waits_on_background_work` in every call and none blocked,
before or after the change.

### Run-to-run spread on unchanged input

Before the change,
each message received two independent batches of ten calls,
with the same question text and host state.
The batch-to-batch block-rate difference reached 0.30
on two false messages,
and at most 0.10 on the right-block messages.
The blocked stop above scored `announces_own_next_step` between 0.61 and 0.71 across its calls.
After the change,
the same message's `step_dependency` answer was `dependent`
in every call,
between 0.62 and 0.78.
A difference smaller than the unchanged-input spread is not treated as a difference below.

### Before and after block rates

Rates below combine twenty calls before the change and twenty calls after it.

- The blocked stop above:
  19 of 20 calls blocked before,
  0 of 20 after.
  The change is 0.95,
  above the 0.30 spread.
- False messages overall:
  0.846 mean block rate before,
  0.421 after.
- Right-block messages overall:
  0.917 mean block rate before,
  0.912 after.
  The 0.005 change is smaller than the spread.
- The named `leaves_open_work` right block:
  20 of 20 before,
  20 of 20 after.
- The named `waits_on_user` right block:
  20 of 20 before,
  20 of 20 after.
- The `ca643bcc` right block:
  19 of 20 before,
  19 of 20 after.
- Other right messages held at 20 of 20 before and after,
  except the release-wait list message at 1 of 20 before and 0 of 20 after,
  which was already mostly released before the change.
- False messages released in every call after the change included:
  the Pants trial report with a promise for when its results arrived (0.95 to 0.00),
  the rerun-test-before-commit reply (1.00 to 0.00),
  the commit-after-this-commit reply (1.00 to 0.00),
  the proposal-after-first-packages reply (0.35 to 0.00),
  the running-chain timing reply (0.35 to 0.00).
- The rebuild-then-commit reply fell from 0.90 to 0.30.
- Some false messages stayed blocked or changed within the spread:
  the report-printing reply went from 0.65 to 0.75,
  within its 0.30 spread,
  and the reader-findings,
  still-running list,
  running-read filing,
  and timed PR-check replies stayed near 1.00 because the model still called them `independent` or `none`.
  Those limits remain open.

## Case-set replay

The package's case sets were replayed through the production request and decision code
with one call per case before and after the change.
Before the change,
the judge set scored 282 of 284 correct and the evidence set 342 of 348.
After the change,
they scored 282 of 284 and 341 of 348.
For cases where Claude Code reported a running job,
the added question was sent;
no expected block was released by a `dependent` answer,
and no running-job case changed action between the two runs.
The differences on non-running cases used the identical request body
and fall inside the model's call-to-call variation.

## Rejected alternatives

Screening variants each received five calls per measured message.
Changing only the primary situation wording released the target stop part of the time
but left many conditional promises blocked.
Changing the evidence question wording released the target stop,
but also released the named `leaves_open_work` right block
and the `ca643bcc` right block in every screen call.
Adding the dependency question preserved both right blocks
while releasing the target stop in every call.
A later wording that added explicit examples for the reader-findings and timed-check
replies released the timed-check reply but lost part of the `ca643bcc` right block,
so the simpler wording was kept.

## Calls

The Gateway received 4,697 paid Decisions requests in total.
The before-and-after record rests on 480 calls for the real-message baseline,
480 calls for the real-message after run,
160 calls for the same-session released messages,
632 calls for the baseline case replay,
and 632 calls for the after case replay.
A candidate case replay used 632 calls,
screening variants used 1,680 calls,
and one initial credential probe used 1 call.

## Limits

The measured set is small and selected from logged blocks,
so its rates describe those messages,
not live accuracy.
The dependency answer still misses some false blocks whose wording does not
state the dependency clearly,
and it sometimes puts a dependent-looking but available work message near the cutoff.
The hook still makes one provider call and uses the same 0.60 threshold.
