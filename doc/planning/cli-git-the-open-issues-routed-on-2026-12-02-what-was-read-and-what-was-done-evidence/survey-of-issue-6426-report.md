# Report: what `main` does for each finding of issue 6426

Status:
 unapproved,
 non-final.
The owner declares completion.
This round read only:
 no file of the repository was changed,
nothing was built,
no test was run,
and no guest,
container or rented machine was started.

This run was ended by a provider's server error at 09:34 on 2026-11-30 (-05:00) and resumed;
nothing of the task changed,
and the reading below is the one that was in hand at the pause,
rechecked against `main` as it stands after the merge.

Worktree:
 `pi-survey-what-main-does-for-each-finding-of-issue-6426-on-held-push-and-landing-branches`,
branch `docs/survey-what-main-does-for-each-finding-of-issue-6426-on-held-push-and-landing-branches`,
merged to `origin/main` at `dd69785fda6d15d4b3c0c6618b4358345e81b6d1`
(2026-12-02T09:56:31-05:00).
The reading was taken at `main` `22fbd921e8989592023498933777bc5b9684f594`
(2026-12-02T08:03:56-05:00),
and the merge brought 32 commits and then four more.
A diff of the folders and files every verdict here rests on,
 from the reading to the merge,
prints two files,
`worktree_clone_forced_removal/the_holders_a_forced_removal_hands_over.rs` and
`landing/service_index_machine_tests.rs`,
and this report cites neither:

```sh
# run in the worktree
git diff --stat 22fbd921e8..HEAD -- package/git-policy/cli/src/native/push \
  package/git-policy/cli/src/native/service/service_server.rs \
  package/git-policy/cli/src/native/service/service_provision_host_and_manager.rs \
  package/git-policy/cli/src/native/landing package/git-policy/cli/src/native/merge \
  package/git-policy/cli/src/native/repair package/git-policy/cli/src/native/foundation
```

`SPEC.md` did move,
so every `SPEC.md` line it cites was re-read after the merge and the three numbers were corrected
(`14365` to `14372`,
`14377` to `14375`,
`25191` to `25195`).
The branch holds no commit of mine,
because this round's only outputs are these two files under `keep/`,
as its brief says;
nothing was committed,
so there was nothing to push.

## The count of findings by verdict

41 findings were weighed in the issue's own order,
in 46 rows
(five rows name a defect the 2026-11-16 review found in a branch,
not a state of `main`).

- `ROUND`:
  3 (`F4`,
  `F25`,
  `F32`;
  `F25` and `F32` are one state of `main`,
  the retiring service's exit,
  which the issue names in two of its sections).
- `SENTENCE`:
  12 (`F6`,
  `F11`,
  `F19`,
  `F26`,
  `F29`,
  `F34`,
  `F35`,
  `F38`,
  `F39`,
  `F42`,
  `F43`,
  `F46`).
- `KEPT`:
  23 (`F1`,
  `F2`,
  `F3`,
  `F5`,
  `F7`,
  `F8`,
  `F9`,
  `F10`,
  `F12`,
  `F13`,
  `F14`,
  `F15`,
  `F16`,
  `F17`,
  `F20`,
  `F21`,
  `F22`,
  `F23`,
  `F24`,
  `F33`,
  `F37`,
  `F44`,
  `F45`).
- Not reached by reading:
  3 (`F18`,
  `F27`,
  `F28`).

## Each `ROUND` in one line

- `F4`,
  a push of a branch that is not checked out:
  what is lost is a published statement on `origin/topic`
  (`Merge origin/topic into main` and "advanced after the commit landed",
  neither true) and the pushed branch left behind its own merge;
  it is reached by any typed `git push origin topic` whose remote moved,
  with no person forcing anything;
  the cheapest change is one field
  (`the_stacking_of_a_failed_push.rs:260`,
  `plan.branch_ref` from the pushed update's `remote_ref` instead of the worktree's `HEAD`)
  and one control in the shape of the branch's
  `a_typed_push_of_a_branch_that_is_not_checked_out_is_named_after_that_branch`.
- `F25` and `F32`,
  the service's exit:
  what waits is the client that asked the service to retire,
  which waits `RETIREMENT_WAIT` (10 s,
  `service_provision_host_and_manager.rs:75`) and then fails its commit,
  while the service goes only when its sync queue empties
  (a queue the repository's own record shows taking 62,465 ms,
  `doc/troubleshooting/git-policy-cli-service-answers-a-commit-late-while-a-round-is-busy.md`);
  it is reached by the idle exit,
  a retire,
  a closed socket and a worktree that goes,
  each at `service_server.rs:332`,
  `:349`,
  `:355`,
  `:417`;
  the cheapest change is one ceiling on `drain()`
  (`service_durable_the_background_sync_thread.rs:256`) that answers the exit and leaves the rest to the write-back,
  and one control that a service asked to retire has left within it.

## Each branch or tip in one line

- `52701f4a5b`:
  holds `F4` (the push of a branch that is not checked out)
  and the eleven controls that keep that branch following its own merge;
  everything else it mends is `KEPT` on `main`.
- `a38c6dbcc7`:
  the same line of work as `52701f4a5b`;
  holds `F4`'s family and nothing `main` needs otherwise.
- `a2f64e8f36`:
  holds nothing the finding names,
  by this reading;
  its additions are a claim on the relink record and a once-only proof.
- `d12acf3d2a`:
  holds the exit's bound (`F25`,
  `F32`) and,
  not weighed,
  `F27`,
  `F28`,
  `F31`.
- `bdcdbca2d6`:
  holds the exit's bound (`F25`,
  `F32`) and the three binary controls of that section.
- `f350db8065`:
  holds the same drain change as `bdcdbca2d6` and nothing else.
- `44647d7aa6`:
  holds the owed-sweep record (`F37`'s stronger form) and the guard (`F38`).
- `ad03d5c8cf`:
  `F18`,
  not reached.
- `b5353bf258`:
  `F19`,
  the ceiling on the gate records.
- `bba41f27d6`:
  the bound on the repository-location read,
  met on the way.
- `874425487f`:
  holds nothing `main` lacks;
  `main`'s log queue drops and counts a line that finds no room
  (`a_stream_nobody_drains_holds_no_caller`).

## My reading of the issue

Three of the five sections are covered by `main` today,
on paths written before the issue and stated in the code:
the relink's wake (`F20`,
`F21`),
the landing's three waits (`F22` to `F24`,
the slow lane and the pool's reserved place),
and the stopped push's sweep and lock judgement (`F37`,
with `F42` to `F45` for what may still be long).
Two are not:
a typed push of a branch that is not checked out is still worded into the checked-out branch
and leaves the pushed branch behind (`F4`,
which is the state the issue quotes in its own words),
and the commit service's exit still waits on its sync queue with no deadline
(`F25`,
`F32`).
The routing round's closing comment read the ceilings and the retirement wait;
`RETIREMENT_WAIT` bounds the client,
not the service,
and the ceilings it read are real.
Closing the issue on that comment would be wrong on two of its five sections,
as the comment itself said it had not covered each path.

## Verdicts I could not reach by reading, and what would settle each

- `F18` (the retry drain forgets a plan a notice could not be written for):
  reading `push/push_retry.rs`'s failure path together with `push_retry_store.rs`,
  or a probe of a plan whose notice cannot be written.
- `F27` (a package repair's clone removing a destination file it never made):
  `main`'s package-repair write path against the branch's own control for it
  (`git show d12acf3d2a -- <the repair files>`).
- `F28` (a look cut at 150 s while a trash is inside its 120 s bound):
  the branch's look and its lease constants against `main`'s `CLAIM_LEASE`.
- Two branch-only rows are not findings against `main` and are outside the counts:
  `F30` and `F31` (protocol `taken` with no version change,
  and the 240 s lease).
- One row is a reading rather than a control:
  `F17` (`git rm --cached` at a path the merge writes),
  where `main`'s capture holds the state as a deletion and no control drives that exact shape.

## Seen on the way

- `main`'s explicit-push reconcile advises `update main with git merge --ff-only -- origin/topic`
  for a push that had nothing to do with `main` (`auto_push_reconcile_run.rs:426`).
- `main`'s repository-location read calls `std::fs::canonicalize` on the round's own thread with no ceiling
  (`repo_read/repo_read_layout.rs:306`,
  from `commit/capture_invocation.rs:191`),
  which is what `bba41f27d6` mends.

## What was run to check these two documents

- The repository's linter,
  from the worktree's root:
  `/home/user/Monochromatic/.cache/toolchain-bin/monochromatic-lint --config monochromatic-lint.config.jsonc`
  on both files,
  with `--fix` for the line breaks its `markdown/semantic-line-breaks` rule asks for
  and a join of the pairs its `markdown/semantic-line-breaks-at-no-boundary` warnings named.
  The last run printed nothing and exited 0.
- `pandoc --from=gfm --to=html5` on both,
  and the rendered output read
  (`keep/table.html`,
  `keep/report.html`).
- `keep/check-quotes.py`,
  which checks 146 quotations and cited lines of `table.md` against their files;
  its last run is `keep/check-quotes-output.txt`
  (`{"checked": 146, "failures": []}`).
- A `grep` for an em dash and for an en dash in either file finds none.
- After the merge of `origin/main` the linter was run once more and printed nothing (exit 0),
  `check-quotes.py` was run once more (149 quotations and cited lines,
  no failure),
  and both files were rendered again and read.
- The "Committing" section of `package/pi-shared/subagent-driver/doc/rules-every-pi-brief-carries.md`,
  read at `origin/main` `dd69785fda`,
  was followed:
  this round adds no workspace package and changes no `package.json`,
  so it regenerates no `pnpm-lock.yaml`,
  and it changes no lint configuration.
  Its copy is kept as `keep/rules-every-pi-brief-carries-on-origin-main-2026-12-02.md`.

## The two outputs

- `doc/planning/cli-git-the-open-issues-routed-on-2026-12-02-what-was-read-and-what-was-done-evidence/survey-of-issue-6426-table.md`
- `doc/planning/cli-git-the-open-issues-routed-on-2026-12-02-what-was-read-and-what-was-done-evidence/survey-of-issue-6426-report.md`

The measures and logs a reader of these needs are in the same `keep/` folder:
 `issue-6426-body.md`
 (the issue's body as `gh` printed it),
 `issue-6426-comment.md`
 (its one comment),
 `issue-6426.txt`
 (`gh issue view 6426 --comments`),
 `issue-6426.json`
 (its title,
 dates,
 state,
 labels and comment count),
 `branch-52701-tests.rs`
 (the branch's control file read whole),
 `check-quotes.py`
 (the script that checks every quotation and cited line of `table.md` against its file;
 its last run,
 after the merge,
 is `check-quotes-output.txt` and reported `{"checked": 149, "failures": []}`),
 `check-quotes-output.txt`,
 `fix-line-breaks.py`
 (the script that joined the line pairs the linter's `markdown/semantic-line-breaks-at-no-boundary` warnings named),
 and `rules-every-pi-brief-carries-on-origin-main-2026-12-02.md`
 (the rules file as `origin/main` holds it after the merge).

## What I chose that the brief did not decide

- The brief says "a table";
  the repository forbids pipe tables (`AGENTS.md` rule `MD5`),
  so the table is one section per finding,
  whose first line is the finding and its verdict.
- The issue's two sections that name one state (the landing's drain and the retiring service's bound)
  are weighed once as `F25` where the issue first names it and once as `F32` where its own section titles it,
  so each section has its verdict.
- Rows that name a defect the review found in a branch (`F30`,
  `F31`,
  `F36`,
  `F40`,
  `F41`) are marked "not a finding against `main`" and left out of the count,
  because the issue asks what each branch mends,
  not whether a branch is right.
- `F17` is given a verdict from my reading of the code and says so.
- `a38c6dbcc7`,
  `de9bb8c909`,
  `2d3d754c7d` and `5ca7b7cc9c` are covered by what their successors name,
  and their own controls were not read.

## What I did not read, and why

- The landing's 370 files,
  read as `landing/mod.rs`'s table of contents plus the files the findings name
  (the slow lane,
  the module reserve,
  the durable syncs,
  the service loop,
  the messages).
  A whole read was not in this round's reach,
  and the routing comment's gap was the one to close:
  whether each named wait has a path and a control.
- Every repository record under `doc/`;
  I searched for the findings' own words
  (`grep --line-number --recursive --ignore-case 'not checked out' doc/`),
  and read the four records that matched,
  plus the troubleshooting doc of the service's late answers.
- The briefs' own `doc/planning/cli-git-no-unbounded-waits.md` was read to its rule and its first section only.
- `main`'s merge isolation is 38,584 lines;
  I read its recovery decisions,
  its carry's kept paths and its late-changes and holder controls by name and assertion,
  not every line.
- The package's guide `package/git-policy/cli/doc/how-to-write-this-packages-code-and-tests.md`
  was read to its table of contents only,
  which is what the brief allows,
  and the sections it pointed at were used to find the controls' files.
- Nothing was probed:
  no control could be run in this round,
  so every verdict rests on the code,
  the controls' source and the repository's records,
  and `F6`,
  `F11` and `F17` say where they rest on my reading alone.

## Nothing of mine is left running

No process,
`systemd-run` unit,
container or guest of this round is left.
No `systemd-run`,
`systemctl`,
`mise` task,
`cargo`,
`podman` or `mvm` command was run at all;
the only commands were `git` reads,
one `git fetch` and one `git merge --ff-only` of `origin/main` (the resume's own instruction),
`gh issue view`,
one read-only `gh api compare`,
`grep`,
`sed`,
`wc`,
`ls`,
`diff`,
`awk`,
`python3` on local files,
and `pandoc` to render these two documents.
No scope or unit of this round was started,
and `systemctl --user list-units --no-ask-password --no-pager` shows none of mine;
the failed `run-` scopes it lists belong to other rounds and were not touched.
The only processes that name this round are the driver's own,
which run this session.
