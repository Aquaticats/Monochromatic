# Briefs for split round 12: the wrapper's test waits, folder by folder

## What the coordinating session did with this report

Unapproved and non-final.
A read-only round wrote this report on the night of 2026-12-07;
the coordinating session copied it here at the clock reading 2026-12-07T23:35:33-05:00,
without its section on the state of the machine,
with home paths shortened.

- Its fifteen briefs are written and wait for the rounds they name:
  the first,
  which makes the ledger one file for each source folder,
  waits for the move of every folder;
  the others wait for that brief,
  for the move,
  and for the two lifts that carry the helpers a bounded wait is moved onto.
  The session kept those waits:
  the report names the failure each prevents.
- Where this report names a file of its own folder,
  the round's tables stand beside this page in one text file,
  under this page's name with a suffix;
  its scripts and its briefs were left to expire with the round's scratch folder.

Unapproved and non-final.
The owner declares completion.

Written by the read-only survey round
`survey-briefs-for-rewrite-the-wrapper-s-test-waits-folder-by-folder-split-round-12-of-2026-12-07-night`,
from `main` as its worktree held it (`69300d43d2`,
`origin/main` the same,
read 2026-12-07T22:54-05:00 onward).
No file of the repository was changed and nothing was committed.
Nothing was built,
no `mise` task ran,
no test ran,
no `cargo` ran,
no guest or container was started,
and no machine was rented.

The tables a reader needs are in this folder:
`ledger-by-folder-and-file.txt`,
`scope-of-this-item.txt`,
`rounds-of-this-item.txt`,
`binary-guest-and-local.txt`,
and the scripts that made them (`table.py`,
`place.py`,
`scope.py`,
`rounds2.py`,
`shapes.py`,
`dups.py`,
`dups2.py`,
`guest.py`,
`mergeprobe2.py`,
`probe-ledger-merge.sh`,
`assemble.py`,
`validate.py`,
`check-quotes.py`,
`files-check.py`).

## What round 12 is, and what it has to wait for

The item is debt ledger item 7 (`package/git-policy/cli/doc/debt-ledger-2026-11-25.md:1206` onward),
and the tree's own reading of it is one line of the split command
(`doc/planning/cli-git-source-layout-the-splits-rounds-read-from-the-tree.md:51`):

> round 12 split-test-waits-<folder>:
> not done (read 4758 files;
> 771 waits are given no bound in
> package/git-policy/cli/src/native/source_guard/test_waits_not_yet_bounded.txt)

A note of 2026-12-08 records that the ledger is a folder of files now,
`source_guard/test_waits_not_yet_bounded/`,
one `.txt` file for each source folder,
so the file the line above names stood where the folder stands,
and every mention of that file on this page names where it stood.
The 771 entries and the 38 counts hold.
See `doc/the-ledger-of-unbounded-test-waits-is-one-file-for-each-source-folder-2026-12-08.md`.

**771 entries,
708 sites.**
The ledger holds 771 entries in 784 lines (13 lines of header) and 708 distinct file-function-call sites;
48 sites carry between two and five identical lines because their function waits more than once,
and the guard asks one entry for each wait (`dups.py`:
`entries 771 distinct sites 708 duplicated sites 48`).
Within this item's 706 entries:
646 sites and 60 such extra lines (`dups2.py`).

**The plan's serial order names a recorded state,
and I keep it.**
`AGENTS.md` rule `HLD` asks a hold to name the failure it prevents,
so I looked for one,
and the plan's own reason turns out to be the code's:

- Three of the four helpers a paid site is moved onto leave the program crate.
  The placement data puts
  `captured_child_run_to_its_end.rs` (`output_of_within_bound`) and `child_waited_for_within_a_ceiling.rs`
  (`wait_within`) in `starting-and-watching-programs`,
  folder `starting_programs_catching_signals_and_keeping_their_output`,
  one of round 11's lifts
  (`doc/planning/cli-git-source-layout-groups.json`,
  the `placements` rows for those two modules;
  `native/process` has no single target,
  so no rule of one folder places them in `cli`).
  The decided rows put `child_test_process.rs`
  (`passed`) and `test_support_wait_bounds.rs` (`finished_within`,
  `finished_within_at`) in `disposable-test-folders`
  (`package/git-policy/cli/layout-placement/decided/native__testing.json`),
  round 10's library.
- Only `real_git_within` and `FIXTURE_GIT_BOUND` stay with the program,
  and their rows say so.

So a program test that takes one of the first three names imports it from a lifted crate,
and no such crate stands
before round 10 and round 11 merge.
That is exactly what the plan's line protects (`:8818` to `:8822`,
"after step 9 so the helpers are final"),
and a round that started now would write an import the lifts then rewrite,
or a bound the lift undoes.
My first reading of this report had it wrong:
it assumed the helpers stayed in the program.
The measurement above is what corrected it,
and the briefs now carry the wait.

- The move (round 7) is a second,
  weaker wait and I keep it too:
  a test-side change runs after the move because every sidecar is renamed with its subject (`:8511` to `:8512`),
  and the mover rewrites paths inside a file
  (`bin/native-source-folder-move.ts:864`),
  so a wait paid first keeps its bound but has its file renamed under it and its
  `#[path]` line rewritten by another branch.
- The collision the plan records is real and is an issue search away:
  `doc/planning/cli-git-source-layout-target-tree.md` `:7507` to `:7509`,
  "each crate-wide rewrite collides with every open branch,
  as three folder moves did on 2026-12-07".
  `gh issue list --state all --search 'split rounds collide branches'` answers nothing today,
  so no issue holds it,
  but the plan's sentence is a record of a real run's cost.

**65 sites are not this item's work at all.**
They stand in files the placement data puts in a library,
so their bound must be one their own crate can reach:
ten in `disposable-test-folders` (round 10,
`doc/planning/cli-git-source-layout-target-tree.md:7026`,
"Extract `disposable-test-folders` (every lifted library uses it
as a dev-dependency)") and 55 in the lifts of round 11.
They are paid after their lift,
by a round briefed then,
and they are the first table of `scope-of-this-item.txt`.
**706 entries remain,
in 255 files**,
all in files that stay in the program.

**The running rounds share no file with the briefs.**
One walk over the unmerged refs
(`git log --remotes --not origin/main --format='%h %D %s' -- <paths>`) named the rounds;
`git diff --name-only origin/main...origin/<branch>` over the eight branches whose rounds are running gave 0 files in
common with the 255.
The cut's own brief deletes `binary/binary_service_provision_tests.rs`,
`binary/binary_service_upgrade_tests.rs`,
`binary/binary_service_upgrade_one_executable_tests.rs`,
`landing/service_messages_of_a_manager_that_did_not_answer.rs` and
`landing/service_messages_of_a_start_that_was_asked_and_did_not_come.rs`;
`rg` finds none of those names,
and no `service_provision*` or `systemd_dbus*` name,
in the ledger.

## The 771 by kind, and where each bound comes from

The guard's four shapes (`WAIT_CALLS`,
`source_guard/every_test_wait_is_bounded_scan_tests.rs`) over the 771 entries,
by `awk -F' *\| *' '{print $3}' test_waits_not_yet_bounded.txt | sort | uniq -c`:

- `.output(`:
  336 entries;
- `.wait(`:
  323 entries;
- `.status(`:
  56 entries;
- `.wait_with_output(`:
  56 entries.

**Which are one mechanical shape,
and which need a judgement.**
None of the four is one rule,
and I say that against the hope in the session's lead that one tool could take the item:

- a `.output()` site is mechanical only where the `Command` it waits on is built in the same function and bound to a name
  (`binary/binary_service_earlier_release_units_tests.rs:195` to `:203`).
  Where the command is one chained expression
  (`landing/service_land_tests.rs:3811` to `:3816`,
  `.output()` at `:3815`),
  a text-level tool must find the expression's own start,
  and the round should judge it;
- a `.wait()` site never shares one rule:
  `child.wait()` after a `kill()` (`binary/binary_killed_holder_lock_tests.rs:133` to `:134`),
  a `Drop` (`process/process_use_tests.rs`,
  function `drop`),
  a child the control spawns and owns
  (`process/process_tree_tests.rs:211` to `:212`),
  and a hand-rolled `try_wait` loop
  (`binary/binary_runtime_build_under_limits_tests.rs:105` to `:121`) all read alike in the ledger and take different
  repairs;
- a `.status()` site becomes an `Output`'s status,
  a small rewrite of the expression and not a call swap;
- a `.wait_with_output()` site keeps pipes the other helpers do not read,
  and has three honest shapes.

Six sites read by hand,
plus the ledger's own reason column,
say the same thing:
**the helper is not readable from the line**.
So there is no tool brief:
each brief carries the rule (`shared-how-a-site-is-moved.md`) and leaves the tool to its round as a suggestion,
naming the one shape a rule could take.

**Where each bound comes from**,
in the order a round tries it:
a constant the crate carries for that command,
named where the site stands (`TIME_BOUND_SECONDS` at `binary/binary_support_program_names_and_time_bound.rs:69`,
which is the supervisor's `SHARED_BACKSTOP_SECONDS`;
`NATIVE_GIT_BOUND_SECONDS` at `:93`;
`FIXTURE_GIT_BOUND` at `testing/fixture_git_query_bounds.rs:30`,
sixty seconds from a measured 4.74 s disk stall;
the `timeout` a command line already states,
`binary/binary_support.rs:127` and `binary/binary_support_observation_bound.rs:512`;
or the deadline that already stands in the file);
then the harness's five minutes,
read from `package/git-policy/cli/.config/nextest.toml`,
for a helper the guard already excuses;
then a measurement of that control's own command on the rented machine,
with the log's name beside the value.
The briefs forbid the shape the guard accepts and the project refuses,
a `Duration` invented at the call (`every_test_wait_is_bounded_tests.rs:119` to `:121`).

**No brief adds a `BOUNDED_BY_THE_HARNESS` line.**
That list
(`every_test_wait_is_bounded_tests.rs:168`) is read by every round of this item and holds the four entries the 2026-11-25
survey left to the harness (`doc/planning/cli-git-no-unbounded-waits.md` item 35).
A round that added a line there would edit a file its fourteen neighbours reach,
so the briefs send such a site to the report instead,
and the round that closes the item adds the line once.

**The ledger,
and how two rounds deleting its lines merge.**
Measured on `main` with `diff3 -m`,
base the whole file,
one side deleting one folder's lines,
the other side deleting another's (`mergeprobe2.py`):

- folders far apart (`commit/` with `conflict/` against `worktree_clone_unmount/` with
  `worktree_clone_snapshot_batch/`):
  clean,
  exit 0,
  743 lines;
- folders whose hunks meet (`lock/` and `lfs/`):
  one conflict,
  exit 1;
- two files of one folder (`lock/abandoned_locks_tests.rs` against `lock/stopped_git_locks_tests.rs`):
  clean,
  exit 0;
- `policy/` against `repo_read/`:
  clean,
  exit 0.

So one ledger file costs a hand resolution wherever two rounds' folders sit next to each other in the file's sort order,
which with 38 folders is most pairs,
and it makes every round of this item share a file with every other.
**The ledger is split by folder first**,
into `source_guard/test_waits_not_yet_bounded/<folder>.txt`,
with the guard and the split command reading every file of the folder at run time,
so a round which empties its own file touches no second file.

**The one file that stays shared:
`binary.txt`.**
The binary folder holds 447 of the 706 entries in 120 files,
and one folder's ledger is one file.
Its seven briefs are chained through `waits_for`,
which is how two rounds that share a file are made one after the other.
Splitting `binary.txt` further would let those seven run beside each other;
that needs a rule for the file names that survives round 7's renames,
which I did not invent,
so it is the session's call and not a brief.

## The briefs, two lines each

All fifteen are `wrapper-rented`:
every one changes the wrapper's crate and builds on a rented machine.
Every paying brief waits for four rounds:
the ledger split,
the move (`refactor/git-policy-cli-split-group-into-folders`),
the test-folders library (`refactor/git-policy-cli-split-test-folders-library`) and the lift that takes the two process
helpers (`refactor/git-policy-cli-split-starting-and-watching-programs`),
which stands in the plan's round-11 order.

1. `git-policy-cli-the-ledger-of-unbounded-test-waits-is-one-file-for-each-source-folder`
   The ledger is one file for each source folder and the guard and the split command read every file of it,
   so the item's rounds touch no file of one another.
   Sized `fix with a control`:
   the collision is measured above,
   and two rounds paying two waits of one function would each delete a line naming the same place,
   which the guard cannot tell apart,
   so one file really does hold the item's rounds in a single order.
   Waits for the move,
   the library and the lift,
   because it edits the guard both of them read.
2. `git-policy-cli-no-wait-in-the-binary-folders-test-support-files-is-given-no-bound` 23 entries in 20 support files,
   the fixtures every binary control starts a program through.
   `fix with a control`
   (issue 6436,
   a control file that hung a Pi run for six hours).
   Waits for brief 1 and the three rounds above.
3. `git-policy-cli-no-wait-in-the-binary-zfs-add-sweep-and-holder-scan-arms-is-given-no-bound`
   74 entries in the six guest arms of the add route,
   which run only in a disposable guest;
   a hang there costs a whole guest run.
   `fix with a control`.
   Waits for brief 2 as well,
   because it shares `binary.txt`.
4. `git-policy-cli-no-wait-in-the-binary-zfs-removal-unmount-doctor-and-slot-arms-is-given-no-bound`
   28 entries in the ten remaining guest-gated binary files.
   `fix with a control`.
   Waits for brief 3.
5. `git-policy-cli-no-wait-in-the-binary-controls-of-the-commit-service-is-given-no-bound`
   108 entries in 23 files whose subject is the service and its client.
   `fix with a control`.
   Waits for brief 4.
6. `git-policy-cli-no-wait-in-the-binary-commit-and-merge-controls-is-given-no-bound`
   72 entries in 15 files whose subject is a commit or a merge.
   `fix with a control`.
   Waits for brief 5.
7. `git-policy-cli-no-wait-in-the-binary-push-hook-ssh-and-lfs-controls-is-given-no-bound`
   60 entries in 16 files whose subject is a push,
   a hook,
   an SSH terminal or an LFS server.
   `fix with a control`.
   Waits for brief 6.
8. `git-policy-cli-no-wait-in-the-remaining-binary-controls-and-fixtures-is-given-no-bound` 82 entries in 30 files,
   everything the six rounds above do not take.
   `fix with a control`.
   Waits for brief 7.
9. `git-policy-cli-no-test-wait-in-the-commit-folder-is-given-no-bound` 36 entries in 7 files of `commit/`.
   `fix with a control`.
   Waits for brief 1 and the three rounds above.
10. `git-policy-cli-no-test-wait-in-the-landing-folder-is-given-no-bound` 33 entries in 17 files of `landing/`.
    `fix with a control`.
    Same waits.
11. `git-policy-cli-no-test-wait-in-the-worktree-and-copy-folders-is-given-no-bound` 41 entries in `worktree/`,
    `worktree_copying/` and `worktree_removal_deferred_origin_check/`.
    `fix with a control`.
    Same waits.
12. `git-policy-cli-no-test-wait-in-the-worktree-clone-folders-is-given-no-bound`
    46 entries in the seven clone folders.
    `fix with a control`.
    Same waits.
13. `git-policy-cli-no-test-wait-in-the-push-lock-index-and-lfs-folders-is-given-no-bound` 37 entries in `push/`,
    `lock/`,
    `index/` and `lfs/`.
    `fix with a control`.
    Same waits.
14. `git-policy-cli-no-test-wait-in-the-merge-invocation-and-repo-read-folders-is-given-no-bound`
    39 entries in `merge/`,
    `conflict/`,
    `invocation/`,
    `repo_read/`,
    `candidate/` and `transaction/`.
    `fix with a control`.
    Same waits.
15. `git-policy-cli-no-test-wait-in-the-remaining-program-folders-is-given-no-bound`
    27 entries in the last fourteen program folders,
    `testing/` and `service/` and `subvolume/` among them.
    `fix with a control`.
    Same waits.

The 706 entries are all accounted for:
447 binary (briefs 2 to 8) and 36 + 33 + 41 + 46 + 37 + 39 + 27 = 259 in the seven program-folder briefs.
Each brief carries its per-file counts,
printed by `awk -F' *\| *'` over the ledger
(`rounds-of-this-item.txt`).

**The parallelism this buys.**
Briefs 9 to 15 share no file and run beside each other once the three rounds above have merged;
briefs 2 to 8 run one after another on `binary.txt`.
That is seven rounds at once against the item's 38 folders,
and each round's own notes say which folders its files stand in.

## Every piece of work that got no brief, and why

### `main` meets it

Nothing of this item is met:
the command's line reads not done with 771 waits.

### Not this item's work: the 65 library-bound sites

31 files,
65 entries,
whose placement row puts them in a library round 10 or round 11 lifts,
and whose bound helper must be one that library can reach.
The list is the first table of `scope-of-this-item.txt`.
They are paid after their lift,
by a round briefed then,
and the guard keeps their ledger lines until it runs.

### One stated sentence each, for the project's records rather than for a round

- The ledger's reason column names `real_git_within` for every `.wait()` site,
  and most of those sites wait on a child the control started,
  where `wait_within` is the helper.
  It belongs in the ledger folder's new `README.md` as one sentence:
  "A reason names the helper the ledger's author expected,
  and a `.wait()` site written before the four helpers settled names `real_git_within`;
  the round that pays the site takes the helper the code there asks for."
- `shadow/replay_reverse_apply_test_support.rs` holds one ledger entry and no placement row,
  and no rule places it
  (`rg --fixed-strings 'replay_reverse_apply_test_support' package/git-policy/cli/layout-placement/decided/` answers
  nothing).
  It belongs beside the rows in `layout-placement/decided/native__shadow.json`.
- `binary/binary_service_native_tests.rs` holds 22 ledger entries,
  and no subject file stands beside it
  (`ls package/git-policy/cli/src/native/binary/ | rg 'binary_service_native'` answers only the sidecar),
  so the mover's sidecar rule cannot place it and the move refuses the folder it stands in until a row exists.
  It belongs beside the rows in `layout-placement/decided/native__binary.json`.
  The brief that pays its 22 entries (brief 5) asks its round to run
  the mover's own placement reader and name a file it refuses,
  so this is caught there too.

### A decision is owed: none

No round of this item needs a decision nobody recorded.
The libraries and where they live are the owner's answers of
2026-11-07 and 2026-11-15 (`doc/planning/cli-git-source-layout-target-tree.md:8053` to `:8060`),
the split is the project's first priority,
and the session's decision covers the rest under the owner's "Make decisions yourself until
after the split."
One thing no record holds,
and which the session may decide:
whether `binary.txt` should be split further so its seven briefs run beside each other instead of in a chain.

## Every recorded decision this report and the briefs quote

Each was checked against its file,
and each appears in the briefs,
by `check-quotes.py`,
which printed `quotations checked and found in their file and in the briefs: 11 of 11`.

- `package/git-policy/cli/src/native/source_guard/every_test_wait_is_bounded_tests.rs`
  - `:53` to `:58`:
    "The repair is said once,
    so every message sends the reader the same way:
    `real_git_within` for a query of real Git,
    `output_of_within_bound` for a command,
    `wait_within` for a child,
    and `passed` for a control of this test binary."
  - `:6` to `:10`:
    "The owner's rule for every wait is "nothing should ever wait forever or indefinitely",
    and it holds a control as much as the program it proves.
    A control file that ran `git --version` with no bound gave no verdict
    until a review's own deadline ended it,
    and a hung control file held a Pi run for six hours (issue 6436)."
  - `:119` to `:121`:
    "Why the helpers and not a number:
    a `Duration` a control picks itself is not the bound the crate owes,
    and each helper carries the bound its own measurement sized."
  - `:168`:
    `const BOUNDED_BY_THE_HARNESS: &[Harness]`,
    the four sites the harness's five minutes excuses.
- `package/git-policy/cli/src/native/source_guard/test_waits_not_yet_bounded.txt`,
  `:9` to `:13`:
  the ledger's own rule
  for its entries,
  quoted in full in every brief.
- `package/git-policy/cli/doc/how-to-write-this-packages-code-and-tests.md`
  - `:882` to `:884`:
    "A test waits for a condition with a bound and fails at the bound with what it waited for,
    never by sleeping for a guess and never without an end.
    A bound in an assertion holds under this host's load,
    because other sessions build on it all the time (issue 6405 is a bound that did not)."
  - `:2965` to `:2970`:
    the owner's size budget of 2026-12-02,
    test files exempt,
    "cut and clean as you go".
  - Sections cited:
    "Every wait has a deadline" (`:880`),
    "A control that reads another module's source follows that file" (`:1333`),
    "The size budget,
    and cutting as you go" (`:2963`).
- `package/git-policy/cli/src/native/testing/fixture_git_query_bounds.rs:22` to `:29`:
  why one real-Git query of a control is sixty seconds,
  with the 4.74 s measurement it rests on.
- `package/git-policy/cli/.config/nextest.toml:4` to `:6`:
  the harness's five minutes,
  and the 2026-11-01 run it answers.
- `doc/planning/cli-git-source-layout-target-tree.md`
  - `:8818` to `:8822`:
    round 12's own line,
    its order,
    and why.
  - `:8839` to `:8842`:
    item 7 "runs folder by folder so two of its branches never edit one helper".
  - `:8501`,
    `:8505` to `:8506`,
    `:8511` to `:8512`:
    the four rules the order keeps.
  - `:7507` to `:7509`:
    a flat sweep then a move into groups "would rewrite every path of the crate twice",
    and three folder moves that collided on 2026-12-07.
  - `:7026`:
    `disposable-test-folders`,
    every lifted library's dev-dependency.
- `package/git-policy/cli/doc/debt-ledger-2026-11-25.md:91` to `:93`:
  "Round D,
  waits and bounds in tests:
  item 7,
  one agent per folder."
- `package/git-policy/cli/layout-placement/README.md:53`:
  a sidecar follows its subject.
- `package/git-policy/cli/layout-placement/decided/native__testing.json`:
  the rows that put `child_test_process.rs` and `test_support_wait_bounds.rs` in `disposable-test-folders`.
- `doc/planning/cli-git-source-layout-groups.json`,
  the `placements` rows of `captured_child_run_to_its_end` and `child_waited_for_within_a_ceiling`:
  both in `starting-and-watching-programs`.
- `package/git-policy/cli/bin/native-source-folder-move.ts:864` and `:1006` to `:1044`:
  what a move does to a `.txt` ledger's paths.
- `AGENTS.md` rules `HLD`,
  `MGN`,
  `LQM`,
  `LYD`,
  `LYL`,
  `WC2`,
  `GFP`,
  `SZ1` to `SZ3`,
  `VHI`,
  `SGO`,
  cited by code and content.

## Where a decision is older than the code it speaks of

- `doc/planning/cli-git-source-layout-target-tree.md:8818` names one branch for each *target* folder.
  No target folder holds any site yet (the placement data's target folders do not exist under `src/native`),
  so the briefs name source folders and say so.
- The plan's `:8505` to `:8506`,
  "a change that only rewrites a file's body goes after the move of its folder,
  so it is written once,
  on its file's final path",
  is older than the mover's code,
  which rewrites paths inside `.rs` and `.txt` files alike (`bin/native-source-folder-move.ts:864`).
  That is why the move's wait is the weaker of the two,
  and why the briefs state both rather than the plan's sentence alone.
- The debt ledger's item 7 counts "about 625 waits to triage" and 335 `.wait()` or `.wait_with_output()` in test files
  (`debt-ledger-2026-11-25.md:1206` onward,
  measured 2026-11-25).
  The guard,
  which came later (issue 6436,
  closed 2026-12-02),
  counts 771 entries,
  379 of them `.wait()` or `.wait_with_output()`.
  The briefs take the guard's count.
- The debt ledger's `:2099`,
  "Item 7:
  after the harness rounds merge,
  one round per folder",
  is met:
  both harness rounds stand on `main` (`source_guard/test_children_owned_tests.rs`,
  `testing/test_process_owner.rs`).
- `doc/how-to-write-this-packages-code-and-tests.md:1325` and `:1449` name the ledger as one file;
  the first brief mends both.
- The plan's `:8818` to `:8822` calls the helpers "final" after step 9 alone;
  the measurement above shows two of them move in round 11 and two more in round 10,
  so the wait runs past step 9 to the lift that takes `starting-and-watching-programs`.

## What I could not judge by reading

- Whether a branch that pays waits merges cleanly with the move once both have run.
  I read the mover's rewrite code and the placement rows,
  and ran no git merge to show it;
  the wait is kept rather than the merge shown.
- Whether the guard can read a folder of ledgers at run time without breaking its own fixture controls.
  Its controls build trees with `write_tree` (`source_guard/source_scan_tests.rs:96`),
  and the crate's other guards read a root at run time;
  I ran nothing.
  The first brief's step 2 makes that a control,
  so its round learns it before the split.
- Where each of the 706 entries' files finally lands.
  I read the placement rows and the planning data with a script of my own (`place.py`),
  which is not the mover's answer;
  each paying brief asks its round to run
  `bin/native-source-folder-placement.ts` and name a file it refuses or places in a library.
- Whether the guest-gated binary arms can run at all in a round's gate.
  They print `SKIP` or `UNRUN` without a guest variable (`binary/binary_zfs_add_guest_tests.rs:21` to `:35`),
  and the briefs say which arms a round may leave unrun and must name.
- Which wait helper `disposable-test-folders` carries after round 10,
  which decides the ten library-bound sites in `testing/`.
  That is round 10's own subject.

## Seen on the way

- `shadow/replay_reverse_apply_test_support.rs` has a ledger entry and no placement row,
  and `binary/binary_service_native_tests.rs` has 22 and no subject file beside it,
  so the mover's sidecar rule places neither
  (both recorded as one stated sentence above).
- The ledger names `real_git_within` as the reason for every `.wait()` site,
  which is the wrong helper for most of them
  (one stated sentence above).

## What this round checked of its own output

- `keep/briefs.json` holds 15 briefs;
  each has exactly the nine keys the brief asks for,
  a name of lower-case letters,
  digits and hyphens under 130 characters beginning `git-policy-cli-`,
  a title ending in a full stop,
  and a body that
  opens `## What this is` and holds `## Your task` with a `One thing:` sentence and no unfilled placeholder
  (`validate.py`:
  `count 15`,
  `keys ok`,
  `shapes ok`).
- Every path in a brief's `files` is repository-relative,
  and the only ones that do not exist on `main` are the ledger folder's 38 files and its `README.md`,
  which the first brief creates (`files-check.py`).
- The only file two briefs name is `source_guard/test_waits_not_yet_bounded/binary.txt`,
  named by the seven binary briefs,
  which are chained through `waits_for`;
  no brief names the guard as a file to change,
  because no brief adds a harness excuse (`validate.py`:
  `files named by more than one brief: 1`).
- Every quotation the briefs carry was found in the file it names and in the briefs (`check-quotes.py`:
  `quotations checked and found in their file and in the briefs: 11 of 11`).
- Each brief's body and this page render through `pandoc --from=gfm --to=html5`,
  16 of 16 with no error.
- The linter was not run on them:
  `monochromatic-lint` answers "No monochromatic-lint.config.jsonc was found for any of
  the 1 input file(s)" for a path outside the repository,
  and this round changed no repository file for it to check.
- The round asked an independent reviewer of another model vendor for a read of its two judgement calls,
  and the first version of this report was wrong in both:
  it dropped the wait the plan keeps,
  and it counted a helper as staying in the program when the placement rows move it.
  The measurement above and the briefs are the corrected form.
