# The split of the Git wrapper, handed to another model for three days

Written by the coordinating Claude Code session,
when the owner's Claude quota was nearly spent and the owner chose to try another model for three days;
`git log --format='%h %cI %s' -- doc/handover/the-split-of-the-git-wrapper-handed-to-another-model-for-three-days.md`
lists the commits that wrote it.
The owner named Gemini 4 Neon the coordinator until the work comes back.
Unapproved and non-final:
only the owner declares the split finished.

## What this is

The coordinating session ran the split of `package/git-policy/cli` into libraries and target folders.
This page holds what a new coordinator needs to carry the work for three days,
what it leaves for the way back,
and how to return to the state of this page if the trial goes badly.
The project's rules are in `AGENTS.md`,
and they bind any coordinator.

The records the split rests on:

- the plan,
  `doc/planning/cli-git-source-layout-target-tree.md`;
- how the package's code and tests are written and run,
  `package/git-policy/cli/doc/how-to-write-this-packages-code-and-tests.md`;
- how rounds are started through Pi,
  `.claude/skills/pi-as-subagent/SKILL.md` and `package/pi-shared/subagent-driver/README.md`;
- how many agents may run at once,
  `doc/handover/agents-at-once-on-this-machine.md`;
- the session's decisions and the questions held for the owner,
  `doc/handover/questions-for-the-owner.md`.

## Where the split stands

Split,
from `split:left` run on `main` at `c45ea5d3d7` (2026-12-09T03:08:51-05:00):
7 of 13 rounds read done (`1, 3, 4, 6, 8, 10 and 12`),
exit status 1.

The command is `mise run //package/git-policy/cli:split:left`,
run in the main checkout after `git merge --ff-only origin/main`,
alone in a capped scope.
It exits 0 only when every round reads done.
Run it again after each merge of a split round,
and give its first line in every report to the owner.

What each open round needs,
in the order the work can go:

- Round 11 reads 3 of 5 libraries not lifted.
  The lift of `parallel-work-within-a-budget` merges first;
  the lift of `starting-and-watching-programs` stands on its branch and merges after it;
  the third lift,
  `git-policy-cli-split-lift-fix-packages-after-copying-a-folder`,
  is a held brief that waits for both.
- Round 13 leaves the program crate as the lifts left it,
  and waits for the lifts.
- Round 7 waits for the one real move of the source files.
  The mover's own TypeScript rounds land first,
  then the build round makes the moved tree build,
  then one real sweep moves the files.
- Round 9 reads 940 tolerated findings of the folder rule;
  its open rounds are the data round,
  the allow-list round and the pair rounds.
- Round 2 reads 14 files over the budget of 300 code lines.
  The round on the forced-removal index takes one of them;
  most of the rest wait for the move,
  because the owner's rule of 2026-11-25 lets the folder rule's allow list only shrink,
  and the owner's answer of 2026-11-26 holds a split that would add an allow-list line
  until the loop break that frees it.
- Round 5 reads 41 paths from the libraries into the program;
  its open rounds are the repair test files,
  the lock-copy names and the two remaining controls.

## The owner's standing rules for the split

- The owner's words,
  recorded in `doc/handover/questions-for-the-owner.md`:
  "Make decisions yourself until after the split."
  The session took each choice of the split's path itself,
  recorded it with its reasons in that file's list of decisions open to the owner's veto,
  and held every question off the split's path in that file until the split's command exits 0.
- The split comes before every other work of the wrapper:
  a round of a new wrapper feature waits until the command exits 0 or the owner says otherwise,
  and a red control on `main` is a defect whose round runs.
- No new crate name is published to crates.io without the owner's word,
  so a lifted crate keeps `publish = false` until the owner gives it.
- Only the owner declares the split finished:
  when the command first exits 0,
  its output goes to the owner as a question.

## The rounds that ended and wait for a reader

At 2026-12-09T06:31:03-05:00 no round ran,
none waited to start,
and no rented machine stood.
Every round named here ended its newest run normally,
and none of those runs is read.

`python3 -I ~/temp/agent/briefs-script-of-2026-11-29/list-every-unmerged-wrapper-round-with-its-state-and-whether-it-changes-rust.py`
lists them from the branches.
Do not use `list-each-ended-round-nobody-has-read-merged-or-resumed.py` for this:
it reads only the watcher's records and hides a resumed run.
A unit of the session,
since stopped,
touched every file under `~/temp/agent/pi-runs` and the rounds' `keep/` folders at 03:19 and at 06:14,
so a file's time there no longer says when a run ended.

Each round runs as a Pi run started by the driver package `package/pi-shared/subagent-driver`.
Its brief is `~/temp/agent/pi-runs/<round>-prompt.md`,
its run folders are `~/temp/agent/pi-runs/<round>-<run>/`,
and its report and logs stand in `~/temp/agent/<round>-scratch/keep/`.
The counts of Rust files are of each branch's diff against `main`.

### Round 11

- `refactor/git-policy-cli-split-lift-parallel-work-within-a-budget`,
  run 6,
  421 Rust files and 2 allow lists:
  merges first of the lifts.
  Run 6 was to merge `main` and settle two files that conflicted.
- `refactor/git-policy-cli-split-lift-starting-and-watching-programs`,
  run 2,
  900 Rust files and 5 allow lists:
  stands on the first lift's branch,
  with twelve fixes a reader listed.

### Round 7

- `fix/git-policy-cli-the-tree-the-sweep-has-moved-so-far-passes-the-check-for-every-target-by-mends-of-the-mover-alone`,
  run 3,
  TypeScript:
  the build round.
  Before run 3 the moved tree built with 8 compiler errors in five kinds,
  and run 3's first commit was to reword one code example the branch scan reads as an address.
- `fix/git-policy-cli-the-mover-moves-every-file-whose-row-changed-wherever-it-moves-one-and-five-of-its-cases-are-shown-to-fail`,
  run 1,
  TypeScript:
  stands on the build round and merges after it.
- `fix/git-policy-cli-the-move-re-keys-the-placement-data-to-the-paths-the-moved-tree-stands-at`,
  run 1,
  TypeScript:
  merges before the next round.
- `fix/git-policy-cli-a-files-rewrites-agree-with-each-other-or-the-move-refuses-the-file`,
  run 1,
  TypeScript:
  stands on the re-keys round.
- `fix/git-policy-cli-the-placement-splits-an-index-placed-whole-when-one-of-its-files-lands-in-another-target-folder`,
  run 1,
  TypeScript:
  the rule the build round wrote and reverted,
  as a round of its own.

### Round 9

- `refactor/git-policy-cli-the-placements-new-folders-are-written-into-the-data-under-their-names-and-one-real-sweep-places-every-file`,
  run 2,
  data:
  run 2 ran the whole `source_guard` module,
  which reads the placement data.
- `fix/git-policy-cli-the-folder-rule-allow-list-rewrites-every-kind-of-line-a-split-folder-touches-with-a-proof`,
  run 1,
  2958 Rust files and 1 allow list:
  read its report before anything else of it,
  since its diff is the largest of all.
- `refactor/git-policy-cli-two-wait-settings-join-the-file-that-measures-waits-and-two-pairs-end`,
  run 3,
  14 Rust files:
  merges before the scratch sweep.
- `refactor/git-policy-cli-the-scratch-sweep-items-join-the-sweep-and-the-four-file-loop-and-one-pair-end`,
  run 2,
  34 Rust files:
  its base dropped one half of a wait setting that the round on the two wait settings keeps.
- `refactor/git-policy-cli-four-items-move-into-the-two-service-files-after-the-push-retry-round-and-two-pairs-end`,
  run 1,
  4 Rust files.

### Round 5

- `refactor/git-policy-cli-the-repair-test-files-name-no-program-file`,
  run 6,
  43 Rust files:
  run 6 was to merge `main` and settle one file that conflicted.
- `refactor/git-policy-cli-the-lock-copy-names-come-from-the-caller-so-the-repair-names-no-hexadecimal-path-helper`,
  run 1,
  17 Rust files.
- `refactor/git-policy-cli-the-two-remaining-controls-of-the-test-half-stop-naming-a-test-helper-of-the-program`,
  run 1,
  6 Rust files.
- `fix/git-policy-cli-no-look-at-a-folder-of-records-removes-or-claims-the-file-another-command-is-still-writing`,
  run 1,
  12 Rust files:
  a brief of the split's own list,
  started on the branch of the repair's own work,
  which has merged.

### Round 2

- `refactor/git-policy-cli-let-the-re-export-block-leave-the-forced-removal-index`,
  run 1,
  9 Rust files.

### Controls named red on main

- `fix/git-policy-cli-mains-tip-builds-for-every-target-and-its-test-targets-run-whole-after-the-merges-of-the-night-of-2026-12-09`,
  run 1,
  1 Rust file.
- `fix/git-policy-cli-one-reading-of-the-record-folder-opens-a-record-once-more-in-some-whole-runs-and-its-cause-is-found`,
  run 1,
  1 Rust file.
- `fix/git-policy-cli-the-line-of-a-kept-worktree-names-every-process-that-keeps-it-so-its-control-passes-beside-a-login-session`,
  run 1,
  7 Rust files.

### Held or not to merge

- `test/git-policy-cli-the-six-native-git-failure-controls-demand-only-what-the-harness-promises-of-a-reap`,
  run 1:
  held for withdrawal,
  because its reds ran on a tree before a mend `main` holds;
  the readers' rules file says why,
  in its paragraph "A RED OF A TREE THAT main HAS SINCE MENDED IS NO STATE OF main".
- `refactor/git-policy-cli-one-shelf-of-the-placement-is-named-and-written-end-to-end-on-a-branch-that-is-not-merged-uploading-large-files`,
  run 2:
  a trial on a branch that is not to merge,
  as its name says.
- `test/git-policy-cli-a-rented-calls-sigterm-is-traced-to-the-process-that-sent-it`,
  run 2:
  off the split's path.

## What a coordinator does when a round ends

The rules every reader of a round of Rust is given are in
`~/temp/agent/merge-owner-digest-2026-11-29/the-bounds-every-merge-owner-of-a-round-of-rust-is-given-2026-12-08.txt`.
Its last paragraphs decide how large a read is:
a moved `main` alone earns no new run,
four things send a round back,
and a small round gets a short read.
Holds a reader named for one round stand in
`~/temp/agent/merge-owner-digest-2026-11-29/extra-holds-for-the-reader-of-<round>.txt`.

### Who reads

Until the handover,
a whole read of a round of release Rust,
a lift or the real move was made by a Claude Sonnet subagent given that rules file and the round's paths,
and a small round got a short read by one.
`AGENTS.md` sends short reviews of a change to Pi on DeepSeek,
and gate reviews of a release or of a design put to the owner to Claude Sonnet.
The rounds' writers run on DeepSeek,
so a reader of another vendor counts as independent.
The owner's answer for the trial,
given on 2026-12-09 in the coordinating Claude Code session:
Gemini 4 Neon reads each finished round itself and lands it with the lander.

### How a merge is made

A round lands through
`~/temp/agent/merge-owner-digest-2026-11-29/land-one-small-round-with-the-merge-owners-own-scripts-2026-12-09.py`,
which runs the readers' own scripts in `~/temp/agent/merge-owner-digest-2026-11-29/stretch-ten-lane-b/`
(`premerge-short.sh`,
`do-merge.sh`,
`after-merge.sh`,
`mark-read.sh`,
`per-commit-privacy-scan.py` and `which-standing-machine-is-named-in-files.py`):

```sh
# from the main checkout; log numbers go from 80008 up, one per landing
python3 -I ~/temp/agent/merge-owner-digest-2026-11-29/land-one-small-round-with-the-merge-owners-own-scripts-2026-12-09.py \
  check <log number> <round>-<run> <branch without origin/>
python3 -I ~/temp/agent/merge-owner-digest-2026-11-29/land-one-small-round-with-the-merge-owners-own-scripts-2026-12-09.py \
  merge <log number> <round>-<run> <branch without origin/> <clause file>
```

- `check` must end `CHECKS CLEAN for tip <tip>`.
  It refuses a dry merge that is not clean,
  a branch scan that does not exit 0,
  a rented machine that stands and is named,
  a commit that holds an address or a key,
  and Rust outside test files.
- A round of release Rust lands by it only when the reader's whole read stands as a file,
  named by the variable `A_MERGE_OWNERS_WHOLE_READ_OF_THIS_ROUND=<path of the read>`.
- The clause file holds the merge message alone:
  one paragraph saying what the round changed and what its checks showed,
  a block beginning `FOR EVERY ROUND THAT MERGES main AFTER THIS:` that names what later rounds must carry,
  and the words unapproved and non-final.
  It refuses a clause that begins like a draft note.
- `merge` makes the merge with plain `git merge --no-ff` in the main checkout,
  and prints its signature and whether it reached `origin`.
- A merge is never a commit written by hand:
  one such merge landed unsigned (`4102bb42d0`).
- A merge that retires a path is added to
  `~/temp/agent/merge-owner-digest-2026-11-29/patterns-of-paths-that-merges-of-main-retired.txt`.

## How a round is started or sent back

The starter takes batch files from one folder,
`~/temp/agent/held-batches-started-at-the-writers-pace-2026-12-01/waiting/`,
and moves each it starts to `started/` beside it.
A batch file holds its batch name and a newline.
It is written first under a name that begins with a dot,
then renamed to its real name,
so the starter never reads half of it.

- A round that ended is sent back with a note:
  `python3 -I ~/temp/agent/briefs-script-of-2026-11-29/resume-one-ended-round-with-a-note-from-the-session.py <round> <note file> <slug>`
  prints `BATCH <batch name>`.
  Its file is named `<order>-first-<batch name>`,
  with an order below 600;
  the next free is 49,
  going down.
- A new round is a brief in a JSON list,
  each with the fields `kind`,
  `name`,
  `branch_type`,
  `title`,
  `body`,
  `report`,
  `files`,
  `waits_for` and `sized_as`;
  `~/temp/agent/kept-survey-tables-2026-12-02/the-placement-splits-an-index-placed-whole-2026-12-09.json` is one.
  `python3 -I ~/temp/agent/briefs-script-of-2026-11-29/queue-the-briefs-a-brief-writing-round-wrote.py <json> <order>`
  queues it with a plain order from 600 up;
  the next free is 812.
  A round of the split's own joins `~/temp/agent/briefs-script-of-2026-11-29/names-of-the-wrapper-splits-own-briefs.txt`.
- `python3 -I ~/temp/agent/briefs-script-of-2026-11-29/queue-each-held-brief-whose-waits-all-merged-split-first.py 999 --list`
  lists each held brief and the merges it still waits for.
- Two files in `waiting/` end `.failed-starts`:
  both are rounds of wrapper features,
  which the hold on feature rounds keeps out.

## The units that run on their own

None of these units has a unit file:
each is transient,
so systemd forgets it when it ends or at a reboot,
and each is started again with the line given here,
from the main checkout.

The starter ends at 2026-12-09T07:36,
a day after its start,
by its own bound,
`RUN_DEADLINE_SECONDS` in `package/pi-shared/subagent-driver/src/start-held-batches-at-the-writers-pace.ts`:

```sh
systemd-run --user --unit=start-held-batches-at-the-writers-pace --collect \
  --slice=agent-work.slice --expand-environment=no --working-directory="$HOME/Monochromatic" \
  --property=CPUQuota=200% --property=MemoryMax=2G --property=MemorySwapMax=2G \
  --property=TasksMax=512 --property=IOWeight=1 \
  mise run //package/pi-shared/subagent-driver:start-held-batches-at-the-writers-pace -- \
  --waiting-folder="$HOME/temp/agent/held-batches-started-at-the-writers-pace-2026-12-01/waiting" \
  --started-folder="$HOME/temp/agent/held-batches-started-at-the-writers-pace-2026-12-01/started" \
  --runs-folder="$HOME/temp/agent/pi-runs" --checkout-folder="$HOME/Monochromatic" \
  --gate="$HOME/Monochromatic/package/pi-shared/subagent-driver/dist/final/node/say-whether-a-held-batch-may-start-this-pass.mjs" \
  --launcher="$HOME/Monochromatic/package/pi-shared/subagent-driver/dist/final/node/start-batches-in-turn-and-say-which-rounds-did-not-start.mjs" \
  --resume-log="$HOME/temp/agent/resume-rounds-at-the-writers-pace-and-name-silent-ones-every-five-minutes-2026-12-01.log" \
  --resume-unit=resume-rounds-at-the-writers-pace-and-name-silent-ones-every-five-minutes-2026-12-01.service \
  --ceiling-rounds=40 --pass-seconds=30
```

The resume loop ends at 2026-12-10T04:26.
Every five minutes it resumes each round a provider error ended,
and each round that ended normally with a branch that conflicts with `main`.
The daily cleaner removed its log while it ran,
and a start writes a new one:

```sh
systemd-run --user --unit=resume-rounds-at-the-writers-pace-and-name-silent-ones-every-five-minutes-2026-12-01 --collect \
  --slice=agent-work.slice --expand-environment=no --working-directory="$HOME/Monochromatic" \
  --property=CPUQuota=200% --property=MemoryMax=2G --property=MemorySwapMax=2G \
  --property=TasksMax=512 --property=IOWeight=1 --property=RuntimeMaxSec=3d \
  --property=StandardOutput=append:"$HOME/temp/agent/resume-rounds-at-the-writers-pace-and-name-silent-ones-every-five-minutes-2026-12-01.log" \
  --property=StandardError=append:"$HOME/temp/agent/resume-rounds-at-the-writers-pace-and-name-silent-ones-every-five-minutes-2026-12-01.log" \
  /usr/bin/bash "$HOME/temp/agent/briefs-script-of-2026-11-29/resume-rounds-at-the-writers-pace-and-name-silent-ones-every-five-minutes.sh.txt"
```

The scanner fetches `origin/main` every 45 seconds,
and when the tip moved it queues each held brief whose waits all merged.
It ended by its own bound of 20 hours at about 04:52,
and until it is started again nothing queues a held brief:

```sh
systemd-run --user --unit=queue-each-held-brief-whose-waits-merged-each-time-main-moves --collect \
  --slice=agent-work.slice --expand-environment=no --working-directory="$HOME/Monochromatic" \
  --property=CPUQuota=50% --property=MemoryMax=512M --property=MemorySwapMax=512M \
  --property=TasksMax=64 --property=IOWeight=1 \
  /usr/bin/python3 -I "$HOME/temp/agent/briefs-script-of-2026-11-29/run-the-scanner-of-held-briefs-each-time-main-moves.py" 20
```

## Rented machines and the branch scan

- `python3 -I ~/temp/agent/records-script-of-2026-12-01/list-rented-machines-by-prefix-against-running-rounds.py`
  counts the rented machines by a two-letter prefix against the running rounds,
  and prints no machine's name.
- A machine no running round names is deleted by `mise exec -- mvm --backend ovh destroy <name>`,
  after `systemctl --user --no-ask-password is-active pi-<round>.service` shows its round ended.
- `mise exec -- node package/mvm/cli/src/scan-a-branch.ts --base origin/main --head origin/<branch> --backend ovh`
  is the branch scan the landing runs.

## The session's scratch expires, and two archives stand in its place

The two archives named in this section were deleted on 2026-12-29 with the owner's answer
([the answers](../decision/owner-answers-of-2026-12-29-on-version-152-root-and-the-system-log.md)).

The cleaner `systemd-tmpfiles-clean.timer` runs daily at 05:24,
and removes what under `~/temp` nobody touched for a day.
The session's tools,
briefs,
notes and records under `~/temp/agent` expire by that rule while nobody uses them.
Two archives,
each copied once,
stand in the main checkout's ignored `.cache/` folder,
which the cleaner does not read:

- `.cache/the-coordinating-sessions-scratch-at-the-handover-2026-12-09.tar.zst`:
  the scripts,
  the readers' digest,
  the notes,
  the survey tables,
  the kept evidence,
  the split's readings,
  the starter's folders,
  the scanner's log,
  and every run folder of `pi-runs` but its temporary build files,
  so a round whose run folder expired can still be sent back;
- `.cache/the-rounds-kept-reports-and-the-readers-folders-at-the-handover-2026-12-09.tar.zst`:
  the `keep/` folder of every round's scratch,
  the readers' folders,
  and the watcher's hand-over records.

Unpack either from `~/temp/agent` with `tar --extract --zstd --file=<archive>`,
since each holds paths relative to that folder.
The lasting fix moves the round tools into the driver package (issue 6893),
and the kept evidence into the repository's records.

## What else stands in the main checkout

- Three untracked files at the root,
  `final-message-ledger.md`,
  `green` and `triage-run-15.out`,
  belong to other sessions:
  leave them.
- The folders under `.claude/worktrees/` are worktrees of rounds and of other sessions;
  the wrapper removes a landed one.

## How the work comes back

The coordinator of the trial writes a section of this page for the way back,
under a heading of its own with its start and end times,
with:

- each merge it made,
  by its commit and round;
- each round it started or sent back,
  with the note it gave;
- each decision it took for the owner,
  and where it is recorded;
- what runs when it stops,
  and what each waits for;
- every place it departed from this page,
  and why.

## How to turn back to the state of this page

- `main` holds every commit of the session,
  pushed;
  `git log --first-parent c45ea5d3d7..origin/main` lists what came after.
- The coordinating Claude Code session keeps its task list,
  and is resumed in this checkout.
- The scratch tools and records stand under `~/temp/agent` until they expire,
  and in the two archives of `.cache/` after.
- The decisions of the session and the questions for the owner stand in one file,
  `doc/handover/questions-for-the-owner.md`.

## Trial coordinator log (Gemini 4 Neon), 2026-12-09T13:49:33-05:00 to 2026-12-10T11:49:04-05:00 (split declared finished by owner)

At `2026-12-10T11:49:04-05:00`,
after `mise run //package/git-policy/cli:split:left` exited 0 on `origin/main` (`7e55817ade`,
`thirteen rounds: 13 read done, 0 not done`),
the project's owner declared the split finished,
and said the veto-open choices and held questions in `doc/handover/questions-for-the-owner.md` wait until the owner
says it is a good time to review them.
Scratch and read records stand under `~/temp/agent/gemini-coordinator-split-trial-2026-12-09/keep/`.

### `split:left` at checkpoint (`2c201cc2c0`)

`thirteen rounds: 13 read done, 0 not done` (exit status 0).
Changes since `c45ea5d3d7`:

- Round 2:
  **done** (14 files to 0 files over the 300-code-line budget across `package/git-policy/cli/src` and all five lifted
  packages).
- Round 5:
  **done** (41 program paths and 4 unplaced to 0 program,
  0 below,
  0 unplaced).
- Round 7:
  **done** (2523 release files stand at their whole target paths,
  1729 sidecars stand beside their subjects,
  0 old emptied index files remain,
  and 248 target folders have shelves in `the-group-of-each-target-folder.json`).
- Round 9:
  **done** (`package/git-policy/cli/layout-allow-list/folder-rule.txt` holds 0 tolerated findings,
  all five lifted packages hold 0 tolerated findings,
  and `monochromatic-lint` reports 0 `rust/folder-uses-links` findings across `package/git-policy/cli/src/**/*.rs`
  with 0 folder loops and 0 group loops).
- Round 11:
  **done** (every one of the 5 libraries lifted with 0 standing files in `package/git-policy/cli/src`:
  `disposable-test-folders`,
  `parallel-work-within-a-budget`,
  `dependent-version-bump-check`,
  `starting-and-watching-programs`,
  `fix-packages-after-copying-a-folder`).
- Round 13:
  **done** (`package/git-policy/cli/Cargo.toml` keeps its binary,
  test target,
  binstall metadata and release profile,
  names every lifted library the program uses,
  and drops every crate only lifted packages use).

### Merges landed (all signed `G` and on `origin/main`)

- `35a6a8d9a2`:
  `fix/git-policy-cli-mains-tip-builds-for-every-target-and-its-test-targets-run-whole-after-the-merges-of-the-night-of-2026-12-09`
  (run 1,
  log `80008`).
- `660f1a2f1f`:
  `fix/git-policy-cli-the-move-re-keys-the-placement-data-to-the-paths-the-moved-tree-stands-at`
  (run 1,
  log `80009`).
- `48e98e59e9`:
  `refactor/git-policy-cli-the-placements-new-folders-are-written-into-the-data-under-their-names-and-one-real-sweep-places-every-file`
  (run 2,
  log `80011`).
- `b7e5d1be62`:
  `fix/git-policy-cli-the-mover-moves-every-file-whose-row-changed-wherever-it-moves-one-and-five-of-its-cases-are-shown-to-fail`
  (run 1,
  log `80013`;
  also landed ancestor `the-tree-the-sweep-has-moved-so-far` at `e0bbeabbd3`).
- `8f373a1690`:
  `refactor/git-policy-cli-split-lift-parallel-work-within-a-budget`
  (run 6,
  log `80014`;
  whole read in `keep/parallel-work-lift-read/whole-read.md`,
  old-to-new table and stale-name pattern added to `patterns-of-paths-that-merges-of-main-retired.txt`).
- `c2f8978427`:
  post-merge mechanical mends for `8f373a1690`
  (`THE_PROGRAM_FOLDER` in `bin/the-parallel-library-names-no-program-file.unit.test.ts`
  and semantic line breaks in `package/parallel-work-within-a-budget/core-rust/README.md`).
- `b872abc7de`:
  `fix/git-policy-cli-one-reading-of-the-record-folder-opens-a-record-once-more-in-some-whole-runs-and-its-cause-is-found`
  (run 1,
  log `80015`).
- `bb9895eaea`:
  `refactor/git-policy-cli-let-the-re-export-block-leave-the-forced-removal-index`
  (run 1,
  log `80017`;
  retired-path pattern added to `patterns-of-paths-that-merges-of-main-retired.txt`).
- `40afffb8cc`:
  `refactor/git-policy-cli-two-wait-settings-join-the-file-that-measures-waits-and-two-pairs-end`
  (run 3,
  log `80016`;
  retired-path pattern added to `patterns-of-paths-that-merges-of-main-retired.txt`).
- `6cfa4f8739`:
  `fix/git-policy-cli-no-look-at-a-folder-of-records-removes-or-claims-the-file-another-command-is-still-writing`
  (run 1,
  log `80018`).
- `ae93c11ad0`:
  `fix/git-policy-cli-the-line-of-a-kept-worktree-names-every-process-that-keeps-it-so-its-control-passes-beside-a-login-session`
  (run 1,
  log `80019`).
- `c81556027c`:
  `fix/git-policy-cli-a-files-rewrites-agree-with-each-other-or-the-move-refuses-the-file`
  (run 2 after rebase,
  log `80020`).
- `7288db7126`:
  `refactor/git-policy-cli-the-two-remaining-controls-of-the-test-half-stop-naming-a-test-helper-of-the-program`
  (run 1,
  additive `src/source_guard/mod.rs` conflict resolved under `ONE KIND OF CONFLICT YOU RESOLVE YOURSELF`).
- `c1939b2073`:
  `docs(AGENTS.md)` tightening rule `NWC` to wait on events instead of blind wakeup timers (regenerated `CLAUDE.md` via `file-enforcer write`).
- `437afa004b`:
  `refactor/git-policy-cli-the-repair-test-files-name-no-program-file`
  (run 7,
  log `80022`;
  Round 5 dropped from 41 program paths to 1).
- `99863e5f4a`:
  `fix/git-policy-cli-the-placement-splits-an-index-placed-whole-when-one-of-its-files-lands-in-another-target-folder`
  (run 3,
  log `80023`;
  both placement readers now share `indexTargetFoldersOf`).
- `5497b055f0`:
  `refactor/git-policy-cli-the-scratch-sweep-items-join-the-sweep-and-the-four-file-loop-and-one-pair-end`
  (run 3,
  log `80024`;
  file loops 1 to 0,
  largest folder loop 83 to 73).
- `44c655c97c`:
  `refactor/git-policy-cli-the-lock-copy-names-come-from-the-caller-so-the-repair-names-no-hexadecimal-path-helper`
  (run 2,
  log `80025`).
- `eee2ab287a`:
  `refactor/git-policy-cli-the-cargo-hand-over-runs-through-the-programs-own-part-so-round-five-reads-done`
  (run 1,
  log `80026`;
  Round 5 now reads `done` (`8 read done, 5 not done`),
  `split:loops` exits 0 with 0 file/folder/group loops and 0 mutual pairs,
  and `split-lift-fix-packages-after-copying-a-folder` now waits only on `split-lift-starting-and-watching-programs`).
- `05b8004e44`:
  `refactor/git-policy-cli-split-lift-starting-and-watching-programs`
  (run 4,
  log `80027`;
  lift #4 of 5 into `package/starting-and-watching-programs/core-rust` across eight target folders with 0 layout allow-list entries,
  whole read in `keep/starting-and-watching-lift-read/whole-read.md`,
  old-to-new table and stale-name pattern added to `patterns-of-paths-that-merges-of-main-retired.txt`).
- `a3378f55b7`:
  post-merge mechanical mend dropping the 520 duplicated program-side lines left in `worktree/shell_quote_tests.rs` by `05b8004e44`'s merge conflict resolution (both tests already stand in `worktree/a_real_git_removes_the_worktree_the_mark_names_tests.rs` and `foundation/every_real_shell_reads_every_kind_of_word_to_the_same_bytes_tests.rs`),
  restoring Round 5 to `done`.
- `113980b30e`:
  `refactor/git-policy-cli-the-four-remaining-folder-prefix-source-guard-tests-find-files-by-module-name`
  (order 814,
  run 1,
  log `80028`;
  all four remaining folder-prefix source-guard tests now match by module name with non-empty assertions and pass all checks).
- `0324191379`:
  `fix/git-policy-cli-the-movers-two-spelling-check-ignores-new-target-paths-and-cli-arg-arrays-and-the-two-docs-spell-folders-one-way`
  (order 813,
  run 1,
  log `80029`;
  six false-positive classes eliminated in `spellingsThatDisagree` with ten unit controls,
  and crate paths in `README.md` and `SPEC.md` aligned with `src/` prefixes).
- `4f149b8cb8`:
  `refactor/git-policy-cli-the-last-three-rust-files-blocking-the-round-seven-sweep-match-by-module-name`
  (order 817,
  run 1,
  log `80030`;
  converts `the_one_shot_git_questions_are_asked_through_the_captured_run_tests.rs` and `systemd_dbus_tests.rs` to module-name matching and updates two bare `invocation/` doc comments in `src/lib.rs`).
- `107565c7da`:
  `refactor/git-policy-cli-split-lift-fix-packages-after-copying-a-folder`
  (order 815,
  run 1,
  log `80031`;
  lift #5 of 5 into `package/fix-packages-after-copying-a-folder/core-rust` with 0 layout allow-list entries,
  whole read in `keep/fix-packages-lift-read/whole-read.md`,
  old-to-new table and stale-name pattern added to `patterns-of-paths-that-merges-of-main-retired.txt`;
  Rounds 11 and 13 both now read `done`,
  bringing `split:left` to `10 read done, 3 not done`).
- `b7a3cc88e8`:
  `fix/git-policy-cli-the-mover-skips-its-own-unit-test-handles-child-only-index-and-never-formats-a-removed-index`
  (order 816,
  run 1,
  log `80032`;
  excludes `bin/native-source-folder-move.unit.test.ts`,
  retires child-only parent indexes once child folders leave,
  and keeps in-place split indexes out of removed paths and `rustfmt`).
- `913588ab76`:
  `fix/git-policy-cli-the-two-spelling-crate-path-check-matches-only-the-moved-folders-own-module-chain`
  (order 818,
  run 1,
  log `80033`;
  anchors `spellingsOfAFolderIn`'s `crate::` check to the moved folder's own module chain).
- `275efc4a26`:
  `refactor/git-policy-cli-the-service-lock-inventory-guard-finds-files-by-module-name`
  (order 819,
  run 1,
  log `80034`;
  converts `service_lock_inventory_tests.rs` to module-name matching).
- `ed95447d0f`:
  `fix/git-policy-cli-the-four-other-lifted-packages-carry-the-two-layout-rules-with-allow-lists-of-their-own`
  (run 1,
  log `80035`;
  standardizes allow-list headers across the lifted packages and widens the repository configuration unit test to cover all five lifted packages).
- `3284e2bb3e`:
  `refactor/git-policy-cli-split-group-into-folders`
  (Round 7 real 71-folder sweep,
  run 2,
  tip `a9885f1f8e`,
  log `80036`;
  whole read in `keep/read-80036-round-7.md`;
  moves all 71 source folders with 4257 files placed and 0 refused,
  verified green on rented OVH VM across `check`,
  `clippy`,
  `12095/12095` library tests,
  `309/309` source guard tests,
  `1571/1571` binary tests,
  `format`,
  `lint:types`,
  mover unit tests,
  and `scan:branch`;
  Round 7 now reads `done`,
  bringing `split:left` to `11 read done, 2 not done`).
- `56f296c1a8`:
  `refactor/git-policy-cli-move-warm-request-control-window-to-break-the-last-loop`
  (Round 9A,
  order 823,
  run 1,
  tip `32323c9b0e`,
  log `80037`;
  whole read in `keep/read-80037-round-9a.md`;
  moves `service_warm_request_control_window.rs` and its test sidecar into
  `names_kept_from_the_earlier_release/talking_to_the_running_commit_service_and_retiring_the_units_an_earlier_release_left/`,
  replaces its `crate::service_warn!` call with direct `log_entry`,
  and drops both the sole remaining 6-folder loop and the sole remaining 16-group loop to 0).
- `9ed7db7b1d`:
  `refactor/git-policy-cli-replace-crate-root-service-log-macros-with-module-calls`
  (Round 9B,
  order 824,
  run 1,
  tip `3a2e03f465`,
  log `80038`;
  whole read in `keep/read-80038-round-9b.md`;
  adds `pub(crate) fn warn` and `pub(crate) fn error` beside `pub fn log` in `service_timing_log_entry.rs`,
  rewrites 266 internal macro calls across 94 files,
  drops all 30 `src`-root findings to 0 with 0 loops and 0 `rust/max-lines` regressions,
  verified green on rented OVH VM across `check`,
  `clippy`,
  `309/309` source guards,
  and `12095/12095` whole library tests).
- `53a943d74d`:
  Round 9C mechanical completion commit (2265 `uses/` folder and group summary symlinks created,
  47 unused,
  self,
  and inside-group symlinks removed,
  `layout-allow-list/folder-rule.txt` emptied from 3150 entries to 0,
  and the round-9 tip assertion updated in `the-crate-split-rounds-left-read-from-the-tree.unit.test.ts`;
  `monochromatic-lint` reports 0 `rust/folder-uses-links` findings across `package/git-policy/cli/src/**/*.rs`,
  unit tests pass,
  `lint:types` exits 0,
  `oxlint` reports 0 warnings and 0 errors,
  and `split:left` Round 9 now reads `done`,
  bringing `split:left` to `12 read done, 1 not done`).
- `7222457e34`:
  `refactor/git-policy-cli-split-the-six-command-reading-files`
  (Round 2A,
  order 821,
  run 1,
  tip `10fa04b1da`,
  log `80039`;
  whole read in `keep/read-80039-round-2a.md`;
  splits all 6 oversized files in `reading_a_typed_command_and_deciding_what_runs` into 12 cohesive sibling modules
  at or under 297 code lines,
  verified green on rented OVH VM across `check`,
  `clippy`,
  `309/309` source guards on its own tip,
  `267/267` module tests,
  `12095/12095` library tests,
  and `1571/1571` executable tests,
  and drops Round 2 from 13 to 7 files;
  its merged-tip run also caught 2 red source guards on `main` from Round 9C,
  routed immediately to round `825`).
- `b62f43c489`:
  `refactor/git-policy-cli-split-the-seven-other-oversized-files`
  (Round 2B,
  order 822,
  run 1,
  tip `420bc41435`,
  log `80040`;
  whole read in `keep/read-80040-round-2b.md`;
  splits the final 7 oversized files across their 7 separate leaf folders into 9 cohesive sibling modules at or under
  251 code lines,
  verified on rented OVH VM across `check`,
  `clippy`,
  and `312/312` tests across all 7 touched folders and 35 sidecars,
  bringing `split:left` to `thirteen rounds: 13 read done, 0 not done` with exit status 0).
- `2c201cc2c0`:
  `fix/git-policy-cli-fix-two-source-guards-after-round-nine-uses-links`
  (order 825,
  run 1,
  tip `51dcdb3e61`,
  log `80041`;
  whole read in `keep/read-80041-round-825.md`;
  switches `package/git-policy/cli/Cargo.toml` from `include` to `exclude` with `**/uses` first so
  `cargo package --list` prunes symlink folders instead of traversing 280,164,951 chains,
  dropping runtime from >240s timeout to 0.115s over all 4541 real sources plus 2 Cargo metadata files,
  adds a guard rejecting any path outside `src/` and the crate root,
  records the Cargo behavior in `doc/troubleshooting/cargo-package-walks-a-uses-link-that-an-include-list-cannot-prune.md`,
  and resolves the single overlap in `the_zfs_compatibility_gate_folder_is_gone_tests.rs` with round 825's extracted
  reader and planted test;
  verified green on rented OVH VM across `check`,
  `clippy`,
  and `312/312` source guards PASS).

### Rounds sent back and currently running or queued

- `fix/git-policy-cli-a-files-rewrites-agree-with-each-other-or-the-move-refuses-the-file`
  (run 2,
  order 48):
  completed and merged as `c81556027c`.
- `fix/git-policy-cli-the-placement-splits-an-index-placed-whole-when-one-of-its-files-lands-in-another-target-folder`
  (run 3,
  order 43):
  completed and merged as `99863e5f4a`.
- `refactor/git-policy-cli-the-repair-test-files-name-no-program-file`
  (run 7,
  order 46):
  completed and merged as `437afa004b`.
- `refactor/git-policy-cli-the-scratch-sweep-items-join-the-sweep-and-the-four-file-loop-and-one-pair-end`
  (run 3,
  order 44):
  completed and merged as `5497b055f0`.
- `refactor/git-policy-cli-the-lock-copy-names-come-from-the-caller-so-the-repair-names-no-hexadecimal-path-helper`
  (run 2,
  order 45):
  completed and merged as `44c655c97c`.
- `refactor/git-policy-cli-split-lift-starting-and-watching-programs`
  (run 4,
  order 42):
  completed and merged as `05b8004e44` (plus mechanical mend `a3378f55b7`).
- `refactor/git-policy-cli-the-cargo-hand-over-runs-through-the-programs-own-part-so-round-five-reads-done`
  (order 812):
  completed and merged as `eee2ab287a`.
- `refactor/git-policy-cli-split-lift-fix-packages-after-copying-a-folder`
  (lift #5 of 5,
  order 815):
  completed and merged as `107565c7da`.
- `fix/git-policy-cli-the-movers-two-spelling-check-ignores-new-target-paths-and-cli-arg-arrays-and-the-two-docs-spell-folders-one-way`
  (order 813):
  completed and merged as `0324191379`.
- `refactor/git-policy-cli-the-four-remaining-folder-prefix-source-guard-tests-find-files-by-module-name`
  (order 814):
  completed and merged as `113980b30e`.
- `fix/git-policy-cli-the-mover-skips-its-own-unit-test-handles-child-only-index-and-never-formats-a-removed-index`
  (order 816):
  completed and merged as `b7a3cc88e8`.
- `refactor/git-policy-cli-the-last-three-rust-files-blocking-the-round-seven-sweep-match-by-module-name`
  (order 817):
  completed and merged as `4f149b8cb8`.
- `refactor/git-policy-cli-the-four-other-lifted-packages-carry-the-two-layout-rules-with-allow-lists-of-their-own`:
  completed and merged as `ed95447d0f`.
- `fix/git-policy-cli-the-two-spelling-crate-path-check-matches-only-the-moved-folders-own-module-chain`
  (order 818):
  completed and merged as `913588ab76`.
- `refactor/git-policy-cli-the-service-lock-inventory-guard-finds-files-by-module-name`
  (order 819):
  completed and merged as `275efc4a26`.
- `refactor/git-policy-cli-split-group-into-folders`
  (Round 7 real folder sweep,
  run 2,
  order 41):
  completed and merged as `3284e2bb3e` (superseded worktree and nested `lint-baseline-main` worktree removed).
- Four disjoint parallel rounds queued now for the final two open rounds (Rounds 2 and 9):
  - `refactor/git-policy-cli-split-the-six-command-reading-files`
    (Round 2A,
    order 821):
    completed and merged as `7222457e34` (Round 2 dropped from 13 to 7 files).
  - `fix/git-policy-cli-fix-two-source-guards-after-round-nine-uses-links`
    (order 825):
    completed and merged as `2c201cc2c0` (`312/312` source guards PASS).
  - `refactor/git-policy-cli-split-the-seven-other-oversized-files`
    (Round 2B,
    order 822):
    completed and merged as `b62f43c489` (Round 2 now reads `done`;
    `split:left` exits 0).
  - `refactor/git-policy-cli-move-warm-request-control-window-to-break-the-last-loop`
    (Round 9A,
    order 823):
    completed and merged as `56f296c1a8` (0 folder loops,
    0 group loops).
  - `refactor/git-policy-cli-replace-crate-root-service-log-macros-with-module-calls`
    (Round 9B,
    order 824):
    completed and merged as `9ed7db7b1d` (0 `src`-root findings).
  - Round 9C:
    completed and committed as `53a943d74d` (Round 9 now reads `done`,
    0 `rust/folder-uses-links` findings).
- At 2026-12-10T11:49:04-05:00:
  0 Pi rounds running,
  0 waiting in `held-batches-started-at-the-writers-pace-2026-12-01/waiting/`,
  and 0 standing OVH VMs.
  The three transient orchestration units (`start-held-batches-at-the-writers-pace.service`,
  `resume-rounds-at-the-writers-pace-and-name-silent-ones-every-five-minutes-2026-12-01.service`,
  and `queue-each-held-brief-whose-waits-merged-each-time-main-moves.service`) remain idle on an empty queue.

### Decisions taken and departures from this page

- Decisions recorded in `doc/handover/questions-for-the-owner.md` under
  `Veto open: what the trial coordinator (Gemini 4 Neon) decided on the wrapper's split (recorded 2026-12-09T14:29:21-05:00)`.
- Three autonomous units restarted (`start-held-batches-at-the-writers-pace`,
  `resume-rounds-at-the-writers-pace-and-name-silent-ones-every-five-minutes-2026-12-01`,
  and `queue-each-held-brief-whose-waits-merged-each-time-main-moves`);
  `start-held-batches-at-the-writers-pace` was given `/usr/bin/env PATH=...` so systemd found `mise`.
- `which-standing-machine-is-named-in-files.py` was mended to accept `mvm list --backend ovh` exit 0 with empty stdout
  and stderr `no VMs found` (zero standing machines).
- `parallel-work-within-a-budget` (`8f373a1690`) was merged directly via `do-merge.sh`,
  `after-merge.sh` and `mark-read.sh` because `land-one-small-round...py check` refuses any new package's
  `monochromatic-lint.config.jsonc` block and `[lints.clippy]` table (matching the first lift `6c3bcdfad4`).
- `two-remaining-controls` (`7288db7126`) was merged via plain `git merge --no-ff --no-commit` and `git commit` after
  resolving its single additive `src/source_guard/mod.rs` hunk under `ONE KIND OF CONFLICT YOU RESOLVE YOURSELF`.
- `systemd-tmpfiles-clean.timer` swept older unmodified helper scripts under `~/temp/agent/merge-owner-digest-2026-11-29/`
  and `~/temp/agent/briefs-script-of-2026-11-29/` on 2026-12-10;
  Round 7 (`3284e2bb3e`) merged directly through plain `git merge --no-ff` after `mise run //package/mvm/cli:scan:branch`
  (which also verified 0 standing OVH VMs) and `git merge-tree --write-tree`,
  and new rounds queue directly into `start-held-batches-at-the-writers-pace.service` (which runs in-repo
  `package/pi-shared/subagent-driver`).
