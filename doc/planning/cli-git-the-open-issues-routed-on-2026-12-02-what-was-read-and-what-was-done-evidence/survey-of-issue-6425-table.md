# What the held driver branches of issue 6425 do that `main` does not, and which of its `main` defects still stand

Unapproved and non-final:
a read-only survey for issue 6425,
written by an agent on 2026-12-02.
The owner declares completion.
Nothing was built,
run from source,
or changed:
every verdict rests on reading code,
tests and the repository's records,
and each claim names which.
No test was run,
so no claim here is a measured behaviour:
a control is quoted by the text it asserts,
not by a run.

`main` here is `origin/main` at `7ecf474cbad09c054d0ef6a9479e157b44fc19cc` (2026-12-02T18:22:25-05:00),
which the worktree was fast-forwarded to before the reading began,
so every line number below is that revision's.

`origin/main` has since advanced to `f567db1f02d7ce20979b40960638556cdd45cfdd` (2026-12-02T18:48:03-05:00),
which the worktree was fast-forwarded to before the checks were re-run:
no file of `package/pi-shared/subagent-driver` changed between the two (`git diff --name-only 7ecf474cba HEAD -- package/pi-shared/subagent-driver` is empty),
so every line number this table cites of the package is both revisions',
and only `doc/decision` and `doc/handover` moved.
`keep/logs/02-branches-against-main-7ecf474cba.txt` holds the branch measurements,
`keep/logs/tests-added-b<N>.txt` the test names each branch adds,
and `keep/collect-test-names.ts` and `keep/which-names-main-holds.ts` print them again.
The twelve branches add 781 test and describe names against their merge bases,
689 of them distinct;
780 of the 781 are held by no file of `main`'s package,
and the one that is held is b9's "refuses to answer when git did not answer with a success,
naming the question and what git said",
which `main`'s `material-of-a-review.unit.test.ts` holds word for word.

Every citation of a `main` file is checked against `main` by `keep/check-citations.ts` (86 citations,
82 resolved and 4 naming a file only a branch holds),
and every sentence this file quotes is checked against its file,
or against the branch that holds it,
by `keep/check-quotations.ts` with `keep/quotations.tsv` (36 quotations,
all found).
Both outputs pass the repository's linter with no finding (`keep/logs/lint-on-the-two-outputs-at-the-tip.txt`,
exit `0`) and are rendered once by `pandoc --from=gfm --to=html5` (`keep/logs/table-rendered.html` and `keep/logs/report-rendered.html`).

## The branches, and which of them still stand on `origin`

The issue's body names one tip in each of its six section titles;
its first comment names six more.
All twelve are on `origin` today,
none is an ancestor of `main`,
and none is gone:

- body,
  `c4f67da297`:
  `origin/feat/pi-shared-subagent-driver-review-briefs-demand-what-was-read-and-run-and-a-review-that-ran-nothing-is-started-again`.
- body,
  `db8a6d84f9`:
  `origin/fix/pi-shared-subagent-driver-two-starts-of-one-run-name-never-share-a-run-folder-or-remove-each-others-worktree`.
- body,
  `c1aa6b042d`:
  `origin/fix/pi-shared-subagent-driver-masking-limits-page-says-what-the-code-does-and-the-driver-tests-leave-no-file-in-the-home-folder`.
- body,
  `d525bcf531`:
  `origin/fix/pi-shared-subagent-driver-run-whose-last-answer-is-empty-is-asked-to-go-on-and-never-ends-as-finished`.
- body,
  `58bfdf1ced`:
  `origin/fix/pi-shared-subagent-driver-scan-for-work-a-run-left-running-treats-a-process-that-has-gone-as-gone`.
- body,
  `40c29379bf`:
  `origin/fix/pi-shared-subagent-driver-queue-of-runs-entry-is-claimed-before-it-is-started-built-in-a-fresh-run`.
- comment,
  `7e530d5999`:
  `origin/fix/pi-shared-subagent-driver-launcher-ends-when-its-run-has-ended-and-an-entry-whose-launcher-fails-is-never-lost`.
- comment,
  `a634fbf060`:
  `origin/fix/pi-shared-subagent-driver-queue-of-runs-is-filled-from-the-package-and-an-entry-whose-start-fails-never-holds-the-entries-behind-it` (an ancestor of the queue-of-runs tip above:
  `git rev-list --count origin/fix/pi-shared-subagent-driver-queue-of-runs-is-filled-...`.
  = 19 of its 29).
- comment,
  `e5598c41fe`:
  `origin/fix/pi-shared-subagent-driver-review-brief-says-what-the-change-under-review-is-and-where-its-diff-stands`.
- comment,
  `97a4137e0c`:
  `origin/fix/pi-shared-subagent-driver-review-brief-writer-reads-every-kind-of-code-file-the-repository-holds`.
- comment,
  `a75145b0b1`:
  `origin/feat/pi-shared-subagent-driver-start-gate-holds-a-machine-wide-cap-on-agents-and-a-floor-for-the-runs-folder-drive`.
- comment,
  `32420328ac`:
  `origin/merge-main-into-silence-branch`.
  The comment's own reading is that it is a helper merge for the silent-command branch of issue 6384,
  and it says it was not read further;
  this survey measured it and read it no further either.

Two tips the issue names belong to other issues and are not surveyed here:
`b75c20af41` (issue 6378's branch) and `ecec388cdb` (issue 6391's).
Two tips the first comment quotes as an earlier run of a branch are ancestors of the same branch's tip,
not separate branches:
`48b43b71bd` is 2 commits behind the review-briefs tip,
and `1a1bb85312` is 3 behind the two-starts tip.

## The count of states by verdict

Forty-five state rows are in this file.
Thirty-two are in step 1,
each one an ask the issue itself states.
Thirteen are groups in step 3,
one for each state the branches' tests assert that step 1 does not already name,
so a state named in both steps is counted once here,
under step 1:
`S3`,
`S12` and `S13` are the three step 3 rows whose state step 1 does not hold.

Step 1's thirty-two rows:

- `KEPT` (`main` covers it):
  ten,
  `A1`,
  `C1`,
  `C2`,
  `C3`,
  `C4`,
  `D1`,
  `D3`,
  `D4`,
  `E2` and `E4`.
- `ROUND` (`main` loses work,
  a real run met it,
  or a recorded decision requires it):
  seven,
  `B1`,
  `B2`,
  `B3`,
  `D2`,
  `D5`,
  `E1` and `F8`.
- `SENTENCE` (nobody has met it and nothing is lost):
  fifteen,
  `A2` to `A7`,
  `C5`,
  `E3` and `F1` to `F7`.

Step 3's thirteen groups:

- `KEPT`:
  one,
  `S7`.
- `ROUND`:
  nine,
  `S3`,
  `S5`,
  `S6`,
  `S8`,
  `S9`,
  `S10`,
  `S11`,
  `S12` and `S13`.
- `SENTENCE`:
  three,
  `S1`,
  `S2` and `S4`.

The whole file's count,
of rows:

- `KEPT`:
  eleven rows.
- `ROUND`:
  sixteen rows.
- `SENTENCE`:
  eighteen rows.

Of distinct states the file counts thirty-five,
because ten step 3 groups state a state step 1 already states (`S1`,
`S2`,
`S4`,
`S5`,
`S6`,
`S8`,
`S9`,
`S10` and `S11`,
and `S7` a case of `C2`):

- `KEPT`:
  ten.
- `ROUND`:
  ten (`B1`,
  `B2`,
  `B3`,
  `D2`,
  `D5`,
  `E1`,
  `F8`,
  `S3`,
  `S12` and `S13`).
- `SENTENCE`:
  fifteen.

Measured from this file's own row headings,
each of which begins with an `A` to `F` and a number,
or an `S` and a number,
and ends in its verdict:

```sh
rg --count '^### [A-FS][0-9]+ .*\| KEPT$' keep/table.md      # 11
rg --count '^### [A-FS][0-9]+ .*\| ROUND$' keep/table.md     # 16
rg --count '^### [A-FS][0-9]+ .*\| SENTENCE$' keep/table.md  # 18
rg --count '^### [A-F][0-9]+ .*\| (KEPT|ROUND|SENTENCE)$' keep/table.md  # 32
rg --count '^### S[0-9]+ .*\| (KEPT|ROUND|SENTENCE)$' keep/table.md      # 13
```

Step 4's headings name the rows they take and begin with a row's own number,
so each of the five commands above is anchored on the verdict that ends a row's first line.

## Step 1: the issue's own asks, sentence by sentence

Each row is one sentence of what the issue says is to be done,
read on `main` as it stands.
"Control `NONE`" means no file of `main` asserts that state.

### A1 a run folder with no summary counts as still going, with no age test | KEPT

`main` reads a run folder with no `summary.json` as a run still going,
with no age test in the read:
`package/pi-shared/subagent-driver/src/finished-pi-runs.ts:22-26`,
"A run whose folder holds no summary yet,
which is every run still going."
Nothing on `main` hangs a wait or a refusal on that read:
its one consumer is the overdue watch's length sample (`src/overdue-limits.ts:162`),
which drops such a folder before it is used (`src/finished-pi-runs.ts:171-190`,
the filter that keeps only a `FinishedPiRun`).
Control `NONE`,
and nothing is lost while the read decides only a sample.

### A2 a correct review reads as a mismatch through a fixed slice of the file list | SENTENCE

`main` has no review check:
`main`'s review commands are `write-a-brief-for-a-review`,
`start-reviews-of-finished-branches` and `write-a-fix-brief-for-each-review` (`README.md:2169-2385`),
and no file of `main` reads a review's statement against its session (`rg --files-with-matches 'check-a-review|checking-a-review' package/pi-shared/subagent-driver/src` finds nothing).
Control `NONE`.

### A3 the doc says the check starts the second review itself where the code wants `--start` | SENTENCE

Not on `main`:
no doc of `main` makes that claim,
and no option of `main` is named `--start` (`rg --line-number '\-\-start' package/pi-shared/subagent-driver/README.md` finds only `--start-pause-seconds` and `--start-pause-seconds` again at line 3473).
On the branch the claim is at `doc/a-review-states-what-it-read-and-ran.md:231`,
"A first review that is thin or incomplete is answered by one second review,
started by the command itself;
a person needs no flag."
Control `NONE`.

### A4 commands through `mise run`, `mise exec`, `systemd-run`, `bash -c`, `time` and `cargo nextest` count as run | SENTENCE

Not on `main`:
no file of `main` decides which words of a command ran a program.
`main` has `usage-of-a-command.ts` (how a command was written,
for a start's line) and no program-position reader.
Control `NONE`.

### A5 a stale start marker has exactly one owner | SENTENCE

Not on `main`:
`main` has no start marker of a restart.
Its `retry-start.ts` and `kept-start-failure.ts` hold retries of a failed start and a kept failure log,
neither a marker another check claims.
Control `NONE`.

### A6 over thirty-two real reviews of 2026-11-16 the check accepts seven and would start twenty-five again | SENTENCE

Not on `main`,
which has no check to accept or refuse a review.
The thirty-two reviews are the branch's own measurement,
quoted in the issue and not in the repository.
Control `NONE`.

### A7 the failing-first cycle was not done | SENTENCE

Not a state of `main` but a statement about the branch's own process.
`main` holds no cycle to be missing.
Control `NONE`.

### B1 the start guard is a read followed by a write, so two starts can share a run folder | ROUND

`main` asks twice whether the folder holds an earlier attempt,
and both asks are reads:
`src/checks-before-a-start.ts:380` (the launcher,
`earlierAttemptProblemIn({ runFolder, })`) and `src/what-a-run-settles-before-it-starts-pi.ts:135` (`refuseWhenTheFolderHoldsAnEarlierAttempt`),
which list the folder (`src/write-summary.ts:189-209`).
Neither makes a name:
`src/start-pi-run-in-a-worktree.ts:352-355` makes the folder with a `mkdir` of the run folder whose options carry `recursive: true`,
which succeeds on a folder another start made in the same instant.
What `main` does have is a refusal of a name that is already going:
`src/pool-gate.ts:315-325` answers `ALREADY RUNNING: <run name>`,
and a start asks the gate first,
which closes the window everywhere but the instant between two starts.
Control `NONE`:
`rg --line-number 'two starts|same run folder' package/pi-shared/subagent-driver/src` finds no test of two starts.
`main` has moved here since the issue was filed:
the second summary no longer replaces the first,
because `writeSummary` takes its name by a link that fails when the name is taken (`src/write-summary.ts:255-259`).
What that leaves is one start spent and its record refused,
not the first run's record overwritten.

### B2 a launcher picks its run number by a read with no claim | ROUND

`src/start-pi-run-in-a-worktree.ts:188-192` takes the next number from `nextRunNumber({ runName, entries: await readdir(options.runsFolder,) })`,
and `src/next-run-number.ts:73-96` answers one more than the highest number any entry of that name holds.
No file,
no lock and no atomic name is taken for it.
Control `NONE`.

### B3 a worktree at a run's name with no proof of its maker is kept with no bound | ROUND

`main` never removes a worktree it cannot tie to a finished run:
`src/remove-finished-worktrees.ts:265` walks `runWorktreesIn(...)`,
and `src/finished-worktrees.ts:129-147` keeps only worktrees under `<worktreeFolder>/pi-`,
whose removal then needs every condition of `README.md:2405-2425` (a unit ended,
a summary saying `idle` or a `review.md`,
nothing working in it,
`git status` clean).
A worktree a killed add left with no run folder of that name meets none of them and is kept for ever.
Control `NONE`:
`src/finished-worktrees.unit.test.ts:274` asserts only that a run whose unit still runs,
one that has not finished,
one with a brief waiting,
one holding uncommitted work and one git could not read are left alone.

### C1 the truncated-output path is accepted, and the page says so | KEPT

`package/pi-shared/subagent-driver/doc/troubleshooting/secret-values-reaching-a-model.md:709-720`:
"A tool result that cannot be serialised whole is withheld,
and the full-output file it names still holds the value."
Also `:712-714`,
a full-output file in a folder that refuses a new file stays as Pi wrote it.
Control:
the page's own row for the feed names its control,
"masks the arguments of a tool call on the feed" (`package/pi-shared/subagent-driver/doc/troubleshooting/secret-values-reaching-a-model.md:130-146`),
and `README.md:3045` onward is the same statement in the package's own words.

### C2 a resumed session is masked only when the driver finds the file | KEPT

`package/pi-shared/subagent-driver/doc/troubleshooting/secret-values-reaching-a-model.md:691-700`:
"A session a run resumes keeps whatever it holds:
the run reads it,
masks a copy,
and Pi resumes the copy.
The original is never rewritten".
The code that decides the file:
`src/a-session-file-this-run-may-rewrite.ts:100-137` and `:145-180`,
which refuses a file Pi names when this run made no copy and the file existed before the run began.
Control:
`src/a-session-file-this-run-may-rewrite.unit.test.ts:84`,
"answers a file only when this run made no copy and the file did not exist before the run began".

### C3 the rename window's real check, and what it gives up | KEPT

`package/pi-shared/subagent-driver/doc/troubleshooting/secret-values-reaching-a-model.md:666-676`:
"A program this package did not start,
writing into a run's own folder in the moment between the last identity read and the rename that puts a masked file in place,
can lose what it appended.
No session file of another run is ever rewritten".
Control:
the same page's section `:36-244` rows name the control for each road,
and `src/a-session-file-this-run-may-rewrite.ts:29-32` holds the rule as a value a summary can state.

### C4 an inbox preview is masked before it reaches the feed | KEPT

`package/pi-shared/subagent-driver/doc/troubleshooting/secret-values-reaching-a-model.md:130-146` puts "an inbox preview" under one boundary in `src/record-of-pi-run.ts`,
with the controls "masks the arguments of a tool call on the feed" and "keeps a value a tool printed out of every file the run writes".
Control:
those two names are in `src/record-of-pi-run.unit.test.ts` (`rg --line-number 'masks the arguments of a tool call on the feed' package/pi-shared/subagent-driver/src`).

### C5 one clock reading anchors the birth-time check and the deadline | SENTENCE

`main` still takes two readings of the clock in one expression:
`src/what-a-run-settles-before-it-starts-pi.ts:158-164`,
`const deadline = Date.now() + wallMilliseconds;` and `const runStartedAt = new Date(deadline - wallMilliseconds,);`.
The branch's fix is one reading used for both (`supervise-pi-run.ts` at `c1aa6b042d`).
What can go wrong on `main` is the rounding of one double against another,
which is under a millisecond for any `--wall-seconds` the driver accepts,
against a birth time whose own file system records whole seconds.
Control `NONE`,
because no file of `main` asserts the anchor of the birth-time comparison.

### D1 a keep on a file system with no hard links is published by a copy into its final name | KEPT

`main` copies nothing:
it publishes a kept message by `link` then `unlink` (`src/an-inbox-message-pi-did-not-take.ts:50-70`),
and on `EPERM` or `EACCES` by `rename` into the final name (`:71-86`),
which is atomic,
so no kill can leave a partial `.failed-<name>`.
Control:
`src/drive-pi-subagent.unit.test.ts:2334-2358`,
"a message Pi refuses is kept under a dot name and not sent again",
asserting `expect(run.inbox.toSorted(),).toEqual(['.failed-later.txt', '.failed-message.txt',],);`.
The branch's copy path is its own risk (`keeping-a-message-aside.ts:399-420` at `d525bcf531`),
and `main` does not have it.
What `main`'s `rename` gives up is the next row.

### D2 two keeps of one name on a file system with no hard links both survive | ROUND

`main`'s `publishUnder` renames the claim onto the target when `link` answers `EPERM` or `EACCES` (`src/an-inbox-message-pi-did-not-take.ts:71-86`),
and `rename` replaces an existing target without a word,
so the earlier kept message of that name is gone.
The branch's comment names the promise `main` breaks here (`keeping-a-message-aside.ts:386-402` at `d525bcf531`):
"A filesystem without hard links still keeps the no-replacement promise".
Control:
`NONE` for the no-hard-link case;
`main`'s controls cover the hard-link case only (`drive-pi-subagent.unit.test.ts:2361-2380`).

### D3 the README promises one kept name where two are allowed | KEPT

`main`'s `README.md:2882-2884` says two names are allowed:
"A message Pi refused stays as `.failed-<name>`,
and a later message of the same name that is also refused gets `.failed-<name>.<n>`,
so no kept message replaces another."
That agrees with `src/an-inbox-message-pi-did-not-take.ts:100-134`,
which tries the next number.
Control:
`src/drive-pi-subagent.unit.test.ts:2375-2377` asserts both names and both texts.
The branch's own page `package/pi-shared/subagent-driver/doc/states-of-a-claimed-message.md:146-150` is not in `main` at all.

### D4 a doubled `/**` in `driver-types.ts` ships in the built types | KEPT

`main` has no doubled TSDoc opener in the package's source:
`awk` over `package/pi-shared/subagent-driver/src/*.ts` for two `/**` lines in a row finds none.
Control:
that scan is the only control,
and it is a scan of the source,
not of the built types.

### D5 an agent whose last answer said nothing ends as a run that came back | ROUND

`main` ends a run `idle` when the inbox is empty and no work is left,
and looks at nothing else:
`src/watch-pi-run.ts:413-427`,
`return 'idle';`.
`main`'s end reasons are `idle` and `stop-file` only (`src/end-reasons.ts:18-21`),
so a run whose agent answered with nothing is a run that came back.
Control `NONE`:
no test of `main` names an empty last answer (`rg --line-number 'empty answer|answer was empty|said nothing' package/pi-shared/subagent-driver/src` finds nothing).

### E1 a run whose read of its work fails is ended `idle` at once | ROUND

`main` reports the failed read beside the ending and ends the run anyway:
`src/kept-while-work-runs.ts:228-246`,
`catch (error) { watch.record.noteWorkProblem(String(error,),); return 'nothing'; }`,
and `src/watch-pi-run.ts:409-427` then answers `idle`.
The failure is recorded (`record-of-pi-run.ts:414-420`,
`workProblem` and a `work-unreadable` record),
so `main` names what it could not read but does not keep the run or end it as failed.
Control:
`src/kept-while-work-runs.unit.test.ts` has no case of a read that fails;
`rg --line-number 'noteWorkProblem|work-unreadable' package/pi-shared/subagent-driver/src/*.unit.test.ts` finds none.

### E2 the ending names the work it knew of, and the worktree is kept | KEPT

`main` names the work it was waiting for when the wall clock ends such a run (`src/watch-pi-run.ts:362-372`),
and keeps the worktree a process still works in (`README.md:1871`;
`src/finished-worktrees.ts:200-225`,
the folders a process working in keeps the worktree).
Control:
`src/finished-worktrees.unit.test.ts:255`,
"keeps a worktree some process still works in,
which is the check that keeps a build a run left running from being removed under it".

### E3 a process is told from a later one by the kernel's start ticks on both sides | SENTENCE

`main`'s scan tells a process that is there by its control group,
not by a start tick:
`src/work-the-run-left-running.ts:174-243` (`cgroupOf` and `processIsThere` through it).
It reads start ticks in one place only,
the worktree add's disk measurement (`src/disk-bytes-an-add-moved.ts:81-85`,
`started`).
So a later process the kernel gave a recorded number counts as the recorded work on `main`.
Control `NONE`.

### E4 the git wrapper's commit service is never counted as the run's work | KEPT

`main` counts a process only when it descends from the run's own process (`src/work-the-run-left-running.ts:456-470`,
through `descendsFrom`),
so the wrapper's commit service,
which the manager starts,
is not counted.
Control `NONE` for the commit service by name;
`src/work-the-run-left-running.unit.test.ts:2003` holds the nearest one,
"never counts a real process another session started that works in the run folder,
which held two runs of 2026-11-19 on their wall clocks".
The mechanism differs from the branch's own rule (`commit-service-of-the-git-wrapper.ts`).

### F1 a test hands one entry of a queue to exactly one of two real processes | SENTENCE

`main` holds no queue of runs:
`rg --files-with-matches 'queue' package/pi-shared/subagent-driver/src` finds no queue module,
and `main`'s batch is one JSON list started in order (`README.md:2086-2148`).
Control `NONE`.

### F2 a whole command and its settlement killed at each step are recovered | SENTENCE

Not on `main`,
which holds no queue folder and no claim of an entry.
Control `NONE`.

### F3 the sweep no longer deletes the file a killed take set aside | SENTENCE

Not on `main`:
`main` holds no sweep of a queue folder.
Control `NONE`.

### F4 an entry whose batch fails after its unit exists | SENTENCE

Not on `main`,
and not closed on the branch either (the issue says so).
Control `NONE`.

### F5 the moment between the manager accepting a unit and its output file existing | SENTENCE

Not on `main`,
and not closed on the branch either.
Control `NONE`.

### F6 put-backs have no cap | SENTENCE

Not on `main`:
`main` has no put-back.
Control `NONE`.

### F7 a count that fails open when the launcher listing fails | SENTENCE

`main` refuses rather than counting when the unit listing cannot be read:
`src/going-runs.ts:387` raises `PiUnitsUnreadableError`,
and `src/going-runs.ts:22` imports it,
so the fail-closed shape the branch's finding asks for is `main`'s.
That is a different reader from the branch's count of free places,
so the state is not the branch's,
and nothing on `main` fails open.
Control:
`rg --line-number 'PiUnitsUnreadableError' package/pi-shared/subagent-driver/src/*.unit.test.ts` names the cases in `running-pi-units.unit.test.ts`.

### F8 an entry whose failing start holds every entry behind it | ROUND

`main`'s batch command goes on past a failing entry:
`src/batch-list.ts:499-514` starts every entry into a promise of its own and collects them all,
and `README.md:2138-2143` reports how many failed and exits `1`.
But the queue the coordinator runs is not `main`'s code at all:
the filling unit and its queue live in the handover's record (`doc/handover/agents-at-once-on-this-machine.md:345-348`),
and no file of `main` claims an entry,
sets one aside or puts one back.
Control `NONE`.

## Step 2: each branch against `main` today

Measured by the commands in `keep/logs/02-branches-against-main-7ecf474cba.txt`.
Every branch was compared with `origin/main` at `7ecf474cba`,
its merge base taken by `git merge-base`,
its files by `git diff --stat <base> origin/<branch>`,
the movement under them by `git log --oneline <base>..origin/main -- <paths> | grep -c .`,
and its dry merge by `git merge-tree --write-tree origin/main origin/<branch>`,
which writes to no worktree and answers `0` for a clean merge and `1` for one with conflicts.

### b1 review briefs demand what was read and run, 19 commits, does not merge cleanly

- tip `c4f67da297` (2026-11-16T18:46:07-05:00),
  merge base `d15df9912b` (2026-11-16T18:40:05-05:00).
- 19 commits `main` does not hold.
- 56 files changed against the base,
  14,102 lines added and 8 removed.
- `main` holds 14,602 commits after that base,
  193 of them touching those files.
- dry merge exit `1`,
  two conflicted paths:
  `.agents/skills/pi-as-subagent/SKILL.md` and `package/pi-shared/subagent-driver/src/review-brief.ts`.

### b2 two starts of one run name, 20 commits, does not merge cleanly

- tip `db8a6d84f9` (2026-11-18T22:08:56-05:00),
  base `367d7d9a1a` (2026-11-18T21:44:37-05:00).
- 20 commits ahead;
  46 files,
  4,761 added and 757 removed.
- 14,424 commits of `main` after the base,
  179 touching those files.
- dry merge exit `1`,
  eleven conflicted paths:
  `README.md`,
  `before-a-run-is-made.unit.test.ts`,
  `checks-before-a-start.ts`,
  `finish-a-run.ts`,
  `git-command.ts`,
  `index-of-starting-a-run.ts`,
  `index.ts`,
  `run-settings-of-one-run.unit.test.ts`,
  `start-pi-run-in-a-worktree.ts`,
  `unit-command-of-a-run.ts`,
  `worktree-of-a-run.ts`.

### b3 the masking limits page, 6 commits, does not merge cleanly

- tip `c1aa6b042d` (2026-11-18T22:19:49-05:00),
  base `367d7d9a1a`.
- 6 commits ahead;
  4 files,
  126 added and 91 removed.
- 14,424 commits after the base,
  34 touching those files.
- dry merge exit `1`,
  four conflicted paths:
  `doc/troubleshooting/secret-values-reaching-a-model.md`,
  `connection-to-pi.unit.test.ts`,
  `drive-pi-subagent.unit.test.ts`,
  `supervise-pi-run.ts`.

### b4 the run whose last answer is empty, 38 commits, does not merge cleanly

- tip `d525bcf531` (2026-11-15T13:54:03-05:00),
  base `f27a4fe3f3` (2026-11-15T13:36:28-05:00).
- 38 commits ahead;
  31 files,
  and its six test files hold 58 of its test names.
- 15,003 commits after the base,
  208 touching those files.
- dry merge exit `1`,
  twelve conflicted paths:
  `README.md`,
  `answer-a-model-error.ts`,
  `drive-pi-subagent.unit.test.ts`,
  `observe-pi-events.ts`,
  `record-of-pi-run.ts`,
  `stand-in-pi-scenario-plays-fixture.ts`,
  `stand-in-pi-work-plays-fixture.ts`,
  `starts-of-a-run.ts`,
  `the-line-a-driver-ends-with.ts`,
  `watch-pi-run.ts`,
  `watch-pi-run.unit.test.ts`,
  `watch-request.ts`.

### b5 the scan for work a run left running, 11 commits, does not merge cleanly

- tip `58bfdf1ced` (2026-11-16T18:11:22-05:00),
  base `93f91a5dff` (2026-11-16T17:52:26-05:00).
- 11 commits ahead;
  27 files.
- 14,610 commits after the base,
  210 touching those files.
- dry merge exit `1`,
  fourteen conflicted paths:
  `README.md`,
  `going-runs.ts`,
  `kept-while-work-runs.ts`,
  `record-of-pi-run.ts`,
  `stand-in-pi-work-plays-fixture.ts`,
  `starts-of-a-run.ts`,
  `supervise-pi-run.ts`,
  `the-line-a-driver-ends-with.ts`,
  `wake-a-run-whose-work-outlives-its-turn.ts`,
  `watch-pi-run.ts`,
  `watch-pi-run.unit.test.ts`,
  `watch-request.ts`,
  `work-the-run-left-running.ts`,
  `work-the-run-left-running.unit.test.ts`.

### b6 the queue of runs as a folder, 29 commits, does not merge cleanly

- tip `40c29379bf` (2026-11-16T18:32:46-05:00),
  base `0406724b1f` (2026-11-16T18:05:18-05:00).
- 29 commits ahead;
  65 files (its own queue modules,
  among them `claiming-an-entry-of-a-queue.ts`,
  `entry-of-a-queue.ts`,
  `fill-free-places-from-a-queue.ts` and `index-of-filling-a-queue.ts`).
- 14,608 commits after the base,
  180 touching those files.
- dry merge exit `1`,
  two conflicted paths:
  `package/pi-shared/subagent-driver/package.json` and `pnpm-lock.yaml`.

### b7 the launcher that outlives its run, 15 commits, does not merge cleanly

- tip `7e530d5999` (2026-11-16T03:02:16-05:00),
  base `7406a1aa3a` (2026-11-16T00:28:30-05:00).
- 15 commits ahead;
  62 files.
- 14,718 commits after the base,
  217 touching those files.
- dry merge exit `1`,
  five conflicted paths:
  `package.json`,
  `going-runs.ts`,
  `index-of-starting-a-run.ts`,
  `wake-a-run-whose-work-outlives-its-turn.ts`,
  `pnpm-lock.yaml`.

### b8 the first queue design, 10 commits, does not merge cleanly

- tip `a634fbf060` (2026-11-14T17:24:23-05:00),
  base `df2ef53f69` (2026-11-14T17:04:54-05:00).
- 10 commits ahead;
  40 files.
- 15,470 commits after the base,
  201 touching those files.
- dry merge exit `1`,
  two conflicted paths:
  `package.json` and `pnpm-lock.yaml`.
- Its own six reproduced defects are the issue's list;
  this survey read none of them again.

### b9 the review brief says what the change is and where its diff stands, 27 commits, does not merge cleanly

- tip `e5598c41fe` (2026-11-16T04:59:44-05:00),
  base `7406a1aa3a`.
- 27 commits ahead;
  39 files.
- 14,718 commits after the base,
  186 touching those files.
- dry merge exit `1`,
  nine conflicted paths:
  `doc/troubleshooting/mise-sops-container.md`,
  `README.md`,
  `package.json`,
  `briefs/review-of-a-change-template.ts`,
  `material-of-a-review.ts`,
  `material-of-a-review.unit.test.ts`,
  `review-brief.ts`,
  `writing-a-review-brief.ts`,
  `writing-a-review-brief.unit.test.ts` (add/add).

### b10 the review brief writer reads every kind of code file, 19 commits, does not merge cleanly

- tip `97a4137e0c` (2026-11-16T03:41:59-05:00),
  base `7406a1aa3a`.
- 19 commits ahead;
  17 files.
- 14,718 commits after the base,
  144 touching those files.
- dry merge exit `1`,
  eleven conflicted paths,
  among them `material-of-a-review.ts`,
  `review-brief.ts`,
  `worktree-of-a-run.ts` and an add/add of `writing-a-review-brief.unit.test.ts`.

### b11 the start gate's machine-wide cap, 15 commits, does not merge cleanly

- tip `a75145b0b1` (2026-11-13T15:15:30-05:00),
  base `d2cdefe176` (2026-11-13T15:12:29-05:00).
- 15 commits ahead;
  30 files.
- 16,241 commits after the base,
  287 touching those files.
- dry merge exit `1`,
  six conflicted paths:
  `README.md`,
  `going-runs.ts`,
  `index-of-starting-a-run.ts`,
  `start-pi-run-in-a-worktree.unit.test.ts`,
  `start-pi-run-when-a-pool-has-room.ts`,
  `start-pi-run-when-a-pool-has-room.unit.test.ts`.

### b12 the merge into the silence branch, 12 commits, does not merge cleanly

- tip `32420328ac` (2026-11-16T01:38:51-05:00),
  base `7406a1aa3a`.
- 12 commits ahead;
  21 files.
- 14,718 commits after the base,
  188 touching those files.
- dry merge exit `1`,
  seven conflicted paths:
  `README.md`,
  `driver-constants.ts`,
  `observe-pi-events.ts`,
  `parse-driver-options.ts`,
  `record-of-pi-run.ts`,
  `run-tallies.ts`,
  `stand-in-pi-for-tests.ts`.

## Step 3: every state the branches' tests name

The names below are the tests each branch adds against its merge base (`keep/logs/tests-added-b<N>.txt`,
printed by `keep/collect-test-names.ts`),
kept where no file of `main`'s package holds that name as text (`keep/which-names-main-holds.ts`:
778 of the 779 are missing from `main`,
and the one that is not is `describe` name "the masking of a secret value" on b3).
A missing name proves nothing by itself,
so each group below says which test body was read on the branch,
and `main`'s answer is given from `main`'s code,
not from the name.

The branch named in each heading is the one whose tests the group holds:
`b1` to `b6` are the issue body's branches and `b7` to `b11` the comment's.

### S1 b1: the check compares a statement with its session, 72 tests | SENTENCE

Groups `checking-a-review.unit.test.ts` (19),
`review-statement.unit.test.ts` (25),
`review-command-matching.unit.test.ts` (12),
`review-diff.unit.test.ts` (8),
`command-words.unit.test.ts` (5) and `parse-check-review-options.unit.test.ts` (3).
Bodies read on the branch:
`git show origin/<b1>:package/pi-shared/subagent-driver/doc/a-review-states-what-it-read-and-ran.md`,
whose "What is compared" and "What it cannot see" sections state every one of these 72,
and the doc says of itself that a program a build folder outside the worktree holds is a stated limit (`:171-192`).
`main` has none of it (row A2).
Control `NONE`.

### S2 b1: the check's verdicts, its limits and its last line, 5 tests | SENTENCE

`check-a-review-that-ended.unit.test.ts` (5),
including "names in the verdict what it cannot see,
and the line says so before any review is read".
The doc's "The verdicts" and "What it cannot see" (`:171-229`) state the same.
`main` has no verdict (row A2).
Control `NONE`.

### S3 b1: a second review is written and started by itself, 21 tests | ROUND

`restarting-a-review.unit.test.ts` (15),
`reviewer-pair.unit.test.ts` (3),
`review-brief.unit.test.ts` (3,
e.g. "writes the second review of a thin first one for the other reviewer,
and a start starts exactly one run on it").
A recorded decision requires this state (step 5,
the answer "Restart once by itself ON A DIFFERENT MODEL"),
and `main` has no path that starts a second review of a review it judges thin:
`main`'s `start-reviews-of-finished-branches` refuses a branch already reviewed in one line (`README.md:2284-2289`).
Control `NONE`.

### S4 b1: the session commands and process starts a statement is held against, 11 tests | SENTENCE

`session-commands-of-a-run.unit.test.ts` (11),
bodies read:
the file's names assert which words of a `bash` call and a `process` start count as a program (e.g. "reads a program in its own segment,
and the script an interpreter or a shell runs after it").
`main` has no such reader (row A4).
Control `NONE`.

### S5 b2: two starts of one name are given a folder each, 10 tests | ROUND

Ten names about claiming the folder and the number,
five of them in `run-settings-of-one-run.unit.test.ts` ("makes the runs folder when it is not there,
and claims the first free number of the run",
"refuses a number the caller named that another start holds,
and claims one the caller named that is free",
"refuses to claim a number at the largest a run can be counted to,
where no number follows",
"refuses to name a number after the largest a run can be counted to,
which adding one would leave unchanged",
"refuses a name that carries the character telling a run name from its folder number,
and a run number past what a run can count to"),
four in `two-starts-of-one-run-name.unit.test.ts` ("gives each of two starts held at the same step a run folder,
a unit and a report of its own",
"gives two starts of one name that read the runs folder at the same instant a folder each,
the one that loses taking the number after it",
"hands an empty claim to the driver and refuses a pinned folder holding an earlier attempt",
"refuses a run folder number past the largest a run can be counted to,
and a number after it,
where each is read"),
and one in `retry-start-and-the-batch.unit.test.ts` ("refuses a pinned run number while reading the batch,
before starting even a valid preceding entry").
Bodies read:
`git show origin/<b2>:package/pi-shared/subagent-driver/src/claim-a-run-folder.ts` and `src/run-folder-of-a-unit.ts`.
`main` has no claim (rows B1 and B2);
what it does have is the refusal of a name already going,
which is the next paragraph.
Control `NONE`.

A sixth state of b2's is `KEPT`:
a run name another start is already using is refused.
`main`'s `src/pool-gate.ts:315-325` answers `ALREADY RUNNING: <run name>`,
and `src/pool-counts-and-the-pool-gate.unit.test.ts:1122` asserts `expect(outcome.lines,).toEqual(['ALREADY RUNNING: copy-route',],);`.
b2's own six names for it are in `before-a-run-is-made.unit.test.ts` and `running-pi-units.unit.test.ts` ("names the unit a run of that name already has,
and says a run of that name is going",
"reads a unit that is starting or stopping as a run that has not ended,
and one that ended as no run",
"preserves a run name starting with pi- instead of mistaking it for a unit name").
That state is counted under row B1's `ROUND` and adds no row of its own.

### S6 b2: a worktree is taken up only when its maker is gone, 10 tests | ROUND

The ten names about a worktree's proof and its maker's bound:
eight in `run-settings-of-one-run.unit.test.ts` ("keeps a nonempty unproven path before the grace period and clears it once the period has elapsed",
"keeps a worktree whole while the making that left it may still be under way,
and clears it only when that making process is gone",
"leaves a worktree that no proof says this run made exactly as it is,
asking git nothing",
"leaves a worktree whose proof names another branch,
so a start asked for one branch is never handed a worktree on another",
"takes up a worktree whose proof says another run folder made it on the branch this start asks for",
"tries a worktree add again after a killed attempt,
clearing only what this start own making left,
and asks for a bound of its own",
"writes the proof of this making before it asks git,
and again once the making finished,
naming the run folder and the branch",
"removes a folder that is empty and is no worktree,
keeps one a person holds for a day,
and then removes it and makes its own"),
two in `two-starts-of-one-run-name.unit.test.ts` ("keeps an unfinished worktree while its maker is alive or unknown,
and replaces it once the maker is gone",
"refuses a worktree another start of the name made on another branch,
and leaves it exactly as it is").
Bodies read through `git show origin/<b2>:package/pi-shared/subagent-driver/src/unproven-worktree-sighting.ts`,
`src/worktree-proof.ts` and `src/worktree-taking-up.ts`'s module docs.
`main` has no sighting and no bound (row B3).
Control `NONE`.

### S7 b3: an older session file is left alone, and no test file is left in the home folder, 2 tests | KEPT

`drive-pi-subagent.unit.test.ts`,
"leaves an older reported session alone even when the wall limit dwarfs the current clock" and "removes the fresh stand-in session without leaving it in the home folder".
The first is `main`'s state (row C2,
control `a-session-file-this-run-may-rewrite.unit.test.ts:84`),
reached on `main` by the birth-time comparison rather than by the branch's own anchor;
the second is a test of the tests and is not a state of the code.
The anchor itself is row C5,
`SENTENCE`.

### S8 b4: a keep publishes once, and two kept names are settled, 27 tests | ROUND

`claims-of-an-inbox.unit.test.ts` (27),
bodies read through `git show origin/<b4>:package/pi-shared/subagent-driver/src/keeping-a-message-aside.ts`,
whose copy path at `:386-420` the issue names,
and the two names "two keeps of one name on a filesystem without hard links both survive" and "a keep on a filesystem without hard links publishes a claimed message by a copy of its own".
`main` keeps the two-names promise on a hard-link file system only (row D2);
its own copy path does not exist (row D1).
Control `NONE` for the no-hard-link case.

### S9 b4: an agent whose last answer said nothing is asked to go on, 27 tests | ROUND

`watch-pi-run.unit.test.ts` (18),
`drive-pi-subagent.unit.test.ts` (6),
`end-reasons.unit.test.ts` (1) and `record-of-pi-run.unit.test.ts` (2),
read through `git show origin/<b4>:package/pi-shared/subagent-driver/src/ask-an-agent-whose-answer-was-empty.ts` and the names "asks an agent whose last answer said nothing to go on,
and ends idle once the reply carries words" and "ends a run as empty-answer once the asks are used up,
and the summary names how many went".
`main` ends such a run `idle` (row D5).
Control `NONE`.

### S10 b5: the work a run left running is told by the kernel's start, 27 tests | ROUND

`work-the-run-left-running.unit.test.ts` (12),
`kept-while-work-runs.unit.test.ts` (7),
`the-line-a-driver-ends-with.unit.test.ts` (3),
`watch-pi-run.unit.test.ts` (2),
`record-of-pi-run.unit.test.ts` (2) and `drive-pi-subagent.unit.test.ts` (1).
Bodies read through `git show origin/<b5>:package/pi-shared/subagent-driver/src/reads-of-the-process-folder.ts`,
`src/recorded-work-of-a-run.ts` and `src/commit-service-of-the-git-wrapper.ts`'s module docs,
and the names "counts recorded work as gone when a later process holds its number",
"ends the run as one whose leftover work could not be read after the span of failed reads,
and keeps it before that",
"passes over the git wrapper's commit service working in the run's worktree,
and keeps a scope of the agent's".
Three states are in it,
and `main` covers one:
the failed read ends the run `idle` at once (row E1,
`ROUND`),
the start tick tells no later process from the recorded one (row E3,
`SENTENCE`),
and the commit service is not counted (row E4,
`KEPT` by descent).
Control for E1:
`NONE`;
for E3:
`NONE`.

### S11 b6: the queue of runs is a folder of claimed entries, 78 tests | ROUND

`queue-commands.unit.test.ts`,
`queue-folder-a-race-and-a-kill.unit.test.ts`,
`queue-folder-set-aside-and-put-back.unit.test.ts` and the branch's other queue test files (18 files in all),
read through `git show origin/<b6>:package/pi-shared/subagent-driver/src/claiming-an-entry-of-a-queue.ts` and `src/entry-of-a-queue.ts`,
and the names "a file name and a unit name of one entry",
"answers a claim that names a process which is gone by giving the entry back,
in a line that says so",
"a changing command killed at each of its instructions".
Its states are rows F1 to F8,
and `main` covers none of F1 to F6;
F7's fail-closed shape is `main`'s by another reader,
and F8 is the incident a real run met.
Control `NONE`.

### S12 b7: a launcher ends when its run has, and a failed entry is never lost, 105 tests | ROUND

`105` names over the launcher,
the fill and the entry.
Two states:

- A launcher that outlives its unit is ended,
  and a process of another run working in this run's folders is not counted as this run's work.
  `KEPT`:
  `src/launchers-whose-unit-has-ended.ts:20-31` sets the bound (`LAUNCHER_MINIMUM_AGE_SECONDS = 3_600`,
  an hour rather than b7's thirty minutes,
  and the module doc says why),
  and `src/work-the-run-left-running.ts:456-470` counts only a process descended from the run.
  Control:
  `src/launchers-whose-unit-has-ended.unit.test.ts:300`,
  "finds every process that runs a launcher entry and names a run,
  and leaves a process that runs another program or names no run out";
  no test of `main` names the three launchers that waited six hours,
  and none compares a thirty-minute bound with an hour's.
- An entry whose launcher fails is never lost.
  `ROUND`,
  and the state is the queue's (row F8),
  which `main` does not hold.
  Control `NONE`.

The b7 tests are in `launcher-ends-when-its-run-has-ended.unit.test.ts` and the fill's own files,
read through `git show origin/<b7>:package/pi-shared/subagent-driver/src/launchers-whose-unit-has-ended.ts` and the issue's own description of the six-hour wait.

### S13 b9 and b10: the brief says what the change is, and the writer reads every kind of file, 170 tests | ROUND

`96` names on b9 and `74` on b10,
over `review-brief.ts`,
`writing-a-review-brief.ts`,
`material-of-a-review.ts` and the template.
Bodies read:
`main`'s own `briefs/review-of-a-change-template.ts:25-39` and `src/material-of-a-review.ts:553-570`,
read side by side with the branches' names "names the range it covered,
and a review whose stated range is not the one it was given is not taken as clean" (b9) and "lists a changed file whose name holds a byte outside ASCII,
and a path git quotes without its quotes" (b10).
`main` covers the first half of b9's state (rows of step 1 have no row for it here;
see the note below),
and does not cover the quoted and non-ASCII path,
because `material-of-a-review.ts:559-566` reads `git diff --name-only --diff-filter=AM <range> -- <source>` and splits the answer on `'\n'` with no `-z`,
so git quotes such a path (`core.quotepath`) and `main` takes the quotes and the octal escapes as the path.
Control `NONE`.
The step-1 rows for b9's and b10's state are A2 and A4's neighbour neither:
this row is the state row,
and its loss is a file a reviewer is told to read under a name no file has.

## Step 4: how each uncovered state is reached, what it loses, and the verdict

Every row of steps 1 and 3 that is not `KEPT` is taken here once.
"Reached" says how the state arrives without a person forcing anything;
"lost" says what it costs;
"met" says whether the repository's records or the issue tracker show a real run meeting it (`rg` over `doc/`,
and `gh issue list --state all --search`).

### A2, A3, A4, A5, A6, A7 and S1, S2, S4: the review check is not on `main`

- Reached:
  not at all on `main`;
  the state is a demand on a check that only the branch has.
- Lost:
  nothing on `main`.
  The branch's own two defects in it (A2's fixed slice,
  A3's doc claim) cost a review trusted less than it should be,
  and both are the branch's to fix.
- Met:
  no record shows `main` misjudging a review,
  because `main` judges none.
  The issue's own 32-review measurement is the branch's.
- Verdict:
  `SENTENCE`.
  The sentence,
  for wherever a round that builds such a check will read it:
  "`main` has no review check;
  when one is built,
  compare the whole file list rather than a fixed slice,
  and make the doc and the code agree about whether a person must pass `--start`.""""""""""""""""""""""""""""""""""""""""""""""""""""""""""""""""
- `S3` is the exception and is `ROUND`.

### S3: one second review, started by itself, on the other reviewer

- Reached:
  a review ends with a `review.md` that states nothing or names no built program it ran.
  Nothing forces this:
  a reviewer whose session is cut,
  or that read and ran nothing,
  arrives by itself,
  and the issue's own count found the state common.
- Lost:
  the change is answered once,
  by a reviewer that showed nothing,
  and the fix round it writes answers a review that proved nothing.
  Two of five finished reviews in the issue took the commit for the change.
- Met:
  a real run met it.
  The owner answered it on 2026-11-15 or 16 (`doc/decision/pi-subagent-driver-owner-answers-2026-11-15-to-2026-11-18.md:45-50`),
  "Restart once by itself ON A DIFFERENT MODEL",
  "The other of the pair;
  Sonnet while Qwen is dry";
  and the issue's first comment counts it among the branch's own states.
- Verdict:
  `ROUND`.
- Cheapest change that makes it safe:
  `main`'s `start-reviews-of-finished-branches` starts a review already (`README.md:2266-2308`),
  so the cheapest safe change is one reader that says whether a `review.md` is thin (no statement,
  or no command that ran a built program) and one start of the second review with the other reviewer's provider and model,
  recorded once so no third is started.
- One control:
  a stand-in review folder whose `review.md` states nothing is given one second start,
  on the reviewer the first did not use,
  and a second call of the command starts nothing.

### B1 and B2: two starts of one name share a run folder, and the number is a read

- Reached:
  two starts of one name at the same instant,
  which a batch's twenty-second stagger does not prevent (`README.md:2086-2098`) and a person's second start does not either.
  The launcher's check and the driver's check both read an empty folder,
  and both proceed.
- Lost:
  one of the two starts is spent:
  its summary is refused (`write-summary.ts:244-252`),
  so its work is reported to nobody,
  and both wrote into one run folder and one worktree (`start-pi-run-in-a-worktree.ts:176-183`,
  the worktree is named by the run's name alone).
  The first run's record is safe on today's `main`;
  the second run's is not.
- Met:
  the reviews of the earlier run of this work found it (the issue's second comment,
  "Two starts of one run name"),
  and the issue's body says "two starts can still share a run folder".
  No repository record under `doc/` shows a real run meeting it after 2026-11-18.
- Verdict:
  `ROUND`.
- Cheapest change that makes it safe:
  make the folder's name atomic.
  `mkdir(runFolder)` without `recursive` fails `EEXIST` on a folder another start made,
  and `nextRunNumber` already answers one more than the highest number,
  so the cheapest change is to try the number and take the next on `EEXIST`,
  which is a claim with no lock and no new file.
- One control:
  two starts of one name released at the same barrier each get a folder,
  a unit and a summary of its own,
  and the arm passes only when both summaries are there.

### B3 and S6: a worktree with no proof of its maker is kept with no bound

- Reached:
  a `git worktree add` killed between its checkout and its registration,
  or a worktree whose run folder was removed,
  leaves a folder under `<worktreeFolder>/pi-` that no run claims.
  `remove-finished-worktrees` walks `runWorktreesIn` and needs a run's summary,
  so it never touches it.
- Lost:
  disk,
  and the run name it holds:
  a later start of that name meets a worktree that is there and is not its own (the issue's comment,
  "an add killed during its checkout is accepted on the next start as 'already there' with staged deletions nobody made").
- Met:
  the owner decided this state on 2026-11-15 or 16:
  "A worktree at a run's name with no proof of who made it:
  **Remove after a bound**" (`doc/decision/pi-subagent-driver-owner-answers-2026-11-15-to-2026-11-18.md:47-48`).
  The branch keeps one 24 hours from first sighting (its `unproven-worktree-sighting.ts`);
  `main` has neither the sighting nor the bound.
- Verdict:
  `ROUND` (a recorded decision requires it).
- Cheapest change that makes it safe:
  `main` already reads worktrees (`finished-worktrees.ts:129-147`),
  so the cheapest change is to keep the age of the first sighting of a worktree no run claims in the runs folder's own record and remove it after the owner's bound,
  which is a keep-or-remove decision and no new mechanism.
- One control:
  a worktree with no run folder of its name,
  first seen on day one and read again on day two past the bound,
  is removed;
  and the same worktree read again inside the bound is kept.

### D2 and S8: two keeps of one name on a file system with no hard links

- Reached:
  a runs folder on a file system without hard links (a removable drive,
  a FUSE mount) and two refused inbox messages of one name,
  which the inbox's own delivery produces (`watch-pi-run.ts:380-400`).
- Lost:
  the earlier kept message:
  `rename` replaces it without a word (`an-inbox-message-pi-did-not-take.ts:98-105`),
  and the run's summary names one kept failure where two were kept.
- Met:
  no record under `doc/` and no issue shows a real run meeting it;
  the issue's own sentence about this path is a review finding,
  not a run.
- Verdict:
  `ROUND`.
  The sizing rule for a state nobody has met that could lose work gives the cheapest change that makes it safe and one control,
  so this is not a page of alternatives.
- Cheapest change that makes it safe:
  refuse rather than replace.
  Keep `link` as it is and,
  on `EPERM` or `EACCES`,
  create the kept name exclusively (the branch's `copyFile(..., COPYFILE_EXCL)` at `keeping-a-message-aside.ts:399-420`) and,
  if that copy is killed half done,
  let the next look at the inbox unlink a kept name that is not whole.
  That keeps the no-replacement promise and removes the branch's partial-name risk in the same place.
- One control:
  two keeps of one name where `link` answers `EPERM`,
  both survive under their own names;
  and a kill between the first byte of the copy and its last leaves no kept name an inbox reader would deliver.

### D5 and S9: a run whose last answer said nothing is a run that came back

- Reached:
  a model that answers with no text (a refusal for content,
  a turn cut by the provider,
  an empty assistant message) and a driver that sees an empty inbox and no work left.
  Nothing forces it:
  `watchUntilEnded` reads the inbox and the work,
  not the last message.
- Lost:
  the run is reported `idle`,
  which is the word the coordinator reads as "the agent finished its turn and its work is readable",
  and its agent said nothing,
  so its task is not done and nothing says so.
- Met:
  no record under `doc/` and no issue names it.
  The branch's own name for the state ("and never ends as finished") is what its author expected,
  not a run.
- Verdict:
  `ROUND`.
- Cheapest change that makes it safe:
  end the run under a name of its own rather than `idle`.
  `main` already builds the ending from a set of reasons (`end-reasons.ts:18-21`),
  so the cheapest change is one look at the last assistant message before `return 'idle'` and one reason,
  `empty-answer`,
  in the set the summary and the exit status carry.
- One control:
  a stand-in Pi whose last assistant message is empty ends the run `empty-answer`,
  not `idle`;
  and the same stand-in with one word in its last message still ends `idle`.

### E1 and S10: a run whose read of its work fails ends `idle` at once

- Reached:
  a `/proc` that cannot be read for one process of the scan,
  or a feed that cannot be read while the agent has rested.
  The read is retried by the next look,
  and the first failed look already ended the run.
  The clock,
  not the failure,
  decides nothing today.
- Lost:
  a run is reported `idle` while a build it started may still be working in its worktree,
  and the worktree's removal is stopped only by the process scan of `remove-finished-worktrees` (`finished-worktrees.unit.test.ts:255`),
  which is a different reader that may see what this one could not.
- Met:
  a real run met the family on 2026-11-12 and 2026-11-13;
  `main`'s own module doc records it (`src/work-the-run-left-running.ts:1-20`,
  "the driver that ended one as `idle` on 2026-11-12 ...
  the agent's work was never read"),
  and the owner answered the state on 2026-11-15 or 16:
  "A run kept because its scan cannot be read:
  **A shorter limit,
  then end as failed**" (`doc/decision/pi-subagent-driver-owner-answers-2026-11-15-to-2026-11-18.md:49-50`).
- Verdict:
  `ROUND`.
- Cheapest change that makes it safe:
  `askAboutItsWorkOrReportAFailure` already catches the failure and records it;
  the cheapest change is to count the span of failed reads from its first failure against the owner's shorter bound and,
  when the span is spent,
  end the run as failed (`driver-failed`) with the lines it knew of named beside the reason,
  leaving every other case as it is.
- One control:
  a read that fails for the span and one look more ends the run as failed and names the work it knew of;
  and a read that recovers inside the span leaves the run up and counts the span again from the next failure.

### E3: a later process with a recorded number counts as the recorded work

- Reached:
  the recorded process ends and the kernel gives its number to another process,
  which the scan reads by its control group.
  Nothing forces it;
  process numbers wrap on a busy machine.
- Lost:
  a run waits out its whole wall clock (two hours by default) on work that has ended,
  holding a pool slot and its worktree.
- Met:
  no record under `doc/` and no issue names it.
  `main`'s scan reads the tool's recorded state as well (`work-the-run-left-running.unit.test.ts:1711`),
  which narrows the window and does not close it.
- Verdict:
  `SENTENCE`.
  The sentence,
  for the module doc of the scan beside the control-group rule:
  "a process number the kernel has given to another process is read as the recorded work until the run's wall clock ends it;
  a start tick compared on both sides would tell them apart.""""""""""""""""""""""""""""""""""""""""""""""""""""""""""""""""
- Control `NONE`.

### F1 to F8 and S11: the queue of runs as a folder

- Reached:
  the coordinator's filling unit starts entries from a queue that is not this package's code (`doc/handover/agents-at-once-on-this-machine.md:345-348`),
  and the queue's own failures arrive from a start that fails every time,
  a filler killed between two of its steps,
  and a sweep of the queue folder.
- Lost:
  hours in which no agent was started:
  on 2026-11-14 the filling unit started nothing from 04:00:14 to 08:40:02 with fifty-seven entries standing,
  as the issue's first comment states;
  the repository's own record of it is one line,
  "no Pi run was started from 04:00:14 on" (`doc/handover/agents-at-once-on-this-machine.md:1393-1399`),
  which names the incident and a former section of another handover that no longer holds it.
- Met:
  a real run met it,
  as that record and the issue both say.
  The owner also decided the queue's shape on 2026-11-15 or 16:
  "Pi driver,
  the queue of runs:
  **Folder,
  one file per entry**" (`doc/decision/pi-subagent-driver-owner-answers-2026-11-15-to-2026-11-18.md:60-65`).
- Verdict:
  `ROUND` for F8 and S11 only.
  F1 to F7 are `SENTENCE`:
  they are states of the branch's own design,
  none is `main`'s code,
  none is met by a record of `main`,
  and what is left when the branch is not merged is a queue that is run by hand.
- Cheapest change that makes it safe (F8):
  give the entry a claim and a set-aside file with its reason,
  which is the branch's own shape at its smallest:
  a filler that finds an entry's claim gone takes it,
  and a start that fails every time is set aside with its reason so the entries behind it go on.
- One control:
  two fillers given one queue folder start one entry once,
  and an entry whose start fails every time is set aside in one line while the entries behind it are started.

### S13: a changed path git quotes is listed under a name no file has

- Reached:
  a range that changes a path with a byte outside ASCII,
  a space,
  a quote or a newline in it.
  `material-of-a-review.ts:559-566` asks `git diff --name-only --diff-filter=AM` and splits on `'\n'` with no `-z`,
  so git answers `"package/a/caf\303\251.ts"` with the quotes and the octal escapes.
- Lost:
  the reviewer is told to read a path that is not there,
  or is told about no file at all when the quoted name fails the `\.ts$` and code-file tests,
  so a changed file goes unreviewed under a brief that says it was listed.
- Met:
  the branch's own second review found it (the issue's first comment quotes it),
  and no record under `doc/` shows a run.
- Verdict:
  `ROUND`.
- Cheapest change that makes it safe:
  ask git with `-z` in both calls of `materialOfAReview` and split on `'\0'`,
  which is one flag and one split.
- One control:
  a range that renames a file holding a byte outside ASCII lists that path once,
  exactly as the file system names it,
  in the brief and in `what-the-review-read.json`.

## Step 5: the recorded decisions that bear on these branches

Quoted from `doc/decision/` and `doc/planning/`,
found with `rg --line-number -i 'queue|worktree|review|masking|run folder|cap' doc/decision`.

### The hold is over, and a round may work in a worktree

`doc/decision/heavy-worktree-use-waits-for-the-zfs-route.md:263-266`,
heading "The owner's answer of 2026-12-02:
the hold is over":
"Asked on 2026-12-02 whether the sentence of 2026-11-18 still binds issues 6377,
6386,
6425 and 6440,
the owner chose "Hold is over (Recommended)"."
Where the branches' shape rests on it:
none of them could be brought up to `main` in a worktree before this;
every row of step 2 is work this answer unlocked,
and a rebuild of any state above needs its own worktree.
Nowhere does a branch depart from it.

### A worktree at a run's name with no proof of its maker is removed after a bound

`doc/decision/pi-subagent-driver-owner-answers-2026-11-15-to-2026-11-18.md:47-49`:
"- A worktree at a run's name with no proof of who made it:
**"Remove after a bound"** (against the session's recommendation)."""""""""""""""""""""""""""""""""""""""""""""""""""""""""""""""",
and the issue's second comment records the two questions that follow it (how long the bound is,
and whether such a worktree falls back to age).
b2 rests on this decision:
`unproven-worktree-sighting.ts` keeps a first sighting and `worktree-taking-up.ts` waits on the bound.
`main` departs from it by having no bound at all (row B3).

### A run kept because its scan cannot be read ends as failed, after a shorter limit

`doc/decision/pi-subagent-driver-owner-answers-2026-11-15-to-2026-11-18.md:52-54`:
"- A run kept because its scan cannot be read:
**"A shorter limit,
then end as failed (Recommended)"**."
b5 rests on this decision:
the span of failed reads is counted by the clock and the run ends under a name of its own (its test "ends the run as one whose leftover work could not be read after the span of failed reads,
and keeps it before that").
`main` departs from it (row E1):
the first failed read ends the run `idle`.

### The git wrapper's commit service is not counted as the run's work

`doc/decision/pi-subagent-driver-owner-answers-2026-11-15-to-2026-11-18.md:51-52`:
"- A wrapper process in a run's worktree:
**"Do not count the commit service (Recommended)"**."
b5 rests on it with a rule of its own (`commit-service-of-the-git-wrapper.ts`).
`main` meets the same state by counting only a process descended from the run (row E4),
which is a different mechanism and the same answer.

### The queue of runs is a folder, one file per entry

`doc/decision/pi-subagent-driver-owner-answers-2026-11-15-to-2026-11-18.md:60-65`:
"- Pi driver,
the queue of runs:
**"Folder,
one file per entry (Recommended)"**.
The lock file over one JSON file is set aside;
the rule on lock-free concurrency decides it."
b6 and b8 rest on it:
`convert-a-queue-file-into-a-queue-folder.ts` is that conversion,
and every claim of an entry is an atomic name.
`main` has no queue at all (rows F1 to F8);
the queue the coordinator runs is a handover's operation,
so whether the decision is met today is outside this repository and this survey did not read it.

### A review that does not cover its change is restarted once, on a different model

`doc/decision/pi-subagent-driver-owner-answers-2026-11-15-to-2026-11-18.md:40-44`:
"- A review that does not cover its change:
**"Restart once by itself ON A DIFFERENT MODEL"**,
and which model:
**"The other of the pair;
Sonnet while Qwen is dry (Recommended)"**."
b1 rests on it (`restarting-a-review.ts`,
`reviewer-pair.unit.test.ts`).
`main` departs from it:
it starts no second review of a review it judges thin (row S3).

### Masking stays narrow, nothing is rotated, and the limits are stated

`doc/decision/pi-driver-secret-masking-stays-narrow-and-nothing-is-rotated.md:1` and its moved answer at `:33-38`:
"Masking only,
and keep the masking work narrow.
There are gotta be more and more ways through always,
and we shouldn't fight that.
We'll accept the risk and rotate."
b3 rests on it:
its limits page states the ways through,
one by one,
which is what "keep the masking work narrow" asks of a page.
`main` meets it:
`package/pi-shared/subagent-driver/doc/troubleshooting/secret-values-reaching-a-model.md:619-741` is that page (rows C1 to C4),
and b3's page is a shorter ancestor of it.

### A brief states requirements as the project's own and names no owner

`doc/decision/briefs-and-notes-to-any-agent-imply-no-human-owner.md` and,
in the shared rules the briefs carry,
`package/pi-shared/subagent-driver/doc/rules-every-pi-brief-carries.md`,
"The final report".
b1 and b9 rest on it:
their briefs carry the rules file first and state the requirements as the project's.
`main` meets it (`briefs/review-of-a-change-template.ts:21-40`).

### A brief that gives a round its order names no hurry

`AGENTS.md`,
rule `NHX`,
and `doc/decision/pi-writers-and-reviewers-owner-answers-and-audits-2026-11-17-to-2026-11-19.md`.
Bears on b1's restart brief and on b9's brief text;
neither branch departs from it,
and neither does `main`.

## Step 6: what a closing would have to show, and what the table says for each way forward

A closing of issue 6425 would have to show,
state by state,
one of two things:
that `main` does it today,
or that what the branch holds for it is merged or filed as its own work.
The issue's "What would settle it" asks for three things,
and the table answers each:

- "Review each tip once more and merge the ones that meet the owner's bar":
  step 2 says none of the twelve merges cleanly today,
  and two of them (b9,
  b10) conflict in seven of the same files of the review-brief path,
  so "merge as it stands" is not available for any of them.
- "give the two retention questions of the second section to the owner":
  they are still open,
  and row B3 is decided only in its first half (a bound,
  not the length of it nor the fallback to age).
- "file the 'main too' items of each section as issues of their own once they are checked against current `main`":
  steps 1 and 4 are that check.
  Sixteen of the states are not issues of their own yet:
  `A2` to `A7`,
  `B1`,
  `B2`,
  `B3`,
  `C5`,
  `D2`,
  `D5`,
  `E1`,
  `E3`,
  `F8` and `S13`,
  and beside them the three states the branches' tests name that no row of step 1 does (`S3`,
  `S12`'s second state,
  and the queue states `F1` to `F7`,
  which are the branch's own and are sized as sentences).

### The branch merged as it stands, once it is brought up to `main`

- Evidence for:
  each branch's states are stated and controlled by its own tests,
  and b1,
  b2,
  b4 and b5 each carry a document that states what it does and what it cannot see.
- Evidence against:
  none of the twelve merges cleanly (step 2),
  and the merge would have to resolve `review-brief.ts` (b1),
  `worktree-of-a-run.ts`,
  `checks-before-a-start.ts`,
  `index-of-starting-a-run.ts` and `start-pi-run-in-a-worktree.ts` (b2),
  `supervise-pi-run.ts`,
  `watch-pi-run.ts` and `record-of-pi-run.ts` (b3,
  b4,
  b5) and `material-of-a-review.ts` and `writing-a-review-brief.ts` (b9,
  b10),
  every one of them a file `main` has rewritten since the base.
  Two of the six body branches also carry states `main` has since covered differently (rows `C1` to `C4` on `main`'s own page,
  and rows `E2` and `E4` by `main`'s own readers),
  so a merge would bring a second mechanism for a state that is already safe.
- What the table says:
  this way is the largest of the three and the only one that lands b1's check and b6's queue as they are,
  which are the two largest states and the two whose decisions are unmet.

### The states rebuilt on `main` by a fix round briefed from this table

- Evidence for:
  ten rows are `ROUND`,
  each with the cheapest change that makes it safe and one control named in step 4,
  and the four smallest of them (S13,
  E3 or D2,
  D5,
  B1) are one flag,
  one reason,
  one exclusive create and one non-recursive `mkdir`.
- Evidence against:
  S3,
  B3 and F8 are each a mechanism rather than a line:
  a thinness reader and one second start,
  a sighting with a bound,
  and a claimed entry with a set-aside.
  All three are the branch's own code,
  so a rebuild is a rewrite of work already written.
- What the table says:
  the rounds worth their own brief are the four small ones first,
  because each is safe by itself and each has a control that fails without it;
  the three mechanisms come after,
  and each is a round of its own by rule `A1T`.

### The branch left where it is

- Evidence for:
  `main` covers fifteen of the forty-one rows,
  and three of the six body branches now hold a state `main` answers differently and safely.
  Nothing in the repository expires or deletes these branches,
  and the survey changed none.
- Evidence against:
  ten rows are not covered and their decisions are recorded,
  and five of them lose work when met:
  B1,
  B2,
  B3,
  D2,
  D5,
  E1,
  F8 and S13.
  A branch left in place is also read by nobody:
  the issue's own first step,
  "the first step for each branch is its own last commit and report",
  is what this survey did for the first time since 2026-11-18.
- What the table says:
  leaving them where they are costs nothing today and keeps eight states of loss unfixed,
  and every one of them is reachable without a person forcing anything.

## Seen on the way

- `doc/handover/agents-at-once-on-this-machine.md:1393-1399` cites "`doc/handover/cli-git-rust-implementation.md`,
  the section of 2026-11-14T08:50:39-05:00",
  and that file holds no section of that time any more (`rg --line-number '08:50:39|2026-11-14T08' doc/handover/cli-git-rust-implementation.md` finds nothing),
  so the queue incident's own record is the handover line alone.
- `README.md:2138-2143` says a batch prints "how many of how many failed and which they were",
  and `src/batch-list.ts:499-514` starts every entry into a promise of its own and collects them all,
  so `main`'s own batch does go on past a failed entry;
  what the issue's 2026-11-14 incident describes is the coordinator's queue,
  which is not this package's code.
- `doc/decision/pi-subagent-driver-owner-answers-2026-11-15-to-2026-11-18.md:41-44` states the review answer with its model,
  and `:72` quotes the same answer again for a thin review,
  so the decision is stated twice in one record and the second statement adds that no other model was left while Sonnet was the only reviewer.
