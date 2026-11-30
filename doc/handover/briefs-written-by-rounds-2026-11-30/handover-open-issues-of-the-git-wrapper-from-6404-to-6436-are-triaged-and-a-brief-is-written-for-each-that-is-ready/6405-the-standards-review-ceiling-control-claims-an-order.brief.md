<!-- monochromatic-lint-disable markdown/semantic-line-breaks,markdown/semantic-line-breaks-at-no-boundary -- the brief's header is read by a script, one field each on one line -->
NAME: git-policy-cli-the-standards-review-ceiling-control-claims-an-order-and-not-a-clock
KIND: test
ISSUES: 6405
TITLE: The standards review runner's ceiling control is measured under a starved scope and its claim is an order, or the measured spread is recorded beside it
CPU: 800
MEMORY: 24G
QUOTE: package/git-policy/cli/src/native/standards_review/standards_review_run_tests.rs :: Owner, 2026-11-04, "Silence plus a ceiling (Recommended)": a job that is still running when the ceiling passes is not waited for any longer, though it is working; the runner answers while the job still runs.
QUOTE: package/git-policy/cli/doc/how-to-write-this-packages-code-and-tests.md :: A bound in an assertion holds under this host's load, because other sessions build on it all the time (issue 6405 is a bound that did not).
QUOTE: package/git-policy/cli/doc/how-to-write-this-packages-code-and-tests.md :: A bound that is the control's own wait, rather than the code's promise, is stated as a multiple of the bound the code owes,
QUOTE: package/git-policy/cli/doc/how-to-write-this-packages-code-and-tests.md :: A test waits for a condition with a bound and fails at the bound with what it waited for, never by sleeping for a guess and never without an end.
QUOTE: doc/troubleshooting/git-policy-cli-controls-that-wait-on-a-guessed-bound-or-a-flush.md :: Both are arrangement defects, not product waits: neither control claimed what it measured.
REPORT: the capped runs and what each printed, the measured spread of the wait, whether the claim changed or the spread was recorded, the red and green of the control and of any plant, and what you did not verify
BODY:
<!-- monochromatic-lint-enable markdown/semantic-line-breaks,markdown/semantic-line-breaks-at-no-boundary -- the brief's prose follows -->
## What this is

`package/git-policy/cli` is the Git wrapper this repository runs as plain `git`.
One of its services runs a standards review of a commit in the background:
`src/native/standards_review/` holds the runner,
which runs the review job on a thread of its own and stops waiting for it at a ceiling,
so a review that never answers does not hold the command.
The control the issue names is `the_runner_stops_waiting_for_a_job_at_its_ceiling`,
`src/native/standards_review/standards_review_run_tests.rs:402`,
and its doc states what the runner promises:
"Owner,
2026-11-04,
"Silence plus a ceiling (Recommended)":
a job that is still running when the ceiling passes is not waited for any longer,
though it is working;
the runner answers while the job still runs."

What the issue saw,
in its own words:

> One control of that family still decides on a wall clock on `main` at `ab4834e815`:
> `package/git-policy/cli/src/native/standards_review/standards_review_run_tests.rs`,
> line 252 (in `the_runner_stops_waiting_for_a_job_at_its_ceiling`),
> asserts `waited >= ceiling && waited < ceiling * 20`.
> The line dates from 2026-11-04.
>
> The assertion on line 252 itself has not been seen to fail.

The assertion is at line 418 of that file today,
in the same shape:
it compares the elapsed wait of the control's own thread with the runner's ceiling and with twenty times that ceiling.
The package's own guide already names this defect as a known one:
"A bound in an assertion holds under this host's load,
because other sessions build on it all the time (issue 6405 is a bound that did not)."
The record `doc/troubleshooting/git-policy-cli-controls-that-wait-on-a-guessed-bound-or-a-flush.md` states the cost:
"Both are arrangement defects,
not product waits:
neither control claimed what it measured."

The rest of the issue is a reading,
not a measurement,
and this brief carries it as such:
the upper bound is twenty times the ceiling,
so the risk is small until the starvation is extreme,
and the issue says it is certain only about this one line.

## Your task

One thing:
what that control's assertion should be,
decided by running it starved and measuring what the wait costs there.

1. Read,
   in your worktree:
   the control and `run_contained_in` with the `Containment` it holds,
   so you know what the control waits for and what the runner promises at the ceiling;
  `doc/how-to-write-this-packages-code-and-tests.md`,
   the section "Every wait has a deadline",
   whole;
  and `doc/troubleshooting/git-policy-cli-worktree-copy-stamp-control-wait-on-order-not-time.md`,
   which gives the command shape a starved run of one control uses.
2. Run the control starved:
   one process of the package's test binary,
   in a scope of its own with a `CPUQuota` small enough to starve it and the same `MemoryMax`,
   `TasksMax` and `IOWeight` that record uses,
  a few runs and not dozens.
  Print the elapsed wait each run;
   the guide's rule for a count of runs is the rules of this round.
3. Decide from what you measured:
  - if the control fails or sits near the bound,
    its claim becomes the order the runner promises (the job was ended at its ceiling,
    and the answer names it),
    the way the client controls this family already claims order and not time,
    and you plant the fault that must turn it red:
    a ceiling dropped or never applied,
    so the control fails for the reason it was written for;
  - if it passes comfortably in every starved run,
    change nothing in the assertion and record the measured spread in the control's comment,
    with the scope's values,
    the run count and the time.
    A recorded spread is what the guide asks for:
    "A bound that is the control's own wait,
    rather than the code's promise,
    is stated as a multiple of the bound the code owes,"
    and the comment says which multiple it is and where the spread came from.
4. Read the other controls the issue names and say in your report whether each decides on a wall clock:
  `service/service_review_tests.rs` (the issue read a 30 second bound at line 389) and `landing/service_work_tests.rs` (a 20 second bound at line 726),
  and the name lookup controls of the standards review client,
   which the issue says it did not look at.
  Each of the two lines the issue saw is a hang detector,
   so name what each asserts and whether a starved host can stretch it.
  A control of another module that is the same defect is named in your report and not changed here:
   one issue,
   one brief,
   and that finding is the coordinating session's to hand out.
5. Every sentence `SPEC.md` or `README.md` writes about this ceiling,
   and the notice the runner answers with,
   checked against the claim you settle on,
   and corrected where the measurement shows them wrong.

## What the build has to meet

- The control is shown red first,
  whatever you change:
  with the ceiling dropped and the assertion in place,
  or with the plant you choose,
  it must fail,
  and the red output is in your report (`GFP`).
  A comment-only change is the one case without a red,
  and then the measurement that earns the comment is in the report.
- The control keeps the rule every test of this package keeps,
  and states it where the wait is:
  "A test waits for a condition with a bound and fails at the bound with what it waited for,
  never by sleeping for a guess and never without an end."
- The control's claim names what the runner did,
  not how long the host took:
  the job was ended at its ceiling,
  the answer says the ceiling passed,
  and the call and the figure are in the words the fixture can prove.
- A person sees a review that never answered answered for,
  in one plain line,
  and no command waits for it:
  that stays true,
  and the report says how the control now shows it.
- The package's tasks,
  once each after your last change,
  from your worktree's root:
  `mise run //package/git-policy/cli:native:check`,
  `mise run //package/git-policy/cli:lint:clippy`,
  and the module through `mise run //package/git-policy/cli:native:test:host -- standards_review`,
  naming its `test result` line,
  threaded as the guide says,
  filtered by the module path libtest prints.
  A starved run is a second shape of the same control and does not replace the threaded one.
- A starved run happens in a scope whose bounds are its own,
  and the starvation is the scope's quota alone:
  no load generator,
  and no other session's work counted as the cause.

**How this package's code and tests are written**:
`package/git-policy/cli/doc/how-to-write-this-packages-code-and-tests.md`,
and `.agents/skills/dum-dum-non-ts/SKILL.md`;
read both whole before your first change.

## What your report must say

- the starved runs,
  the scope's values,
  and what each run printed,
  with the elapsed wait each time;
- whether the claim changed or the spread was recorded,
  and the measurement behind the choice;
- the control's red and then green,
  with both `test result` lines,
  and the plant you used;
- each other control of this family you read,
  what it asserts,
  and which of them a starved host can stretch;
- the sentences of `SPEC.md`,
  `README.md` and the module docs you corrected,
  if any;
- what you did not verify,
  and why.
