# Briefs for the wrapper's byte tests: split round 8 is debt ledger item 12, and it gets no brief today

Unapproved and non-final.
The owner declares completion.
Written by the read-only survey round
`survey-briefs-for-rewrite-the-wrapper-s-byte-tests-after-the-folder-move-split-round-8-of-2026-12-07-late`,
from `main` as its worktree holds it
(`HEAD` `60fc83b308`,
`origin/main` `d600dd5225`,
read at 2026-12-07T20:50-05:00 and after).
Nothing of the repository was changed and nothing was committed.
No test,
build,
container or guest was started.
Two kinds of measurement ran:
the repository's linter,
three times and each in a capped scope (once over the crate's `src/`,
and twice over this report and its measurements page),
and scripts of my own that only read files.
Every number here is in `measurements.md` beside this report,
with the command that answers it.

The task was to say whether the byte-test rewrite can land before the mover's sweep
that round 7 now makes,
and to write the briefs if it can.
It can,
mechanically,
but it needs three things no record holds first,
and the split's own order puts it after the move twice.
So `briefs.json` holds no brief,
and this report says what it waits for,
what was measured,
and the three decisions the coordinating session owes before a brief can be written.

## The briefs, in two lines each

None.
`keep/briefs.json` is an empty list.

The one thing a brief for this item would say:
the 104 copies of the eight byte predicates become calls to one shared helper,
with the count of copies as its control,
red on `main` and zero after.
It gets no brief today because the helper has no recorded home in the target tree,
its new file has no placement row the mover would accept,
and the split's order places the item after the move.
See "Whether the rewrite can land before the mover's sweep".

## The state on `main` today, measured

Debt ledger item 12 is `package/git-policy/cli/doc/debt-ledger-2026-11-25.md:1484`,
"One-line byte tests are copied into 101 definitions".
It measures 101 definitions in eight names,
98 of them one of four bodies
(`*byte == 0` 41,
`*byte == b'\n'` 32,
`*byte == b'/'` 10,
`*byte == b' '` 15),
and its fix is one `foundation/` file with the four named tests,
replacing the copies.

Today the same eight names define 104 functions in 81 files:

- `is_nul_byte` 29,
  `is_nul` 15,
  `is_line_feed_byte` 14,
  `is_newline` 11,
  `is_slash` 11,
  `is_space` 10,
  `is_space_byte` 7,
  `is_line_feed` 7;
- 101 of the 104 are one of four one-line bodies
  (`*byte == 0` 43,
  `*byte == b'\n'` 32,
  `*byte == b' '` 16,
  `*byte == b'/'` 10);
- the other three are `*byte == b'\0'` at `src/native/repo_read/repo_read_main_worktree.rs:77`,
  `matches!(byte, b' ' | b'\t' | b'\n' | b'\r')` at `src/native/invocation/alias_value.rs:140`
  (which takes `u8` by value),
  and `character == '/'` at `src/native/config/config_rules_file.rs:105` (which takes a `char`);
- 102 sites take `&u8`,
  so the shared helper's signature is `&u8` for all but those two;
- 80 of the 81 files are release files and one is a test sidecar,
  `src/native/candidate/candidate_prediction_tests.rs`;
- the sites' own TSDoc blocks and bodies come to 946 lines by my script's count,
  and 49 of the blocks carry an `In TS you'd write` line;
- two sites are published outside the crate and are listed in
  `src/native/source_guard/items_nameable_from_outside_release.txt:3265` and `:8886`,
  both `pub fn is_slash` (`src/native/index/index_byte_search.rs:26`,
  `src/native/worktree/worktree_add_plan_path_questions.rs:29`);
  one more is `pub(super)`
  (`src/native/worktree/worktree_dirty_restore_stage_git_questions.rs:38`).

So the ledger's numbers are twelve days of drift behind the tree
(`is_nul` 13 to 15,
`is_space` 9 to 10),
not behind by a round:
no branch has rewritten a predicate.

The wider debt the same audit named is larger than this item's fix.
A script of mine that took any function taking a `&u8`,
`u8` or `char`
and returning `bool` from one `return <x> == <byte or char literal>` line
finds 174 definitions in 120 files under 44 names
(`is_tab_byte` 6,
`is_zero_byte` 6,
`is_equals` 4,
`is_a_tab` 4,
`is_comma` 3,
`is_equals_sign` 3,
`is_slash_byte` 2,
and thirty-six more names with one,
two or three sites each).
The ledger's fix names four bodies,
so it covers 104 of those 174.

Item 15's remainder does not stand in this item's way.
The linter's own count on `main` today is 14 files over `rust/max-lines`
(300 code lines,
`monochromatic-lint.config.jsonc:21` to `:24`),
all of them under `native/invocation/`,
`native/health/` or two `mod.rs` files
(`keep/lint-crate-src-2026-12-07T2055.jsonl` lists them with their counts).
None of the 14 is one of the 81 files that hold a byte predicate,
so the plan's condition "after item 15" has no overlap left in this item's file set,
though item 15 itself is not finished.

Round 7 has moved nothing on `main`.
`src/native/` still holds 67 source folders,
no target folder of the plan's table exists,
and the mover round running now moves one folder on its own branch only.

## Whether the rewrite can land before the mover's sweep

The question the session asked has three named fights.
Each,
measured.

The fourteen release files over 300 lines that a later round splits:
not in the way.
The linter's 14 files hold none of the 104 sites.
The fight would only stand if the round took the wider 174-definition family,
which holds two of the fourteen
(`src/native/invocation/started_as_git.rs` and `src/native/invocation/real_git.rs`).
So a round that keeps to the ledger's eight names does not touch a file item 15 will split.

The re-export removal running now:
a conflict of files,
not of meaning.
That round's branch changes 1,839 files,
55 of them are site files,
and it must merge before the mover applies anyway,
so a byte-test round waits for its merge and shares nothing after it.
The policy folder move running now changes 11 of the 81 site files,
and the other five wrapper rounds running change none of them.

The placement of the one new helper:
this is the real blocker.
`src/native/foundation/` holds 165 files and the planning data gives it ten target folders
(`doc/planning/cli-git-source-layout-groups.json`,
`folder_placement` under `native/foundation`),
so no rule places a module nobody has written:
the `split_from` rule needs a placed module whose name is the new file's prefix,
and the `folder_default` rule needs a folder with one target.
A new file there needs a row in `layout-placement/decided/`,
and that folder holds nine JSON files today and none for `native/foundation`.
The mover refuses what nothing places
(`package/git-policy/cli/layout-placement/README.md`,
"The tool that moves the files reads the planning data,
the rules and these rows,
and refuses a file that none of them places."),
and the session decided that the rows are
"written by rounds that change no Rust" (`doc/planning/cli-git-source-layout-target-tree.md:7087` to `:7093`).
So a helper created before the sweep is either a round that writes Rust and a row at once,
against that decision,
or a no-Rust row round that does not exist yet and would have to choose the helper's crate and folder
before the target tree exists to look at.

The order,
recorded twice.
The plan's rules for the order say "- a change that only rewrites a file's body goes after the move of its folder,
so it is written once,
on the file's final path;"
(`:8142` to `:8144`),
and item 8 of "Next" says "debt ledger item 12,
after the move and after item 15,
because it rewrites bodies in about 90 files and creates one helper,
so it must not edit a file another round is about to split,
and its new helper is placed in the folder it belongs to before any file list is written."
(`:8426` to `:8429`),
and "What the order keeps apart" says "Debt ledger item 12 (step 8) touches release files across every folder,
so it runs after the move and before the lists are written,
or the new helper file would be missing from 110 file lists" (`:8472` to `:8474`).
The session's decision of 2026-12-07T19:51:43-05:00 changed how round 7 moves
(one branch,
one commit per source folder,
a tool making each commit) and moved nothing about where item 12 sits.

The judgement:
the rewrite must not be briefed today,
and the move is not a technical prerequisite for it.
Waiting loses nothing (the state is maintenance only,
unchanged since 2026-11-25) and it is what two recorded statements ask.
What would let it land before the sweep,
in an order that keeps every decision intact:

1. the session amends item 8's place in the plan,
   recording the reason (the mover carries a rewritten body with its file),
   since a survey round may not;
2. the session records the helper's crate,
   folder and file name,
   with a reason
   (see "The helper's home");
3. a round that changes no Rust writes that row into a new `layout-placement/decided/native__foundation.json`,
   and any target-folder entry the mover's data needs,
   and measures that the mover accepts it;
4. the byte-test round runs after the re-export and policy rounds merge and before the mover resumes,
   and it waits for the mover only through the serial order the session gives the two.

That is four rounds' worth of coordination to land a maintenance-only change early.
The cheaper path,
and the one the record already holds:
brief it once round 7's move is on `main`,
with the helper created directly in its target folder,
where no placement row stands between the file and the tracker,
and where the round can see the folder its users landed in.

Two more ordering rules the item meets,
either way.
The plan says "- a test-side change runs after the move,
because every sidecar is renamed with its subject and its `#[path]` line rewritten" (`:8147` to `:8148`),
so the one site in `candidate/candidate_prediction_tests.rs` belongs to whatever round runs after the move,
or the order must be amended for it too.
And the plan says
"- nothing that writes a folder's file list or its `uses/` links runs before the content changes of that folder,
or the lists go stale" (`:8145` to `:8146`),
which is why the helper must exist before step 8 writes the lists,
and why item 12 sits before step 8.

## Every piece of work that got no brief, and why

The rewrite itself is sized by `AGENTS.md` rules `SZ1` to `SZ3`.
The ledger's own sentence for its cost is "Cost:
maintenance only."
(`package/git-policy/cli/doc/debt-ledger-2026-11-25.md:1508` to `:1509`).
No record under `doc/` and no issue names a run that met a failure caused by the copies
(`gh issue list --state all --search 'byte tests'` and `--search 'is_nul_byte'` name none),
and nothing is lost by leaving equivalent one-line predicates in place.
So by `SZ3` its state is one nobody has met and nothing is lost over:
`one stated sentence`,
and by this round's own rules that means no brief.
The sentence belongs in the ledger item's text,
and reads:
the eight names cover 104 sites in 81 files today,
101 of them one of four bodies,
and their copies differ in nothing a run has met.
The round that exists for it is one of the split's thirteen by the session's order,
which is what authorizes it as work at all;
its control then is the tree count (104 red before,
zero after),
which is a fact about the tree,
not a failure anyone met.

Three decisions are owed,
and each is drafted here.
None is a question for the owner:
the owner said "Make decisions yourself until after the split."
(`doc/handover/questions-for-the-owner.md:30`),
so each is the session's to record with the veto open.

### The helper's home

The four predicates are used by files that will stand in 26 source folders,
whose placement data names 90 distinct target folders and library crates,
and 63 of the 81 files have a placement row of their own
(61 crate `cli`,
one `linux-file-and-disk-calls`,
one `safe-file-saving`).
So the helper's crate must be one every user can reach.
The table's own dependency lines settle which crates can be that:
`text-time-and-log-line-formats` depends on none (`doc/planning/cli-git-source-layout-target-tree-files.md:165`),
`safe-file-saving` and `starting-and-watching-programs` and `linux-file-and-disk-calls` depend on it
(`:216`,
`:271`,
`:452`),
and the program crate depends on most of the libraries (`:527`),
while `dependent-version-bump-check`,
`parallel-work-within-a-budget` and `talking-to-the-systemd-user-manager` depend on no crate (`:56`,
`:98`,
`:507`).

- Option A,
  a file of its own in `text-time-and-log-line-formats/text_time_and_records_written_like_javascript/`,
  the folder that already holds `hexadecimal_of_bytes.rs`,
  `text_operations_like_javascript.rs` and `compact_json_records.rs`.
  How it works:
  four `pub` functions in one new file,
  reached by every library that depends on this crate and by the program;
  the crate itself reaches nothing,
  so no loop is added.
  It gives up:
  a place in a library that three libraries do not depend on,
  so a site that lands in one of those three cannot call it and would have to be left as a copy.
  This is the best of the three:
  the file's subject is exactly what the predicates are
  (the TSDoc of each copy already says `In TS you'd write ... byte === 0`),
  and it is the crate with no dependency of its own.
- Option B,
  the four functions inside the existing
  `text_time_and_records_written_like_javascript/text_operations_like_javascript.rs`
  (`src/native/foundation/js_text.rs` today).
  How it works:
  no new file,
  so no placement row before the move and no index line after it;
  the file's subject is text operations with JavaScript's semantics,
  which is what these are.
  It gives up:
  a file whose one job is JavaScript text operations now also holds four byte predicates,
  and its top doc must say so.
- Option C,
  a file of its own in the program crate,
  in the folder of the bytes a listing is split on
  (`cli/reading_the_bytes_a_commit_would_save` is the nearest target the table names,
  and it is about a commit's bytes,
  not a listing's).
  How it works:
  it sits beside the code that splits Git's listings.
  It gives up:
  the four library crates reach it only because they depend on nothing,
  so a lift that puts a user in a library cannot call it,
  and the helper would have to move again at the lifts.

Ranking:
A > B > C,
because A and B both stand in the one crate every other crate can depend on while A keeps the subject in a
file of its own,
and B buys one less file at the price of a mixed subject,
while C puts the helper behind a crate boundary its users will cross at the lifts.
After the move,
A costs one new file and one index line;
before it,
A also costs a placement row and a session decision.

### The two published names

`src/native/index/index_byte_search.rs:26` and `src/native/worktree/worktree_add_plan_path_questions.rs:29`
are `pub fn is_slash`,
and both are on the published list.
The list's own header says why that matters:
"publishing is a decision,
and a split that moves a private helper into a file of its own must not take that
decision by writing bare `pub` where `pub(crate)` or `pub(super)` says the same thing to the caller.",
and its guard says
"`source_guard/nothing_becomes_nameable_from_outside_tests.rs` reads this file and fails on a published name
without a line,
a carried name without a line,
and a line whose name is
no longer published" (`src/native/source_guard/items_nameable_from_outside_release.txt:8` to `:12`).

- Option A,
  each keeps a one-line body that calls the shared helper.
  How it works:
  both lines of the published list stay,
  the library's published surface does not change,
  and the round's count control reads the copies' bodies,
  not the names.
  It gives up:
  two delegating wrappers stay behind after the duplication goes.
- Option B,
  both are unpublished (`pub(crate)` where the crate calls them) and their two lines are deleted.
  How it works:
  the library stops publishing two internal byte questions,
  which is a change to the release's surface and so a decision of the session,
  recorded with its reason.
  It gives up:
  a published name that a consumer outside this repository could be using,
  a check no one in this repository can make.

Ranking:
A > B,
because shrinking a published surface is a decision the ledger's item does not ask for,
and one line per name is the cheapest thing that keeps the round's own control honest.

### The `b'\0'` copy and the wider family

`src/native/repo_read/repo_read_main_worktree.rs:77` returns `*byte == b'\0'`,
which is the NUL predicate written another way,
so a round that dedupes by meaning takes 102 sites and not 101.
The 70 further one-line byte predicates under other names
(`is_tab_byte`,
`is_zero_byte`,
`is_equals`,
`is_comma`,
`is_separator_byte` and the rest) are the same debt in a wider shape:
two of them stand in files item 15 will split.
Whether the round takes them is a scope choice,
and the cheapest record is one sentence in the ledger item:
the ledger's eight names cover 104 of the 174 one-line byte predicates in 120 files today.

## Every recorded decision quoted, with path and lines

`doc/planning/cli-git-source-layout-target-tree.md`

- The order's four rules (`:8138` to `:8150`),
  quoted in "Whether the rewrite can land before the mover's sweep".
- Item 8 (`:8426` to `:8429`),
  quoted there.
- "What the order keeps apart",
  the item 12 bullet (`:8472` to `:8474`),
  quoted there.
- The session's decision of 2026-12-07T19:51:43-05:00,
  section "How round 7 runs:
  one placement table and one mover":
  "Round 7 is one branch with one commit for each source folder,
  bottom first,
  as the section "Next" writes it,
  and a tool makes each commit."
  (`:7083` to `:7086`);
  "The placement of every file is data before any file moves.
  ...
  Each of the 357 others gets a row in `package/git-policy/cli/layout-placement/decided/`,
  one file of rows for each source folder,
  with one sentence of reason,
  written by rounds that change no Rust."
  (`:7087` to `:7092`);
  "It refuses a file that has no placement."
  (`:7095`);
  "The mover is built at once and applied after the removal of the re-exports outside index files has merged
  and the wrapper rounds then running have merged,
  since it rewrites the same `use` lines they do."
  (`:7103` to `:7105`).

`package/git-policy/cli/doc/debt-ledger-2026-11-25.md`

- Item 12 (`:1484` to `:1515`):
  the 101 definitions,
  the eight names,
  the four bodies,
  "Cost:
  maintenance only.",
  "Fix:
  one `foundation/` file with the four named tests,
  replace the copies (mechanical).",
  "Size:
  98 definitions."
- Its routing (`:2110` to `:2112`):
  "Item 12:
  after the live rounds of 2026-11-25 merge,
  since it edits many of their files.",
  which is older than the plan's order (see "Where a decision is older than the code it speaks of").

`package/git-policy/cli/layout-placement/README.md`

- "A sidecar,
  a file whose name ends in `_tests.rs`,
  has no row:
  it follows its subject."
  (`:52` to `:55`).
- "The tool that moves the files reads the planning data,
  the rules and these rows,
  and refuses a file that none of them places."
  (`:61` to `:63`).

`doc/planning/a-hold-placed-for-a-goal-lifts-only-when-a-command-reads-the-goal-as-reached.md`

- "Rounds 7 to 13 have no merge:
  the move of the files into their folders,
  the byte tests,
  the folder lists and links,
  the test-folders library,
  the lift of each library,
  the test waits,
  and the program crate as what is left."
  (`:63` to `:69`).

`doc/handover/questions-for-the-owner.md`

- "Make decisions yourself until after the split."
  (`:30`).

`doc/planning/cli-git-source-layout-target-tree-files.md`

- The library blocks' "Depends on crates:"
  lines (`:56`,
  `:98`,
  `:165`,
  `:216`,
  `:271`,
  `:392`,
  `:452`,
  `:507`,
  `:527`).

`package/git-policy/cli/doc/how-to-write-this-packages-code-and-tests.md`

- The size budget (`:2963` onwards):
  "A change's report says how many lines of code it adds and removes outside test files,
  names each state whose code it cut,
  and says what it refactored."
  So a later round for this item owes its added and removed lines outside test files.

`monochromatic-lint.config.jsonc`

- `rust/max-lines` at `"max": 300` (`:21` to `:24`),
  and the exemptions that keep test files out of it (`:183`).

`src/native/source_guard/items_nameable_from_outside_release.txt`

- Its header's reason and mechanism (`:8` to `:12`),
  quoted in "The two published names".

## Where a decision is older than the code it speaks of

- The ledger's 101 definitions and 98 one of four bodies (`:1484` to `:1505`) are older than the tree:
  104 and 101 today,
  `is_nul` 15 and `is_space` 10.
- The plan's "it rewrites bodies in about 90 files" (`:8429`) is older than the tree's 81 files.
- The plan's "or the new helper file would be missing from 110 file lists" (`:8474`) counts file lists
  the step 8 measurement already found written:
  the plan's own step 8 note and the measuring round of 2026-12-07 both say the lists stand and the links do not
  (`package/git-policy/cli/doc/where-each-step-of-the-crate-split-and-source-layout-stands-measured-2026-12-07.md`,
  "What each step of the plan stands at today,
  measured",
  the step 8 bullet).
  The item still runs before step 8's writing of the lists and links,
  which is that bullet's point.
- The ledger's routing of item 12 "after the live rounds of 2026-11-25 merge" (`:2110`)
  is older than the plan's "after the move and after item 15" (`:8424` to `:8429`)
  and than the session's decision of 2026-12-07 about how the move runs (`:7053` onwards).
- The plan's status section of 2026-11-26 (`:7179`) is older than rounds 4,
  5,
  6 and the session's record of 2026-12-07 in every line it gives for them;
  the measuring round of 2026-12-07 says so and its own refresh is the newer statement.
- Debt ledger item 15's count of 24 files over 300 non-comment lines (`Next`,
  round 2) is older than today's linter count of 14 files over `rust/max-lines`' 300 code lines.
  Neither count is this item's business;
  both were measured by a different rule.

## What I could not judge by reading

- Whether a round that creates a file in a target folder before the sweep can be accepted by the mover at all.
  The decision says placement is data written by rounds that change no Rust,
  and the mover refuses a file it cannot place;
  whether a row in `decided/` whose target is a folder the mover has not made yet is accepted,
  I read no record of,
  and the mover round's own fixture is what would settle it.
- Whether the mover rewrites a new file's own `use` lines.
  The evidence for the mover's rewrite of `crate::<folder>::<module>` paths is the ZFS gate move's diff,
  which moved no new file,
  so a file created before the sweep is outside what was measured.
- Whether the sweep is one round with a commit per source folder or 66 rounds.
  The plan's decision says "Round 7 is one branch with one commit for each source folder" (`:7083` to `:7086`),
  and the mover round's running brief says "this round moves one,
  and the 66 others are later rounds of the queue".
  Both are the session's words;
  the session's word settles it,
  and until then no brief of mine could name what this item waits for.
- Whether the linter's own count can be trusted on this machine today.
  My run reports `core/processing-failure`:
  `rust/avoidable-closure could not check this package: cargo dylint exited with 1`,
  so one rule checked nothing.
  `rust/max-lines` reported its 14 findings and is a rule of the linter itself,
  so the count stands;
  the run is not a clean run of the crate,
  and the previous survey round declined to run the linter for the same reason.
- Whether `text-time-and-log-line-formats` is where the four predicates belong.
  The dependency lines make it the only crate every other crate can depend on,
  which is a fact;
  which folder and file inside it is a design judgement,
  and neither record names one.
- What the round costs in lines.
  My count of the sites' TSDoc and bodies (946 lines) is a reading,
  not a diff;
  only the round's own `git diff --numstat` settles it.
- Whether the ledger's guess about the cause of the copies is right.
  It says "Probably the `rust/avoidable-closure` rule
  (`monochromatic-lint.config.jsonc`,
  warn) pushes each file to name its own."
  (`:1506` to `:1507`),
  and that rule is the one my run could not check.

## Seen on the way

- The rule the ledger blames for the copies checks nothing on a host run today:
  issue 6643,
  open since 2026-11-28,
  "`rust/avoidable-closure` is skipped on every host run because its Dylint driver is absent,
  and a skip reads as a pass",
  and my run reports the skip as `core/processing-failure`.
- The wider debt is 174 one-line byte predicates in 120 files under 44 names,
  and two of them stand in `src/native/invocation/started_as_git.rs` and `src/native/invocation/real_git.rs`,
  two of the 14 files item 15 must split.
- The same linter run reports `rust/file-order-in-folder` once,
  as an error,
  at `src/native/worktree/worktree_removal_a_worktree_inside_keeps_the_outer_one.rs:50`,
  and its message names a loop of three files of `worktree/`:
  `worktree_removal_a_worktree_inside_keeps_the_outer_one.rs` uses `worktree_removal_second_look.rs`,
  which uses `worktree_removal_git_work_it_would_destroy.rs`,
  which uses the first again.
  `layout-allow-list/file-rule.txt` holds 22 lines today,
  15 `index-item` and 7 comments,
  so nothing records that loop,
  and the rule's allow list is that file.
  The linter on 2026-12-03 already reported one such finding
  (`package/git-policy/cli/doc/briefs-written-for-splitting-the-wrappers-source-files-over-the-line-limit-report-2026-12-03.md`),
  and it is not this round's work.
- If the four predicates are lifted into a library crate,
  three libraries (`dependent-version-bump-check`,
  `parallel-work-within-a-budget`,
  `talking-to-the-systemd-user-manager`) depend on no crate,
  so a user landing in one of them could not reach the shared helper without a new dependency edge;
  that is the lifts' business,
  not item 12's,
  which runs before them.

## The state of the machine

No process,
unit,
container or guest of mine stands.
Three `systemd-run --user --scope --slice=agent-work.slice` runs of the linter were mine,
and each ended;
no scope of mine is running,
and `ps -o pid,cmd -C monochromatic-lint` answered no line when I last looked
(a linter of another round passed through while this round finished).
No other scope,
service,
container,
guest or `virsh` was started,
and nothing was installed,
enabled,
masked,
loaded or removed;
no command of mine used `sudo`,
no command opened `/dev/zfs`,
no call went to a provider's API,
and no environment was printed.
The `pi-*` units of this account were 11 when I listed them early in this round and 12 at its end,
as other rounds start and end;
none of them is changed by me.

The work of this round is unapproved and non-final.
The owner declares completion.
