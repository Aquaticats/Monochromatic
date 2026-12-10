# What the commit service should do with a push the server refuses with GH009

**Unapproved and non-final.**
The owner declares completion,
and nothing here is a decision.

Written 2026-11-27T03:39:42-05:00 by the Pi round working in `.claude/worktrees/pi-issue-6559-proposal-for-pushes-the-server-refuses-with-gh009`,
on branch `docs/planning-issue-6559-proposal-for-pushes-the-server-refuses-with-gh009`,
from `main` at `e0521efb8c`,
for the owner's answer to [issue 6559](https://github.com/Aquaticats/Monochromatic/issues/6559).
Revised 2026-11-29T06:48:36-05:00 by the Pi round working in `.claude/worktrees/pi-cli-git-push-refused-by-the-server-with-gh009-revised-against-its-gate-read-with-what-changed-since-and-questions-that-stand-alone`,
from `main` at `7935651326`,
against the first gate read of 2026-11-29.
Revised again 2026-11-29T19:11:03-05:00 by the Pi round working in `.claude/worktrees/pi-cli-git-push-refused-by-the-server-with-gh009-its-first-question-carries-the-count-and-the-last-try-rule-and-says-what-each-answer-tells-a-person`,
from `main` at `d264250d21`,
against the second gate read of 2026-11-29,
which read the revision before this one.
Both reads are second passes by readers of the same vendor as the coordinating session,
so neither is an independent review.
This revision changes no code,
builds nothing,
and settles nothing.

A note added 2026-11-30T14:20:25-05:00:
the owner has answered both questions this page still asked.
Question 1,
"Keep trying (Recommended)" on 2026-11-29,
is on `main` since `7499bb14d9`.
Question 4,
"No extra upload (Recommended)" on 2026-11-30:
the service runs no `git lfs push --all` on a refusal.
Questions 2 and 3 fell away with the first answer.
Both answers are in `doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md`.

The LFS note this page points at is `doc/troubleshooting/github-lfs-integrity-rejection.md`,
linked as [the LFS note][].

What is not known yet,
and what this page therefore cannot settle:

- what the owner decides;
- whether the readable refusal and the bare `(failed)` refusal are one condition of GitHub's or two.
  Three readable refusals with recorded commits were pushes of `main`,
  and the three bare ones were pushes of branch names,
  so the target ref is a candidate the page's measurements never separated;
- whether a retry of a refused commit ever lands that same commit.
  Every landing of a refused commit this repository records was by a later push,
  most of them a new commit of the same branch,
  and two by a plain `git push` made outside the service.
  The boot's reading of its plan lines found none that landed the oid it was planned for,
  and the journal that held those lines is gone;
- where the rounds quoted in the issue read their `GH009` line from,
  since the commit service's own record of those three pushes holds no `GH009` line at all;
- what a plan born of one shape does when a later try comes back in the other.
  Today such a try ends the plan,
  because it reads as a decline (`service_work_drains_awaiting_the_due_push_retries.rs:269`),
  and no answer here says what it should do instead.

## The order the questions must be answered in

Question 1 is answered before any work starts,
and it settles what the service does with a readable `GH009` refusal:
stay final,
try a bounded number of times,
or keep trying.
It is the only answer a build waits on.
The count and the width of a bounded answer are answers inside the question rather than parts of one option,
because a bound whose count the owner cannot set is a bound chosen for them.

Question 2,
whether a plan born of a bare `(failed)` refusal is bounded too,
is asked only if question 1 is a bounded answer.
It amends the decision of 2026-11-11 that left every cause but `GH006` uncounted,
so it is not the page's to take by default,
and it changes nothing about the readable shape.

Question 3,
what a stop record names,
is asked only if question 1 is not the answer that never stops.
The words it chooses are the words the samples under question 1 already show,
so an answer here other than the first changes those samples,
and the question says so.

Question 4,
whether the service offers the repository's LFS objects again on a refusal,
is asked last and stands on its own:
no answer to question 1 changes it and it changes no answer to question 1.
The page's own default is its first answer,
no upload,
because the measurement here says the step has nothing to send.

Nothing else on this page is the owner's.
What follows from an answer,
or from the owner's recorded words,
is work,
and it is listed under "Work that is not the owner's" rather than asked.

## What changed since this page was written

This section is the second gate read's first requirement:
what is no longer true of the page,
checked against `main`,
merge by merge,
and what each change does to each option.
The check was made 2026-11-29T19:00 at `d264250d21`,
the head of `main` in the worktree this revision was written in.

### Merge by merge

`git log --oneline 7935651326..HEAD` answers `336` commits,
`94` of them merges,
so a merge-by-merge account of every one would be the repository's whole day.
The account below is of the commits that touch what this page names,
by path and by subject.

The six files the options name hold no change at all:
`git log 7935651326..HEAD -- push_retry_failure.rs push_retry.rs push_retry_pauses.rs service_work_planned_retry.rs service_work_settling_a_verdict.rs service_work_drains_awaiting_the_due_push_retries.rs` answers nothing,
and the same log from the page's own first commit `e0521efb8c` answers nothing either.
So the classifier,
`out_of_tries`,
the pauses,
the retry notice and the two landing files are the code this page has always described.
Every `path:line` this page writes into `push_retry_failure.rs` was re-read at `d264250d21`,
and each names the declaration the page says it does.

Five commits touch the push and landing folders (`git log 7935651326..HEAD -- package/git-policy/cli/src/native/push package/git-policy/cli/src/native/landing`):

- `d848f21e9d`,
  merged by `a075e309db` at 2026-11-29T07:27:39-05:00:
  a branch whose upstream has another name is not pushed,
  as Git's own default refuses it (`README.md`,
  the passage that reads "a branch whose upstream has another name is not pushed").
  It is a refusal of the wrapper's own before anything is sent,
  so no server answers and no shape of this page changes.
- `7bcc214ff4` and `d9a569680f`,
  style commits of that round;
- `bc792ef3b5`,
  a refactor that moves items down in the push,
  candidate,
  commit and lock watchers and gives the child watcher plain terms;
  it touches no `push_retry` file and reads no refusal;
- `b1bf388b71`,
  which holds the ZFS clone removal plan's stamp by value across a time zone or a summer-time change.
  It is not the push retry plan,
  and it stores the same fields a plan held before.

None of the five reads a refusal.
`package/git-policy/cli/src/native/lfs` holds no commit in the range,
so the upload step the page describes is the code it describes.
`package/git-policy/cli/SPEC.md` and its `README.md` hold `27` commits,
including the passage `d848f21e9d` added,
and the line cites this page made into both of them no longer name the passages they quote.
This revision cites those three fast-moving files by heading and by the text it quotes,
and keeps `path:line` only where the file hardly moves at all.

The wrapper's version at `main` is `0.6.1-alpha.56`,
released by `1a5a5db0a8` at 2026-11-29T11:15:40Z;
`0.6.1-alpha.55` (`4c12613fd1`) repaired an unforced removal of a proved ZFS clone,
and neither names push retry or refusal classification.

Two things about the record behind the figures changed:

- the user journal now holds three boots,
  the earliest starting 2026-11-29T04:19:27-05:00 (`journalctl --user --list-boots`),
  where the previous revision's read saw four and the page's own reading saw the boot of 2026-11-26T09:53:47-05:00.
  Every figure taken from that boot is now a one-time reading,
  and so is every figure the journal of 2026-11-28 would have given;
- the repository's LFS endpoint is no longer in Git's configuration.
  The tracked file `.lfsconfig` names it,
  and the per-machine token went live at 2026-11-29T17:17:57-05:00 with the shared secret removed (`doc/troubleshooting/lfs-credential-in-url.md`,
  its section "The per-machine Worker went live on 2026-11-29").
  The wrapper still runs its upload for this repository:
  `git lfs version` is `3.8.1`,
  the local Git configuration holds four `lfs.*` keys (`git config --local --get-regexp '^lfs\.' | wc --lines` answers `4`),
  and `uses_lfs` counts a key of the local,
  worktree or command scope and never a global one (`lfs_pre_push.rs:87`).
  What the upload reaches is the endpoint in `.lfsconfig`,
  which is this project's own server and not GitHub's LFS endpoint.

### What each change does to each option

- A:
  nothing in the classifier or the plan,
  and one thing to its record:
  it says nothing about what the upload did,
  because this repository's client uploads to its own endpoint,
  and the page cannot show what reached GitHub.
- The three bounded answers,
  E,
  B and S:
  nothing.
  Their count,
  pauses,
  stop and record are written against files that did not move,
  and `0.6.1-alpha.56` is the release their cost figures hold for.
- C:
  nothing.
- The upload add-on:
  one change of substance.
  The endpoint a client uses for this repository is the one `.lfsconfig` names,
  so `git lfs push --all <remote>` here offers the objects to the project's own server,
  and nothing on this page measures what GitHub's check reads.
  The add-on was already the answer the measurement disfavours;
  this is one more reason it cannot be shown to mend anything.

## What the two gate reads found, and what this revision did with them

The first read was made 2026-11-29T06:09 to 06:30 (-05:00) against `3487c07d65`,
in which this file was the one `8530a844f3` added.
The second read was made 2026-11-29T07:35 (-05:00) against `c759106cca`,
the first revision of this file,
and its findings are the second revision's gate read.
Both readers are Claude Sonnet and this page's authors are Claude,
so each is a second pass and not an independent review.
Neither read changed anything or ran a build,
test or container.

Each finding below is given in its reader's own words,
beside what it rests on and what this revision did with it.
A finding the revision could not close says what closing it needs.

### The second read, of the second revision

The second read's verdict is that the four questions are not ready,
and it lists five changes as the fewest that would make them ready.
All five are made here,
and each finding that names one says which.
The read also suggests that questions 2,
3 and 4 take the page's own default with a veto open.
This revision takes that for questions 3 and 4,
which say in their own text which answer the page has taken and that the owner may say otherwise,
and does not take it for question 2,
because bounding the bare shape amends a recorded owner decision and is therefore the owner's.

#### High

- H1,
  "the last-try rule needs a stored cause the plan does not have,
  and it is the revision's choice,
  not a quoted decision".
  Held in part,
  and the part that does not hold is the part that matters:
  the rule is not this page's choice.
  The plan does hold no cause (`push_retry_waiting_branches.rs:35`,
  `:65`,
  `push_retry_store_plan_record.rs:56`,
  and its stored record is version `1`,
  `:32`),
  which the page never said.
  But the rule itself is written in `SPEC.md`:
  a counted cause is "given `PROTECTED_BRANCH_TRIES` tries in all",
  "and is then reported as failed",
  and "A try the push spent on a stall or an offline failure counts too,
  since the plan names a try and not a cause."
  The shipped `out_of_tries` asks the words of the try that just ended (`push_retry_failure.rs:353`),
  which does not keep that sentence:
  a plan whose fifth try comes back with no code goes on past its count.
  What this revision did:
  it quotes those three sentences,
  names the stored cause as part of every bounded answer,
  says a stall or an offline last try ends a bounded plan because the recorded sentence counts it,
  says `GH006` plans gain the same stop when `out_of_tries` is repaired,
  and lists that repair as work rather than as the owner's.
- H2,
  "the page says C tells nobody,
  and the source says every C try writes a record the person reads".
  Held.
  Every retried failure is recorded for the person with the retry notice
  and the server's words (`service_work_settling_a_verdict.rs:192`,
  `service_work_drains_awaiting_the_due_push_retries.rs:251`),
  the record says the service keeps trying (`push_failure_notice_words.rs:171`),
  and the next wrapper command in that worktree shows it once (`push_failure_notice.rs`,
  its top doc).
  C also writes a journal line on every try,
  because a refusal it no longer reads as a decline is a reason the release does not know (`service_work_pushes.rs:170`).
  What changed:
  C no longer claims to tell nobody.
  What C never writes is a terminal record,
  and the ranking now compares a stop sentence against a still-trying sentence.
- H3,
  "the top pair rests on `164` and `324` seconds,
  which are pauses plus one push,
  and on an inversion test that points the wrong way".
  Held.
  `164` is `150` of pauses plus four pushes of `3.513` seconds,
  `324` is `310` plus four of them,
  and `13.5` is `10` plus one.
  The window moves with the push:
  whether the five-try answer's last try passes `204` seconds is arithmetic on the push's own time,
  and it does only when a push takes more than `13.5` seconds,
  and the page now says so and gives the window as pauses plus the pushes' own times.
  The inversion test is corrected:
  a clearance timed between a bounded answer's last try and C's next one confirms that answer's
  place rather than inverting it,
  and what would invert the order is a clearance timed after every bounded answer has stopped,
  which would put C first,
  or a refusal still refused after every try,
  which would put every bounded answer below C on nothing but the host's load.
  What changed:
  the arithmetic section,
  the corrected test,
  and a sized bound offered so that a bound which does pass `204` seconds is reachable.
- H4,
  "the bounded options are offered at two counts,
  and the page calls both too short for its only timed clearance".
  Held.
  The count is now an answer inside question 1:
  two tries,
  five,
  six,
  or no count.
  Six is the smallest count whose last try starts after `204` seconds,
  which is the sizing method the audit records for `GH006` (`doc/planning/cli-git-shipped-limits-audit.md:2380`),
  and the page says that is arithmetic from the shipped pauses and not a measurement.

#### Medium

- M1,
  "questions bind each other without the page saying so".
  Held.
  The samples under question 1 no longer answer question 3 for the owner,
  each answer of question 1 says which of the other three questions is asked after it,
  question 4 is written so that its answers carry no count and presume no answer to question 1,
  and question 3 says that its first answer is the words the samples show.
- M2,
  "E's 'gives up' claim in question 1 contradicts the page's own evidence".
  Held.
  The only timed interval is `0` to `204` seconds,
  and "all of the recorded ones that were timed" is one interval whose clearing moment is not recorded.
  The three refusals of 2026-11-26 are the bare shape,
  which E does not touch,
  and the issue and [the LFS note][] describe the third round differently,
  so the sentence is gone and E's cost is stated as what it is.
- M3,
  "the proposed shipped strings state facts about this repository and one unmeasured claim".
  Held.
  The wrapper is released,
  so "this repository" in a string it prints means the reader's repository;
  "within minutes" measures when a branch next published and not when a refusal cleared.
  All three samples now say what the server said and what a push by hand does,
  and no sample claims what any repository's record holds.
- M4,
  "the headline evidence sentence in question 1 counts a refusal whose end is not recorded
  and omits outside evidence of a retry".
  Held.
  The count is fifteen readable refusals whose end the record holds,
  the `2026-11-09` refusal is named as one whose end is not recorded and left out of the count,
  what became of the three bare refusals with no later push is stated as not recorded,
  and the git-lfs thread's third-party report of a third try that landed is named with its differences.
- M5,
  "the ranking criterion's workload premise is unmeasured and cut by the page's data".
  Held.
  Eleven of the thirteen refusals were carried by the branch's next landed push,
  median `3.8` minutes,
  and no recorded refusal is shown to belong to a branch that stayed quiet,
  so the premise is stated as unmeasured and named as what would justify C.
- M6,
  "the evidence that would close the question has no mechanism,
  and the retained journal is shrinking".
  Held.
  The work list now names the capture:
  the session that meets the next refusal copies its journal line and that worktree's failure record
  before the next command in that worktree can remove them,
  and tabulates the two shapes.
  The retained window holds no refusal to practise on:
  `423` push records and no refusal of either shape (the command is given under "The figures this page uses").

#### Low

- L1,
  "the six-file log is misreported".
  Held,
  and the figure is smaller than the read found:
  at `d264250d21` the log answers no commit at all.
  The paragraph about `03cad3178d` stays,
  because that commit's change to `service_work_pushes.rs` is real,
  and it is a seventh file.
- L2,
  "\"the 70 is withdrawn\" is not true of the page".
  Held.
  The page no longer says the `70` is withdrawn.
  It says the boot held both counts,
  that what the difference was cannot be told now,
  and that the one claim taken from the plan lines is a reading of those lines that cannot be repeated.
- L3,
  "cost lists still omit three changes".
  Held.
  The costs now name the stored cause,
  `unrecognised_rejection` (`push_retry_failure.rs:361`,
  called at `service_work_pushes.rs:170`),
  and the list of names a release may expose (`source_guard/items_nameable_from_outside_release.txt`,
  its `final_failure` and `out_of_tries` lines).
- L4,
  "\"within seconds\" and \"same minute\" for a pair `92` seconds apart".
  Held.
  The pairs are given as two within eleven seconds and one ninety-two seconds apart.
- L5,
  "two readable refusals with recorded commits,
  or three".
  Held.
  Three readable refusals have recorded commits and all three were pushes of `main`;
  three bare refusals have recorded commits and all three were pushes of branch names.
- L6,
  "the add-on section".
  Held,
  all three parts.
  The dry-run question is answered from the client's own source,
  the `--all` failure for a missing local object is added to what the add-on gives up,
  and the twenty-two request figure is marked as presuming that every stored object is reachable.
- L7,
  "\"ten times longer\"".
  Held.
  The figures are given and no multiple is claimed.
- L8,
  "question 1's answers are listed worst first and numbered against option letters".
  Held.
  Question 1 lists its answers best first,
  marks the first as the page's own preference,
  and names each in plain words with its letter after them.
- L9,
  "line numbers into `SPEC.md`,
  `README.md` and the handover are stale at the commit the owner reads".
  Held,
  and worse at `d264250d21`:
  the `SPEC.md` passages stood about two hundred lines later than this page cited them,
  the `README.md` ones about fifty-four,
  and the handover's eleven earlier.
  Those three files are now cited by heading and quoted text,
  which the script under "What a person can check" confirms by finding each quotation in its file.

#### What the second read said the page still lacks

The read lists six things the page does not say and should.
All six are in this revision:
the `GH006` divergence is named as a defect to file,
a mixed plan is named under "What is not known yet" and in the bare-shape walk,
the already-pushed commits of the 17:43:56 merge are under the two-shape question,
C's duty cycle is stated at the ten-minute pause,
a bound plus an end sentence is offered as an answer,
and question 1 no longer hides its count or its last-try rule.

### The first read, of the first revision

#### High

- H1,
  the page predates a timed clearance that bears on the size of the bound.
  Held.
  The sighting of 2026-11-27T17:43:56 and its `204` seconds are now in front of every option that has a bound,
  and the five-try figure is named as not measured on `GH009`.
- H2,
  option C changes every server hook decline and the page did not say so.
  Held.
  C is matched on GitHub's `GH009` words,
  so every other hook decline keeps the decision of 2026-11-03.
  Widening C to every decline is named in C's own section as a further change that amends that decision,
  and is not what C is.
- H3,
  the bound of the bounded answers does not hold across the two shapes,
  so question 1 could not be answered without question 2.
  Held.
  The last-try rule belongs to every counted plan and is now stated inside each bounded answer,
  with the `SPEC.md` sentences it follows from,
  so question 1 is answerable alone and question 2 is the bare shape's own question.
- H4,
  three of the four adjacent ranking reasons fail the repository's rule or contradict the page.
  Held.
  The ranking is rebuilt in delivered terms,
  and the old option D's place in it is gone:
  D repeated the same retry and was a complement of it,
  not an alternative.

#### Medium

- M1,
  the owner decisions that already govern this are not named.
  Held.
  "The decisions that already bind the answer" quotes them,
  says where each stands,
  and says for each option which of them it amends.
- M2,
  "same condition,
  different words" is written as measured.
  Held.
  The page says what it has:
  three readable refusals with recorded commits were pushes of `main`,
  the three bare ones were pushes of branch names,
  the target ref is an untested candidate,
  and the rounds reported readable words on branch pushes that the service's own record holds as `(failed)`.
- M3,
  every journal figure is unrepeatable and most refused commits are named nowhere.
  Held.
  Every journal figure is marked as a one-time reading with the command that took it,
  the figures that can be taken again are taken again,
  and the six commits the repository names are listed with what each push carried.
- M4,
  the options' examples show where each starts,
  not what it ends in,
  and none shows the bare shape.
  Held.
  Each option shows the record it writes first and the record it writes when it stops,
  the bare shape stands beside the readable one,
  and the case of 2026-11-27T17:43:56 is walked through each option.
- M5,
  the add-on's mechanism misses the upload the wrapper already runs.
  Held.
  The upload that precedes every service push is described under "What happens today",
  the add-on is a question of its own,
  and it carries what the client's own documentation says.
- M6,
  the questions are not separable as put,
  and one is not the owner's.
  Held.
  Question 1 offers staying final,
  question 2 is the bare shape alone,
  question 3 is asked only where a stop happens,
  question 4 is the upload and is asked on top of any answer to question 1,
  and accepting the sightings is work and not a question.
- M7,
  the remedy words overclaim and send a person to an action the page's own evidence says is irrelevant.
  Held.
  No record names GitHub's page,
  which names no code,
  and question 3 states what the measurements say about its steps.

#### Low

- L1,
  line drift.
  Held.
  Every `path:line` this page now writes was re-read in the worktree this revision was written in,
  and the three fast-moving files are cited by heading.
- L2,
  "395 MB" is not the objects.
  Held.
  The store is `2180` objects and `362688345` bytes,
  and `395M` is named for what it is,
  the whole `.git/lfs` folder in disk blocks.
- L3,
  two counts for one thing.
  Held.
  The `61` is named as the records whose outcome is `retrying`,
  and the `70` is a reading of the boot's plan lines that cannot be reconciled with it now.
- L4,
  a search that could not find what it looked for.
  Held.
  The page names where a record lives,
  a worktree's own Git directory,
  and says that the search of the service's state folder could never have found one.
- L5,
  build-cost lists are incomplete.
  Held.
  The costs name the words the code chooses,
  the drain's question,
  the last-try words,
  the stored cause and the controls.
- L6,
  "the person's next commit" is not the only trigger.
  Held.
  The page says that a commit or another command moving the tip makes a new push,
  and names the commands the wrapper hands a push after.

## The figures this page uses, and whether they can be taken again

Taken again for this revision,
with the command named:

- the LFS patterns in `.gitattributes`:
  `grep -c 'filter=lfs' .gitattributes` answers `8`,
  at `.gitattributes:3` to `.gitattributes:10`,
  and no nested `.gitattributes` file holds one;
- the LFS store's objects and bytes.
  A worktree's `.git` is a file,
  so the store is read through `git rev-parse --git-common-dir`:
  `find <the common dir>/lfs/objects -mindepth 3 -maxdepth 3 -type f | wc --lines` answers `2180`,
  `du --summarize --block-size=1 --apparent-size <the common dir>/lfs/objects` answers `362688345`,
  and `du --summarize --human-readable <the common dir>/lfs` answers `395M`;
- the journal's retention:
  `journalctl --user --list-boots` answers three boots,
  the earliest starting 2026-11-29T04:19:27-05:00;
- the retained window's contents,
  read 2026-11-29T19:08:39-05:00 with `journalctl --user --since "2026-11-29 04:19:00" --no-pager --output=cat`:
  `324554` lines,
  of which `29458` are a `systemd-run` start line and not a record;
  `423` push records;
  `389` of them `done`,
  `34` `skipped`,
  none `retrying` and none `failed`;
  and no refusal of either shape,
  no `GH009` and no `GH006`;
- the state folder's size and its lack of a refusal's words:
  `du --summarize --bytes` over `~/.local/state/monochromatic-git-policy-cli` answers `9311958`,
  and `grep --recursive --files-with-matches --extended-regexp -e GH009 -e GH006` over it answers nothing;
- what each of the six commits the repository names carried,
  by the path-level read named under "What the refused pushes carried":
  their commit counts,
  their changed-file counts and their `filter` attributes;
- the two external texts this page quotes,
  read again on 2026-11-29:
  GitHub's page "Resolving Git Large File Storage upload failures" names no error code,
  and the `git-lfs` maintainer's comment of 2021-12-16 reads as quoted below;
- the client's own documents and source,
  read on 2026-11-29 at the `main` branch of `git-lfs/git-lfs`,
  with the installed client at `3.8.1` (`git lfs version`);
- the repository's LFS setting:
  `git config --local --get-regexp '^lfs\.' | wc --lines` answers `4`,
  `git config --get-all lfs.url | wc --lines` answers `0`,
  and the tracked `.lfsconfig` names a URL.

One-time readings,
which cannot be taken again because the boot's journal is gone.
Each was taken from the user journal of the boot of 2026-11-26T09:53:47-05:00 to 2026-11-27T03:21:07-05:00,
with a bounded `journalctl --user --since "2026-11-26 00:00"`:

- `211113` lines and `1311` push records in that window;
- `1203` records whose outcome is `done`,
  `61` `retrying`,
  `34` skipped,
  `13` `failed`;
- the `61` by cause:
  `9` with `GH006`,
  `49` with a bare `(failed)` reason and no code,
  `3` a stall or an offline failure;
- the spans of `0.1` to `39.7` minutes for the thirteen,
  of `0.1` to `218.7` for the nine,
  and of `0.1` to `66.8` for the forty-nine,
  with medians of `3.8`,
  `1.1` and `6.7`;
- push times of `2.0` to `601.7` seconds with a median of `4.2`;
- `70` lines about a planned retry,
  which is a different count from the `61` records whose outcome is `retrying`,
  and what the difference was cannot be told now;
- the two windows the thirteen and the forty-nine fall inside,
  and the three pairs of timestamps that show them interleaved.

One-time readings of a fixture,
which no longer exists:
the `0.4` seconds a plain `git push` took against a bare repository
whose `pre-receive` hook printed the two captured lines and exited 1.

## What the issue asks

The issue reports three pushes refused on 2026-11-26 with `remote: error: GH009: Git LFS object integrity could not be checked`,
and says each cleared on a plain `git push` moments later,
as one earlier refusal did on 2026-10-15.
It reads the package's `SPEC.md` as making such a refusal final for the commit service,
and asks the owner "whether a `GH009` refusal gets a bounded retry as `GH006` does",
and for the three sightings to be added to [the LFS note][],
which recorded only the one of 2026-10-15.
The note now holds that sighting,
the three of 2026-11-26,
and a fourth of 2026-11-27,
each under its own heading,
and the issue carries one comment recording the fourth.
Adding them was the issue's second request and is done;
what remains is its question.

## What happens today

### The words the refusal arrives in

GitHub's own message reaches a push as `remote:` lines,
and Git prints a line of its own for every refused reference,
`! [remote rejected] <old> -> <ref> (<reason>)`.
The service reads both,
in `package/git-policy/cli/src/native/push/push_retry_failure.rs:192`:

```text
// package/git-policy/cli/src/native/push/push_retry_failure.rs:192
pub fn final_failure(output: &str) -> Option<FinalFailure> {
    if output.contains(CONFLICT_PHRASE) {
        return Some(FinalFailure::Conflict);
    }
    let protected: bool = protected_branch_refusal(output).is_some();
    for line in rejection_lines(output) {
        if !protected && line.contains(HOOK_DECLINED) {
            return Some(FinalFailure::Declined);
        }
    }
```

`HOOK_DECLINED` is the pair of words the reason carries,
declared at line 72:

```text
// package/git-policy/cli/src/native/push/push_retry_failure.rs:72
pub const HOOK_DECLINED: &str = "hook declined";
```

When GitHub sends the reason `pre-receive hook declined`,
as it did for the thirteen readable refusals the measured boot recorded and for the one of 2026-11-27,
the push is read as a decline,
unless the push's output also holds GitHub's protected-branch words,
which it does not (`package/git-policy/cli/src/native/push/push_retry_failure.rs:96`):

```text
// package/git-policy/cli/src/native/push/push_retry_failure.rs:96
pub const PROTECTED_BRANCH_REFUSAL: &str = "GH006: Protected branch update failed";
```

Only that one code is exempt from the decline rule,
and it is given a counted retry instead (`package/git-policy/cli/src/native/push/push_retry_failure.rs:127`,
five tries whose default pauses add up to two and a half minutes).
`SPEC.md`,
in the section "Merges and commits never fail",
states the rule the classifier implements:
"A hook decline with no such code anywhere in the push's output stays final."
`README.md`,
in the section "Waiting and time limits",
says the same to a reader of the package:

```text
// package/git-policy/cli/README.md, section "Waiting and time limits"
   and a hook on the server that declined the push (a `[remote rejected]` line whose reason ends in
  "hook declined",
  with no protected-branch code anywhere in the push's output).
```

The verdict becomes a failure the service stops on,
in `package/git-policy/cli/src/native/landing/service_work_pushes.rs:163`:

```text
// package/git-policy/cli/src/native/landing/service_work_pushes.rs:163
            Ok(result) => match final_failure(result.shown.as_str()) {
                Some(cause) => Verdict::Failed(match plain_words(cause) {
                    Some(words) => format!("{words}\n{}", result.shown),
```

No plan is written for such a push,
so nothing tries it again until something moves the branch:
a commit or another command that moves the tip makes a new push of the branch,
and that push carries the refused commit with it.
The other commands are a merge,
a pull's merge,
a cherry-pick,
a revert and an applied patch (`package/git-policy/cli/src/native/push/auto_push_trigger.rs:1`,
whose top doc names them).

One local refusal was added on 2026-11-29 and changes none of this:
a branch whose upstream has another name is refused before anything is sent (`README.md`,
the section that reads "a branch whose upstream has another name is not pushed"),
so no server answers it and no shape of this page arises from it.

### What the person reads

The failure record starts with the decline's plain words (`package/git-policy/cli/src/native/push/push_retry_failure.rs:409`),
above GitHub's own lines.
This is the journal line of the refusal at 2026-11-27T17:43:56-05:00,
as [the LFS note][] prints it,
and its words after the colon are the source's own at line 409:

```text
# the commit service's journal, 2026-11-27T17:43:56-05:00
pushed branch="refs/heads/main" oid=0f69dbfe932f8c95605e5f523538ee80253b7e2b items=1 outcome=failed push_ms=3513: monochromatic-git-policy-cli: the server refused this push: a hook on the server (a check the server runs before it accepts a push) declined it, with the message shown below. The commit service stops pushing this branch until your next commit.
remote: error: GH009: Git LFS object integrity could not be checked. Please contact GitHub support.
remote: pre-receive hook declined
 ! [remote rejected]       0f69dbfe932f8c95605e5f523538ee80253b7e2b -> main (pre-receive hook declined)
```

`SPEC.md`,
in the same section,
lists what needs the person,
"for a hook on the server that declined the push without a protected-branch code",
and says such a decline "may succeed if the cause has cleared,
since a decline says what the server answered then and nothing about a later try".

The record lives in the Git directory of the worktree whose commit it was,
and the next wrapper command in that worktree shows it once on standard error,
removing it only once its words are known written (`package/git-policy/cli/src/native/push/push_failure_notice.rs:1`,
its top doc).
It is not a file in the service's own state folder,
which holds landing journals,
retry plans and claim watches.

The first thing a reader of the word list should know is that `plain_words` takes a cause
and not the push's output (`push_retry_failure.rs:400`).
So a decline that names LFS integrity and a decline of any other hook on any other server read the same today,
and a record that names this refusal needs the same match on GitHub's `GH009` words that a retry needs.
That is part of option A's cost and not a change of its behaviour.

### The upload that already precedes every push

Every push the service makes is preceded by the Git LFS upload when the repository has one,
and the upload sends the LFS objects the pushed commits point to,
"exactly as a typed `git push` does" (`package/git-policy/cli/src/native/lfs/lfs_bounded_push.rs:7`,
in its top doc).
The upload runs "only when the Git configuration holds LFS keys" (`package/git-policy/cli/src/native/lfs/lfs_pre_push.rs:12`,
in its top doc),
and a key counts when it belongs to this repository's local,
worktree or command scope and never when it is global (`lfs_pre_push.rs:87`).
This repository's local configuration holds four `lfs.*` keys,
so the step runs here,
and it names objects in runs of `500` (`package/git-policy/cli/src/native/lfs/lfs_upload_plan_itself.rs:79`).

Where those objects go is not GitHub.
The tracked file `.lfsconfig` at the repository root names this project's own LFS server,
which the client reads for a repository's endpoint and which Git's own configuration overrides (`git-lfs-config(5)`,
its "LFSCONFIG" section),
and no Git configuration key names another endpoint (`git config --get-all lfs.url | wc --lines` answers `0`).
So a push that references no LFS object has nothing for that step to send,
a push that references one has had it sent to this project's server before the server sees the push,
and nothing here measures what GitHub's integrity check reads.
Whatever `GH009` is,
it is answered after that upload ran.

### The second shape of refusal, the bare `(failed)`

A refusal also arrives in another shape,
with no `remote:` line and the reason `failed`,
`! [remote rejected] <old> -> <ref> (failed)`.
`final_failure` reads no `hook declined` in that shape,
so the push is retried on the plan's own schedule,
which has no count of tries (`README.md`,
in "Waiting and time limits"):
"A rejection by the server whose reason is none of these is tried again,
and the journal names its line."
Here is one of the three of 2026-11-26,
as the commit service's journal recorded it and as [the LFS note][] prints it:

```text
# the commit service's journal for one of the three, 2026-11-26T19:44:26-05:00, as the push printed it
To https://github.com/Aquaticats/Monochromatic
 ! [remote rejected] f4e8d2fb9b22b0aebf1db770c7ae8c1bb9a01772 -> refactor/git-policy-cli-split-wrapper-start-probe-files-over-the-line-budget-1 (failed)
error: failed to push some refs to 'https://github.com/Aquaticats/Monochromatic'
```

That output names no code and no hook,
so nothing the service receives in that shape says which cause answered,
and the label "pre-receive" is this repository's reading and not the output's.

The two shapes are not shown to be one condition.
What the record holds is this:

- the three readable refusals whose commits are recorded,
  `634b29b15e`,
  `0bd15253d5` and `0f69dbfe93`,
  are pushes of `main`,
  the first of them at 2026-10-15;
- the three bare ones are pushes of round branches,
  one of them the first push of a new branch,
  and the rounds that made them reported the readable `GH009` words for the same pushes;
- the readable and the bare records fall within seconds of each other in the measured boot,
  three times,
  two of the pairs within eleven seconds and one ninety-two seconds apart,
  which is consistent with one condition and is not proof of it.

The last two points pull in opposite directions,
and a tabulation by target ref,
and by whether the ref was new on origin,
is what would separate them.
The journal that held the sixty-two records is gone,
so the tabulation has to be made from the next refusals,
by the capture rule under "Work that is not the owner's".

Two further facts bear on the same hypothesis and are unused by any measurement here.
The push of 2026-11-27T17:43:56 carried a merge of six commits
that had been pushed under the branch's own name minutes earlier with no refusal ([the LFS note][],
its section on that refusal),
so little reached the server that it had not already taken.
And the three bare refusals of 2026-11-26 came from three worktrees in one minute,
which fits a condition of the service in that minute better than three conditions of the commits.

### The plan's record holds no cause

A retry plan keeps three things and no cause:
the Git directory whose service pushes,
the newest push item of the branch,
and the number of the try that is due (`package/git-policy/cli/src/native/push/push_retry_store_plan_record.rs:56`,
and the stored file is version `1`,
`:32`).
The waiting list and the due item hold the same fields (`push_retry_waiting_branches.rs:35`,
`:65`).

That is why the words of the try that just ended are what `out_of_tries` asks,
beside the try number (`push_retry_failure.rs:349`,
`:353`).
It is also why a plan cannot say "this push was refused with `GH009`",
and why a bounded answer that bounds only that cause has to give the plan a cause to keep.
The person's failure record cannot stand in for it:
the record is shown and removed by the person's next command,
while the plan outlives it (`push_retry.rs:22`,
`push_failure_notice.rs:24`).

## What was measured

### The count, one boot

The service writes its journal to journald.
A bounded read of the user journal of the boot of 2026-11-26T09:53:47-05:00 to 2026-11-27T03:21:07-05:00 gave `211113` lines,
and `1311` push records among them,
`pushed branch="..." oid=... items=N outcome=...`.
That boot's journal is no longer retained,
so every figure in this section is a one-time reading.

By outcome:

- `1203` landed (`outcome=done`);
- `61` retried (`outcome=retrying`);
- `34` skipped,
  nothing was sent;
- `13` failed (`outcome=failed`),
  and all 13 are the readable `GH009` shape.

The `61` retried records are,
by why:

- `9` with `GH006: Protected branch update failed`;
- `49` a server's pre-receive refusal whose reason is `failed` and whose output holds no code,
  the shape the issue's three pushes arrived in;
- `3` a push that stalled or was offline.

So every failure the service stopped on in that boot is a `GH009` refusal,
and `13` of them happened in about seven hours.
The `13` fall between 2026-11-26T20:12:53-05:00 and 2026-11-27T03:19:13-05:00,
and the `49` unreadable refusals fall between 2026-11-26T16:46:32-05:00 and 2026-11-27T03:10:02-05:00,
interleaved with the readable ones and often within the same minute:
`20:12:53` readable with `20:13:04` unreadable,
`21:26:20` with `21:26:21`,
`01:25:57` with `01:27:29`.
The interleaving is consistent with one condition of GitHub's and is not proof of it.

The boot's journal also held `70` lines about a planned retry,
which is not the same count as the `61` records whose outcome is `retrying`.
What the difference between the two counts was cannot be told now,
because the journal is gone.
The `61` is the count this page uses for what the service did with a retry,
and the `70` is used only where the page says so,
for one reading of the boot's plan lines that cannot be repeated.

The retained journal is a different window and holds none of these:
its `423` push records include no refusal of either shape and no retry (the command
and its counts are under "The figures this page uses").

### What the refused pushes carried

The repository tracks eight image kinds through Git LFS,
at `.gitattributes:3` to `.gitattributes:10`:
`*.png`,
`*.jpg`,
`*.jpeg`,
`*.gif`,
`*.webp`,
`*.heif`,
`*.avif` and `*.jxl`,
and its LFS store holds `2180` objects,
`362688345` bytes.

For each of the thirteen refused pushes,
the commits the push carried were read from the journal's own record of the branch's previous landed push up to the refused commit,
and none of the thirteen carried a single path under an LFS pattern.
The thirteen pushed between one and fifteen commits each.
That is a reading of changed paths,
which is what a push publishes,
and the other eight cannot be rechecked now,
because their journal lines went with the boot.

Of the refusals this repository names a commit for,
there are six,
and this revision read each one again at `d264250d21`,
by path:

- `0bd15253d5`,
  the refusal of 2026-11-27T01:26:26,
  three commits,
  three changed files;
- `0f69dbfe93`,
  the refusal of 2026-11-27T17:43:56,
  six commits,
  thirty-five changed files;
- `634b29b15e`,
  the refusal of 2026-10-15,
  one commit,
  two changed files;
- `f4e8d2fb9b`,
  `95f72f6d3b` and `bbc1d4d626`,
  the three bare refusals of 2026-11-26T19:44:26,
  one commit each,
  of three,
  three and four changed files.

The read is `git diff --name-only <the commit>^ <the commit>` fed to `git check-attr --stdin filter`,
and it answers `0` paths with `filter: lfs` for every one of the six.
That is a path-level reading.
The gate reads' blob-level check of five of the commits found no LFS pointer blob either,
and the sixth,
`634b29b15e`,
changes a handover file and a TypeScript test.

That is the measurement GitHub's documented cause does not fit:
its LFS integrity check blocks a push whose referenced LFS files were not uploaded,
and these pushes referenced none,
while the upload that would have sent them ran before each push.

### How each refusal ended

All thirteen refused commits of the measured boot were on GitHub when the journal was read,
and `gh api repos/Aquaticats/Monochromatic/commits/<oid>` answered for each;
three of them were asked again by the gate read on 2026-11-29 and answered.

Of the thirteen,
eleven were carried by a later landed push of the same branch,
`0.1` to `39.7` minutes after the refusal,
median `3.8` minutes.
The other two are on GitHub by other paths:
one is an ancestor of `main` today,
and the other's branch head on origin is a later commit.
The one of 2026-11-27T17:43:56,
which came after that boot,
was carried by a person's `git push origin main` `204` seconds later.
The one of 2026-10-15 was carried by a plain `git push` whose time is not recorded ([the LFS note][]).

For comparison,
the `9` `GH006` refusals were each carried by a later landed push of the branch `0.1` to `218.7` minutes later,
median `1.1` minutes,
and `46` of the `49` bare refusals were followed by a landed push of the branch,
`0.1` to `66.8` minutes later,
median `6.7` minutes.
What became of the other three bare refusals is not recorded,
and cannot be learned now,
because the journal that held them is gone.
Those spans also measure when the branch next published the commit,
which is usually the next commit of the same session,
never the clearance of the refusal itself.

The journal cannot show a retry landing its own commit.
The boot's reading of its plan lines found none that landed the oid it was planned for,
and that reading is one-time:
the `70` lines it counted cannot be reconciled with the `61` retried records now,
and the journal is gone.
Whether a retry of the same commit would have landed is therefore unmeasured,
and the one timed interval is a person's push and not a retry.

Outside this repository,
the `git-lfs` issue thread the page quotes holds one report of a retry that did land:
its author ran the push three times,
the first did not complete,
the second answered with a `GH010` warning and a `GH009` error,
and the third worked ([the thread's comment of 2024-03-21](https://github.com/git-lfs/git-lfs/issues/4787#issuecomment-2012707001)).
That push carried `12108` LFS objects and 2.1 GB,
unlike any push measured here,
and it is not evidence about this repository's refusals.
It is the only observation anywhere here of a retry landing the commit it was tried for.

### What GH009 is, from GitHub and from the LFS client's maintainers

GitHub documents the condition,
not the code,
on [Resolving Git Large File Storage upload failures](https://docs.github.com/en/repositories/working-with-files/managing-large-files/resolving-git-large-file-storage-upload-failures),
fetched 2026-11-27 and read again on 2026-11-29:

> The Git LFS integrity check ensures that all referenced Git LFS files in a push have been
> uploaded properly.
> If the check detects referenced files that have not been uploaded,
> you will receive an error message and your push will be blocked.

Its remedy is client-side:
"you must reinstall your local Git LFS client",
then `git lfs install` and `git lfs push --all origin`.
The page names no error code anywhere,
so that its remedy belongs to the code `GH009` is an inference and not the page's own statement,
and it says nothing about whether such a refusal clears by itself.

The `git-lfs` maintainer reads the same text differently,
in [the git-lfs maintainers' comment on issue 4787](https://github.com/git-lfs/git-lfs/issues/4787#issuecomment-995811913),
whose text and author were read again on 2026-11-29:

> This message comes from GitHub and it means that something went wrong on their end.
> You'll want to contact GitHub support as directed to see if they can help you figure out
> what's wrong.

GitHub's own page says nothing about the code,
and the package's own comment records that GitHub answers refusals of more
than one kind with codes of one family (`package/git-policy/cli/src/native/push/push_retry_failure.rs:88`),
so the code alone never identifies the condition.
The words after the code do,
and they say the server could not check the integrity of the push's LFS objects.

**A refusal that will never succeed cannot be told apart from one that will**:
GitHub documents no marker,
the client's output carries none,
and the two shapes measured here differ in nothing this page can show to be the cause.
The only way to learn whether a given refusal would have cleared is to try it again,
and this repository's records show every refusal whose end they hold clearing,
and none that stayed.

### Where the refusal is recorded

The service's own state folder (`~/.local/state/monochromatic-git-policy-cli`) holds the instances' landing journals,
the retry plans and the claim watches,
it was `9311958` bytes when read on 2026-11-29,
and no file in it holds `GH009` or `GH006` (`grep --recursive --files-with-matches --extended-regexp -e GH009 -e GH006` over it answers nothing).
That search could not have found a refusal's record even if one were there:
a record is a plain file in the Git directory of the worktree whose commit it was,
not a file in this folder.
The refusal lives in journald,
in that worktree's record,
and in the failure words the next command prints,
and the record is removed once its words are written out.
An earlier refusal than the retained journal is therefore not recoverable from the service's own records,
and the one of 2026-10-15 survives only in [the LFS note][].

### What could not be measured

- Whether the retried shape clears faster than the final shape:
  both groups end at the branch's next push,
  which is usually a new commit.
- What any of the thirteen would have done on a second try seconds later,
  which would need a live server answering the same way twice.
- When the refusal of 2026-11-27T17:43:56 actually cleared:
  the record holds a refusal and a landing `204` seconds apart,
  nothing between them.
- Whether the two shapes are one condition,
  for the reasons under "The second shape of refusal,
  the bare `(failed)`".
- What a plan born of one shape does when a later try comes back in the other.
- How often a push on this host takes more than the `13.5` seconds that decide
  whether a bounded answer's last try passes `204` seconds.
  The one-time push times of `2.0` to `601.7` seconds are all this page has,
  and the median is `4.2`.
- The cost of the upload add-on,
  because probing it means offering objects to the real repository's LFS server.
  Its client's behaviour is read from the source instead,
  under "The upload add-on".

## The decisions that already bind the answer

Each quotation below was found in its file by the script under "What a person can check",
with whitespace collapsed.
The three files that move fastest are cited by heading and by the text quoted,
because their line numbers did not survive one day.

### What an owner decision already settles

`SPEC.md`,
in the section "Merges and commits never fail",
records the owner's correction of 2026-11-03:

```text
// package/git-policy/cli/SPEC.md, section "Merges and commits never fail"
Owner correction (2026-11-03,
verbatim):
"never fail doesn't primarily mean retries!"
A failure that can happen is a design defect to remove by construction (one owner,
durable hand-over,
nothing to wait for).
A retry is at most the last resort for a cause outside the system,
and then the cause is named and why it cannot be
designed out is said.
```

The same section names this refusal as outside our control and allows both answers:

```text
// package/git-policy/cli/SPEC.md, section "Merges and commits never fail"
What is outside our control (owner,
question tool,
2026-11-03;
binding):
the wrapper may stop with a clear message,
or retry
where the cause can clear by itself,
and work already handed over stays on disk and the next run finishes it.
- network down (no route,
  DNS,
  reset,
  refused);
- the remote refusing (login or auth,
  a server hook,
  GitHub's GH009,
  branch protection);
```

So what the owner is deciding is not whether retrying is permitted,
which is allowed,
but which of the two answers is wanted for this cause,
how large a retry is,
and,
if a retry is chosen,
what the cause is named as,
which the correction of 2026-11-03 requires of any retry.

The decision of 2026-11-03 that a server hook's decline stops the branch is quoted in the package's own words in `README.md`,
in the section "Waiting and time limits",
and it is what makes a `GH009` refusal final today:

```text
// package/git-policy/cli/README.md, section "Waiting and time limits"
   Three failures stop the retry until the person's next commit
   (owner decision,
  2026-11-03:
  "Offline is retried,
  but auth and server hook declines stop until your next commit."):
```

`SPEC.md` and `README.md` are the classifier's reading of that decision,
quoted under "The words the refusal arrives in".

The decision of 2026-11-11 that GitHub's `GH006` refusal is retried five times is the precedent the bounded answers copy,
in `SPEC.md`:

```text
// package/git-policy/cli/SPEC.md, section "Merges and commits never fail"
One cause is tried a fixed number of times instead of until it passes:
a refusal GitHub answers with `GH006: Protected branch update failed for <ref>`
is the hosting service's own protected-branch rule,
which cleared by itself three times in this repository and can also refuse every push,
so a push answered with it is given `PROTECTED_BRANCH_TRIES` tries in all,
which the default first pause spreads over two and a half minutes,
and is then reported as failed (owner decision,
2026-11-11:
"Make the wrapper auto retry on GH006").
```

Two sentences of the same section decide the last-try rule,
and the shipped `out_of_tries` does not keep them:

```text
// package/git-policy/cli/SPEC.md, section "Merges and commits never fail"
A try the push spent on a stall or an offline failure counts too,
since the plan names a try and not a cause.
A hook decline with no such code anywhere in the push's output stays final.
```

What sized the five-try figure is recorded beside it,
in `doc/planning/cli-git-shipped-limits-audit.md:2380` to `doc/planning/cli-git-shipped-limits-audit.md:2383`,

```text
// doc/planning/cli-git-shipped-limits-audit.md:2380
  With the default first pause the last try comes 150 seconds after the first refusal,
  past the two minutes the refusal recorded at `2026-11-11T06:42-05:00` took to clear
  (`doc/troubleshooting/github-protected-branch-refusal-that-cleared.md`).
  A hook decline with no such words is still final.
```

and that is the figure a `GH009` bound cannot borrow as it stands:
the one timed `GH009` interval is `0` to `204` seconds,
and the five-try figure's last try stands at `150` seconds,
inside it.
The same record states what the plan does with every other cause,
at `doc/planning/cli-git-shipped-limits-audit.md:2372`:

```text
// doc/planning/cli-git-shipped-limits-audit.md:2372
  the pauses keep these values and stay uncounted for every cause but one.
```

The plan's own record of tries with no count is not a wait of a command,
and the owner's rule that nothing waits forever does not reach it,
at `doc/planning/cli-git-no-unbounded-waits.md:351` to `doc/planning/cli-git-no-unbounded-waits.md:356`:

```text
// doc/planning/cli-git-no-unbounded-waits.md:351
32. The push retry plan (`src/native/push_retry.rs`):
    by design it keeps trying;
    each try is bounded by entry 23,
    and the plan
    spaces the tries (10 s to 10 minutes).
    This is the owner's "keep retrying" and is not a wait of the command.
```

What the owner chose for a push that stops making progress is the same shape,
in `SPEC.md`,
in the section that lists the wrapper's waits and their answers:

```text
// package/git-policy/cli/SPEC.md, the wrapper's waits and their answers
  "Bound it,
  keep retrying (Recommended)" ("A connected push that stops making progress for a measured time is
  ended;
  the service's retry plan keeps the push and tries again;
  the command returns with a line saying the push is
  queued.").
```

And the rule that bounds every wait of a command is the owner's,
at `doc/decision/cli-git-wrapper-owner-answers-2026-11-12.md:271`:

```text
// doc/decision/cli-git-wrapper-owner-answers-2026-11-12.md:271
  "60s is fine for adding worktrees" and "nothing should ever wait forever or indefinitely" already decide that a 600-second window does not fit;
```

### Which decision each option amends

- A amends none of them.
  It keeps the decision of 2026-11-03 for this refusal,
  and it changes words,
  which the `SPEC.md` and `README.md` passages quoting them follow.
  It needs the same match on GitHub's words that the bounded answers need,
  because the record it rewrites is written from a cause and no cause names LFS today.
- E,
  B and S amend the decision of 2026-11-03 for this refusal,
  as the decision of 2026-11-11 amended it for `GH006`,
  and each leans on the correction of 2026-11-03 by naming the cause in its record.
  Each also makes a counted plan stop on its try number,
  which is what `SPEC.md` already says a counted cause is reported by,
  and that is a repair to `out_of_tries` and not a further amendment.
- C amends the decision of 2026-11-03 for this refusal,
  and it gives this refusal the treatment `README.md` already gives a rejection
  whose reason the release does not know,
  which the plan's own entry 32 already allows.
  It must name the cause in its retry record,
  by the correction of 2026-11-03.
- The upload add-on amends none of them,
  and adds a step to a push path whose upload step already exists.

## Options

Four ways the service can answer a readable `GH009` refusal,
plus one more that bounds it past the only timed interval,
and one add-on that can be laid on whichever is chosen.
Each example is a case from this repository's own record,
and each case is walked through all of them under "The case of 2026-11-27T17:43:56,
in each option".

### What every bounded answer changes

The bounded answers are E,
B and S,
and they differ only in their count.
Each needs the same four pieces,
and each needs them for the reason the last one is written down here.

1.  A cause matched on GitHub's `GH009` words.
    The code alone never identifies the condition (`push_retry_failure.rs:88`),
    and the words after it do.
2.  A count beside `PROTECTED_BRANCH_TRIES` (`push_retry_failure.rs:127`).
3.  The cause kept in the plan.
    A plan holds a Git directory,
    a push item and a try number and nothing else (`push_retry_store_plan_record.rs:56`),
    and the store refuses a file whose version is not the one it writes (`:32`,
    `:82`).
    So the record gains the cause and its version,
    and the reader refuses a plan written under the older version (`:82`),
    so a push waiting for a retry is dropped by the upgrade,
    and it waits for the person's next commit,
    which is the cost of this piece and is stated in each answer's "what it gives up".
4.  `out_of_tries` asking the plan's count and its try number instead of the ended try's words (`push_retry_failure.rs:353`),
    so that the last try ends the plan whatever it came back with.
    `SPEC.md` already says a counted cause "is then reported as failed" and that "A try the push spent on a stall
    or an offline failure counts too,
    since the plan names a try and not a cause.",
    so this is the code keeping its own recorded rule.
    It also ends a `GH006` plan on its fifth try even when that try was a stall,
    which today's code does not do,
    and that repair belongs to every counted cause.

Two smaller pieces follow from the same cause:
the retry notice must choose its words by the plan's cause and not by the ended try's words,
which is what it asks today (`service_work_planned_retry.rs:106`),
and `unrecognised_rejection` (`push_retry_failure.rs:361`,
called at `service_work_pushes.rs:170`) must know the cause,
or it logs "a reason this release does not know" for a refusal the release now knows.

### A. Keep the refusal final, and rewrite the words

The service keeps stopping at a readable `GH009` refusal,
and the record says what the machine measured,
without claiming that GitHub's page's remedy is this refusal's remedy.

#### How it works

`final_failure` and `out_of_tries` are untouched,
and the retry plan is untouched.
The record's words gain a branch that matches GitHub's `GH009` words first,
because `plain_words` is written from a cause (`push_retry_failure.rs:400`) and no cause names LFS today.
Every `SPEC.md` and `README.md` passage that quotes the record follows the new words.

#### What it stores or changes for good

One cause and one string in the classifier's file,
and the passages that quote them.
No plan,
no child,
no count,
no new file,
and no plan dropped by an upgrade.
For good:
a person who meets the refusal learns that the server could not check the push's LFS objects,
and that a push by hand needs no new commit.
For good also:
the service never pushes that branch again until something moves its tip.

#### What a person reads

Today,
the line under "What the person reads".
What A would write instead,
proposed and not in the tree:

```text
monochromatic-git-policy-cli: the server refused this push: it could not check the integrity of the Git LFS objects this push references, with the message shown below. The commit service stops pushing this branch until a commit or another command moves its tip. A push by hand needs no new commit, and may succeed if the server's condition has cleared.
```

It says what the server said,
what the service does,
and what the person can do,
and it claims nothing about any repository's history.

#### What it gives up

Publication without a person.
A branch nobody touches again stays unpublished until someone pushes it,
and on this machine that has cost a session's own hand push,
which the handover tells every session to make for `main` (`doc/handover/cli-git-rust-implementation.md`,
its "Next" section,
the sentence that begins "when the commit service's push of `main` is refused with `GH009`").

#### The case of 2026-11-27T17:43:56

The record appears at once;
the branch stays at `0997c27674` until a person pushes at 17:47:20,
`204` seconds later,
which is what happened.

### E. One more try after the first pause, then final

The refusal gets a second try at the first pause,
ten seconds by default,
and it is final if the server refuses that as well.

#### How it works

As "What every bounded answer changes",
with a count of two.
The plan already numbers its tries and already has the first pause (`push_retry_pauses.rs:36`).

#### What it stores or changes for good

The four pieces,
with a count of two.
For good:
one extra push per refusal,
and a stop about `17` seconds after it.

#### What a person reads

The first notice,
modelled on the one the plan writes for `GH006` (`service_work_planned_retry.rs:107`),
proposed and not in the tree:

```text
monochromatic-git-policy-cli: the commit service tries this push again by itself in 10 seconds (try 2 of 2). The server could not check the integrity of the Git LFS objects this push references, and such a refusal can clear by itself; if the server refuses try 2 as well, the service stops trying this branch and tells you what the server said.
```

The record after the last try,
modelled on `out_of_tries_words` (`push_retry_failure.rs:501`),
proposed and not in the tree:

```text
monochromatic-git-policy-cli: the server refused the last try of this push, and the commit service has stopped trying this branch, after 2 tries over 10 seconds. The server could not check the integrity of the Git LFS objects this push references; that was the server's answer at that moment and nothing about a later try. What the server said on the last try is below. A push by hand needs no new commit and may succeed if the condition has cleared, or contact GitHub support as the message asks.
```

#### What it gives up

A clearance that comes after about ten seconds of pauses and one push.
The only timed interval here is `0` to `204` seconds,
so E covers its first few seconds and nothing more,
and a plan an older service wrote is dropped by the upgrade.

#### The case of 2026-11-27T17:43:56

One try,
starting `10` seconds of pause plus one push after the refusal,
about `13.5` seconds with the one timed push,
and ending about `17` seconds after it.
Nothing records whether the refusal had cleared by then,
so this case neither shows E working nor shows it failing.

### B. Five tries, the count GH006 has

A readable `GH009` refusal becomes a counted cause with `GH006`'s count:
five tries in all,
counted on the push's own try number,
with the pauses the plan already makes.

#### How it works

As "What every bounded answer changes",
with a count of five,
the figure `PROTECTED_BRANCH_TRIES` already holds (`push_retry_failure.rs:127`).

#### What it stores or changes for good

The four pieces,
with a count of five.
For good:
at most four extra pushes per refusal,
a stop with a count and a span,
and a record that names what the server said on the try that used up the count.

#### What a person reads

The first notice is E's with `5` in place of `2`.
The record after the last try,
proposed and not in the tree:

```text
monochromatic-git-policy-cli: the server refused the last try of this push, and the commit service has stopped trying this branch, after 5 tries over 2 minutes and 30 seconds. The server could not check the integrity of the Git LFS objects this push references; that was the server's answer at that moment and nothing about a later try. What the server said on the last try is below. A push by hand needs no new commit and may succeed if the condition has cleared, or contact GitHub support as the message asks.
```

#### What it gives up

A clearance that comes after `150` seconds of pauses,
which is inside the only timed interval and not past it.
The interval is `0` to `204` seconds,
so B's last try starts at about `164` seconds with the one timed push,
and the interval has about `40` seconds left to run.
It also gives up the `GH006` figure's justification for this cause:
that figure was sized to pass the two minutes one `GH006` refusal took to clear,
which it does,
and this interval's upper bound is `204`.
And a plan an older service wrote is dropped by the upgrade.

#### The case of 2026-11-27T17:43:56

Tries after pauses of `10`,
`20`,
`40` and `80` seconds,
the last starting about `164` seconds after the refusal and ending about `168` seconds after it,
about `36` seconds before the hand push that landed the commit.
Its four new tries all fall inside the interval the refusal is known to have cleared in,
and none of them is known to have landed it.
So this case does not show B failing and does not show it working.

### S. Six tries, sized past the only timed clearance

The same counted cause as B,
with a count of six,
so that the last try starts after the only timed interval ends.

#### How it works

As "What every bounded answer changes",
with a count of six.
The pauses double from ten seconds (`push_retry_pauses.rs:76`),
so the tries start at `0`,
`10`,
`30`,
`70`,
`150` and `310` seconds:
the fifth stands where B's last one does,
and the sixth is the first past `204` seconds.

The count is not invented for this page.
It is the audit's own method for `GH006` applied to this cause:
that figure's last try stands "past the two minutes the refusal recorded at `2026-11-11T06:42-05:00` took to clear" (`doc/planning/cli-git-shipped-limits-audit.md:2380`).
Six is the smallest count whose last try stands past `204` seconds,
and the figure is arithmetic from the shipped pauses and not a measurement.

#### What it stores or changes for good

The four pieces,
with a count of six.
For good:
the whole of the only timed interval is asked,
`310` seconds of pauses,
a stop with a count and a span,
and a record that names what the server said on the last try.

#### What a person reads

The first notice is E's with `6` in place of `2`.
The record after the last try is B's with `6 tries over 5 minutes and 10 seconds`.

#### What it gives up

A clearance after `310` seconds of pauses,
which no record shows and which the cause does not rule out,
five extra pushes per refusal and one more than B,
and the plans an older service wrote,
as every bounded answer does.
It also rests on one interval rather than on a clearance that was timed:
`204` seconds is when the person's push landed the commit,
not when the server stopped refusing.

#### The case of 2026-11-27T17:43:56

Tries after pauses of `10`,
`30`,
`70`,
`150` and `310` seconds.
The fifth stands before the hand push at `204` seconds and the sixth after it,
so on this case S spends six pushes and the last of them comes after the person had already landed the commit.

### C. Give it the schedule every unclassified refusal gets

A readable `GH009` refusal stops being a decline.
Matched on GitHub's `GH009` words,
so every other hook decline keeps the decision of 2026-11-03,
it takes the path the bare `(failed)` refusal already takes:
the plan retries it with doubling pauses up to `600` seconds until it lands or something moves the tip,
and the retry record names the cause.

#### How it works

`final_failure` no longer answers `Declined` for a push whose output holds GitHub's `GH009` words,
which needs the same code match B needs.
Nothing else is built on the retry side:
the uncounted path the `README.md` passage describes is the path this refusal takes.
The retry notice must also name the cause,
which today's notice for an unclassified cause does not (`service_work_planned_retry.rs:106`).

Widening this to every server hook decline is a different change,
which would amend the decision of 2026-11-03 for every hook on every server,
and it is not what C is.

#### What it stores or changes for good

The classifier's decline reading narrows,
and the retry notice and the retry record gain the cause.
No plan format change,
so no plan is dropped by an upgrade.
For good:
one schedule for both shapes,
as far as the words allow,
and a push that publishes whenever the server's condition clears,
with nobody watching.

#### What a person reads

The retry notice,
modelled on today's for an unclassified cause (`service_work_planned_retry.rs:114`,
whose sentence ends "until the push lands or a conflict needs you"),
proposed and not in the tree:

```text
monochromatic-git-policy-cli: the commit service tries this push again by itself in 10 seconds (try 2), and keeps trying with longer pauses until the push lands or a conflict needs you. The server could not check the integrity of the Git LFS objects this push references.
```

And at the next command the person reads the record of that try,
whose shipped words state the refusal:
the server refused the push,
so nothing of the commit was delivered,
and the commit service keeps trying it (`worded_refused_with_retry` in `push_failure_notice_words.rs`,
shown whole in [the LFS note][],
"What the commit service does with this refusal since 2026-11-29T20:58:46-05:00").
The record's own first sentence is:

```text
The backup push of branch <branch> for commit <oid> was refused by the server, so that commit exists only on this computer for now. It is saved in this repository and nothing was lost, and the commit service keeps trying this push by itself.
```

The cause this section adds follows in the plan's own line under it,
with the server's lines.

That record reaches the person,
and it is not a terminal one:
it says the service is still trying,
and the person reads it again after every try.

A note added 2026-12-10T18:36:47-05:00,
unapproved and non-final as a note;
the owner declares completion.
This section first proposed the record with the unfinished push's sentence,
and said one of its sentences needed its words changed,
because a refusal did not leave the remote unsure whether it took the commit:
the server refused it.
The shipped words make that change,
so the unfinished push's sentence stands only in the record of a push that was stopped or failed for a reason that can pass,
where nothing is known about the remote.

#### What it gives up

The end.
A refusal that never clears is never reported as one,
and no record ever says "stopped,
needs you".
It also asks the host for a push every ten minutes while the branch stays refused:
at the ten-minute pause a push of the median `4.2` seconds fills under one percent of the time,
and at the longest one-time reading of `601.7` seconds it fills about half.
It gives up the distinction between a cause that clears and one that does not,
and its record's own words needed the repair named under "What a person reads",
which has shipped.

#### The case of 2026-11-27T17:43:56

Tries after pauses of `10`,
`30`,
`70`,
`150`,
`310` and `630` seconds.
The person's push landed the commit at `204` seconds,
so C's first try after that moment is the one at `310`,
and with nobody pushing by hand C would have kept trying.

### The upload add-on, which was option D

The page's first option D ran `git lfs push --all origin` on a refusal and then the five-try retry.
That repeated a retry the page already offers,
so it was an add-on and not a fifth answer,
and asking it as one of the retry answers made "B with the upload" unreachable.
It is now a question of its own,
laid on whichever answer to question 1 is chosen.

#### How it works

On a readable `GH009` refusal the service runs `git lfs push --all <remote>` in the repository with its own bound,
then answers as question 1 said.
`--all` pushes every object referenced by any commit reachable from the refs it is given,
and every local ref when it is given none (`git-lfs-push(1)`).
A batch holds a hundred objects by default (`git-lfs-config(5)`,
`lfs.transfer.batchSize`),
and the wrapper's own upload plan names `500` objects a run (`lfs_upload_plan_itself.rs:79`).
The client verifies the remote's locks before it scans or uploads anything,
with no exception for `--dry-run` (`commands/uploader.go:24` of the client's `main`),
so a dry run is a read of this machine's store and a request to the server's locks endpoint,
while a real run prints and uploads in batches.

#### What it stores or changes for good

A child process with its own bound in the service's push path,
its words in the record,
a control against a fixture LFS server,
and the `SPEC.md` passage for the new step.
For good:
on every refusal,
the objects reachable from this repository's local refs are offered again,
including those of refs the refused push does not carry,
to the endpoint `.lfsconfig` names.

#### What a person reads

Proposed and not in the tree:

```text
monochromatic-git-policy-cli: the server could not check the integrity of the Git LFS objects this push references, so the commit service offered this repository's LFS objects again before trying the push again. What the upload said is below.
```

#### What it gives up

Nothing this repository's record shows is missing,
and it adds a statement that can read as "the cause was looked at" when it was not:
the objects the refused pushes would have carried were already uploaded by the step every push runs,
and none of the six commits the repository names carried an LFS path at all.
The endpoint the client uses here is this project's own server,
so the step cannot be shown to put anything where GitHub's check reads.
It can also fail outright:
if any object reachable from a local ref is absent from the store,
`--all` refuses with status `2` and the hint "Your push was rejected due to missing or corrupt local objects"
unless `lfs.allowincompletepush` is set (`commands/uploader.go:289`),
so a repository with a hole in its store would answer a refusal with a second,
different refusal.
And the twenty-two requests a store of `2180` objects implies at a hundred a batch presumes
that every stored object is reachable from a local ref,
which nothing here measures.

#### The case of 2026-11-27T17:43:56

That push carried six commits and thirty-five changed files,
none of them under an LFS pattern,
so the upload would have had nothing to send for it,
and the record would have had to say so.

### The case of 2026-11-27T17:43:56, in each option

The commit `0f69dbfe93` was pushed to `main` at 17:43:56 and refused with the readable `GH009` words
and `pre-receive hook declined` after `3.513` seconds.
The refusal cleared at some moment between 17:43:56 and 17:47:20,
when one `git push origin main` with nothing changed landed it,
`204` seconds later.

- A:
  the record says what happened at once,
  and the commit waits for a person.
  It waited `204` seconds and a session's command.
- E:
  one try,
  starting about `13.5` seconds after the refusal and ending about `17` seconds after it.
  It would have landed the commit if the refusal had cleared by then,
  which nothing records;
  after it,
  the same record A writes.
- B:
  four tries,
  the last starting about `164` seconds after the refusal and ending about `168`.
  It would have landed the commit if the refusal had cleared inside the interval that ends there,
  which the record does not exclude and does not confirm.
- S:
  five tries,
  the last starting about `328` seconds after the refusal and ending about `331`.
  In this case it would have landed the commit at its fifth try at the earliest,
  which is `127` seconds after the person's push had already done it.
- C:
  tries that include all of B's and S's,
  and the next at about `651` seconds.
  With nobody pushing by hand it would have kept trying past the moment the person landed the commit.
- The add-on:
  as whichever of the four is chosen,
  with an upload of every object a local ref reaches before the first try,
  which had nothing of this push's to send.

### The bare `(failed)` refusal, in each option

The record of one of the three of 2026-11-26,
quoted under "The second shape of refusal,
the bare `(failed)`",
is a push of a round branch whose reason is `failed` and whose output names no code.

- A changes nothing here:
  that shape is already retried with no count,
  and A is about the readable shape.
- E,
  B and S leave it as it is unless the owner answers question 2,
  and their last-try rule reaches only a plan born of a readable refusal,
  which is what the stored cause is for.
  A plan whose every try comes back bare never fires a stop,
  which is why question 2 exists,
  and a plan whose fifth try comes back bare under B stops anyway if the last-try rule is question 1's first answer,
  because the plan's own count is what ends it.
- C reaches no further here either,
  since it is matched on GitHub's words and this shape carries none.
  The shape already has C's schedule,
  and C gives the readable shape the same one.

## The windows these answers deliver

The figures below are arithmetic on the shipped pauses and one measured push.
They are not measurements,
and the second gate read is right that the previous revision wrote two of them as ends when they are starts.
The pauses are `10`,
`20`,
`40`,
`80` and `160` seconds before the second to the sixth try,
and `600` thereafter (`push_retry_pauses.rs:36`,
`:43`,
`:76`).
A pause begins when the previous try ends,
so with `d` the time one push takes:

- the first try starts at `0` and ends at `d`;
- try `k` starts `(the pauses before it) + (k - 1) · d` after the refusal,
  and ends one `d` later.

That gives,
at `d = 3.513` seconds,
the one push this repository timed:

- E:
  the second try starts at `13.5` seconds and ends at `17.0`;
- B:
  the fifth try starts at `164.1` seconds and ends at `167.6`;
- S:
  the sixth try starts at `327.6` seconds and ends at `331.1`;
- C:
  the tries start at `13.5`,
  `37.0`,
  `80.5`,
  `164.1`,
  `327.6` and `651.1` seconds,
  and each later one about `604` seconds after the one before it.

The interval the refusal is known to have cleared in is `0` to `204` seconds,
and what is known is only its end.
So:

- whether E's second try passes the interval does not depend on `d`:
  it does not,
  because `13.5` is inside it whatever `d` is;
- whether B's last try passes it does:
  `150 + 4d` passes `204` when `d` is more than `13.5` seconds.
  The one-time push times here run from `2.0` to `601.7` seconds with a median of `4.2`,
  and a median push puts B's last try at `166.8` seconds,
  inside the interval and short of its end;
- S's last try passes it whatever `d` is,
  because `310` seconds of pauses alone are past `204`;
- C passes it whatever `d` is,
  and its coverage after the sixth try depends only on how long the pause is.

What the page cannot say is how often a push on this host takes more than `13.5` seconds.
The one-time range is the only evidence,
and it is why the window is written as pauses plus the pushes' own times rather than as one figure.

## Ranking

The order is S > C > B > E > A,
with no place for the upload add-on,
which is asked separately and ranked within its own question.

The criterion is what each answer delivers for this workload:
a commit published without a person,
then what a person is told when it is not published,
then what the host is asked to do.
Effort to build is stated per option and is not in the order.
The workload is the one this repository recorded:
refusals that arrive in bursts,
every recorded one of which cleared,
pushes that take seconds on this host but have taken minutes under load,
and branches that can stay quiet with nobody watching.
The last clause is the weakest part of this and is named as unmeasured below.

S over C,
by what each delivers.
S's last try stands past the end of the only timed interval,
so for every clearance that record allows S publishes,
and C's extra reach begins after S has already stopped:
a clearance later than `310` seconds of pauses,
which no recorded refusal shows.
S also ends,
so a person is told the branch stopped,
and C never says that.
C is ahead only if a refusal clears after S's last try has ended,
about `331` seconds with the one timed push,
and nothing here records one.

C over B,
by what each delivers.
B's last try stands at `164` seconds when a push takes the median `4.2`,
and the interval runs to `204`,
so B can miss a clearance C catches.
B's advantage is its end,
which is the second tier of the criterion and not the first.

B over E,
by what each delivers.
Both end with the same record and the same two ways out,
and B's window is `150` seconds of pauses against E's `10`,
so B covers what E cannot and asks four extra pushes for it.
E is the same promise with less of it,
and its record comes about `150` seconds earlier.

E over A,
by what each delivers.
E can publish with nobody watching inside the first pause,
and A cannot publish without a person at all.
A tells the person at once and asks the host for nothing,
which is the right answer only if no retry ever lands,
and the record holds no refusal that stayed and no refused commit landed by a retry of this repository's.

The add-on,
against the same answer without it,
by what each delivers.
It is laid on top of any of the four,
so the comparison is with that answer alone.
It adds an upload that cannot act on a push's own objects,
because they were uploaded before the push was tried,
and it can only add a statement that the cause was looked at.
Neither of its two claimed deliveries survives that:
the mend is for a cause the documented page names and the measured pushes did not have,
the missing-object finding cannot arise for an object the existing upload already sent,
and the endpoint a client uses here is this project's own server.

What would change the top pair:
a clearance timed after S's last try has ended,
about `331` seconds with the one timed push,
which would put C above S,
or a refusal still refused after S's six tries,
which would leave every bounded answer failing on this cause
and the choice between them a choice about the host's load.
What would change the second pair:
a clearance timed between `204` seconds and S's last try,
which S catches and B misses,
or one timed after `204` seconds on a host whose pushes take more than `13.5` seconds,
which B catches too.
What the premise needs is a count of refused branches whose next push came more than S's window later;
the journal that would have given it is gone,
so it has to come from the next refusals,
by the capture rule under "Work that is not the owner's".

## What each option costs to build

- A:
  one cause and one string in `package/git-policy/cli/src/native/push/push_retry_failure.rs` (`plain_words`,
  `:400`),
  the tests that hold it,
  and the `SPEC.md` and `README.md` passages that quote it.
- E,
  B and S:
  a cause in `final_failure` and its constant (`:192`,
  `:96`),
  a count beside `PROTECTED_BRANCH_TRIES` (`:127`),
  the cause in the stored plan and a new plan version (`push_retry_store_plan_record.rs:32`,
  `:56`),
  `out_of_tries` asking the plan's count and its try number (`push_retry_failure.rs:349`),
  the notice the code chooses by the plan's cause (`service_work_planned_retry.rs:106`),
  the question the drain asks (`service_work_drains_awaiting_the_due_push_retries.rs:170`),
  `unrecognised_rejection` taught the cause (`push_retry_failure.rs:361`,
  `service_work_pushes.rs:170`),
  `out_of_tries_words` and a second set of words beside it (`:501`),
  the list of names a release may expose (`source_guard/items_nameable_from_outside_release.txt`,
  its `final_failure` and `out_of_tries` lines),
  and the controls:
  `a_protected_branch_refusal_is_given_a_fixed_number_of_tries` at `push_retry_failure_tests.rs:430`,
  a code-less last try behind coded ones,
  a plan written by the previous version read by this one,
  and `a_push_a_server_hook_declines_is_not_tried_again` at `service_push_retry_tests.rs:1724`,
  which pins that a hook decline is not tried again and which a readable `GH009` refusal now contradicts.
  With any of the three,
  the record that the handover tells sessions to make by hand is no longer always needed.
- C:
  several lines of `final_failure` to stop reading GitHub's words as a decline,
  the same control at `service_push_retry_tests.rs:1724`,
  `unrecognised_rejection` taught the cause,
  the retry notice's cause at `service_work_planned_retry.rs:114`,
  the retry record's words at `push_failure_notice_words.rs:151`,
  and one `SPEC.md` passage.
- The add-on:
  a child process with its own bound in the service's push path,
  its words,
  a control against a fixture LFS server,
  and the `SPEC.md` passage for the new step.

## Questions for the owner

### Question 1. What should the commit service do when GitHub refuses a push with GH009?

GitHub sometimes answers a push with `remote: error: GH009: Git LFS object integrity could not be checked. Please contact GitHub support.` and `pre-receive hook declined`.
The wrapper reads a `hook declined` reason as a decline the service must not retry,
by the owner's decision of 2026-11-03,
so it stops pushing that branch until a commit or another command moves the tip.
Every refusal whose end this repository records cleared:
thirteen readable ones in one boot of 2026-11-26,
one of 2026-11-27 with a timed interval,
and the one of 2026-10-15 that [the LFS note][] records.
That is fifteen.
A further refusal of 2026-11-09 is named in the protected-branch note without a commit or an end,
so it is not counted here.
None of those landings was a retry of the refused commit,
so whether a retry would land one is not measured here;
the only observation anywhere on this page of a retry landing its commit is the third-party one under "How each refusal ended".

The question has three parts and they are one answer:
the shape,
the count when the shape is bounded,
and what the last try does.

#### Part one: the shape

1.  Bounded:
    a counted number of tries,
    then a stop that needs the person (options E,
    B and S).
    The page's preference.
    How it works:
    `final_failure` gains a cause matched on GitHub's `GH009` words,
    the plan keeps the cause,
    and the plan stops on its count.
    For good:
    a person is told the branch stopped,
    with the count,
    the span and the server's last words,
    and the host is asked for a known number of pushes.
    Gives up:
    a clearance after the last try,
    and the retry plans an older service wrote,
    which the new plan version drops.
    On 2026-11-27T17:43:56 it spends its tries before or after the person's push depending on the count,
    and is walked through that case above.
2.  Uncounted:
    keep trying on the doubling schedule,
    with pauses up to `600` seconds (option C).
    How it works:
    a readable `GH009` refusal stops being read as a decline,
    and it takes the schedule every unrecognised refusal already has.
    For good:
    a push that publishes whenever the server's condition clears,
    and no plan dropped by an upgrade.
    Gives up:
    the end.
    No record ever says the branch stopped,
    and a branch that stays refused is pushed every ten minutes.
    The person still reads a record at the next command,
    and it says the service is still trying,
    with the server's words.
3.  Final:
    stop at once,
    and rewrite the record (option A).
    How it works:
    nothing in the classifier's decision or in the plan changes,
    and the record's words say what the server said and that a push by hand needs no new commit.
    For good:
    no new machinery,
    no plan dropped by an upgrade,
    and a record that claims only what is measured.
    Gives up:
    publication without a person,
    which on this machine has already cost a session's own hand push.

#### Part two: the count, when the shape is bounded

The count sets the window.
With the shipped pauses,
tries start at `0`,
`10`,
`30`,
`70`,
`150`,
`310` and `630` seconds after the refusal,
plus one push's time for each earlier try.

1.  Six tries (option S).
    The page's preference.
    How it works:
    the count is six.
    For good:
    the last try starts after `310` seconds of pauses,
    past the end of the only timed interval whatever a push costs.
    Gives up:
    a clearance after about `331` seconds,
    and five extra pushes per refusal.
    This is the audit's own sizing method applied to this cause,
    and it rests on one interval whose end is an upper bound.
2.  Five tries (option B).
    How it works:
    the count is `PROTECTED_BRANCH_TRIES`,
    the figure `GH006` already has.
    For good:
    one count for both counted causes,
    and a window that passes `204` seconds when a push takes more than `13.5`.
    Gives up:
    a clearance between about `168` and `328` seconds when pushes are fast,
    which is the most of the only timed interval.
    Five was sized for a refusal that took two minutes to clear,
    and this cause's one interval runs to `204`.
3.  Two tries (option E).
    How it works:
    the count is two,
    at the first pause of `10` seconds.
    For good:
    the smallest change of the three,
    one extra push,
    and an end at about `17` seconds.
    Gives up:
    every clearance after about `17` seconds,
    which is all of the only timed interval but its first seconds.

#### Part three: what the last try does, when the shape is bounded

1.  Ends the plan whatever that try came back with.
    The page's preference,
    and what `SPEC.md` already says a counted cause does:
    it "is then reported as failed",
    and "A try the push spent on a stall or an offline failure counts too,
    since the plan names a try and not a cause."
    How it works:
    the plan keeps the cause,
    and `out_of_tries` asks the plan's count and the try number.
    For good:
    the count is a bound.
    Gives up:
    a plan whose last try failed for a cause that clears by itself,
    such as an offline host,
    ends and sends the person to a hand push.
    This also ends a `GH006` plan on its fifth try whatever that try said,
    which today's code does not do,
    and that is the code keeping its recorded rule.
2.  Ends the plan only when that try carried GitHub's `GH009` words.
    How it works:
    `out_of_tries` keeps asking the ended try's words,
    so no plan format change is needed and no plan is dropped by an upgrade.
    For good:
    no stored cause and no upgrade cost.
    Gives up:
    the bound,
    because a try that comes back in the other shape,
    or as a stall,
    does not stop the plan,
    and the plan then has no end at all.
    This is the shape of today's code for `GH006`.

#### Which of the other questions follow each answer here

- Bounded,
  either count,
  either last-try answer:
  question 3 is asked,
  because a stop happens,
  and question 2 is asked,
  because there is a count to give the bare shape.
- Uncounted:
  question 3 is not asked,
  because nothing stops,
  and question 2 falls to the choice between leaving the bare shape as it is and making it final.
- Final:
  question 3 is asked,
  because the record's words are a choice,
  and question 2 falls to the same choice as under the uncounted answer.

The permission is not in question:
`SPEC.md` already allows stopping with a clear message or retrying where the cause can clear by itself.
A wrong answer changes what a person's push does,
more pushes or none,
and nothing else.

### Question 2. Should a plan born of a bare `(failed)` refusal be bounded too?

A push can also be refused with the reason `failed` and no `remote:` line,
as three pushes of 2026-11-26 were.
That output names no code and no hook,
so nothing the service receives says which cause answered,
and the wrapper retries it with no count until the push lands or something moves the tip,
which the owner's decision of 2026-11-11 left as it was when `GH006` was made the one counted cause.
In the measured boot,
`49` records were of this shape,
and `46` of them were followed by a later landed push of the branch,
which is not shown to be the retry itself.

The answers:

1.  Leave it uncounted as it is.
    The page's preference.
    How it works:
    no change at all.
    For good:
    it keeps the one datum this shape has,
    which is that `46` of `49` branch pushes went on to publish,
    and it asks nothing of a plan for a refusal that names no cause.
    Gives up:
    an end.
    A branch whose bare refusals never stop is tried every ten minutes with nobody told.
    Three of the `49` were not followed by a landed push,
    and what became of them is not recorded.
    The shape's own case is the record of 2026-11-26T19:44:26 quoted above,
    which the service retried at once and which a round's plain `git push` landed.
2.  Bound it exactly as question 1 bounds the readable shape.
    How it works:
    the same count and the same last-try answer,
    asked of the try number alone for this shape,
    since there is no code to match.
    For good:
    one rule,
    and no plan that runs without an end.
    Gives up:
    the uncounted retry the owner left in place on 2026-11-11,
    and it needs words that claim no cause,
    because the server named none.
    This answer is available only if question 1 is a bounded answer;
    under question 1's other answers there is no count to give it.
3.  Make it final on its first try,
    as a hook decline is.
    How it works:
    `final_failure` reads this shape as a decline.
    For good:
    nothing is retried that the server may never accept,
    and the person is told at once.
    Gives up:
    everything the shape publishes by itself,
    which the `46` of `49` suggests is most of it,
    and it makes a refusal the service cannot name a reason to stop.

Ranking:
1 > 2 > 3,
by what each delivers.
Leaving it delivers the schedule the shape already keeps and the `46` of `49` it published;
bounding it delivers an end at the price of a stop on words that name no cause;
making it final gives up the publication altogether.
If question 1 is a bounded answer and the owner wants one rule for both shapes,
answer 2 is the one that keeps the count a bound.
A wrong answer here changes what the service does for pushes whose output says almost nothing,
and it is not words only.

### Question 3. What should the stop record name besides the server's words?

Asked only if question 1 is a bounded answer or the final one,
because the uncounted answer writes no stop record.

The page has taken the first answer,
and the sample records under question 1's options already print it,
so an answer here other than the first changes those samples.

The answers:

1.  The server's words,
    that the branch has stopped,
    and that a push by hand needs no new commit.
    The page's preference.
    How it works:
    one or two sentences above GitHub's own lines.
    For good:
    it names an action the record shows working,
    an unchanged push that landed every refusal whose end the record holds,
    and it claims nothing about any repository's history,
    which a released message cannot know.
    Gives up:
    GitHub's own remedy,
    which nothing here ties to this code.
    The case is the record of 2026-11-27T17:43:56,
    whose commit one `git push origin main` with nothing changed landed `204` seconds later.
2.  The server's words only,
    and nothing about what might clear it.
    How it works:
    the decline's present words with "fix what the message names" removed.
    For good:
    it says only what the server said.
    Gives up:
    the one action the record supports,
    so a person who was not watching learns what happened and not what to do.
3.  Also GitHub's page's steps,
    `git lfs install` and `git lfs push --all origin`.
    How it works:
    a second sentence naming them as GitHub's suggestion.
    For good:
    it repeats what the only page on the condition says.
    Gives up:
    nothing true,
    but it adds a lead nothing measured supports:
    the page names no error code,
    the objects it is about were uploaded before every recorded push,
    none of the six commits the repository names carried an LFS path,
    and this repository's client uploads to its own server.

Ranking:
1 > 2 > 3.
The first names the action the record shows working and claims nothing else;
the second says only what the server said,
which leaves the person without an action;
the third adds a step whose documented cause no measured push had.

### Question 4. Should the service offer the repository's LFS objects again on a refusal?

Every push the service makes already runs the Git LFS upload first when the repository has one,
and that upload sends the objects the pushed commits point to.
This question asks whether,
on a readable `GH009` refusal,
the service should also run `git lfs push --all <remote>`,
which offers every object any local ref reaches,
before trying the push again.

It stands alone:
no answer to question 1 changes it,
and its answers carry no count,
so it presumes no count either.

The answers:

1.  No. The page's preference.
    How it works:
    nothing is added.
    For good:
    every recorded push's own objects were already sent,
    and none of the six commits the repository names carried an LFS path,
    so there is nothing this step could have mended.
    Gives up:
    a repository whose store is missing an object the push does not reference would not be told,
    which the existing upload would also not tell it.
2.  Once,
    when the refusal arrives.
    How it works:
    one bounded `git lfs push --all <remote>` before whatever question 1 says happens next,
    which is before the decision under the final answer,
    before the first retry under a bounded one,
    and before the plan's first try under the uncounted one.
    For good:
    it offers every object a local ref reaches,
    in at least twenty-two requests at the client's default batch of a hundred objects,
    if every stored object is reachable.
    Gives up:
    the same nothing,
    and it adds a record line that can read as "the cause was looked at",
    and it can fail with a second refusal of its own when the store is incomplete.
3.  Before every try.
    How it works:
    as 2,
    at each try the answer to question 1 allows,
    which is one under the final answer,
    two to six under a bounded one,
    and every ten minutes under the uncounted one.
    For good:
    the same,
    more often.
    Gives up:
    the same,
    with its own requests multiplied at each try,
    and on a loaded host the upload is on the path of every try.

Ranking:
1 > 2 > 3.
The first asks the host for nothing and claims nothing;
the second asks for a step whose documented effect no measurement here shows;
the third multiplies it.

## Work that is not the owner's

These are the page's own to correct,
or a defect to fix,
and none of them is asked above.

- `out_of_tries` does not keep `SPEC.md`'s sentence that a counted cause "is then reported as failed" and
  that a stall or an offline try counts:
  it stops only on the ended try's `GH006` words (`push_retry_failure.rs:353`).
  That is a defect against the recorded rule,
  it is why a `GH006` plan can outlive its count,
  and it should be filed and repaired whichever answer question 1 gets.
- The three control sites a bounded answer changes are named in its cost,
  including the control that pins today's behaviour (`service_push_retry_tests.rs:1724`).
- The last-try rule needs a control of its own:
  `out_of_tries` fed a last try holding `(failed)` after four holding the code,
  which today answers false and would leave the plan unbounded.
- [the LFS note][] should mark its journal figures as one-time readings of a boot that is no longer retained,
  and say that its "no refused push referenced a Git LFS object" rests on changed paths for thirteen pushes
  and on path and blob content for six.
- The note's count should be made to read as it now stands:
  one sighting of 2026-10-15,
  three of 2026-11-26,
  and one of 2026-11-27,
  and the issue's own comment records the last of them.
  Accepting them is not a decision,
  and this page takes it out of the owner's list.
- The two shapes should be tabulated by target ref and by whether the ref was new on origin.
  The journal that held the sixty-two records is gone,
  so this needs the next refusals,
  and it needs a taker:
  the session that meets one copies the commit service's journal line and that worktree's failure record
  before the next command in that worktree removes it,
  and that is the only way the capture can happen,
  because the record is shown and removed by that next command.
  Nobody is assigned to it today.
- The earlier draft's sample for the upload,
  which said the upload had found "2180 objects,
  nothing the server lacked",
  was not taken from any invocation of `git lfs push`.
  It is removed rather than repeated,
  because a string that stands for a program's output is copied from a capture or built the way the program builds it,
  and nothing here has run that program.
- A mixed plan,
  born of one shape and met by a try in the other,
  has no answer here,
  and today's behaviour ends it as a decline (`service_work_drains_awaiting_the_due_push_retries.rs:269`).
  It is named under "What is not known yet" and is the author's to settle with the answer chosen.
- [the LFS note][] and this page both say that every push runs the upload first.
  A repository whose LFS keys are all global,
  or which names its endpoint in `.lfsconfig` and nothing else,
  is the case the wrapper's `uses_lfs` reads as no LFS at all (`lfs_pre_push.rs:87`),
  and this repository is the second of those but has four local keys,
  so it runs.
  That is a note for the LFS note and not a change of this page's options.
- The handover entry for this page says the ranking is `C > B > E > A`
  and lists four questions with the count inside them,
  and both are now wrong.
  The coordinating session carries the replacement in this round's report.

## What a person can check

Two scripts were written for this revision and are kept in the round's scratch folder,
beside its report,
until the folder expires.
Their counts at `d264250d21`:

- the first finds every quotation this page takes from a record of this repository in that record,
  with whitespace collapsed,
  and reports each as found or not found.
  It read `15` quoted blocks and found all `15`.
  It also read `22` double-quoted spans of prose:
  `12` are in a cited record and were found,
  and the other `10` are not quotations of a record at all.
  Five of those are the second read's own finding headings,
  one is a phrase of the previous revision of this page quoted while it is corrected,
  one is the issue's words,
  two are the external documents,
  and the tenth is a hint line of the `git-lfs` client's own source,
  read in the round's scratch folder at `commands/uploader.go:289` and named there;
- the second reads every `path:line` this page writes,
  against the file in the worktree it was written in,
  and prints the line's text.
  It read `70` cites,
  and every file was there and every line was inside its file.

The same check is repeatable without either script:
join a quotation's lines with single spaces,
and look for that string,
with runs of whitespace collapsed,
in the file its first line names.
The quotations taken from the three fast-moving files are found by their text,
and not by a line number,
which is why the page cites those three by heading.

[the LFS note]:
../troubleshooting/github-lfs-integrity-rejection.md
