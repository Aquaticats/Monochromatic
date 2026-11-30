```text
  NAME: git-policy-cli-a-push-plan-given-the-protected-branch-count-is-reported-as-failed-at-that-count
  KIND: fix
  ISSUES: 6723
  TITLE: A push plan the service gave the protected-branch count is reported as failed at that count whatever its last try came back with
  CPU: 400
  MEMORY: 24G
  QUOTE: package/git-policy/cli/SPEC.md :: so a push answered with it is given `PROTECTED_BRANCH_TRIES` tries in all, which the default first pause spreads over two and a half minutes, and is then reported as failed (owner decision, 2026-11-11: "Make the wrapper auto retry on GH006").
  QUOTE: package/git-policy/cli/SPEC.md :: A try the push spent on a stall or an offline failure counts too, since the plan names a try and not a cause.
  QUOTE: doc/planning/cli-git-push-refused-by-the-server-with-gh009.md :: That is a defect against the recorded rule, it is why a `GH006` plan can outlive its count, and it should be filed and repaired whichever answer question 1 gets.
  QUOTE: package/git-policy/cli/src/native/push/push_retry_failure.rs :: return protected_branch_refusal(output).is_some() && try_number >= PROTECTED_BRANCH_TRIES;
  REPORT: what the count now does and what a person reads at it, for each kind of last try; the record version and how an older plan is read; each control red and then green; what you left as a question for the owner, quoted from the records; what you did not verify, and why
```
BODY:
## What this is

`package/git-policy/cli` is the Git wrapper people and agents here run as plain `git`.
After a commit lands,
the wrapper's commit service pushes the branch on its own,
and a push the server refuses is retried on a schedule that doubles its pauses.
One refusal the project gives a fixed number of tries,
`package/git-policy/cli/SPEC.md:11397` to `:11401`:

```text
so a push answered with it is given `PROTECTED_BRANCH_TRIES` tries in all, which the default first pause spreads over two and a half minutes, and is then reported as failed (owner decision, 2026-11-11: "Make the wrapper auto retry on GH006").
```

and the same section says the count is a count of tries and not of causes:

```text
A try the push spent on a stall or an offline failure counts too, since the plan names a try and not a cause.
```

What issue 6723 found,
in its own words:

```text
`out_of_tries` in `package/git-policy/cli/src/native/push/push_retry_failure.rs` (lines 349 to 354) is `return protected_branch_refusal(output).is_some() && try_number >= PROTECTED_BRANCH_TRIES;`, and its one caller is `package/git-policy/cli/src/native/landing/service_work_drains_awaiting_the_due_push_retries.rs` (line 170).

Where the two part: a plan whose try at the count comes back without the `GH006` words (a stall, an offline failure, or a bare `(failed)` refusal) is not reported as failed. It stays on the uncounted schedule and ends only at the first later try the server answers with `GH006`, or when the push lands or the branch moves. So a plan can make more tries than `PROTECTED_BRANCH_TRIES` "in all", and the record never says the service stopped while the later tries keep coming back in another shape.
```

Where that stands on `main` as this branch merged it last (`8bac162990`):

- `package/git-policy/cli/src/native/push/push_retry_failure.rs:401` to `:406` is the classifier,
  and `:405` is the line the issue quotes:

```text
return protected_branch_refusal(output).is_some() && try_number >= PROTECTED_BRANCH_TRIES;
```

  `PROTECTED_BRANCH_TRIES` is at `:129` and is `5`.
- Its one caller is `package/git-policy/cli/src/native/landing/service_work_drains_awaiting_the_due_push_retries.rs:171`
  (`if out_of_tries(text.as_str(), due.attempt + 1)`),
  which prints the stop's words and the server's last words
  and stops trying that branch.
- A stored plan holds three things and no cause:
  `package/git-policy/cli/src/native/push/push_retry_store_plan_record.rs:56` to `:63`
  (the Git directory,
  the newest push item,
  and the number of the try that is due),
  and the record's format version is `1` (`:32`).
  So nothing can say that a plan was born of a `GH006` answer once a later try came back differently.
- The stop's words are `out_of_tries_words` (`push_retry_failure.rs:556` to `:565`),
  whose first sentence says the server refused the last try as an update to a protected branch (`:558`);
  that is false of a last try that stalled,
  was offline,
  or came back as a bare refusal.
  The words' own doc at `:542` to `:544` says they are the push's own count of tries and not a count of refusals,
  so the sentence has to be true of a try refused for any reason.

The project's record decides that this is a defect and not a question,
in the package's own planning page `doc/planning/cli-git-push-refused-by-the-server-with-gh009.md`,
under "Work that is not the owner's":

```text
That is a defect against the recorded rule, it is why a `GH006` plan can outlive its count, and it should be filed and repaired whichever answer question 1 gets.
```

The same page,
at "Part three:
what the last try does,
when the shape is bounded",
weighs the two ways the issue names and prefers the count as a bound,
and the specification's sentence above is the recorded rule the code does not keep.
So the count is the bound,
and that is what this task builds.
The other way the issue names,
correcting the specification's sentence to what the binary does today,
would drop a sentence the project recorded,
so it is not this task's to take:
where that way looks better to you,
say so in your report with what it costs and with the record's sentence quoted.

## Your task

One thing:
a plan the service gave the protected-branch count is reported as failed at that count,
whatever its last try came back with.

1.  **The count decides,
    and the plan carries what the stop needs.**
    `out_of_tries` asks the ended try's words because a stored plan holds no cause.
    The record's own sentence,
    "A try the push spent on a stall or an offline failure counts too",
    says what the code should do,
    and doing it needs the plan to know it was given the counted schedule:
    a field the plan keeps,
    a record version that reads an older plan as it stands,
    and a reading that is what the service asks rather than the ended try's words.
    Designs you weigh before you build:
    the plan stores the cause;
    the plan stores a counted flag,
    or the count it was born with;
    the plan's count and try number alone bound it.
    Say how each works,
    what an older plan file does under it,
    and what it gives up.
    Pick the one the records leave open and say why,
    and where a choice changes what a plan file holds for good,
    state the upgrade cost
    and ask the owner in your report if the records do not settle it.
2.  **The stop says something true of every last try.**
    `out_of_tries_words` claims the last try was refused as a protected-branch update,
    and a plan stopped after a stall,
    an offline failure or a bare refusal was not.
    The words a person reads at the stop must be true of the last try whatever it was,
    must still say what the protected-branch refusal is and what the person can do about it,
    and must keep naming the server's own last words below them:
    those words are what the person acts on.
    A sentence the release prints is a decision's to make;
    where the record does not say what the stop should claim,
    choose the sentence that is true of the slowest case
    and say so in your report.
3.  **Nothing else about the retry changes.**
    The schedule,
    the pauses,
    the rules of the other causes,
    and the trial a plan that has not reached its count makes are as they stand,
    and the specification keeps saying what the code does.
4.  Where the specification's sentences at `:11393` to `:11403` say what the code now does,
    leave them;
    where the code now does more than they say,
    say that in the same place and register,
    and nothing else.

## What the build has to meet

- **The control the issue names,
  red first,
  and the one beside it**:
  `out_of_tries` fed a last try holding `(failed)` after four tries holding the code,
  which today answers false;
  and the whole path through `service_work_drains_awaiting_the_due_push_retries`,
  where a plan at its count whose last try came back as a stall stops and prints the stop's words.
  The controls of a push retry live in `package/git-policy/cli/src/native/landing/service_push_retry_tests.rs`,
  which is `landing::service_work::push_retry_tests`,
  and the one that pins today's behaviour must keep passing or be changed with the code it pins,
  saying in your report which it was and why.
  The classifier's own controls are `push::push_retry_failure::tests`.
  Quote each red output in your report.
  Rule `GFP` of `AGENTS.md` binds every control you add:
  a guard test proves nothing until it has been shown to fail.
- **What a person reads afterwards**,
  for each kind of last try that can end a counted plan:
  the stop's whole line,
  the words below it,
  and the notice the next command shows in that worktree.
  Quote each whole in your report,
  and say what the person's next step is in each case.
- **A plan file an older release wrote** is read and finished by this one,
  not refused:
  say what happens to it,
  with the control or the run that shows it.
- **Once,
  after your last change**,
  each in its own capped scope,
  in the package folder:
  `mise run //package/git-policy/cli:native:check`,
  `mise run //package/git-policy/cli:native:clippy`,
  and each module you touched threaded,
  with its `test result` line quoted:
  `mise run //package/git-policy/cli:native:test:host -- <module> -- --skip guest --skip _arm_tests`.
  A change to a printed sentence or to a classifier is asked by controls in other modules too:
  search `package/git-policy/cli/src/native` for the sentence or for the call,
  and run each module the search finds.
  No whole container gate and no whole-library run:
  the package's guide says why.

## How this package's code and tests are written

Read `.agents/skills/dum-dum-non-ts/SKILL.md` for the shape a file of this crate takes,
and `package/git-policy/cli/doc/how-to-write-this-packages-code-and-tests.md` for how this package's tests and
fixtures behave;
read both whole before your first edit.
The guide's rules bind this task where it says a test holds as a thread of one process,
that nothing a test changes may be process-wide,
that every child a test starts is the test's to end,
and that a bound a control waits for is stated as a multiple of the code's own promise.

## What your report must say

What the count now does,
and what a person reads at it,
for each kind of last try;
the designs you weighed for the plan's record,
the one you built,
what an older plan does,
and what each gives up;
each control red and then green,
with the red output;
the sentence of the specification or of the stop's words you changed,
with the code line it now matches;
any question you left to the owner,
with the record's sentences quoted beside it;
what you did not verify,
and why.
