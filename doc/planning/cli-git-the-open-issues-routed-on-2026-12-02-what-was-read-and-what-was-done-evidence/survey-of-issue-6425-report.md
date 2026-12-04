# Report: the survey of issue 6425's held driver branches

Unapproved and non-final:
written by an agent on 2026-12-02;
the owner declares completion.
Nothing was built,
run from source,
or changed,
and no file of the repository was written or committed:
`main` was read at `origin/main` `7ecf474cbad09c054d0ef6a9479e157b44fc19cc` (2026-12-02T18:22:25-05:00),
the worktree was fast-forwarded to it before the reading,
and the two outputs stand beside this report.
`origin/main` then advanced to `f567db1f02d7ce20979b40960638556cdd45cfdd` (2026-12-02T18:48:03-05:00),
which the worktree was fast-forwarded to and the checks re-run against;
no file of `package/pi-shared/subagent-driver` changed between the two,
so every package line number in the table is both revisions'.


## The count of states by verdict

Forty-five state rows in `keep/table.md`,
and thirty-five distinct states,
because ten of step 3's groups state a state step 1 already states.

- `KEPT` (`main` covers it):
  eleven rows,
  ten distinct states.
- `ROUND` (a real run met it,
  it loses work,
  or a recorded decision requires it):
  sixteen rows,
  ten distinct states.
- `SENTENCE` (nobody has met it and nothing is lost):
  eighteen rows,
  fifteen distinct states.

The commands that count them are in `keep/table.md`,
under "The count of states by verdict".

## Each `ROUND`, one line

What is lost,
how it is reached,
and the cheapest change that makes it safe;
the full row with its control is in `keep/table.md`.

- `B1`,
  `B2` and `S5`:
  one of two starts of one name is spent and its summary refused (`write-summary.ts:244-252`),
  reached by two starts of one name at the same instant,
  both reading an empty run folder;
  the cheapest change is a `mkdir` of the run folder that is not `recursive`,
  taking the next number on `EEXIST`.
- `B3` and `S6`:
  disk and a run name held by a worktree no run claims,
  reached by a `git worktree add` killed between its checkout and its registration;
  the owner's "Remove after a bound" is met by one stored first sighting and one removal after it.
- `D2` and `S8`:
  an earlier kept inbox message replaced without a word on a file system without hard links (`an-inbox-message-pi-did-not-take.ts:71-86`),
  reached by two refused messages of one name on such a folder;
  the cheapest change is an exclusive create of the kept name,
  with the next inbox look unlinking a copy that is not whole.
- `D5` and `S9`:
  a run whose agent's last answer was empty is reported `idle` (`watch-pi-run.ts:413-427`),
  reached by any model answer with no text;
  the cheapest change is one look at the last assistant message and one reason,
  `empty-answer`,
  in the set the summary carries.
- `E1` and `S10`:
  a run whose read of its own work fails is ended `idle` at once (`kept-while-work-runs.ts:228-246`),
  reached by one `/proc` record or feed line that cannot be read;
  the owner's "shorter limit,
  then end as failed" is met by counting the span from the first failure and ending as failed when it is spent.
- `F8` and `S11`:
  hours in which no agent is started,
  reached by an entry whose start fails every time;
  the cheapest change is a claim and a set-aside with its reason,
  which is the branch's own shape at its smallest.
- `S3`:
  a change answered by a review that showed nothing and cannot be restarted,
  reached by a reviewer that read and ran nothing;
  the cheapest change is a thinness reader and one start of the second review on the other reviewer.
- `S12`'s second state:
  an entry whose launcher fails is lost;
  the same change as `F8`.
- `S13`:
  a changed path git quotes is listed under a name no file has (`material-of-a-review.ts:559-566`,
  no `-z`,
  split on `'\n'`),
  reached by any range that touches a path with a byte outside ASCII;
  the cheapest change is `-z` in both calls and a split on `'\0'`.

## Each branch, one line

What it alone holds,
and whether it merges into `main` today.

- b1 `origin/feat/...-review-briefs-demand-what-was-read-and-run-...` (`c4f67da297`,
  19 ahead):
  a review check that holds a review's statement against its session,
  its diff and its run,
  and starts the second review by itself;
  dry merge exit `1`,
  conflicts in 2 files.
- b2 `origin/fix/...-two-starts-of-one-run-name-...` (`db8a6d84f9`,
  20 ahead):
  a claim of a run folder and a number,
  a worktree's proof of its maker with a bound,
  and a worktree taken up only when its maker is gone;
  dry merge exit `1`,
  conflicts in 11 files.
- b3 `origin/fix/...-masking-limits-page-...` (`c1aa6b042d`,
  6 ahead):
  a limits page stating what the masking does and gives up,
  and one clock reading anchoring the birth-time check;
  dry merge exit `1`,
  conflicts in 4 files.
- b4 `origin/fix/...-run-whose-last-answer-is-empty-...` (`d525bcf531`,
  38 ahead):
  an empty answer asked to go on and never ended as finished,
  and the inbox's claims and kept names published once each;
  dry merge exit `1`,
  conflicts in 12 files.
- b5 `origin/fix/...-scan-for-work-a-run-left-running-...` (`58bfdf1ced`,
  11 ahead):
  a scan that tells a process by the kernel's start tick,
  a failed read kept for a span and then ended as failed,
  and the wrapper's commit service passed over by a rule;
  dry merge exit `1`,
  conflicts in 14 files.
- b6 `origin/fix/...-queue-of-runs-entry-is-claimed-...` (`40c29379bf`,
  29 ahead):
  the queue of runs as a folder,
  an entry claimed before it is started,
  and a filler killed at any step recovered;
  dry merge exit `1`,
  conflicts in `package.json` and `pnpm-lock.yaml`.
- b7 `origin/fix/...-launcher-ends-when-its-run-has-ended-...` (`7e530d5999`,
  15 ahead):
  a launcher outliving its run ended at thirty minutes,
  and an entry whose launcher fails never lost;
  dry merge exit `1`,
  conflicts in 5 files.
- b8 `origin/fix/...-queue-of-runs-is-filled-from-the-package-...` (`a634fbf060`,
  10 ahead):
  the first design of the queue inside the package,
  with an entry whose start fails set aside;
  dry merge exit `1`,
  conflicts in `package.json` and `pnpm-lock.yaml`.
- b9 `origin/fix/...-review-brief-says-what-the-change-under-review-is-...` (`e5598c41fe`,
  27 ahead):
  a brief that names the change's range and the diff beside it,
  and a review whose stated range must be the one it was given;
  dry merge exit `1`,
  conflicts in 9 files.
- b10 `origin/fix/...-review-brief-writer-reads-every-kind-of-code-file-...` (`97a4137e0c`,
  19 ahead):
  one table of what a change is,
  generated from the rule,
  covering non-ASCII and git-quoted paths;
  dry merge exit `1`,
  conflicts in 11 files.
- b11 `origin/feat/...-start-gate-holds-a-machine-wide-cap-...` (`a75145b0b1`,
  15 ahead):
  a start gate holding a machine-wide cap on agents and a floor for the runs folder's drive;
  dry merge exit `1`,
  conflicts in 6 files.
- b12 `origin/merge-main-into-silence-branch` (`32420328ac`,
  12 ahead):
  a merge of `main` into the silence branch's work;
  dry merge exit `1`,
  conflicts in 7 files.

All twelve were found on `origin`;
none is gone.

## The decisions that bear on it, one line each

- `doc/decision/heavy-worktree-use-waits-for-the-zfs-route.md:263-266`:
  the owner's 2026-12-02 answer,
  "Hold is over",
  so rounds of this issue may work in worktrees like any other.
- `doc/decision/pi-subagent-driver-owner-answers-2026-11-15-to-2026-11-18.md:47-49`:
  "Remove after a bound" for a worktree at a run's name with no proof of its maker,
  which b2 rests on and `main` does not meet.
- `...:52-54`:
  "A shorter limit,
  then end as failed" for a run kept because its scan cannot be read,
  which b5 rests on and `main` does not meet.
- `...:50-51`:
  "Do not count the commit service",
  which `main` meets by counting only a process descended from the run.
- `...:60-65`:
  the queue of runs is "Folder,
  one file per entry",
  which b6 and b8 rest on and `main` has no code for.
- `...:40-44`:
  a review that does not cover its change is restarted once,
  on the other model,
  which b1 rests on and `main` does not meet.
- `doc/decision/pi-driver-secret-masking-stays-narrow-and-nothing-is-rotated.md:33-38`:
  masking stays narrow,
  the risk is accepted and the credential rotated,
  which b3's limits page serves and `main`'s own page serves (rows `C1` to `C4`).
- `doc/decision/briefs-and-notes-to-any-agent-imply-no-human-owner.md`:
  a brief states requirements as the project's own and names no owner,
  which b1's and b9's briefs and `main`'s template all keep.

## What the table says for each of the three ways forward

- The branch merged as it stands,
  once brought up to `main`:
  none of the twelve merges cleanly (step 2),
  and the conflicts fall in files `main` has rewritten since every base (the review-brief path,
  the worktree and start path,
  the watch and record path).
  It is the only way that lands b1's check and b6's queue as they are,
  which are the two largest states and two of the four whose decisions `main` does not meet.
- The states rebuilt on `main` by a fix round from this table:
  four of the ten `ROUND` states are one flag,
  one reason,
  one exclusive create and one non-recursive `mkdir` (`S13`,
  `D2`,
  `D5`,
  `B1`),
  each with a control that fails without it,
  so each is a small round of its own;
  `S3`,
  `B3` and `F8` are mechanisms,
  each a round of its own by rule `A1T`.
  This is the way that leaves the least work in a branch nobody reads.
- The branch left where it is:
  it costs nothing today and leaves eight states of loss unfixed (`B1`,
  `B2`,
  `B3`,
  `D2`,
  `D5`,
  `E1`,
  `F8` and `S13`),
  and every one of them is reachable without a person forcing anything.

The choice is not this survey's and no recommendation is made.

## The verdicts I could not reach by reading, and what would settle each

- Whether a runs folder has ever been on a file system without hard links,
  which is what makes `D2` reachable today.
  Settled by a probe on such a file system (a FAT or exFAT volume,
  or a FUSE mount that answers `EPERM` to `link`) and by `rg` over the handover for a runs folder on one;
  this round ran no such probe and found no record.
- Whether a reused process number has ever held one of this machine's runs to its wall clock (`E3`).
  Settled by reading a run's summary for `wall-clock` beside its feed's `process` records;
  no record under `doc/` shows one,
  and the reports of runs that ended `wall-clock` were not searched one by one.
- The states of the queue's own 78 tests (`S11`,
  `F1` to `F7`).
  Settled by reading each body;
  this round read the branch's module docs and the representative names,
  and the verdict for each is `SENTENCE` because the state is not `main`'s code,
  so the cost of the gap is a sentence and not a fix.
- The states behind b11's 73 tests,
  and b8's six reproduced defects.
  Settled by reading them;
  this round measured b11's and b8's commits,
  files and merge status and read neither's bodies,
  because the issue's own list covers b8 and b11's state is the machine-wide cap,
  which `doc/handover/agents-at-once-on-this-machine.md` already records as not in `main`.
- b12's contents beyond its merge measurement:
  the issue says it was not read further,
  and this round did the same.

## Anything seen on the way, one line each

- `doc/handover/agents-at-once-on-this-machine.md:1393-1399` cites a section of `doc/handover/cli-git-rust-implementation.md` that no longer exists,
  so the 2026-11-14 queue incident's own record is one line of the handover and the issue's first comment.
- `doc/decision/pi-subagent-driver-owner-answers-2026-11-15-to-2026-11-18.md` states the review-restart answer twice (lines 40-44 and 72),
  and the second statement adds that no other model was left while Sonnet was the only reviewer.

## The paths of the two outputs

- `keep/table.md`:
  the table,
  in steps 1 to 6.
- `keep/report.md`:
  this report.
- Beside them,
  the measurements a reader needs:
  `keep/logs/02-branches-against-main-7ecf474cba.txt` (each branch's commits,
  files,
  `main`'s movement and dry merge),
  `keep/logs/merge-tree-b<N>.txt` (each dry merge's whole answer),
  `keep/logs/tests-added-b<N>.txt` (the test names each branch adds),
  `keep/logs/tests-vs-main-b<N>.txt` (each of them against `main`'s package),
  `keep/collect-test-names.ts`,
  `keep/which-names-main-holds.ts`,
  `keep/check-citations.ts`,
  `keep/check-quotations.ts` and `keep/quotations.tsv` (the scripts that printed and checked the counts and quotations),
  `keep/reflow-one-clause-a-line.ts` (the shape the linter asks of a Markdown file),
  `keep/logs/lint-on-the-two-outputs-at-the-tip.txt` (the clean lint at the tip),
  `keep/logs/probe-of-the-line-break-rule.txt`,
  and `keep/logs/table-rendered.html` and `keep/logs/report-rendered.html` (the two renderings).

## What I chose that the brief did not decide

- Which branches are "the issue's own":
  I read the six tips the issue's body names in its section titles as its branches,
  and the six more its first comment names as also its own,
  and measured all twelve.
- How the states are counted:
  forty-five rows,
  and thirty-five distinct states with the ten step 3 groups that restate a step 1 state counted once;
  both counts are stated in `keep/table.md`.
- I extracted `main`'s package tree into the scratch folder with `git archive` to test which test names `main` holds,
  which writes nothing in the repository.
- I ran no throwaway repository:
  nothing the reading could not settle needed one,
  and the three open questions above would need a file system this machine does not have rather than a repository.
- No commit was made,
  and nothing was pushed:
  the task says this round changes no file of the repository and commits nothing,
  so the two outputs stay in the scratch folder for the coordinating session.

## What I did not read, and why

- The bodies of b1's 109 test names,
  b6's 78,
  b7's 105,
  b9's 96 and b10's 74:
  read through each branch's own module docs and the representative bodies named in `keep/table.md`,
  because the states they assert are stated in those docs and the question was whether `main` holds the state,
  not whether each test is right.
- `doc/planning/` beyond the branch list in `doc/planning/line-break-count-of-2026-11-28-and-what-clears-it/branch-survey.tsv`:
  no decision of that folder bears on these branches beyond the file counts it records.
- The built artifacts and the package's executable path:
  no build was run,
  so no claim here covers what a build of a branch's code does.
- The queue the coordinator runs today:
  it is not in this repository,
  and its operator's records outside `doc/` were not read.

## What was run under a scope, and what it answered

Every command that was not a plain read ran in its own `systemd-run --user --scope --slice=agent-work.slice` with `MemoryMax`,
`CPUQuota`,
`TasksMax` and `IOWeight=1`:

- the repository's linter,
  thirteen times,
  on copies of the two outputs taken into a temporary folder of the worktree (`keep/logs/lint-on-the-two-outputs.txt` and the runs after it):
  the runs before the last answered `markdown/semantic-line-breaks` findings,
  which `keep/reflow-one-clause-a-line.ts` answered by putting one clause to a line,
  and the last run,
  kept as `keep/logs/lint-on-the-two-outputs-at-the-tip.txt`,
  answers no finding and exits `0` on the tip after the last merge of `main`.
  The folder those copies were taken into was removed after the last run,
  and the worktree holds nothing of it.
- `pandoc --from=gfm --to=html5`,
  once for each output (`keep/logs/table-rendered.html` and `keep/logs/report-rendered.html`),
  both exit `0`;
  both were read after rendering.
- one probe of the linter's own line-break rule on a made-up page in that temporary folder (`keep/logs/probe-of-the-line-break-rule.txt`),
  which is how the rule's demand was read before the reflow.

Nothing was built,
no test was run,
no container and no guest was started,
and no API of a provider was called.

## Nothing of this run is left running

No process,
unit,
container,
scope or guest of this run is left running:
the scopes named above ended before this report was written,
and `systemctl --user list-units` and `ps` show nothing of this run.
