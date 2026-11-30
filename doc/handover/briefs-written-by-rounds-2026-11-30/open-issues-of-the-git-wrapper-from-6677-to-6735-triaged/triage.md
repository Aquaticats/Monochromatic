# Triage of the Git wrapper's open issues 6677 to 6735

Written by the round of 2026-11-30 that took the eleven open issues of `package/git-policy/cli`
listed in issue 6735 to 6677,
against `main` at `b70deeb80f` (commit time 2026-11-30T06:28:43-05:00),
which this branch merged twice after the first reading and whose lines are checked again there,
in the worktree the round was started in.
This triage and the briefs beside it are unapproved and not final;
the owner declares completion.

What was checked per issue:
the issue's body and comments (`gh issue view <number> --json …`),
the code,
records and controls each section cites at the lines they stand at on that commit,
and one command where a command settled the question,
named in that issue's section.
No whole suite,
no whole-package build and no guest run was made for this triage.

## 6735 git-policy-cli: `doc/planning/cli-git-resident-service.md` still says "the next wrapped command that is not machine-read"

A brief is written:
`6735-the-resident-services-record-names-the-command-that-takes-a-notice.brief.md`.

The sentence the issue names stands unchanged at `doc/planning/cli-git-resident-service.md:1734`:

```text
the next wrapped command that is not machine-read prints it once and removes it,
```

It says what the wrapper did before the notice's rule was narrowed.
`ed997b00a6` (2026-11-29T22:33:36-05:00,
merged by `23b46df9c3`) changed the rule to the one stream a command can prove:
`package/git-policy/cli/SPEC.md:10622` reads
"A command whose standard error is the null device shows no notice and takes none",
and `package/git-policy/cli/README.md:725` says the same of a command a program reads.
So the planning record's sentence names a rule the release no longer keeps,
and the fix is documentary:
that sentence and the record's own dated note.
Nothing of the record's decision changes,
and no code is touched.

## 6734 `doc/planning/git-policy-cli-cachyos-test-containers.md` lists the linter's test image as still starting from a Debian base

A brief is written:
`6734-the-planning-page-stops-naming-the-linters-debian-base.brief.md`.

The page's "Left open" list names three files that "still start from Debian images"
at `doc/planning/git-policy-cli-cachyos-test-containers.md:337` to `:345`,
the linter's among them at `:343`.
The linter's image takes its base from the build argument since `49df95b5cd`
(2026-11-29T19:44:32-05:00,
an ancestor of `main` here):
`package/linter/monochromatic-lint/test.Containerfile:19` holds
`ARG CACHYOS_IMAGE=docker.io/cachyos/cachyos:latest` and `:20` holds `FROM ${CACHYOS_IMAGE}`.
The two other files the list names were not checked by this round and stay;
the brief makes checking them part of the round's task.
The work is one list's text,
and the round that made the change named the page as left alone.

## 6733 git-policy-cli: the guest driver's arm step cannot start a binary built outside the guest, and refuses every step on the rented backend

Not for a brief of mine:
**it needs a rented machine.**
The two halves are a route that starts an outside-built binary in a guest
(`package/git-policy/cli/bin/mvm-guest-step-command.ts`,
whose steps start `cargo nextest run` in the guest)
and the refusal of every step on the backend the project rents machines from
(`package/git-policy/cli/bin/mvm-guest-backend.ts:37`).
The alternative the issue offers is a recorded decision that these drivers run only on a local guest,
which is the owner's and not a round's to make.
A measurement of the `cargo nextest run --archive-file` route,
which the issue names as the alternative the reports priced,
would have to run on the rented backend,
so the coordinating session writes this brief.

## 6732 git-policy-cli: the forced act's guest arm stops at phase 11 system-unit-task-ended on rented guests

Not for a brief of mine:
**it needs a rented machine.**
Every sighting in the issue is on a rented guest,
on two of the provider's sizes,
and one more in a round's own run;
no arm of that driver has passed on that route,
so what the phase does there cannot be measured without renting one.
The arm's assertions stand in
`package/git-policy/cli/src/native/worktree_clone_forced_removal/the_forced_act_guest_arms_tests.rs`,
whose phase 11 is at `:866` to `:908` on this commit,
and its conclusions reach the forced act,
which the coordinating session briefs as well.

## 6731 git-policy-cli: the forced-act guest driver's expected markers name neither the locked-unit fallback nor the other-account and system-unit phases

Not for a brief of mine:
**it reaches the forced removal's act.**
The list at `package/git-policy/cli/e2e/forced-act-guest.ts:128` to `:141` holds ten markers,
and the arm it must agree with runs the forced act inside a guest:
it ends holder processes and destroys a clone on a file-backed pool.
Its own "Done" wants one whole-arm guest run whose log holds each phase,
which is that act again.
Code that ends processes or destroys datasets is the coordinating session's to brief.

## 6728 git-policy-cli: two mvm-guest unit test files fail inside the package's `test:unit` and pass alone

A brief is written:
`6728-two-guest-unit-files-fail-only-inside-the-suite.brief.md`.

The defect is reported by rounds and reproduced by nobody,
so it stands as an open contention or ordering question
(`AGENTS.md`,
rule `SUF`).
This round ran the pair of files alone,
through node in a capped scope,
with the suite's own `node --test` shape:

```text
node --test --test-timeout=240000 bin/mvm-guest-detached-script.unit.test.ts bin/mvm-guest-step-command.unit.test.ts
… tests 2 / pass 2 / fail 0 / duration_ms 60550.607247
✔ bin/mvm-guest-detached-script.unit.test.ts (60537.761871ms)
✔ bin/mvm-guest-step-command.unit.test.ts (30660.714129ms)
```

So the two pass beside each other today,
one of them taking 60,537 ms,
and the failure appears only with the rest of the package's unit files in the run.
That is why the brief's task begins with the cause:
neither this run nor the rounds' reports show one.
Nothing in the two files needs a guest:
both start a stand-in `mvm` on a fixture's own search path,
so the cause can be found on this host.

## 6723 git-policy-cli: a GH006 retry plan is not reported as failed at its count when its last try comes back without the GH006 words

A brief is written:
`6723-a-counted-push-plan-ends-at-its-count.brief.md`.

The code asks the ended try's words,
`package/git-policy/cli/src/native/push/push_retry_failure.rs:405`
(`return protected_branch_refusal(output).is_some() && try_number >= PROTECTED_BRANCH_TRIES;`).
Its one caller is `package/git-policy/cli/src/native/landing/service_work_drains_awaiting_the_due_push_retries.rs:171`,
and the stored plan holds no cause
(`package/git-policy/cli/src/native/push/push_retry_store_plan_record.rs:56` to `:63`,
record version `1` at `:32`).
That contradicts a recorded sentence of the specification,
`package/git-policy/cli/SPEC.md:11402` to `:11403`:

```text
A try the push spent on a stall or an offline failure counts too, since the plan names a try and not a cause.
```

and the package's own planning page classifies the contradiction as work and not as a question,
`doc/planning/cli-git-push-refused-by-the-server-with-gh009.md:2351` to `:2355`:

```text
That is a defect against the recorded rule, it is why a `GH006` plan can outlive its count, and it should be filed and repaired whichever answer question 1 gets.
```

So the count is the bound the project recorded,
and the brief asks for it.
The other way the issue names,
correcting that sentence of the specification,
would drop the bound the recorded rule states,
so the brief does not take it.
Where the words a stop prints for a stall or an offline last try need a decision the record does not make,
the round asks in its report,
as the issue itself says the present words are not true of such a try.

## 6681 git-policy-cli: an offline pnpm install of a registry dependency fails in a ZFS clone, because pnpm will not use a store it cannot hard link from

The owner's to decide.

The issue's wanted list has three parts,
and the store half is a choice of the project's,
not the repair of a fault:

```text
Wanted: the design's "Dependency repair and watchers" passage says what the repair does for a registry dependency on this layout (which store, set how, and what a clone inherits); the repair is changed if it cannot work as designed; and a guest arm shows a registry-backed install repaired in a clone.
```

Which store a clone uses was answered by the owner on 2026-11-02 with "Set the shared store (Recommended)",
recorded at `doc/planning/cli-git-main-worktree-ignored-copy.md:1137` to `:1140` and set in `pnpm-workspace.yaml:566` to `:591`
(`storeDir: ${HOME}/.local/share/pnpm/store` and `virtualStoreType: global`),
and the design's passage carries the same answer
(`doc/planning/cli-git-zfs-worktree-design-proposal.md:2432`,
"Keep the pnpm store in home at `${HOME}/.local/share/pnpm/store`").
What the issue reports is that pnpm refuses that layout on a measured arm,
so the sentence that decides the work is the issue's own condition,
"the repair is changed if it cannot work as designed".
Changing it amends a decision the owner made and a passage the project accepted
(`doc/decision/cli-git-zfs-worktree-design.md`,
"The project accepted the ZFS worktree route"),
and the other road,
a guest arm that shows the accepted layout working,
decides nothing until someone measures it.
So the answer is the owner's,
and this round writes no brief that would pick one.
The measurement itself,
one guest and two pnpm runs,
is cheap,
and a round can make it once the owner says which way the work is to decide.

## 6680 git-policy-cli: the ZFS add route declined one add after its gate and said nothing, leaving Git's own checkout

A brief is written:
`6680-a-zfs-add-the-route-declines-says-so-in-one-line.brief.md`.

The path stands on this commit,
and the code narrows the issue's own guess.
`package/git-policy/cli/src/native/worktree_clone_add_route/add_route_run.rs:139` returns `None` when the account
companion refuses the managed attach,
and `None` is the ordinary route,
which says nothing.
The companion prints its own lines as it refuses
(`package/git-policy/cli/src/native/account_companion/companion_parent.rs:71` to `:75`,
`package/git-policy/cli/src/native/account_companion/companion_lines.rs:164` to `:182`,
and `package/git-policy/cli/SPEC.md:5013` to `:5015`),
so a companion that refused would have said something.
The route's silent decline is the preflight's,
at `add_preflight.rs:177` and `:185`,
where a source the fill's own restore cannot prove takes the ladder after a `diagnostic_log::debug` line
that a person never sees (`package/git-policy/cli/SPEC.md:5058` to `:5062`).
The issue's cause is not shown,
and one sighting in a guest with no user manager is all there is,
so the brief's task begins with finding the cause in a guest and ends with the line a person reads.
Nothing on that path ends a process or destroys a dataset,
and the guest run it names is a local one.

## 6678 git-policy-cli: a finished ZFS removal leaves its staging folder in the account's cache

Not for a brief of mine:
**it changes the ZFS removal's own order.**
The staging folder's life is one of the removal's steps,
and a cleanup after a finished removal is not a call at the end:
`clean_up_staging_folder` refuses while the claim's owner is still alive
(`package/git-policy/cli/src/native/worktree_clone_unmount/staging_cleanup.rs:185`,
and the owner check above it),
so where the cleanup runs,
and what proves the wrapper may remove the folder at that moment,
is an ordering decision inside the removal.
The specification's sentence stands at `package/git-policy/cli/SPEC.md:10161` to `:10162`
("The wrapper creates and removes the folder;
the handler never does"),
the wrapper makes the folder at
`package/git-policy/cli/src/native/worktree_clone_removal_proof_and_plan/removal_entry_unmount_and_plan.rs:149`
and `…/removal_resume.rs:310`,
and the one cleanup call is the cancellation's,
`package/git-policy/cli/src/native/worktree_clone_removal_cancel/the_staged_state.rs:181`.
The issue's other road,
"or `SPEC.md` says what stays and why",
is a decision about that order and not a sentence a round can pick.
The evidence the issue asks for is the removal's guest arm,
which is the coordinating session's to brief.

## 6677 git-policy-cli: the push after a commit sends a branch made from `origin/main` to `main`, where Git's own default refuses

Done already,
by `d848f21e9d` (2026-11-29T06:43:48-05:00,
"fix(git-policy-cli):
the push after a commit refuses a branch whose upstream has another name"),
whose follow-up `2a92b2680a` (2026-11-29T22:12:57-05:00) put the neighbouring settings where Git's own send them.
Both are ancestors of `main` here.

What was checked,
so that this is done and not only attempted:

- The refusal is in the code the push after a commit reads,
  not only in a note:
  `package/git-policy/cli/src/native/push/auto_push_destination_by_push_default.rs:122` returns
  `ByMode::Refused(skip(…))` from `simple_target` (`:112`) when the branch tracks a differently named branch.
  The `simple` arm at `:285` reaches it,
  and the setting left unset takes the same arm,
  through `by_mode` (`:247`) and `by_mode_with_an_upstream` (`:275`).
  The `upstream` arm beside it at `:286` sends the same branch to the ref it tracks,
  which is the setting the README names.
- The words name both commands Git names and the setting that makes either permanent (`:124` to `:131`),
  which is what the issue asked for:
  whether the push refuses,
  and what it prints then.
- The specification and the README say it:
  `package/git-policy/cli/README.md:567` to `:583` ("A branch whose upstream has another name is not pushed")
  and `package/git-policy/cli/SPEC.md:14892` to `:14915`.
- A control pins it:
  `a_branch_whose_upstream_has_another_name_is_not_pushed`
  (`package/git-policy/cli/src/native/push/auto_push_tests.rs:528`),
  whose fixture `repo_with_differently_named_upstream` (`:494`) makes a `feature` branch tracking `origin/<default>`
  and which asserts the push is skipped,
  that the remote's refs did not move,
  and that the note is what standard error carries.
- The rules every Pi brief carries now say what a round does until the decision lands everywhere:
  `package/pi-shared/subagent-driver/doc/rules-every-pi-brief-carries.md`,
  section "Committing".

The issue's last paragraph reads:

```text
Not known: whether any other commit has reached `main` this way. A search of `main`'s first-parent history for commits that are neither merges nor made in the main checkout would show it, and has not been run.
```

This round did not run it either,
and the report says why:
which checkout made a commit is in no commit's record,
so the search the issue sketches has no field to read.
The only trace of the one commit the issue names,
`55acf10414`,
is that a later commit removed its file from `main`.
That question is left open and is not work a brief can hold.
