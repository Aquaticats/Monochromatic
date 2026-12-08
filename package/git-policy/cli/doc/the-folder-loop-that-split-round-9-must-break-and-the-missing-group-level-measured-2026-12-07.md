# Round 9 of the wrapper's crate split, read on `main`, and the briefs I wrote

## What the coordinating session did with this report

Added at 2026-12-07T22:39:43-05:00,
when the report was copied from the round's scratch folder into the repository.
The round's own words follow unchanged,
except that paths outside the checkout are shortened,
its script and its measurement are named by the files beside this page,
and its section on what ran on the machine at the time is left out.

- Its two questions are decided by the session,
  under the owner's "Make decisions yourself until after the split.",
  with the owner's veto open,
  in `doc/planning/cli-git-source-layout-target-tree.md`,
  section "Round 9's real size:
  the folder loop,
  and the group level the move must create".
  The loop is untangled and the measure stays (its option A of the first question),
  and the owner's "One level of groups" governs the move (its option B of the second).
- The session measured the loop between files with two scripts of its own,
  kept in `the-folder-loop-that-split-round-9-must-break-and-the-missing-group-level-measured-2026-12-07-the-scripts.txt`:
  with each use followed to the file that defines the item,
  the largest loop between files outside tests holds at most 281 files,
  and 49 of 63 pairs of folders that use each other hold no two files of one file loop,
  so a placement row can end them.
  The numbers are approximate:
  the scripts place files by the plan's file-by-file page and not by the rows of the planning data,
  and do not follow the entries of a brace list.
- Its one brief,
  the tool that writes a link and deletes the line it closes,
  is queued.

## The round's report

Unapproved and non-final.
This is a read-only round:
it changed no file of the repository,
built nothing,
ran no test,
started no machine,
and wrote one brief in `keep/briefs.json`.
The owner declares completion.

- Worktree `.claude/worktrees/pi-survey-briefs-for-write-each-wrapper-folder-s-file-list-and-uses-links-split-round-9-of-2026-12-07-night`,
  branch `docs/survey-briefs-for-write-each-wrapper-folder-s-file-list-and-uses-links-split-round-9-of-2026-12-07-night`.
- The branch's tip is `c6f34e4d0d` (2026-12-07T21:54:04-05:00);
  `origin/main` is `b3e2ef7161` (2026-12-07T22:19:12-05:00),
  merged into this branch before I read.
- The clock at the start of this reading:
  2026-12-07T22:19:33-05:00.
- Every number below is measured by the script
  `round-9-state-measured.py` (in `the-folder-loop-that-split-round-9-must-break-and-the-missing-group-level-measured-2026-12-07-the-scripts.txt`),
  whose whole output is `the-folder-loop-that-split-round-9-must-break-and-the-missing-group-level-measured-2026-12-07-the-rounds-measurement.txt`,
  or by a command I name beside it.
- Nothing in this page is a decision of the project except what it quotes with a path and lines.
- Read whole in the worktree:
  `package/pi-shared/subagent-driver/doc/rules-every-pi-brief-carries.md`,
  `package/git-policy/cli/layout-placement/README.md`,
  the whole of `doc/planning/cli-git-source-layout-the-splits-rounds-read-from-the-tree.md`,
  `doc/planning/cli-git-source-layout.md` section "The `uses/` links and cargo",
  `doc/decision/cli-git-layout-rules-on-with-a-shrinking-allow-list.md`,
  the sections of `doc/planning/cli-git-source-layout-target-tree.md` this page cites,
  `package/git-policy/cli/README.md` "Who depends on whom",
  `package/git-policy/cli/src/native/source_guard/packaged_uses_links_tests.rs`,
  the linter's `layout_link_entries.rs`,
  `layout_group_folders.rs` and `layout_group_summary_links.rs`,
  the two finished prompts this brief names,
  and the prompts of the eleven rounds running.

## Why this round wrote one brief, and not the two the lead expected

Round 9's line is the folder rule's allow list:
`mise run //package/git-policy/cli:split:left` reads
`round 9 split-folder-lists-and-links: not done (read 1 file; 945 findings are still tolerated in package/git-policy/cli/layout-allow-list/folder-rule.txt)`
(`doc/planning/cli-git-source-layout-the-splits-rounds-read-from-the-tree.md`,
"What the command answered",
where the whole output is kept;
the predicate is `roundNine` in `package/git-policy/cli/bin/the-crate-split-rounds-left-file-readings.ts`,
which reads `done` when that file holds no entry).

Of those 945 entries,
the kinds round 9 itself names are the 335 `missing-link` lines and the 17 `summary-missing` ones,
and the record's own condition refuses almost all of them:
322 of the 335 sit inside the folder loop,
all 17 summaries belong to a group that stands on either side of a `uses` line,
and 6 of the remaining 13 name the crate root,
which leaves seven links the tool would write today.
A round that only applied the record reaches seven of the 335,
which is a sentence and not a round.

What can be built today is the thing that applies the record,
and the argument for briefing it now is that the loop blocks the application and not the construction:
the rule,
the condition,
the command and the line to delete are all decided and all readable,
and the tool is proved on fixture crates with a loop,
without one,
with a group folder and without one.
A real run has met what it prevents,
twice:
421 links at once hung `cargo package --list` for 120 seconds,
and seven hand-written links pointed at a folder the rules do not own or at folders nothing uses any more.
That is the sizing rule for a state a real run met,
so it is one brief with a control.

Nothing else is worth a round,
and the sections below give each piece and the reason:
the tool's application writes seven links today and waits for the loop's break to write the rest,
and the loop's break is a decision owed,
with its options stated below.

## The brief, in two lines

- `git-policy-cli-one-tool-writes-the-uses-link-a-folder-rule-finding-names-and-deletes-the-line-it-closes`:
  one tool writes the `uses/` link a folder-rule finding names and deletes that finding's allow-list line,
  refusing one whose use still sits inside a tolerated loop,
  sized `fix with a control` because a real run wrote 421 links at once and lost the packaging walk,
  and it waits for nothing.

## What round 9's measure holds, by kind

`cut --delimiter=' ' --fields=1 package/git-policy/cli/layout-allow-list/folder-rule.txt | sort | uniq --count`
and the script read the same 945 entries:

- `uses`:
  490,
  a use of one folder by another where both sit inside one loop the list tolerates.
- `missing-link`:
  335,
  a use whose folder holds no `uses/` link to the folder it uses.
- `group-file`:
  62,
  a file a group folder holds beside its child folders
  (`src/native/health` 10,
  `src/native/invocation` 52).
- `names-group`:
  34,
  a folder whose code names a group folder
  (`src/native/invocation` 27,
  `src/native/health` 7).
- `summary-missing`:
  17,
  a group folder whose `uses/` holds no link to an entry its children use
  (`src/native/health` 10,
  `src/native/invocation` 7).
- `glob`:
  3,
  a `pub use folder::*` re-export that hides which folder defines an item.
- `link`:
  3,
  a `uses/` entry pointing at `testing`,
  which is not a source folder.
- `unused-link`:
  1,
  `src/native/worktree_clone_removal_cancel/uses/lock`.

`layout-allow-list/file-rule.txt` holds 15 entries,
all `index-item`,
and 7 comment lines.
No file-list finding is tolerated at all:
the crate's 67 source folders each list every file the rule reads,
with none missing,
and the rule that reads those lists (`rust/file-order-in-folder`,
block `layout-git-policy-cli` of `monochromatic-lint.config.jsonc`) reports nothing about them.
Whether every list is in the order the rule asks for is not something an allow-list line measures;
the order itself is this round's reading to take if it matters.

## The finding that decides this round: the folder loop

The 490 `uses` lines name 54 folders and 99 mutual unordered pairs.
The 292 other lines are uses inside the loop whose two folders use each other only through a third.
Read against the record's condition,
the links the list says are owed divide as follows.

- 322 of the 335 `missing-link` lines name an ordered pair that is itself a tolerated loop use,
  so the record refuses them.
- 13 do not.
  Six of those name the crate root (`src/native`),
  which holds the folder that would link it,
  so the link would point into its own ancestor.
  Five name `src/native/zfs_compatibility_gate`,
  a folder a round running now renames.
  The other two are `health/sanoid_coverage -> health/doctor_zfs_route`
  and `worktree_clone_removal_proof_and_plan -> worktree_clone_snapshot_batch`.
  All 17 `summary-missing` lines name `src/native/health` or `src/native/invocation`,
  and both groups stand on either side of `uses` lines,
  so the same condition refuses them too.
- Read the other way,
  as "the folder whose links are written is in no loop at all",
  the number is 0 of 335:
  every one of the 37 folders that owe a link sits in the loop.

So the folder loop is the whole of round 9's own work,
and it is where the round's measure really stands.
Today's tree is not what round 9 writes for,
because round 7's sweep replaces it.
The placement data the sweep follows
(`doc/planning/cli-git-source-layout-groups.json`,
key `after_the_reformat`) holds the graph the swept tree will have,
and my script reads it:

- 109 of the 110 program target folders appear in `target_folder_uses`.
- One strongly connected set holds 83 of those 109.
- It holds 102 mutual unordered pairs and 731 ordered uses inside the loop.
- The library crate `starting-and-watching-programs` holds a loop of its own,
  of 3 folders and 2 mutual pairs.

So the sweep raises the loop,
it does not lower it:
a use that one source folder made is recorded once for each pair of target folders it now runs between,
which is what the session recorded when it allowed the list to grow with a move.

The plan expected the loop to be gone by then:

- "The root's 53 flat re-exports add the other six folders and 54 uses,
  and step 6 takes those away with the re-exports.
  What remains is the set the lists tolerate,
  and a pair leaves it when the uses the loop breaks above take away are gone."
  (`doc/planning/cli-git-source-layout-target-tree.md`,
  "Loops between files,
  and how each is broken (2026-11-26)",
  `:6426` to `:6429`).
- "The program's own folder loop stands apart from that:
  51 of today's 58 source folders use each other both ways,
  and step 3's breaks and step 6's re-export removal are what work on it."
  (the same page,
  "What today's tree changes about the plan",
  `:1172` to `:1176`).

Both sentences are older than the tree:
step 3's file loops are closed and the file rule's list holds no `file-uses` line,
step 6's crate root is done,
and the folder loop still holds 54 folders and 490 lines.
The drafted grouping that was measured loop free was the 2026-11-07 one
("folder loops 0",
the same page `:1261`,
over 87 folders and 74 in the program,
and `:3140`,
"the folder graph is already loop free (78 folders,
0 loops)").
The 2026-11-26 rescan divides the program into 110 folders
and finds "one folder loop holds 100 of the 123 folders" (`:1165`).
The sweep follows the rescan's division,
so it inherits the loop.

The debt ledger already states that this is not a mechanical job:
its item 16's fix reads "the owner chooses a direction first (enable the rules here,
or record the exception);
the loops are not a mechanical edit" (`package/git-policy/cli/doc/debt-ledger-2026-11-25.md`,
item 16,
`:1760` to `:1761`).
The owner enabled the rules,
and nothing after that names a method.

The owner's words behind issue 6261 bear on this and are the reason it matters:

> "the directory names are completely non-descriptive,
> and I cannot tell what depends on what.
> Simply adding nesting is not enough.
> The layout needs descriptive names that make each subsystem's purpose clear,
> and the dependency direction between subsystems needs to be understandable."

(`gh issue view 6261 --comments`,
the second comment,
read whole into `keep/issue-6261.txt`.)

## What unmerged branches carry, and what runs now

One walk over the remote refs,
as the brief asks,
`git log --remotes --not origin/main --format='%h %D %s' -- package/git-policy/cli/layout-allow-list doc/planning/cli-git-source-layout-target-tree.md doc/planning/cli-git-source-layout-target-tree-files.md`
(0.18 s),
names four branches that write the allow list or either plan page:
the mover (`4b7285ba0e`,
`refactor(cli): the underlay entry moves into the dataset the checkout sits on`),
the ZFS kernel gate's hand move (`1a3fe5a33e`),
the policy folder's move (`41a0339170`),
and the lock pass (`9466bac749`).
None of the four is round 9's writing:
each is one round's own move or pass,
and no commit the walk listed has the links for its subject.

The rounds running at the start of this reading,
from `systemctl --user --no-ask-password list-units --type=service --state=running 'pi-*' --no-legend`:
eleven beside this one.
Seven are wrapper rounds and write files of this package (`mise.toml`,
`src/native/lib.rs`,
`SPEC.md`,
`README.md`,
`bin/`,
`e2e/`,
`layout-allow-list/`),
among them the mover and the re-export round.
The other four are three survey rounds for other split rounds and one Pi driver round.
The one brief below writes two new files under `package/git-policy/cli/bin/`,
one beside them,
and one page under its `doc/`,
and reads the allow list without writing it,
so it shares no file with any of them by name.

## Every piece of work that got no brief, and why

### `main` meets it, so it gets a line and no brief

- Each folder's file list,
  the first half of round 9's item:
  no `no-file-list`,
  `no-top-doc` or `missing-entry` entry stands in either allow list,
  and the crate's 67 folders each list their files.
- The target folders' lists and indexes after the sweep:
  the mover,
  whose round runs now,
  writes each target folder's index from its block in
  `doc/planning/cli-git-source-layout-target-tree-files.md` and reports the order it wrote
  (round `git-policy-cli-the-placement-data-moves-a-source-folder-through-one-tool-that-refuses-an-unplaced-file`,
  its brief's step 2 and the "Your task" of that brief).
  Round 9 therefore does not write file lists at all.
- The 15 `index-item` entries of `file-rule.txt`:
  an earlier round measured them and found that no step of the plan names them
  (`doc/planning/cli-git-source-layout-the-splits-rounds-read-from-the-tree.md`,
  "What this reading does not prove",
  and `package/git-policy/cli/doc/where-each-step-of-the-crate-split-and-source-layout-stands-measured-2026-12-07.md`,
  "Every piece of work that got no brief,
  and why",
  the one stated sentence there).
  They are findings of the file rule,
  not the folder rule,
  and round 9's line does not count them.

### One stated sentence, with where it belongs

- The 3 `link` lines and the 1 `unused-link` line leave with the sweep,
  not with round 9:
  the three links point at `src/native/testing`,
  which the placement data dissolves into target folders
  and one library,
  and the unused link points at `lock`,
  which nothing in its folder uses any more.
  The sentence,
  for the plan's round-9 item at `:8651` to `:8655`:
  "the four link findings of the folder rule leave with the move that dissolves `testing/`,
  and none of them is round 9's own work."
- The 3 `glob` lines belong to step 6,
  not step 8.
  The sentence,
  in the same place:
  "the three glob re-exports the folder rule tolerates are step 6's,
  and the round that removes re-exports outside an index file deletes them."
  Round `git-policy-cli-every-use-names-the-module-that-defines-a-name-and-no-file-outside-an-index-reexports-one`
  runs now over the 537 named re-exports and the glob ones outside an index file,
  and its own brief names two of the three files these lines stand in
  (`src/native/landing/service_work.rs:50` and `src/native/worktree_copying/worktree_copy_stage_claim_reaping.rs:70`,
  the third being `pub(crate) use` at `src/native/service/service_server_land_group.rs:35`),
  so whether all three lines leave is that round's report to say.

### The one brief I wrote, and why it is not one of these

`git-policy-cli-one-tool-writes-the-uses-link-a-folder-rule-finding-names-and-deletes-the-line-it-closes`
(`kind` `wrapper-rented`,
`branch_type` `feat`,
sized `fix with a control`).
Its one thing:
`package/git-policy/cli/bin/` gains one tool that applies the record's rule to the folder rule's allow list,
writing the link a `missing-link` or `summary-missing` line names and deleting that line,
refusing every link whose use still sits inside a tolerated loop or whose target is the folder's own ancestor,
and never adding a line.

Why it is sized `fix with a control`:
a real run met what it prevents,
twice.
The round of 2026-11-25 wrote 421 links at once and `cargo package --list` gave no answer after 120 seconds
against 1.9 seconds with 109 (`doc/decision/cli-git-layout-rules-on-with-a-shrinking-allow-list.md`,
`:88` to `:95`),
and seven hand-written links went wrong in the same period
(`package/git-policy/cli/doc/debt-ledger-2026-11-25.md`,
item 16,
`:1817`).
The rule itself is decided and its words are quoted in the brief;
the tool is how the brief proposes the rule be carried,
offered as a suggestion and not as a requirement.

It waits for nothing:
it reads the allow list and takes paths from it,
so the sweep's renames do not touch it,
and its fixture crate is its own.
It writes no link in the tree,
because the record's condition refuses all but a handful today:
its real-tree run is a dry run,
and its report says which entries it would write.
Its files are two under `bin/` and one page under `package/git-policy/cli/doc/`,
and it touches `layout-allow-list/`,
`src/`,
`mise.toml` and `doc/planning/` nowhere.

What comes after it,
and gets no brief yet:
writing the seven links it reads today.
Five of them wait for the round that renames `zfs_compatibility_gate`,
and all of them wait for the loop's break (question 1) to free the other 328,
so the writing belongs in the round that breaks a pair and writes what it frees.

### A decision is owed: the two questions below, no brief

The first question is round 9's measure itself,
and the second decides what "the group summaries" means after the sweep.
Both are stated with their options and how each works in the next section.

## The two questions

### Question 1: how the program's folder loop is broken

The requirement is LYL,
quoted from `AGENTS.md`:

> "Two source folders never use each other,
> and the package's lint fails when a folder's `uses/` folder of links and its code disagree."

The loop that stands against it is 99 mutual pairs today and 102 among the target folders,
and round 9's line cannot read done while any of them stands.
Three ways to meet it are readable from the records.

- **Option A,
  untangle the program folder by folder,
  one commit per pair,
  the way step 3 broke file loops.**
  For each mutual pair,
  the shared item moves into one of the two folders or into a new bottom folder,
  so both `uses` lines go,
  and the links the pair owed are written in the same commit.
  - Pros:
    it is the only option that reaches round 9's measure;
    it is the shape the project already ran,
    15 merges of one commit per file loop
    (`doc/planning/cli-git-source-layout-target-tree.md`,
    "Next" item 3,
    the merges listed there);
    each commit is small and its own control is the linter reading one fewer `uses` line.
  - Cons:
    99 pairs each need a judgement and no record names any of them;
    each move rewrites `use` lines that other rounds touch,
    so the rounds are serial;
    a pair whose item cannot move down needs a new folder,
    which is a new name.
- **Option B,
  let the lifts carry it.**
  Lift the libraries (rounds 10 and 11) so their files leave the program,
  then break what is left.
  - Pros:
    the 72 library uses in 36 files are already planned and are the reason for the lift;
    nothing new is decided.
  - Cons:
    it does not touch the program's own loop,
    which the plan measures separately
    (`:1172` to `:1176`),
    and the lifts come after round 9 in the order,
    so round 9 would read not done for two more rounds whatever it does.
- **Option C,
  give the loop its own measure and let round 9 count the links only.**
  Round 9's line becomes the links and the summaries;
  the `uses` lines move to their own debt item.
  - Pros:
    round 9 becomes reachable once the sweep lands,
    and its rounds stay small.
  - Cons:
    it changes a measure the session chose and the owner asked for in substance
    ("I cannot tell what depends on what");
    a link set that holds mutual uses still makes `cargo package --list` walk without end,
    so the links cannot be written first anyway;
    it makes the split's command answer done while the tree is still one loop.

Ranking:
A > C > B.
A over C:
only A deletes the lines that the loop's own record says may only shrink,
and C leaves the tree in the state the owner complained about while the command says done.
C over B:
B does not address the loop at all and pushes round 9 behind two rounds for no gain.
C is the cheaper stopgap if the session wants round 9's line moving before the untangling is decided.

What would settle A's size:
the first pair's break,
in one round,
with the crate's check green and the two `uses` lines gone.
That is the piece I would brief once the session picks A.

### Question 2: does the swept tree keep the owner's group level, or is it flat

The owner answered "One level of groups" (`doc/planning/cli-git-source-layout-target-tree.md`,
"One level of groups in the program",
`:2596` to `:2600`),
and the drafted grouping is 16 group folders and 10 one-folder entries.
The placement data the sweep follows holds no group at all:
every one of its 123 target folders sits one level under its crate
(`folder_placement` and `new_target_folders` of `doc/planning/cli-git-source-layout-groups.json`,
read by my script;
`counts.program_target_folders` is 110),
and the file-by-file page that gives each target folder its block has no block for a group folder
(`grep -c waits_logs_names_and_checksums_used_everywhere doc/planning/cli-git-source-layout-target-tree-files.md`
answers 0).
The mover's brief names no group folder either.

- **Option A,
  the sweep is flat,
  as the placement data says.**
  - Pros:
    one data source decides every path;
    the mover needs no new rule;
    the 62 `group-file`,
    34 `names-group` and 17 `summary-missing` entries all leave with the sweep,
    because no folder holds child folders any more.
  - Cons:
    the owner's "One level of groups" is not carried out,
    and the 110 flat folders are exactly what a reader cannot scan,
    which is what the owner complained about;
    adding the group level later moves every folder again.
- **Option B,
  the sweep creates the 16 group folders from the drafted grouping.**
  - Pros:
    it carries out the owner's answer once,
    in the move that already rewrites every path.
  - Cons:
    the grouping is 2026-11-07 data over the 2026-11-07 division;
    the rescan's 110 folders do not map onto its 78,
    so a group assignment for 110 folders does not exist and would be new data;
    and each group folder needs its top doc and its summary links,
    which is round 9's item.

Ranking:
B > A if the owner's answer governs;
A > B if the session takes the placement data as the newer decision.
I cannot rank them further:
the owner's answer and the rescan are both records,
and neither says it replaces the other.
That is why this is a question and not a brief.

Until it is answered,
"the 17 group summaries written once the owner words the group rule"
(`:8655`) describes a tree that may not exist after the sweep.

## Every recorded decision I quoted, with path and lines

- `AGENTS.md`,
  rule `LYD`:
  a source folder holds a `uses/` folder of links to the folders its code uses.
  Rule `LYL`:
  quoted above.
  Rule `LYF`:
  files inside one folder never use each other in a loop,
  and the folder's top doc lists them in dependency order.
- `doc/decision/cli-git-layout-rules-on-with-a-shrinking-allow-list.md`:
  `:20`,
  "The loops and mutual uses that exist today go on an allow-list that may only shrink,";
  `:88` to `:95`,
  "The `uses/` links for the 36 folders that lack one ... cannot be written while their folders loop ...
  so each folder's links are written when its uses no longer loop";
  `:108` to `:111`,
  "the owner answered "Everything now,
  untangle over time.":
  every finding of the two rules on the day the rules land goes on the list,
  and each line is deleted when its finding goes."
- `doc/planning/cli-git-source-layout-target-tree.md`:
  `:7053` to `:7057`,
  "How round 7 runs:
  one placement table and one mover",
  decided by the coordinating session at
  2026-12-07T19:51:43-05:00 under the owner's "Make decisions yourself until after the split.",
  veto open;
  `:7094` to `:7098`,
  "The mover is a tool of the package.
  It refuses a file that has no placement.
  After each folder's commit the crate's check passes,
  the source guards pass,
  and the layout allow-list holds no use the tree did not hold before the move";
  `:7122` to `:7123`,
  "The group rule step 8 writes to is the checker's reading,
  as the linter reports it today."
  (decided in the same block,
  under the same owner's words);
  `:7166` to `:7170`,
  "A loop between target folders that a move makes visible is recorded with every one of its edges.
  Breaking it is the work of the rounds after the move,
  which is what "untangle over time" says.";
  `:8651` to `:8655`,
  round 9 of "Next":
  "each folder's file list and its `uses/` links written together,
  the 386 tolerated links and the 1318 tolerated entries deleted as they go,
  the 17 group summaries written once the owner words the group rule";
  `:6422` to `:6429` and `:1172` to `:1176`,
  quoted above;
  `:1165`,
  "one folder loop holds 100 of the 123 folders";
  `:2596` to `:2600`,
  the owner's "One level of groups".
- `package/git-policy/cli/README.md`,
  "Who depends on whom",
  `:11370` to `:11382`:
  "The `missing-link` lines are recorded rather than written,
  because a link set that holds mutual uses makes `cargo package --list` walk without end ...
  So a round writes a folder's links when that folder's uses no longer loop,
  and deletes the lines of those links from the list in the same change."
- `package/git-policy/cli/doc/debt-ledger-2026-11-25.md`,
  item 16,
  `:1806` to `:1817`:
  the same measurement (1.9 s with 109 links,
  no answer after 120 s with 421 added),
  "Seven wrong links went:
  five pointed at the test-only `testing` folder ...",
  and `:1760` to `:1761`,
  "the loops are not a mechanical edit".
- `package/linter/monochromatic-lint/src/layout_link_entries.rs`,
  `link_loop_hazard`,
  `:158`:
  "A crate whose folders still use each other in a loop must untangle that loop first:
  `cargo package` follows a link into a loop without end (1.9 seconds over 3038 paths with 109 links,
  no answer after 120 seconds with 421 more)".
  The sentence goes on to name the `Cargo.toml` negation a package keeps its links with.
  The linter puts that sentence before the `ln --symbolic` command in every `missing-link` finding's help,
  so the reading a person needs is already printed and a writer tool adds only the choosing and the deletion.
- `gh issue 6261`,
  its second comment,
  quoted above (the owner's words on names and on "what depends on what").
- `package/git-policy/cli/Cargo.toml`,
  `:10` to `:14`:
  the `include` list negates `src/**/uses/**`,
  which is what keeps a written link out of the archive;
  `package/git-policy/cli/src/native/source_guard/packaged_uses_links_tests.rs`
  reads `cargo package --list` to hold that negation.

## Decisions older than the code they speak of

- The plan's Option B cons say "the installed lint rejects it today ... so it needs a change in
  `package/linter/monochromatic-lint`" (`:3154` to `:3158`).
  The linter holds `layout_group_summary_links.rs` today and reports 17 `summary-missing` findings,
  so the summary links the plan treated as unavailable are the checker's own rule.
  The session's decision at `:7122` is the newer word,
  and it is what "the group rule" means now.
- The plan's Option A pros say "the folder graph is already loop free (78 folders,
  0 loops)" (`:3140`).
  The 2026-11-26 rescan that the sweep follows divides the program into 110 folders and reports
  one loop of 100 of 123 (`:1165`).
  Read `:1165`,
  not `:3140`,
  when sizing anything about loops.
- Round 9's own item says "the 386 tolerated links and the 1318 tolerated entries" (`:8654`).
  Those counts are from before the 2026-11-25 rules went on and before the rounds that untangled file loops;
  the list holds 335 `missing-link` lines and 945 entries today,
  so read the list itself.
- The plan's "Next" preamble says "nothing that writes a folder's file list or its `uses/` links runs before
  the content changes of that folder,
  or the lists go stale".
  The mover now writes each target folder's index inside the move that creates it (`:7094` to `:7098`,
  and the mover's brief step 2),
  which is newer and is not undone by anything here.
- `doc/planning/cli-git-source-layout-target-tree.md` `:1195` says "24 folders now carry their own `uses/` folder".
  `ls -d package/git-policy/cli/src/native/*/uses | wc --lines` answers 31 today.
- The plan's round-9 item says the group summaries wait for the owner to word the group rule (`:8655`);
  the session decided the checker's reading governs (`:7122`).
  Read `:7122`.

## What I could not judge by reading

- Whether a link from a folder outside a loop into a folder inside one is affordable.
  The records state the condition as a property of the folder whose links are written ("its uses no longer loop"),
  and the only measurement is all-or-nothing (109 links:
  1.9 s;
  421 more:
  no answer after 120 s).
  No record measures a partial set,
  so I cannot say what a swept tree of 83 looped folders and 17 free ones would do.
  What would settle it:
  one measurement of `cargo package --list` under a bound,
  on a tree with the free folders' links written,
  which is a rented-machine measurement and not this round's.
- What the sweep leaves:
  the mover's round is unmerged and running.
  Its brief tells it to write the links that point at the folder it moves and the links from it,
  and to report the rest,
  so how many `missing-link` lines survive the sweep cannot be read yet.
  What would settle it:
  the sweep's own report and the list's count per kind on the merged tree.
- Whether the mover writes a group folder's index:
  the data holds no block for one,
  and its brief names none.
  This is why question 2 is a question.
- Whether the 13 pairs I read as free of a loop are really free.
  My test is the allow list's own `uses` lines,
  which record exactly the uses that sit inside a tolerated loop,
  and the list holds no `own-file-loop` line today,
  so the test reads exact for these pairs;
  I did not run the linter to confirm it,
  and the round that writes a link must confirm with the linter before it writes.

## Seen on the way

- The mover's brief tells the tool to write the links of the folder it moves and its readers
  without the record's condition on loops,
  and the crate's own `source_guard::packaged_uses_links_tests`
  is the only guard that would catch a link set that makes the packaging walk unbounded;
  the sweep is 67 moves,
  so the guard will be asked 67 times.

## `keep/briefs.json`

One brief,
`git-policy-cli-one-tool-writes-the-uses-link-a-folder-rule-finding-names-and-deletes-the-line-it-closes`
(`kind` `wrapper-rented`,
`branch_type` `feat`,
sized `fix with a control`,
`waits_for` empty):
its one thing is the one tool that applies the record's rule to the folder rule's allow list,
writing the link a `missing-link` or `summary-missing` line names and deleting that line,
refusing a link whose use still sits inside a tolerated loop or whose target is the folder's own ancestor,
and never adding a line.
Its body is `keep/brief-one-tool-writes-the-links-body.md`.

Two pieces of work stay unbriefed,
and the two questions above are why:
the untangling of the folder loop (question 1),
and the writing of the links in the swept tree,
which waits for the sweep and for the loop's break,
writes the seven it reads today and the rest as the loop goes,
and belongs in the rounds that break a pair.
A brief that rests on a guess would be worse than none.
