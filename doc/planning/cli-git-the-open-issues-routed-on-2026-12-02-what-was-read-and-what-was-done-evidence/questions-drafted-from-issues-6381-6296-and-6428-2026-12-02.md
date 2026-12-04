# The questions the owner is owed from issue 6381, the merge of issue 6296 and issue 6428

**Unapproved and non-final.**
The owner declares completion.
This draft decides nothing.
It was written by an agent reading `main` for the coordinating session to put to the owner.

Read from 2026-12-02T19:07:38-05:00 in the worktree
`pi-survey-the-questions-the-owner-is-owed-from-the-survey-of-issue-6381-the-merge-of-issue-6296-and-the-survey-of-issue-6428`,
made from `main` at `f567db1f02` (2026-12-02T18:48:03-05:00),
which was `origin/main` when the reading began.
`origin/main` kept moving while this draft was written,
and it was merged again at every move,
as a fast-forward that adds no commit of this branch.
The reading stands at `a272d9b9fb` (2026-12-02T20:55:31-05:00),
the last of those merges.
Each merge grew `package/git-policy/cli/SPEC.md` and `package/git-policy/cli/README.md` above the passages this draft quotes,
which is why their line numbers moved;
the words at each cited line did not,
and `keep/quote-check.log` compares every one of them with its file at that tip.
`git diff --name-only f567db1f02 a272d9b9fb` names nothing under `package/mpm-shadow`,
`package/cargo-shadow`,
`mise.toml`,
`package/monorepo-task/core-exec/src/daily-update-plan.ts` or the stage-claim reaping,
and its only change in `worktree_process_inside.rs` is three doc lines below every line cited here,
so no verdict rests on anything the merges changed.
`keep/commands-and-dates.log` holds the commands and their answers.
Nothing was built,
run or changed:
no `cargo`,
no `mise run`,
no test,
no container,
no guest,
no rented machine,
and no probe.

Sources read whole:
the finished survey of issue 6381 (its report and its rule-by-rule table),
the finished survey of issue 6428 (its report,
its entry 8 and the sections around it),
the merge message and branch of `0cbbc41348`,
the round's record on the issue 6296 branch,
`package/git-policy/cli/SPEC.md` at each line cited,
the mpm-shadow records under `doc/decision/`,
`doc/handover/questions-for-the-owner.md` searched for each subject's words,
and the issues 6381,
6296 and 6428 with `gh issue view <n> --comments`.

Every file this draft cites is cited at a path in the worktree,
except a branch file,
which is named with the commit it was read at.
A quotation is a fenced `text` block whose first line is its citation,
`# <path>:<first>-<last>`,
and the lines after it are those lines of that file;
`keep/quote-check.log` is the output of the script that compared every block with its file.
A quotation from an issue is a block quote whose source line names the issue,
because an issue has no path in the worktree to check against.

## Counts

Six subjects.

- Needs a question:
  three.
  6381's carrier for the removal pass,
  6296's copy-stage arm,
  6428's entry 8.
- A record already answers it:
  two.
  6381's control group around a launched program (rule 5),
  and 6381's launcher refusing an unfinished `current` with words (rule 6).
- No decision is owed now:
  one.
  6381's own removals on the install's waiting path.

Counted by reading each section's verdict line (`rg '^### Verdict' questions.md`),
not by the surveys' own lists of what was open.

## How to read a section

Each subject has one section,
in this order:
the verdict,
the age check,
the question as the owner would read it,
the facts and their sources,
whether a real run has met the state and what is lost,
the options with a ranking,
and what could not be sourced.
A section that needs the owner holds all of those.
A section a record answers holds the record's lines and the work that follows from it,
and drafts no question and no options,
because offering a choice the record has already made would put the same decision twice.
A section where no decision is owed holds the rule or the measurement that decides it next.
The survey of each issue is another agent's reading:
no fact here rests on it without its own source in the repository or the issue.

One thing the surveys' lists carry that no section here asks:
the 6381 survey's "What is the owner's to decide" names rule 5 and rule 6 as open.
Both were answered on 2026-11-15,
and the sections below quote the answers.
That is why six subjects give three questions and not five.

## Issue 6381, decision 1: what carries the removal pass when nobody asks

### Verdict: needs a question

### The age check

The answers this subject rests on,
each with whether `main` changed what it speaks of after it.

- The owner's "auto cleanup" of 2026-11-13 (`doc/decision/mpm-shadow-and-cargo-shadow-clean-up-after-themselves-owner-answers-2026-11-13.md:17-23`).
  Nothing on `main` implements it:
  `rg --line-number 'SIZE_BOUND|AGE_FLOOR|WORK_LIMIT' package/mpm-shadow/cli/src` answers nothing,
  and no task or timer runs `prune`.
  `package/mpm-shadow/cli/src/toolchain` took 323 commits since 2026-11-15
  (`git rev-list --count --since=2026-11-15 origin/main -- package/mpm-shadow/cli/src/toolchain`),
  none of which adds a carrier.
  So the answer is unbuilt and not contradicted.
- The owner's "no hard dependency on systemd" and "Where available" of 2026-11-15 (`doc/decision/mpm-shadow-and-cargo-shadow-owner-answers-2026-11-15.md:33-41`).
  The package's own code did not change in this respect (same search:
  no `systemd`,
  `systemctl`,
  `systemd-run` or `cgroup` call in `package/mpm-shadow/cli/src`).
  The sibling that has the mechanism changed after this answer:
  `package/cargo-shadow/cli/src/control_group_route_child_runs.rs` took seven commits between 2026-11-27T10:42:20-05:00 and 2026-11-27T12:34:14-05:00
  (`git log --since=2026-11-20 --format=%h origin/main -- package/cargo-shadow/cli/src/control_group_route_child_runs.rs | wc --lines` reads 7),
  which is the route the "where available" half can borrow.
- The owner's "We should never invoke ourselves recursively" of 2026-11-03
  (`doc/troubleshooting/search-shadow-copies-start-each-other-without-end.md:19-26`).
  `main` strengthened its enforcement after that:
  `package/mpm-shadow/cli/src/shadow_identity.rs` changed on 2026-11-30 and 2026-12-01
  (`8b55d6861c`,
  `be76d85275`,
  `72a3d68384`),
  and the owner's exchange of 2026-12-01 says the rule stands as it is
  (`doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md:6015-6025`).
  So the later record narrows nothing and stands.
- The daily update was turned back on on 2026-11-28
  (`doc/decision/owner-answers-of-2026-11-28-guests-swap-drives-removal-and-releases.md:1374-1376`).
  Its plan changed twice since 2026-11-28 (`f47bf8e330`,
  `e547e4f2bd`),
  and its toolchain group still runs `toolchain:install`
  (`package/monorepo-task/core-exec/src/daily-update-plan.ts:404-420`).
  So the carrier this section's first option names is a live,
  changing step rather than a stale one.

### The question as the owner would read it

`mpm-shadow` is to remove old tool versions by itself,
without the command a person typed waiting on it,
and it may not start itself:
the four shadow tools stop a shadow that a shadow started,
and your rule is that nothing invokes itself recursively.
Three carriers are open.
Which should run the pass?

1.  A new step in the nightly update the machine's timer already runs.
2.  A second small program installed beside `mpm-shadow`,
    which an install starts and leaves running.
3.  A transient service-manager scope that runs `mpm-shadow`'s own program,
    which needs your exception to the rule against a program starting itself.

### Facts and their sources

1.  `main` has no pass of its own.
    There is no `store_` module under `package/mpm-shadow/cli/src/toolchain`
    (`ls package/mpm-shadow/cli/src/toolchain | rg 'store_'` answers nothing),
    and the only removal that reads locks,
    `prune --toolchain`,
    runs in the foreground of the person's command.

    ```text
    # package/mpm-shadow/cli/README.md:1874-1876
      No task or timer runs `prune`,
      so a killed installer's hidden directory stays until a person runs it
      (see "What a kill leaves and what the next install does about it").
    ```

    Control:
    `NONE` for "nothing runs without a person";
    the nearest is `installing_a_newer_repository_tool_removes_the_older_one_and_leaves_no_dangling_link`
    (`package/mpm-shadow/cli/src/toolchain/cargo_installs_tests.rs:266`),
    which asserts a removal happens inside an install.

2.  Today's removals that run without being asked run inside the person's own command,
    which waits for them.

    ```text
    # package/mpm-shadow/cli/src/toolchain/install_cargo.rs:178
            remove_older_than_newest(&ctx.scope.toolchain_root, &crate_name)?;
    ```

    ```text
    # package/mpm-shadow/cli/src/toolchain/sync/the_install_entry_points.rs:131-132
        retire_after_install(&context, &mut report);
        return Ok(report);
    ```

    The same holds for an archive (`package/mpm-shadow/cli/src/toolchain/install_archive.rs:283`)
    and for the manager installs a full sync retires (`package/mpm-shadow/cli/src/toolchain/sync/the_sync_itself.rs:518`).
    Control:
    `installing_a_newer_repository_tool_removes_the_older_one_and_leaves_no_dangling_link` (`cargo_installs_tests.rs:266`)
    drives the removal through an install;
    no control asserts where the pass may run.

3.  The issue's own bar is that no command waits on a removal,
    and it puts the cost first:

    > split the total by logged steps,
    > then remove it,
    > make it cheaper or move it off the install's waiting path,
    > measured over more rounds than one.

    > Source:
    > issue 6381,
    > "The cost,
    > in the review's figures"

    The repository's rule says the same:

    ```text
    # AGENTS.md:962-970
    SLW:
     Slower under host pressure is our defect:
     measure,
     under that pressure,
     what we add over the baseline (native tool,
     last release);
     remove it,
     make it cheaper,
     or move it off the waiting path.
    ```

4.  The owner asked for the cleanup to be automatic,
    and for each tool to own what it made.

    ```text
    # doc/decision/mpm-shadow-and-cargo-shadow-clean-up-after-themselves-owner-answers-2026-11-13.md:17-23
    - Asked at about 18:28 whether the folders of 2026-11-10 and 2026-11-11 may be deleted
      (both watched,
      the older alone,
      or wait for the new drive):
      "Delete both,
      watched.
      and make our mpm-shadow auto cleanup old toolchains by size + last modified time."
    ```

    ```text
    # doc/decision/mpm-shadow-and-cargo-shadow-clean-up-after-themselves-owner-answers-2026-11-13.md:24-30
    - Asked which of the two tools should own that cleanup
      (the session offered mpm-shadow or cargo-shadow's cleaner as alternatives,
      which they are not):
      "What?
      Shouldn't it be both?
      mpm-shadow cleans up after itself,
      cargo-shadow also cleans up after itself."
    ```

    Neither sentence names a carrier.
    A person's typed `prune` alone is therefore not the answer:
    the owner said the cleanup is "auto".

5.  The rule that a program may not start itself,
    in the owner's words and in `mpm-shadow`'s code.

    ```text
    # doc/troubleshooting/search-shadow-copies-start-each-other-without-end.md:19-26
    The owner's rules,
    verbatim:
    "We should never invoke ourselves recursively.
    That's bad design.
    Audit,
    remove,
    and ban that design aggressively.";
    "nothing should ever wait forever or indefinitely".
    ```

    ```text
    # doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md:6015-6025
    The options were "One more exception (Recommended)",
    "A helper program" and "Fork,
    no exec".
    The owner chose none and wrote instead:

    > Don't we already have the service?

    What that reply is:
    no option is chosen,
    so nothing is decided about the start,
    and the rule that the wrapper never starts itself stands as it is.
    ```

    ```text
    # package/mpm-shadow/cli/src/shadow_identity.rs:22-32
    //! What no test of a file can recognize (a script that runs a shadow,
    //! a launcher with no record)
    //! is stopped by the start itself:
    //! a shadow marks the environment of the program it starts with its own process number and birth identity,
    //! the name of the tool it looked up and the number of shadow starts its chain has made,
    //! and a shadow that finds the mark left for its own process,
    //! or for its direct parent,
    //! was started by a shadow:
    //! it stops when it runs under the name the mark holds,
    //! or when the chain has made as many starts as one chain may,
    //! and it runs the real tool when a script of the family handed it another name (GNU's `egrep` ends in `exec grep`).
    ```

    ```text
    # package/mpm-shadow/cli/src/nesting.rs:18-27
    /// What:
    /// The depth at which a shadow refuses to start another program,
    /// counted in the `MPM_SHADOW_NESTING` value it passes on.
    /// Why:
    /// A measurement of how deep an honest chain of `mpm` starts goes on this account stands beside this figure:
    /// the deepest count a start of the shadow was measured to read is none at all,
    /// and the deepest count such a chain was measured to hand the program it starts is one
    /// (`doc/the-depth-a-chain-of-mpm-starts-reads-and-the-measurement-beside-the-nesting-limit-2026-12-01.md`,
    /// which holds each command,
    /// the depth it reached and how it was read).
    ```

    So a carrier that runs `mpm-shadow`'s own program is not a new design with a new risk;
    it is the state those two stops exist for.
    Anything that would make it work needs an exception the owner alone gives.

6.  The mechanism a scope would use already exists beside this package,
    which makes "where available" a real half of the answer.

    ```text
    # package/cargo-shadow/cli/README.md:792-796
    The install step is this crate's own exception:
    its contained runner (`src/cargo_run.rs`) starts the real cargo by its path,
    because it starts it inside a delegated scope of the user manager
    (`systemd-run --user --scope --unit=<name> --property=Delegate=yes --collect`),
    whose launcher starts the program from a process of its own (see "Limits").
    ```

    ```text
    # package/cargo-shadow/cli/README.md:1051-1056
      `systemd-run --user --scope --unit=<name> --property=Delegate=yes --collect --property=RuntimeMaxSec=<deadline> -- <program>`,
      so the user manager,
      not a thread of this program,
      moves it into a scope of its own before it runs,
      and the wrapper never changes
      its own group.
    ```

    Control:
    `package/cargo-shadow/cli/src/control_group_route_child_runs_tests.rs` and the route's other controls
    drive that start on this machine;
    `mpm-shadow` has none of its own.

7.  The timer that would carry option 1 is installed and runs from the main checkout.

    ```text
    # mise.toml:748-749
    [tasks."toolchain:update:daily"]
    description = "Update the repository toolchain, the machine-global toolchain and the pnpm and Cargo dependency locks, then commit what moved; a failed step lands nothing from its group and notifies (the daily timer runs this)"
    ```

    ```text
    # package/monorepo-task/core-exec/src/daily-update.ts:7-8
     The systemd user service `toolchain-daily-update` runs it once a day (`mise run toolchain:timer:install` installs the
     units). A step that fails lands nothing from its group and the owner is told, on the desktop and in the journal.
    ```

    ```text
    # mise.toml:776-777
    [tasks."toolchain:timer:install"]
    description = "Install the daily update's systemd user units from package/monorepo-task/core-exec/systemd into ~/.config/systemd/user and enable the timer only; run it from the main checkout; `-- --no-enable` writes the units and leaves the timer off"
    ```

    ```text
    # package/monorepo-task/core-exec/src/daily-update-plan.ts:409-415
              task: 'toolchain:update',
              timeoutMs: RESOLVE_TIMEOUT_MS,
            },),
            miseTask({
              task: 'toolchain:install',
              timeoutMs: INSTALL_TIMEOUT_MS,
            },),
    ```

    A step is a `miseTask` of that shape,
    so "the pass is one more step" needs no new unit,
    no new program and no self-start.
    No `toolchain:prune` task exists (`rg --line-number 'toolchain:prune' mise.toml` answers nothing).

8.  The owner's rule about a unit that starts a program on its own is narrower than it looks,
    and it bears on any carrier that is a unit of its own.

    ```text
    # doc/decision/cli-git-zfs-boot-units-start-at-boot-and-the-reload-guard.md:10-18
    The owner's rule of 2026-11-07,
    which `source_guard/no_start_at_login_tests.rs` enforces:
    "Were you implying our wrapper or something in it auto starts itself on system startup or user login?
    It should never do that!
    Follow Bazel."
    Then:
    "Systemd units are fine."
    The guard refuses every `[Install]` and `WantedBy=` line in a unit text the release writes,
    and every release line containing `Reload`.
    ```

    Both readings are taken in the options:
    a step of the timer the machine already runs adds no unit,
    and a timer of `mpm-shadow`'s own would add one the guard refuses without an exception.

### Whether a real run has met the state, and what is lost

The state is an install whose person waits on removals they did not ask for.
A real run met it:
the review of 2026-11-16 measured one round of `install --frozen-lockfile` at 33.918 to 34.782 times `main`
with a same-binary control spread of 0.187 to 1.344,
recorded at `doc/handover/cli-git-rust-implementation.md:40004-40006` at `e3457b4240`
(`git show e3457b4240:doc/handover/cli-git-rust-implementation.md`).
What is lost is time on the person's path,
and nothing of theirs while the pass runs;
a removal that goes wrong loses a version,
which is the issue's own subject and not this carrier's.

The searches agree:
`gh issue list --state all --search 'mpm-shadow cleanup'` returns issue 6381 and two closed issues about other subjects,
`--search 'install slowdown'` returns 6381 and issue 6434 (a runner that waits without a deadline),
and `--search 'prune toolchain'` returns 6381 and closed issues about what a prune should delete.
None of them names a carrier,
and none records a run meeting the wait as a loss beyond time.

So the carrier is not sized by `AGENTS.md` rule `SZ2`:
it is a design choice the record requires ("auto") and the bar forbids from being a wait,
and the wrong pick is met by a kill rather than by a state.
`SZ1` sizes the *remedy* after it is picked,
not the pick.

### Options

#### Option 1: a `prune` step in the nightly update the timer already runs (Recommended)

How it works:
the daily update's plan gains one step,
a `miseTask({ task: 'toolchain:prune' })` after `toolchain:install`,
and a `toolchain:prune` task runs `mpm-shadow prune --toolchain`;
the timer that already starts `toolchain-daily-update` runs it,
so no new unit,
no second program and no program starting itself are added.
What it stores or changes for good:
one task in `mise.toml`,
one step in `package/monorepo-task/core-exec/src/daily-update-plan.ts`,
and the pass's own report in the timer's journal.
What it gives up:
a store can grow for up to a day,
and on a machine whose timer is not installed nothing cleans the store on its own:
what stays is a person's `prune` and the own-tool removals `install` already does,
which today delete a pinned older version of an own tool (the 6381 survey's rule 3,
`DIFFERS`).
Example:
a third-party tool has three versions in the store and no lock names any of them;
under the retention the record decides,
the two newest stay and the third goes;
at the next timer run the pass prints the version it removed into the journal of `toolchain-daily-update`,
and the person's next `install` is no slower than a run that removes nothing.
Does it start itself again:
no.
The manager starts `mise`,
which starts `mpm-shadow prune`,
which is a program the timer started and not a shadow that a shadow started.

#### Option 2: a helper program the install starts and leaves running

How it works:
a second small binary is installed beside `mpm-shadow`;
`install` starts it detached,
once,
after its report,
and it runs the pass,
writes the store marker and exits.
What it stores or changes for good:
a second published program with its own version row in the toolchain plan and lock,
and a detached process after every install that changed something.
What it gives up:
the release publishes and installs a program whose only job is the pass,
and the marker is what a later run reads to finish a pass a kill ended.
Example:
an `install` that takes a new `llama.cpp` starts the helper and returns at once;
the helper's report lands in `<toolchain root>/prune-report`;
the next `mpm` start reads the report instead of waiting for the pass.
Does it start itself again:
no.
The helper is a different program,
and `mpm-shadow` never starts `mpm-shadow`.
It is the shape the 2026-12-01 exchange called "A helper program"
(`doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md:6006-6008`).

#### Option 3: a transient scope that runs `mpm-shadow`'s own program, with the owner's exception

How it works:
`install` asks the user manager for a scope
(`systemd-run --user --scope --unit=<name> --property=Delegate=yes --collect`),
and the program inside it is `mpm-shadow`'s own executable in a mode that runs the pass;
where no manager answers,
the pass runs in the install's foreground instead,
which is today's wait kept for those machines.
What it stores or changes for good:
an exception to "a shadow never starts a shadow",
and the code path that starts the shadow's own file,
which the arrival marker and the depth guard exist to stop.
What it gives up:
the rule,
and the wait where there is no manager.
Example:
an `install` asks for a scope named for the run;
the manager starts `mpm-shadow --prune-after-install`;
with the exception the start passes the marker's stop,
and without it the child stops at its first instruction with the tool's stop line.
Does it start itself again:
yes,
and that is the whole of what the option buys and costs.
Whether the manager's start would in fact escape the marker is unverified (see below).

#### Not offered: a detached child of `install` that runs `mpm-shadow` itself, with no exception

It is option 3 without the exception,
and the rule refuses it:
the parent's mark names the name the child runs under,
so the child stops at once before doing anything
(`package/mpm-shadow/cli/src/shadow_identity.rs:22-32`),
and the depth guard ends a chain that gets that far (`nesting.rs:18-27`).
A record makes it impossible,
and it is named here rather than offered.

#### Not offered: only a person's `prune --toolchain`, with no automatic carrier

The owner answered "auto cleanup" on 2026-11-13
(`doc/decision/mpm-shadow-and-cargo-shadow-clean-up-after-themselves-owner-answers-2026-11-13.md:23`),
so a carrier that runs only when a person types it is not an answer to the question.

### Ranking

Option 1 > Option 2 > Option 3.

Option 1 first because it delivers the cleanup without a new installed program,
without a new unit and without an exception,
and it joins the one path on this machine that already removes old versions unattended.
Option 2 over Option 3 because it delivers a prompt pass with no rule broken and on a machine with no manager,
where Option 3 buys promptness only by an exception and still needs a manager.
Option 3 last because it needs the exception the owner declined to give for the wrapper on 2026-12-01,
and because its fallback is the wait the bar forbids.

If the owner holds "the pass must happen promptly,
on every machine" above a day's delay,
the order is Option 2 first,
and Option 1's cost becomes the reason.

### What I could not source

- Whether a program the manager starts in a scope from `mpm-shadow`'s own file would pass or stop at the arrival marker.
  The marker is written for the program the shadow starts,
  and the manager,
  not the shadow,
  starts the scope's program.
  A probe with a built shadow and a running user manager settles it;
  I ran none,
  because the brief keeps a probe for reading that cannot settle a point and this section's ranking rests on the rule rather than on the probe.
- What `toolchain:prune` should cost,
  and whether the daily update's `INSTALL_TIMEOUT_MS` covers a pass over a large store.
  No record measures a pass on this account's store.
- Whether the timer is installed on machines other than this one.
  The record says it was turned back on here (`doc/decision/owner-answers-of-2026-11-28-guests-swap-drives-removal-and-releases.md:1374`),
  and nothing says what another machine has.
- The owner's words on a program that starts itself again were searched in `doc/decision` and found in the boot-unit record and the 2026-12-01 exchange only;
  I found no `mpm-shadow`-specific answer that permits or forbids a helper program.

## Issue 6381, decision 2: is the control group built, or is the rule met by the exception list alone

### Verdict: a record already answers it

The owner answered this on 2026-11-15,
and the answer selects "built,
where one can be had",
with the exceptions named:

```text
# doc/decision/mpm-shadow-and-cargo-shadow-owner-answers-2026-11-15.md:33-41
- A control group around a launched program:
  first **"I said to not hard depend on systemd,
  and graceful enhancement and graceful degration."**,
  then,
  asked for the reading:
  **"Where available,
  with a named exception list"**.
  The session's first wording of that question misstated the owner's rule as "stop depending on systemd";
  the rule is no hard dependency.
```

The question it answers was whether a group "is worth the helpers it would end"
(`doc/handover/old-git-wrapper-handover-being-sorted-into-records-and-issues.md:5780` at `c84e2f1dbf`),
and the answer is yes where a group is available.
The exception list is the list of *environments* where none can be had,
not a list of programs that are exempt:
the record's own sentence,
"the rule is no hard dependency",
makes that the only reading:
a group is part of the graceful enhancement,
and a list of *programs* exempt from it would be a hard dependency by another name.

So no question is owed.
The work that follows is the build:
`mpm-shadow` starts each program it launches in a control group where one can be had,
and the package's docs name the environments that have none.
The sibling's route is the one to copy
(`package/cargo-shadow/cli/README.md:1051-1056`,
quoted in the section above),
and its controls are the shape of the ones this package needs.

### The age check

The answer is of 2026-11-15.
`main` has not changed the code it speaks of:
`rg --line-number -i 'systemd-run|cgroup|systemctl' package/mpm-shadow/cli/src` finds two prose lines in a start-failure message and no call,
and the runner still ends only the program it started:

```text
# package/mpm-shadow/cli/src/toolchain/runner/ending_a_program_at_its_deadline.rs:103
/// and the deadline ends the one program this command started and nothing else.
```

What changed after the answer is the sibling's mechanism,
which the "where available" half can use:
`package/cargo-shadow/cli/src/control_group_route_child_runs.rs` and its neighbours took seven commits on 2026-11-27,
and the 2026-11-30 reading took "cargo-shadow no longer asks the service manager its version"
(`doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md:4797-4800`).
Nothing in those changes contradicts the answer;
they give the build a worked route where the answer only named the principle.

### Facts and their sources

1.  No control group on `main`,
    and no exception list:
    the search above,
    and `rg --line-number -i 'exception list|no group' package/mpm-shadow/cli` answers nothing.
    Control:
    `NONE`.
2.  The rule's consumer,
    the holder scan,
    is also absent,
    so a merge that built only the group would still have nothing to protect:
    a version directory is removed with `fs::remove_dir_all(path)` and no check before it
    (`package/mpm-shadow/cli/src/toolchain/prune_cargo/what_a_failed_run_says_it_removed.rs:124`),
    and the crate's only readers of `/proc` are the shadow's own start-naming code
    (`package/mpm-shadow/cli/src/shadow_identity/start_name_directory.rs:416`,
    `.../shadow_identity/arrival_marker.rs:247`).
3.  The answer's own cost is stated in the issue 6381 body:
    a version a process works inside is deleted,
    which a script reproduced on a disposable home and store.
    A group is what stops a helper that leaves the parent's group;
    the age rule is what stops the parent's own tree.

### Whether a real run has met the state, and what is lost

The state a group protects is a launched program that keeps a version alive from outside the process tree that started it
(a postinstall that daemonises,
a program that hands work to a detached helper).
No record says a run met exactly that.
What a run met is the wider state:
a version a process works inside is deleted (issue 6381,
"Defects of `main` the removal branch fixes",
reproduced by script),
and the loss there is a running program's files vanishing under it,
which fails a build in progress.
`SZ1` would size a new remedy for that at a fix with a control,
and the record already orders that fix,
so the size is the build's and not a question's.
`gh issue list --state all --search 'control group'` returns issues of `mvm` and `cargo-shadow` and none about `mpm-shadow`,
so no issue records a run meeting a program that left its starter's group.

### What I could not source

- The contents of the exception list.
  No record enumerates the platforms or containers where no group can be had;
  the build drafts it and the owner's veto stands over it.
- Whether a group can be had without a manager on the platforms this repository targets.
  `cargo-shadow`'s own route needs `systemd-run --user`,
  and its README names the route rather than a list of environments.

## Issue 6381, decision 3: does the launcher refuse an unfinished `current` with words, or does the pass take the link away

### Verdict: a record already answers it

The owner answered it on 2026-11-15:

```text
# doc/decision/mpm-shadow-and-cargo-shadow-owner-answers-2026-11-15.md:42-43
- A `current` link that names an unfinished version:
  **"Launcher refuses with words (Recommended)"**.
```

The answer selects the first course:
the launcher refuses,
with words,
when `current` names a version that did not finish.
It does not select the pass's alternative,
which is what the removal branch does today,
and the branch's own doc says the question is open
(`package/mpm-shadow/cli/src/toolchain/store_trim.rs:175-178` at `23047b7e4016058af9b557809bbc379a60c44789`).
The survey of 6381 read the record's bullet and still listed the question as open;
the record answers it,
and the work that follows is the launcher's refusal.

What the refusal must say is not decided by the record:
"with words" names no words.
The build chooses them,
naming the version and the command that repairs the link,
and a control holds them.
That is the build's own call under `AGENTS.md` rule `DGT`,
not a question.

### The age check

The answer is of 2026-11-15.
`main` changed the launcher's words after it,
and the changes bear on what the alternative would show a person:
`9137bc13a6` (2026-11-27) replaced the missing-program advice with one repair command
(`package/mpm-shadow/cli/src/toolchain/launcher_current_link.rs:218-233`),
and `e51982a7cd` (2026-11-30) and `f62efa8596` (2026-12-01) changed how a printed command's scope and path are shown.
Nothing in them adds or removes the unfinished check;
the check is still absent,
so the answer stands unbuilt.
The branch's alternative leans on the missing-program sentence,
which is exactly the sentence those commits rewrote,
so the alternative's own words would have changed even if its mechanism had not.

### Facts and their sources

1.  The launcher starts whatever stands under `current`,
    finished or not.

    ```text
    # package/mpm-shadow/cli/src/toolchain/launcher_current_link.rs:156-160
    pub fn program_to_run(real: &Path) -> PathBuf {
        if real.exists() {
            return real.to_path_buf();
        }
        let Some(link) = current_link_above(real) else {
    ```

    `rg --line-number -i 'unfinished' package/mpm-shadow/cli/src/toolchain/launcher_current_link.rs` answers nothing.
    Control:
    `NONE`.
    The nearest is `an_unfinished_managed_install_behind_current_is_not_a_managed_copy`
    (`package/mpm-shadow/cli/src/toolchain/old_copies_tests.rs:404`),
    which asks a different question (whether such a copy is a managed copy to retire).
2.  `main`'s own writes never point `current` at an unfinished version:
    `point_current_at_newest_archive` (`package/mpm-shadow/cli/src/toolchain/published_archive.rs:275`)
    and the prune removes a link that would name a version it deletes
    (`.../prune_cargo/the_prune_itself.rs:435-438`).
    So the state comes from a person's edit or from a release older than that rule.
3.  The removal branch takes the link away instead of refusing the start,
    by `takes_away_the_current_link_that_names_a_copy_no_record_proved_whole`
    (`store_trim_tests.rs:1465` at `23047b7e4016058af9b557809bbc379a60c44789`),
    which is the course the answer did not take.

### Whether a real run has met the state, and what is lost

No record shows a run starting an unfinished `current`.
The survey of issue 6381 says the state is not settled by reading,
and its own start-probe was not run.
What is lost when it is met is a start that runs a half-written program:
it crashes,
or runs a program whose bytes are a prefix of the real one.
The record answers the response,
so the remedy's size is the build's:
a refusal with words and a control.
`gh issue list --state all --search 'unfinished current'` returns nothing about this state,
so no issue records a run meeting it.

### What I could not source

- Whether the state stands on this machine now.
  A probe with a `current` link pointing at a copy that carries no completion marker,
  and a start through the launcher,
  settles it.
- The words the refusal should print.
  The record names none,
  and the package has a repair command to name (`launcher_current_link.rs:231`,
  `repair_command`).

## Issue 6381, decision 4: do `install`'s own removals stay on its waiting path or move into the pass

### Verdict: no decision is owed now

The issue's own bar decides this once it is measured,
and it is not measured.
The issue says what to do with the cost:

> split the total by logged steps,
> then remove it,
> make it cheaper or move it off the install's waiting path,
> measured over more rounds than one.

> Source:
> issue 6381,
> "The cost,
> in the review's figures"

and `AGENTS.md` rule `SLW` says the same in one sentence.
So whether `install`'s own removals move is not a preference:
if they are part of the measured cost,
the bar moves them;
if they are inside the spread,
the bar leaves them.
The measurement is the next step,
and it is a measurement,
not a question.

The owner's answer that could pull the other way is already satisfied either way:

```text
# doc/decision/mpm-shadow-and-cargo-shadow-clean-up-after-themselves-owner-answers-2026-11-13.md:17-23
- Asked at about 18:28 whether the folders of 2026-11-10 and 2026-11-11 may be deleted
  (both watched,
  the older alone,
  or wait for the new drive):
  "Delete both,
  watched.
  and make our mpm-shadow auto cleanup old toolchains by size + last modified time."
```

"After itself" is about which tool removes,
not about where in the command the removal runs,
so a pass that runs later still satisfies it.

### The age check

The bar's record is the issue of 2026-11-23 and `AGENTS.md` rule `SLW`;
the cost record is `e3457b4240` (2026-11-18T22:49:08-05:00),
a commit to `doc/handover/cli-git-rust-implementation.md`
(`git log --format=%cI -1 e3457b4240`).
`main` changed the install path after it:
`git rev-list --count --since=2026-11-15 origin/main -- package/mpm-shadow/cli/src/toolchain/sync` reads 59,
among them the split of `sync.rs` into `sync/`.
The cost record was never replaced:
the handover file it was written into has since been cut down,
so `rg --line-number '33.918|34.782' doc/` on `main` answers nothing and the figure is read at that commit;
no later record splits the total by step,
which the 6381 survey says in the same words.

So the answer is not older than the code in a way that changes it;
the *measurement* is older than the code,
and the code has moved on,
which is a reason to measure again rather than to ask the owner.

### Facts and their sources

1.  `install`'s own removals run inside the command,
    before its report.
    `package/mpm-shadow/cli/src/toolchain/install_cargo.rs:178`,
    `.../install_archive.rs:283`,
    `.../sync/the_install_entry_points.rs:131-132`,
    `.../sync/the_sync_itself.rs:518`.
    Control:
    `installing_a_newer_repository_tool_removes_the_older_one_and_leaves_no_dangling_link`
    (`package/mpm-shadow/cli/src/toolchain/cargo_installs_tests.rs:266`).
2.  No record splits the cost by step:
    `e3457b4240` records the totals and says the next run would split them,
    and no later record does (`rg --line-number 'split the total' doc/`).
3.  The issue already names moving the removals off the waiting path as one of three ways to answer the cost.

### Whether a real run has met the state, and what is lost

A real run met it:
the interleaved rounds of 2026-11-18 measured the install at 33.918 to 34.782 times `main`
when nothing was removed.
What is lost is the person's time,
and nothing of theirs.
No new loss comes from leaving the removals where they are,
so `SZ2` does not apply,
and the cheapest correct next step is the measurement,
not a round of options.
`gh issue list --state all --search 'removal waits install'` returns issue 6381 and issues about other waits,
none of which records a run meeting a loss from a removal on the waiting path.

### What I could not source

- Which step the 34 times came from.
  No record splits it;
  one instrumented run of that fixture,
  with the two binaries interleaved and a same-binary control,
  settles it.
  I ran none.

## Issue 6296: does the copy-stage arm get the intended-record design, or wait for the branch that holds it

### Verdict: needs a question

### The age check

Two answers bear on this subject,
and a third is the state of the code after them.

- The owner's rule that a command which could destroy a person's data is refused,
  with an opt-out,
  of 2026-11-12
  (`doc/decision/cli-git-never-discarding-a-persons-data-means-refusing-with-an-opt-out-owner-answers-2026-11-12.md:20-29`).
  `main` changed the code it speaks of after it,
  and for this state it changed nothing:
  the copy-stage arm still removes after the private-path check alone
  (`package/git-policy/cli/src/native/worktree_copying/worktree_copy_stage_claim_reaping_of_a_claim.rs:242-260`),
  and the round of 2026-12-02 touched the release,
  not that arm.
- The owner's answer of 2026-11-29 that a later stage folder whose maker is proved gone is deleted whole
  (`doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md:650-701`).
  `main` changed the code it speaks of after it:
  the round merged as `0cbbc41348` (2026-12-02T11:00:55-05:00) made a release remove nothing while the stage folder stands
  (`package/git-policy/cli/SPEC.md:8404-8418`).
  That narrows which states reach the copy-stage arm;
  it does not change what the arm does when it is reached.
  The later record stands,
  and the arm is what it is.
- The planning page the answer names
  (`doc/planning/cli-git-owed-ignored-state-copy-of-a-removed-worktree.md`).
  Its Question 1 is the maker-proved-gone state and is answered
  (`doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md:696-701`).
  Its remaining questions are not this arm.

So the answer of 2026-11-29 speaks of a folder whose *maker is proved gone*,
and the arm this issue is about never asks for that proof:
it decides a stage's kind by the destination record alone
(`.../worktree_copy_stage_claim_reaping_of_a_claim.rs:146`),
and when that record is gone it removes the folder after `assert_private_path` alone,
which asks the path's kind,
mode,
owner and canonical path and never what the folder holds.
An answer about a proved maker does not reach a folder nothing proves.

### The question as the owner would read it

When the wrapper meets a folder its ignored-state copy was filling,
and the records that said what the copy was writing are gone
(an older release left them gone,
or a power cut took them),
it deletes the folder whole after checking only that the folder is the wrapper's own private directory.
A file a person put in that folder goes with it,
and the line the command prints speaks of a copy rather than of that file.
Three courses are open.
Which should it take?

1.  Write down the paths the copy means to write before it writes them,
    and delete a folder only when everything in it is one of those paths.
2.  Keep deleting the folder whole,
    as today.
3.  Keep the folder,
    name it and the file,
    and leave the removal to a person,
    without adding a new record.

### Facts and their sources

1.  The state the issue was seen in,
    and what a run did.
    The issue's own run of 2026-11-13 on the released `0.6.1-alpha.16`,
    in a disposable repository with its own `HOME`:

    > `before: person's file present = true`,
    > `wrapper add exit = 0`,
    > `after: stage present = false, person's file present = false`

    > Source:
    > issue 6296,
    > "Where it was seen"

    The issue's state is a claim with a dead owner,
    a private folder holding one file,
    and neither the `.made` nor the `.add` record.
2.  The arm and its decision.

    ```text
    # package/git-policy/cli/src/native/worktree_copying/worktree_copy_stage_claim_reaping_of_a_claim.rs:146
        let of_an_add: bool = !matches!(std::fs::symlink_metadata(record.as_path()), Err(ref error) if error.kind() == std::io::ErrorKind::NotFound);
    ```

    ```text
    # package/git-policy/cli/src/native/worktree_copying/worktree_copy_stage_claim_reaping_of_a_claim.rs:243-249
            // A copy's stage is a private directory this wrapper made; one another command removed in between is
            // nobody's failure.
            match assert_private_path(container, Role::PrivateStage) {
                Ok(()) => match remove_stage(container) {
                    Ok(()) => {
                        notices.push(removed_copy_stage_words(container));
                    }
    ```

    Control:
    `NONE` for this arm.
    The nearest control is `a_link_at_the_stages_name_is_kept_and_what_it_points_at_stands`
    (`package/git-policy/cli/src/native/worktree_copying/worktree_copy_stage_reaping_of_a_filled_stage_tests.rs:198`),
    whose own doc says it exercises the check "as the arm that removes a copy's stage does".
    I found no control that drives a claim with no `.add` record and a person's file in the folder:
    the `.add` removals in the tests are fixture clean-ups
    (`.../worktree_copy_stage_maker_standing_tests.rs:56`,
    `:142`,
    `:331`,
    `:389`,
    `:651`),
    found with `rg --line-number 'remove_file\([^)]*add|with_extension\("add"\)' package/git-policy/cli/src/native/worktree_copying --glob '*tests.rs'`.
3.  What `main` records about this state.

    ```text
    # package/git-policy/cli/SPEC.md:8036-8040
    a claim whose record is absent leaves the wrapper's own stage to the recovery's copy-stage rules and the destination
    unnamed,
    and the worktree Git registered,
    with everything a person put in it,
    stands as it was (`worktree_copy_stage_claim_tests.rs`).
    ```

    ```text
    # package/git-policy/cli/SPEC.md:8474-8475
    The removal of a copy's stage is therefore left as it is,
    and that window is recorded here as a known limit.
    ```

    ```text
    # package/git-policy/cli/SPEC.md:8404-8407
    A release removes nothing while the stage folder stands and no pending journal names that folder,
    so a kill at any instruction of a release leaves the claim,
    the destination record,
    the record of the object the stage's creation made,
    ```

    ```text
    # package/git-policy/cli/README.md:800-803
      A claim is released only once its stage folder is gone or a pending journal names that folder,
      so a kill inside a release leaves the folder's records and the claim for the next command
      rather than a claim whose records went first;
      the next command then keeps that folder and names the entry a person put in it.
    ```

    So the release's order now closes the state *this release* can leave,
    and the arm still stands for a state an older release left or a power cut makes.
    The round says the same in its own record:

    ```text
    # package/git-policy/cli/doc/a-killed-releases-claim-is-kept-while-its-stage-folder-stands-2026-12-02.md:99-105
    A copy's stage whose records are gone is still removed after `assert_private_path` alone.
    Two states keep reaching that arm:

    - a state a release already in the field left on disk,
      which an upgrade does not rewrite;
    - one a power cut leaves when it takes an unflushed record,
      which `SPEC.md` accepts and hands to "the recovery's copy-stage rules".
    ```

    ```text
    # package/git-policy/cli/doc/a-killed-releases-claim-is-kept-while-its-stage-folder-stands-2026-12-02.md:107-116
    The fix that closes it soundly is the unmerged branch the issue names
    (`fix/git-policy-cli-snapshot-of-a-person-is-never-proved-to-be-the-wrappers-own`):
    a record of what a copy intended to write,
    kept beside its payload,
    so a folder is removed only when nothing in it can be a person's.
    This round did not take it:
    it is a new durable record with its writer,
    its reader,
    a cache and its own controls,
    and it rewrites the passage of `SPEC.md` that decides those rules.
    ```

4.  The 2026-11-29 answer covers the maker-proved-gone folder,
    not this one.

    ```text
    # doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md:669-679
    > Delete it whole (Recommended)

    What the option's own text said,
    which is what the yes covers:
    on the next command in a linked worktree,
    or a `worktree add` or `worktree remove` from the main checkout,
    a folder whose maker's recorded process number and start time name no live process is removed with everything in it,
    unread,
    and one line names it;
    nothing is stored;
    any file in it that differs from the checkout's copy goes too.
    ```

    The arm asks for no maker:
    the `.maker` record and the `maker_standing` question are in the other branch of the same match
    (`.../worktree_copy_stage_claim_reaping_of_a_claim.rs:183-223`).
5.  The owner's rule about a person's data,
    which this arm meets head-on.

    ```text
    # doc/decision/cli-git-never-discarding-a-persons-data-means-refusing-with-an-opt-out-owner-answers-2026-11-12.md:26-29
    - The rule's meaning:
      a command that could destroy a person's data is refused,
      and the person runs it anyway with the guard's `--no-enforce-*` option.
      It does not mean that the wrapper saves a copy of everything and lets the command run.
    ```

    The planning page puts the two answers side by side and says only the owner can say which reading holds
    (`doc/planning/cli-git-owed-ignored-state-copy-of-a-removed-worktree.md:766-786`).
6.  The design option 1 would take,
    and its costs.
    It is the unmerged branch the issue names,
    `fix/git-policy-cli-snapshot-of-a-person-is-never-proved-to-be-the-wrappers-own`,
    tip `8b7c98aa6e` (2026-11-16T14:56:59-05:00).
    Its record is a file named `intended` inside the stage,
    one hex-encoded path per line,
    written before the first payload byte (read at `8b7c98aa6e`,
    `package/git-policy/cli/src/native/worktree_copying/worktree_copy_stage_intended_entries.rs:1-29`).
    Its reader is the package's bounded plain-text reader,
    whose bound is 1 MiB:

    ```text
    # package/git-policy/cli/src/native/foundation/plain_file.rs:60
    pub const SMALL_FILE_LIMIT: u64 = 1 << 20;
    ```

    ```text
    # package/git-policy/cli/src/native/foundation/plain_file.rs:262-264
    pub fn read_plain_text(path: &Path) -> std::io::Result<String> {
        return read_plain_text_at(path, SMALL_FILE_LIMIT);
    }
    ```

    So a stage whose path list passes 1 MiB has a record the reader refuses,
    and the folder is kept for a person.
    The issue's own comment states the same cap and one more cost:
    a person's file named `.registration` or `.intended` in a dead copy's stage counts as the wrapper's own.

### Whether a real run has met the state, and what is lost

A run met the state,
and lost a person's file:
the issue's run of 2026-11-13 built the state by hand and the released `0.6.1-alpha.16` deleted the folder and the file with exit 0.
That run started from the state on disk,
and the whole sequence from a real `git worktree add` and a kill inside the release has never been run
(the issue says so,
and the round's record says so).
What is lost is a file in that folder,
unrecoverably;
`SZ1` therefore sizes a remedy at a fix with a control,
which is why this is a question and not one stated sentence.

`gh issue list --state all --search 'stage person file'` returns issue 6296,
issue 6420 (the checkout migration's four losses) and closed issues about the stage reaping,
and none of them records a person meeting this arm through a power cut.

Since `0cbbc41348` the state is only reachable from an older release's leftovers or a power cut.
No record shows a person meeting it that way,
so the frequency is unmeasured and the loss is unchanged.

### Options

#### Option 1: the copy records the paths it means to write, and only an explained folder is removed (Recommended)

How it works:
before the first payload byte the copy writes `intended` into its stage,
one hex-encoded repository path per line,
and the reaping walks `payload/` and answers "unexplained" at the first entry that is not one of those paths
(or a directory above one);
a folder with an unexplained entry is kept and named,
and a folder whose record is missing or unreadable is kept and named too.
What it stores or changes for good:
a second durable record inside every stage,
its writer,
its reader and its cache of folders already judged;
it is the branch's design,
not a new one.
What it gives up:
a stage from an older release,
or one whose record a power cut took,
is never reaped automatically,
and a copy with more than 1 MiB of paths has a record the reader refuses,
so both kinds stand until a person removes them.
Example:
a person writes `notes.txt` into a stage the wrapper is filling;
the reaping prints that the folder holds an entry the copy did not record and keeps it,
and the same command removes a stage of its own that holds nothing else.

#### Option 2: keep deleting the folder whole, after the private-path check

How it works:
nothing changes from today:
a stage with no destination record is removed after `assert_private_path` alone,
and the line speaks of an interrupted ignored-state copy.
What it stores or changes for good:
nothing.
What it gives up:
a person's file in such a folder goes,
with no refusal and no words about it,
and the arm's proof stays weaker than the maker proof the 2026-11-29 answer asks for.
Example:
the issue's own state on today's `main`,
by a reading of the code and not of a run of this survey:
the folder and `person-keep.txt` are gone after one command,
exit 0.

#### Option 3: keep the folder and name it, without a new record

How it works:
the reaping treats a stage with no destination record as unjudged:
it prints the folder and the entry it cannot account for,
and removes nothing;
the line names the exact `rm -- <path>` that removes it,
which is the shape the owner's 2026-11-16 answer gives a record that cannot be judged
(`doc/decision/cli-git-wrapper-owner-answers-2026-11-15-to-2026-11-16.md:55-59`).
What it stores or changes for good:
nothing durable;
the claim stays,
so the line repeats on every command until the folder goes.
What it gives up:
every such folder stands until a person acts,
including the ones that hold nothing of a person's,
and the line repeats.
Example:
a stage an older release left,
holding only the wrapper's own copy:
it stands and is named on each command in that worktree until a person removes it.

### Ranking

Option 1 > Option 3 > Option 2.

Option 1 first because it is the only one that both stops the loss and keeps the automatic recovery for the folders the wrapper can prove are its own,
and its costs are a record the branch already wrote and a person's action only for the states no record explains.
Option 3 over Option 2 because it loses nothing and needs no new record,
at the price of a leftover folder and a repeated line,
while Option 2 keeps deleting a person's file with no refusal.
Option 2 last because it is the one course the owner's rule about a person's data refuses,
unless the owner reads a stage folder as outside that rule.

If the owner reads a stage folder as not a person's data,
Option 2 stands and the question is whether its sentence should say so;
that is what the 2026-11-29 answer already does for a proved maker.

### What I could not source

- Whether a person has ever met this state through the release in the field,
  or only through a power cut.
  No record shows either;
  the issue's run built the state by hand.
- Whether the intended record's 1 MiB bound would leave large legitimate stages unreaped on this account.
  A copy of this repository's ignored files records every path it writes;
  no record counts those paths against 1 MiB,
  and I ran none.
- What a person is told by the current line,
  word for word.
  I read `removed_copy_stage_words` (`.../worktree_copy_stage_reaping_proof_and_words.rs:419-421`)
  and did not run a binary to see the whole line with its printing rule.
- Whether the arm would still be reached if the destination record's write itself were made durable,
  which would remove the power-cut route.
  No record measures the cost of that flush,
  and `SPEC.md:8031-8032` says a flush of a record is a commit of the whole filesystem.

## Issue 6428, entry 8: what a removal does from inside a user namespace, where the code and the sentence disagree

### Verdict: needs a question

### The age check

The recorded answer is of 2026-11-14,
written into `SPEC.md` on 2026-11-23 (`a2b4fca7c8`):

```text
# package/git-policy/cli/SPEC.md:7959-7964
### The removal guard leaves out the command's own chain of parents (2026-11-14, answered by 18:19-05:00)

Asked what the wrapper does when a removal is run where it cannot read other processes' working folders
(inside an unprivileged user namespace,
found by integration pass 41),
with three courses
```

`main` changed the code this section speaks of after the answer,
and in ways the answer did not consider:

- `5a5bdcf543` (2026-11-11T12:38:25-05:00) is the control that keeps the worktree when the command itself works in it,
  which is *older* than the answer:
  the code already did the opposite when the owner answered.
- `0deec6b268` (2026-11-30T13:06:49-05:00),
  "a hidden process standing in its own mount namespace no longer keeps a landed worktree".
- `c62e6dbc64` (2026-11-30T13:59:43-05:00),
  "what `/proc` still answers about a process that hides its working folder,
  and the rule read from it".
- `a36690771e` (2026-12-01T13:10:29-05:00),
  "a copy of this command's mounts keeps the worktree,
  and another file system at its path does not".
- `52190dde21` (2026-12-02T09:45:29-05:00),
  "the landed sweep ages a worktree by the record Git wrote,
  not by its folder's birth time".

So the answer is older than the guard it speaks of,
and the guard now answers the state the answer was asked about by another route:
a process whose working folder cannot be read is judged by its mount table and by its start,
which is a rule the 2026-11-14 question did not put to the owner.
That is the same shape as the 2026-11-29 case in
`doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md`,
section "A plain `!git` alias stays judged",
where an answer older than the code was put to the owner again.
No later record replaces the 2026-11-14 answer;
the sentence that records it still stands,
and the code still departs from it.

### The question as the owner would read it

Your answer of 2026-11-14 said the removal guard should leave out the wrapper's own process and each of its parents
when it looks for processes working in a worktree,
so that a removal can go ahead from inside a namespace where other processes cannot be read.
The code today counts the wrapper's own process and every parent,
and it keeps a worktree the wrapper itself was started in,
because skipping the wrapper's own number removed that folder,
which a review reproduced;
a control asserts it.
Since your answer the guard also judges a process it cannot read by that process's mount table and its start,
which the question you answered did not offer.
Which stands:
your answer,
so the code changes,
or the code,
so the sentence recording your answer changes?

### Facts and their sources

1.  The sentence,
    in the specification.

    ```text
    # package/git-policy/cli/SPEC.md:7968-7975
    the owner chose "Skip own parent chain".

    - The guard that refuses to remove a worktree a process works in leaves out the wrapper's own process and each of its parents,
      and no other process.
    - What stays:
      a process that is not one of those parents and whose working folder cannot be read still keeps its worktree.
    - The cost that was put to the owner with the option:
      a parent whose working folder is the worktree loses that folder when the removal goes through.
    ```

    Note what the question put to the owner did *not* say:
    the cost named is a parent's folder,
    not the folder the command itself was started in,
    and the code already kept that folder when the owner answered (fact 2).
2.  The code today counts the command's own process and says why.

    ```text
    # package/git-policy/cli/src/native/worktree/worktree_process_inside.rs:120-131
    //!  This command's own process is read like every other one:
    //!  a wrapper started with a worktree as its working folder
    //!  (a program that spawns `git -C <another worktree> merge <branch>` there,
    //!  which is what a tool driving this wrapper does)
    //!  does not work in the worktree `-C` names,
    //!  and skipping it removed the folder the command itself was started in,
    //!  which a cross-vendor audit of the landed sweep reproduced:
    //!  `/proc/<pid>/cwd` of the wrapper was the landed worktree,
    //! and no other process was in it.
    //!  The worktree then stays,
    //! the notice says this command was started in it,
    //!  and a person removes it when nothing there is theirs.
    ```

    ```text
    # package/git-policy/cli/src/native/worktree/worktree_process_inside.rs:304
        for entry in listing.flatten() {
    ```

    Control:
    `this_command_working_in_the_folder_keeps_it`
    (`package/git-policy/cli/src/native/worktree/worktree_process_inside_tests.rs:341`),
    whose doc names the reproduced defect it prevents (`:330-337`) and whose assertion is at `:361-366`.
3.  The rule the code now uses for a process it cannot read,
    which the 2026-11-14 question did not offer.

    ```text
    # package/git-policy/cli/src/native/worktree/worktree_process_inside.rs:41-50
    //!  A process of this account whose working folder cannot be read is judged by two reads,
    //!  and the first of them is a fact rather than a guess:
    //!  a program can hide its working folder from every other reader
    //!  (`PR_SET_DUMPABLE` 0 makes `/proc/<pid>/cwd` unreadable to the account that owns the process),
    //!  and skipping such a process removed a worktree under a live one,
    //!  which a cross-vendor review of the landed sweep reproduced
    //!  with the same process keeping its worktree while the link was readable.
    //!  The kernel still answers the process's mount table (`/proc/<pid>/mountinfo`),
    //!  and a mount table is a fact about where a path leads for that process:
    //!  two processes share a mount namespace only when their tables name the same mounts,
    ```

    Control:
    `a_hidden_process_in_a_copy_of_these_mounts_keeps_the_worktree`
    (`package/git-policy/cli/src/native/worktree/worktree_process_inside_tests.rs:777`),
    with the test helpers that commit `9ba027e375` (2026-12-01T13:00:27-05:00) added.
4.  What met the state.
    Integration pass 41 ran the wrapper inside an unprivileged user namespace on a btrfs root and read the working folders of 2 of 1,162 processes
    (issue 6428,
    section "A typed `git worktree remove` ...").
    A cross-vendor audit of the landed sweep reproduced the own-process loss the code now prevents
    (`worktree_process_inside_tests.rs:330-337`).

### Whether a real run has met the state, and what is lost

Both states were met by real runs.
The namespace state was met by integration pass 41 (2 of 1,162 processes readable).
`gh issue list --state all --search 'user namespace'` returns issue 6428,
issue 6791 (the holder scan where a task's namespace link is refused),
issue 6793 and issue 6839,
and none of them records a removal losing a person's data from inside a namespace.
The own-process state was met by a cross-vendor audit of the landed sweep.
What each course loses:

- The answer's letter:
  the working folder of the wrapper's own command,
  or of a parent,
  is removed under it,
  which is the reproduced defect the control exists for;
  with a parent in another mount namespace the newer rule would no longer keep the worktree either,
  because the answer leaves out every parent.
- The code's behaviour:
  nothing of a person's is lost;
  a worktree a wrapper command is started in is kept and the person is told,
  and they remove it when nothing there is theirs.
  The cost is a removal a person must repeat by hand.

So the loss sits entirely on the answer's side,
and `SZ1` sizes the recommended remedy (correct the sentence) at one stated change whose control already exists.
The reason this is still a question rather than a one-sentence correction is that the sentence records the owner's own answer:
changing it overturns a decision,
which `AGENTS.md` rule `DRR` leaves to the owner.

### Options

#### Option 1: keep the code and correct the sentence (Recommended)

How it works:
`SPEC.md:7959-7976` is rewritten to say what the guard does:
it counts the command's own process,
it does not skip its parents,
a process it cannot read is judged by its mount table and its start,
and it names the reason (the reproduced removal of the folder the command was started in);
the section then says the 2026-11-14 answer is superseded and by what.
What it stores or changes for good:
a specification that describes the guard the release has,
with the control `this_command_working_in_the_folder_keeps_it` as its warrant.
What it gives up:
the 2026-11-14 answer's letter,
and a wrapper command started in a landed worktree keeps it until a person removes it.
Example:
`git -C ../other merge topic` run from inside a landed worktree prints that this command works there and removes nothing;
the person runs `git worktree remove` from elsewhere.

#### Option 2: count the command's own process, and skip every parent

How it works:
the scan builds the set of the command's ancestor process numbers and lets none of them keep a worktree,
while the command's own process still counts;
a process that is not a parent is judged as today.
What it stores or changes for good:
the answer's rule for parents,
and the code's fix for the command itself;
the specification says both.
What it gives up:
a parent shell,
build or agent session whose working folder is the worktree loses it when the removal goes through,
which is the cost the 2026-11-14 option stated,
and that loss is now silent rather than prevented.
Example:
a shell `cd`-ed into a landed worktree starts `git -C ../other merge topic`;
the worktree goes and the shell's folder with it,
while the merge's own folder stays.

#### Option 3: skip the command's own process and every parent, as the answer says

How it works:
the scan leaves out the command's own number and every ancestor's,
and judges every other process as today.
What it stores or changes for good:
the code matches `SPEC.md:7970-7971` again.
What it gives up:
both losses:
the folder the command itself was started in,
which the control `this_command_working_in_the_folder_keeps_it` was added to prevent,
and a parent's folder.
Example:
the same `git -C ../other merge topic` from inside the worktree removes the worktree it was started in,
which is the state the 2026-11-11 control `this_command_working_in_the_folder_keeps_it` was added for.

### Ranking

Option 1 > Option 2 > Option 3.

Option 1 first because it loses nothing,
keeps every worktree a process works in,
and records the reason beside the control that already proves it.
Option 2 over Option 3 because it keeps the fix for the command's own process,
which is the one loss a review actually reproduced,
and gives up only the parent case the answer was asked about.
Option 3 last because it re-opens both losses and has a control that must be made red to do it.

If the owner holds the 2026-11-14 answer as binding on parents but not on the command,
Option 2 is the answer and Option 1's sentence should say so.

### What I could not source

- Whether a parent of the wrapper in a copy of the command's mount namespace would be skipped under the answer and so lose the worktree.
  The answer leaves out every parent without asking what it can read;
  the newer rule would otherwise judge that parent by its mount table.
  No run has met a parent in that state,
  and I ran none.
- What an unprivileged user namespace actually costs a removal on this account now.
  Integration pass 41's 2 of 1,162 was measured on a btrfs root in a rented machine's container,
  and no record repeats it on this machine.
- Whether any later record narrowed the 2026-11-14 answer beyond the mount-table rule.
  I searched `doc/decision`,
  `doc/planning`,
  `doc/handover/questions-for-the-owner.md` and `AGENTS.md` for "own parent chain" and "Skip own parent"
  and found it quoted once,
  in the two-force removal's own context
  (`doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md:5786`,
  beside "Accept the gap"),
  with no narrowing of the removal guard's rule.

## Seen on the way

- Issue 6428's body cites `SPEC.md`,
  line 4665,
  for the "Skip own parent chain" answer;
  at the tip read,
  line 4665 is inside the passage on what a removal does around a foreign volume,
  and the nearest sentence about a kept reference is at `:4739`,
  so the answer is at neither:
  it is at `SPEC.md:7959-7976`.
  One stale citation,
  met while reading the issue.
- The survey of issue 6381 lists its rule 5 and rule 6 as the owner's to decide,
  and both were answered on 2026-11-15 (`doc/decision/mpm-shadow-and-cargo-shadow-owner-answers-2026-11-15.md:33-43`).
  The survey's own tables quote the answers,
  so this is a slip in its summary and not in its reading.
- The 6296 round's record says a copy's stage whose records are gone is removed after `assert_private_path` alone,
  and no control drives that arm with a claim that has no `.add` record.
  That is a gap in the controls rather than a defect of the code,
  and it is the arm this draft asks about.
