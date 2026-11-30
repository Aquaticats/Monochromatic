```text
  NAME: git-policy-cli-a-zfs-add-the-route-declines-says-which-check-declined-it-and-why-in-one-line
  KIND: fix
  ISSUES: 6680
  TITLE: An add the ZFS clone route declines after its gate says in one line which check declined it and why, so nobody takes Git's own checkout for a clone
  CPU: 400
  MEMORY: 24G
  QUOTE: doc/decision/cli-git-zfs-start-probe.md :: when the account helper cannot run its check (a host that refuses user namespaces, denies their permissions, or blocks a setup mount), it prints a line naming the refused call and the add goes ahead.
  QUOTE: package/git-policy/cli/SPEC.md :: The dataset name is the gate the route has until plan step 19's one-time migration makes it, so no person meets the route before that step.
  QUOTE: package/git-policy/cli/SPEC.md :: Every other answer refuses that add's managed attach and prints one line:
  QUOTE: package/git-policy/cli/SPEC.md :: A source holding a path the fill's own restore would refuse makes the whole route decline, so that add takes the ladder, whose own failed restore destroys its stage and finishes with Git's own checkout:
  QUOTE: package/git-policy/cli/e2e/README.md :: The arms add worktrees on the step 19 design's layout, which the guest makes rather than finds because the owner's migration has not run, and each arm clears the slot it made, so one guest serves the whole run.
  REPORT: the cause, with the guest that showed it and what the guest answered; the line a person now reads at each way the route declines after its gate; each control red and then green; the guest arm's own result; each record sentence changed and the code line it now matches; what you did not verify, and why
```
BODY:
## What this is

`package/git-policy/cli` is the Git wrapper people and agents here run as plain `git`.
In the main checkout,
`git worktree add` first asks the **ZFS clone route** whether it serves the add.
The gate is the checkout's own dataset,
and the route's other checks come after it:
a source whose copy the route's fill can prove,
and one account-side check of the namespaces the managed attach needs.
An add the route does not serve takes the ordinary route instead,
which is a reflink copy of the ignored state or Git's own checkout of the new worktree.

Which adds the route serves is the project's decision,
recorded in `package/git-policy/cli/SPEC.md` at `:4906` to `:4952`:

```text
The dataset name is the gate the route has until plan step 19's one-time migration makes it, so no person meets the route before that step.
```

The account-side check is the **account companion**,
whose refusals and skips are the owner's answer of 2026-11-20 in `doc/decision/cli-git-zfs-start-probe.md`,
Q-a:

```text
when the account helper cannot run its check (a host that refuses user namespaces, denies their permissions, or blocks a setup mount), it prints a line naming the refused call and the add goes ahead.
```

What issue 6680 saw,
in its own words:

```text
In a guest run of plan step 21's arms on 2026-11-28 at 03:52, one `git worktree add` did not go through the ZFS clone route and nothing said so. The registration Git left carried no lock (`git worktree list` marks the route's registrations `locked`), the clone container held no dataset for it, and the worktree stood on the checkout's dataset: Git's own checkout.
```

and what it wants:

```text
Wanted: the cause found in a guest; and an add the route declines after its gate says so in one line, with the reason, so a person does not take Git's own checkout for a clone.
```

Where that stands on `main` as this branch merged it last (`8bac162990`):

- `package/git-policy/cli/src/native/worktree_clone_add_route/add_route_run.rs:107` is `run_a_zfs_add`,
  and its `None` answers are the ordinary route.
  Four of them come before any gate has passed (`:118`,
  `:121`,
  `:122`,
  and `:124` to `:125`,
  the gate's own answer).
  One comes after it,
  at `:139`:
  the account companion answered,
  and the route gives the add up without a word.
  That is the one the issue names,
  and the file's own doc calls it a route that declines.
- The companion is not silent when it refuses.
  `package/git-policy/cli/src/native/account_companion/companion_lines.rs:164` to `:182` gives each verdict its lines,
  and `package/git-policy/cli/SPEC.md:5013` says the refusal prints one:

```text
Every other answer refuses that add's managed attach and prints one line:
```

  so a companion that refused the managed attach would have said so.
  A companion that answered a pass,
  or a control that ran nothing,
  goes ahead,
  and neither declines the add.
- The route's other decline is the preflight's,
  and it is silent.
  `package/git-policy/cli/src/native/worktree_clone_add_route/add_preflight.rs:177` and `:185` answer `Ok(None)`
  for a source the fill's own restore cannot prove and for one whose shapes could not be read,
  each after a `crate::diagnostic_log::debug` line that a person does not see.
  `package/git-policy/cli/SPEC.md:5058` to `:5062` records the decline itself:

```text
A source holding a path the fill's own restore would refuse makes the whole route decline, so that add takes the ladder, whose own failed restore destroys its stage and finishes with Git's own checkout:
```

So the cause is **not known**,
and the code alone does not decide it:
the guest's own answers decide whether that add met the companion,
the fill's proof,
or a reader that could not read a shape.
The issue warns of the same limit:
it says the companion is the likeliest cause,
and that no record says what a companion answers in a guest with no user manager.
Finding which check declined that add is the first half of the task.

The design behind the companion is `doc/planning/cli-git-zfs-start-probe-design.md`,
"The account companion";
the design's own open items and the route's accepted scope are `doc/decision/cli-git-zfs-worktree-design.md`;
and the step that ends the route's decline,
plan step 16's settle,
is `doc/planning/cli-git-zfs-worktree-implementation-plan.md`.
Read those three before you change what a decline means,
and quote in your report every sentence of them that bears on what a person is told.

## Your task

One thing:
an add the route declines says so,
once,
in one line,
and the line names the check that declined it and what it found.

1.  **Find the cause,
    in a guest.**
    The route's arms are `mise run //package/git-policy/cli:e2e:zfs-step-21-arms`,
    whose page is `package/git-policy/cli/e2e/README.md`,
    section "The step 21 guest arms";
    its driver is `package/git-policy/cli/e2e/zfs-step-21-guest.ts` and the guest's recipe is that driver's own.
    The page says what those arms are,
    in its own words:

```text
The arms add worktrees on the step 19 design's layout, which the guest makes rather than finds because the owner's migration has not run, and each arm clears the slot it made, so one guest serves the whole run.
```

    Name the **local** backend in `MVM_BACKEND` after reading the driver's `--help`, and rent no machine.
    Read the companion's answer out of the guest rather than guessing it:
    its skip line and its refusal line are the two shapes `companion_lines.rs` writes,
    and `git monochromatic-git-policy-cli doctor` prints the same facts without running an add
    (`package/git-policy/cli/SPEC.md:5010` to `:5012`, and `src/native/group_drop_report/`).
    Say what that guest answered, and whether the add the issue saw was that answer or the fill's proof.
    Where a fact can only be had from a machine you may not have, say which one and what you tried.
2.
     **Make every decline after the gate say so.**
    `run_a_zfs_add`'s `None` is today one answer for a route that was never asked and for a route that declined;
    a person sees neither and gets Git's own checkout.
    Make the smallest change that gives the person one line at each decline after the gate,
    naming the check and the reason in words a person can act on,
    and that keeps every route the release serves and leaves as it is:
    no work of yours adds a route or takes one away.
    Say in your report what a person read at each of those points before and what they read after.
3.
     **Say it where a person reads it**,
    which is where the route's own lines go today,
    on standard error,
    in the register the lines already there use:
    the companion's skip and refusal lines and the preflight's own refusals
    are what a person is used to reading from this route.
    A line that would change what a command's output means to a program reading it is a decision you may not make;
    where the route must print to a stream a program reads,
    say why in your report.
4.
     `package/git-policy/cli/SPEC.md` says what the code now does at those points,
    in its own register there,
    and no sentence of it claims more than the code does.

## What the build has to meet

- **Each line has a control shown red first.**
  Drive the route into that decline over a fixture,
  through `run_a_zfs_add` or the function that declines,
  watch the control fail for the absence of the line against the code as it stands,
  and pass once the line is there,
  with the red output quoted in your report.
  The controls that drive the route live beside it (`add_route_run_tests.rs`,
  `add_preflight_tests.rs`,
  `account_companion/companion_parent_tests.rs`),
  and none of them needs a guest.
  Rule `GFP` of `AGENTS.md` binds every control you add:
  it is not a guard until it has been shown to fail.
- **What a person sees afterwards**:
  one `git worktree add` in the guest's layout,
  at the decline you found,
  prints its one line on standard error and then does what it did before;
  the line names the check,
  what it found,
  and the route the slot took instead.
  Quote the line whole in your report,
  with the arm's log line that carries it.
- **Once,
  after your last change**,
  each in its own capped scope,
  in the package folder:
  `mise run //package/git-policy/cli:native:check`,
  `mise run //package/git-policy/cli:native:clippy`,
  and each module you touched threaded,
  with its `test result` line quoted:
  `mise run //package/git-policy/cli:native:test:host -- <module> -- --skip guest --skip _arm_tests`.
  Run also the module of every control that asserts the answer or the words you change,
  wherever it lives:
  search `package/git-policy/cli/src/native` for the sentence or for the declining call,
  and run what the search finds.
  Run the guest arm once and add its log to `package/git-policy/cli/e2e/README.md` as a part of its own,
  headed by what it covers and the clock's time,
  with the commit the guest built.
  No whole container gate and no whole-library run:
  the package's guide says why.

## How this package's code and tests are written

Read `.agents/skills/dum-dum-non-ts/SKILL.md` for the shape a file of this crate takes,
and `package/git-policy/cli/doc/how-to-write-this-packages-code-and-tests.md` for how this package's tests and
fixtures behave,
and read both whole before your first edit.
The guide's rules bind this task where it says a test holds as a thread of one process,
that nothing a test changes may be process-wide,
that every child a test starts is the test's to end,
and that no control writes into this account's cache or home.

## What your report must say

The cause you found,
and the guest that showed it,
with what the guest answered;
what a person read at each decline before and after,
each line quoted whole;
each control red and then green,
with the red output;
the guest arm's own result and the log part you added;
each sentence of `SPEC.md` you changed,
with the code line it now matches;
the sentences of the decision record and the design you relied on,
quoted;
what you did not verify,
and why;
anything you decided that this brief did not decide,
with the way not taken and what each costs.
