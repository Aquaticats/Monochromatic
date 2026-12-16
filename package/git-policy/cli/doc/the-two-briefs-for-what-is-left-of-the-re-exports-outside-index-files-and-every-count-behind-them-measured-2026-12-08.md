# Briefs for removing the wrapper's re-exports outside index files: split round 6's rest

## What the coordinating session did with this report

Unapproved and non-final.
A read-only round wrote this report in the night of 2026-12-08;
the coordinating session copied it here at the clock reading 2026-12-08T02:25:17-05:00,
without its section on the state of the machine,
with home paths shortened.

- Its two briefs are queued,
  each with a note of the session.
- The session took the waits out of the first brief.
  The report has the tree-wide rewrite wait for eight unmerged branches;
  it starts at once instead,
  because its tool is run over the whole tree again after its last merge of `main`,
  and only its own merge is read alone.
  Its note names what `main` will take while it works,
  the removal of the `native` level among it.
- The decisions it stands on are in `doc/planning/cli-git-source-layout-target-tree.md`,
  section "Round 6 after its first merge:
  what the command still counts,
  and what becomes of each kind".
- The first round's rewriting tool,
  which was not committed,
  was recovered by the session from an hourly snapshot;
  the first brief has its round keep it.
- The round's measurements stand beside this page in one text file.

UNAPPROVED AND NON-FINAL.
The owner declares completion.
This page says what was read,
what was measured,
which work got a brief,
and what is open.

Read-only round at `.claude/worktrees/pi-survey-briefs-for-remove-the-wrapper-s-re-exports-outside-index-files-split-round-6-s-rest-of-2026-12-08-after-midnight`,
branch `docs/survey-briefs-for-remove-the-wrapper-s-re-exports-outside-index-files-split-round-6-s-rest-of-2026-12-08-after-midnight`,
from `main` at `9fcaf690cb` (read at 2026-12-08T01:38:10-05:00).
No file of the repository was changed and nothing was committed:
the two briefs stand in `keep/briefs.json`,
and this page beside them.

## The two briefs

1. `git-policy-cli-no-file-outside-an-index-reexports-a-name-in-either-target-and-every-use-names-the-defining-module`
   (`wrapper-rented`,
   `refactor`,
   sized `fix with a control`,
   1,941 files listed).
   Its one thing:
   after it,
   no file of `package/git-policy/cli` outside an index file re-exports a name or every name of a module,
   in the library target or in either test target,
   and every use names the module that defines the name.
   It waits for the eight unmerged Rust branches named in it,
   the folder move and the byte tests first among them,
   because a tree-wide rewrite merges alone among the rounds that change the crate's Rust.
2. `git-policy-cli-the-split-commands-round-six-line-counts-no-reexport-of-an-inline-module-and-no-line-in-a-text`
   (`driver-host`,
   `fix`,
   sized `fix with a control`,
   four files listed).
   Its one thing:
   the split command's line for round 6 counts no re-export whose names come from an inline module of the same file,
   and no line that stands inside a text literal.
   It waits for no branch:
   no running round and no unmerged branch changes either of the two files it changes.

Both were sized `fix with a control`:
a real run met the state (the check was red on the tree with 525 statements in 228 files,
the command's line has read 846 in 287 and 319 in 138,
and the seven non-statements make round 6 unable to read done),
and what is lost while it stands is the split's own measure and the widened check.

## The state on `main`, measured by this round

The head of the table is the reader's own count,
made by `keep/scripts/module_tree.py`,
`keep/scripts/count_reexports.py` and `keep/scripts/rewrite-sets.py`,
over the module tree of the library root `lib.rs`
and of the two test-target roots `binary/binary_tests.rs` and `candidate/candidate_consumer_tests.rs`.
Every number below is in `keep/measurements-files-and-statements-2026-12-08.txt`,
`keep/measurements-the-rewrite-set-of-the-round-2026-12-08.txt` and
`keep/measurements-the-gates-on-the-librarys-statements.txt`.

- 319 re-export lines in 138 files:
  the library 271 in 128 files,
  the executable's test target 48 in 10 files.
  This agrees with the session's note and with the command's own line.
- The library's 271:
  260 by name (237 `pub(crate)` in 96 files,
  23 `pub(super)` in 11),
  four globs (`service/service_server_land_group.rs:35`,
  `testing/test_support.rs:118`,
  `testing/test_support.rs:231`,
  `worktree_copying/worktree_copy_stage_claim_reaping.rs:67`),
  the two inline-module statements,
  and five lines of fixture text.
  Gates:
  78 under `#[cfg(test)]`,
  eight under another `cfg`.
- The executable's 48:
  22 `pub` globs,
  nine `pub` names,
  11 restricted names (six inside the inline `mod the_destruction_plans_writer`),
  six restricted globs.
- 312 of the 319 are statements this round removes:
  264 in the library,
  48 in the test target.
  The other seven are the two inline-module statements and the five fixture lines;
  no round can remove them,
  and the round that stops the command counting them is brief 2.
- A rewrite touches 1,938 files:
  the 264 library statements are named through by 1,864 files and stand in 125;
  the 48 test-target statements are named through by 16 and stand in 10;
  one file,
  `binary/binary_support.rs`,
  is on both sides.
  `testing/test_support.rs` is placed in `cli` and its door is written by 905 files on 2,053 lines.

### By the crate the placement gives each file (the session's note)

Read from the placement the split's own command uses
(`keep/measurements-by-the-crate-the-placement-gives-each-file.txt`,
made with the session's script `print-the-crate-of-every-file-with-the-tree-2026-12-08.ts` run from the worktree):

- the library's 264:
  219 in the program's files,
  2 in files nothing places
  (`source_guard/source_scan_tests.rs:36` and `:37`),
  14 in the four folded libraries' files
  (`safe-file-saving` 6,
  `text-time-and-log-line-formats` 4,
  `linux-file-and-disk-calls` 3,
  `talking-to-the-systemd-user-manager` 1),
  and 29 in the five lifted libraries' files:
  `disposable-test-folders` 7 in `testing/run_progress.rs`,
  `parallel-work-within-a-budget` 3 in `foundation/lazy_runtime.rs`,
  `starting-and-watching-programs` 5 in five files,
  `fix-packages-after-copying-a-folder` 14 in six files,
  `dependent-version-bump-check` none;
- the executable's 48:
  42 in `cli` files,
  six inside `binary/binary_tests.rs`,
  whose row the placement does not hold.

Which is better for the 29,
and why the brief takes them:
**this round removes them** (`keep/measurements-the-lifted-libraries-statements-and-their-users.txt`).
They are 29 statements in 13 files,
named through by 209 files (215 with the 13),
and every one of those files is a file this round's tool reads and writes anyway;
a lift then writes the 209 again because it rewrites the paths of the moved module.
The other way,
each of the five lift rounds removing its own,
buys one write of those 209 files and costs five readings no one has:
after the move,
the re-export's file and the module defining the name stand in two crates,
so a walk of one crate's module tree cannot resolve the name,
and each such round would edit by hand with the compiler as its guide while
the program's widened check reads that library's findings until the last lift landed.
`testing/test_support.rs` is not that choice:
the placement gives it to `cli`,
so it stays,
its 14 statements are this crate's,
and this round takes them;
the 905 files that write the door are written once more by the lift that moves the helpers behind it.
What the brief does when a lift or the folder move merges mid-run is a section of its own:
merge `origin/main` before the first edit and again before the last run of the tool,
re-read the module tree and re-run the tool over the tree as it stands,
count a statement that has left the crate as left,
print every use the walk cannot resolve with its file and line instead of guessing a path,
and re-run the check and the command after the merge.

## Why one brief covers the executable's test target

The session's note allows one brief for (A) and (B) together "if its files are disjoint from (A)'s".
They are not:
`binary/binary_support.rs` names `crate::push::push_failure_notice::...` (three of the library's
statements) and itself holds 20 `pub use ...::*` lines of the test target.
So the two are one brief,
and the table above gives its 1,938 files.
Beyond that file,
the test target's statements are named through by 15 files and stand in 10.

## Work that got no brief

- `main` already meets:
  nothing of this task's work.
  Round 6 reads 319 lines today.
- The six executable controls red on the rented machine:
  no brief,
  because four are the other read-only round's
  (`survey-briefs-for-find-why-three-service-pruned-controls-and-one-held-commit-control-of-the-wrappe-of-2026-12-08-after-midnight`,
  running now) and two are the kill sweeps whose read
  `fix/git-policy-cli-a-kill-sweep-reads-an-unrecovered-repository-by-the-wrappers-own-leftovers-not-by-a-killed-gits-temporary-packs`
  is mending now.
  Brief (A) names them and asks its round to read them,
  not to mend them.
- The seven lines that are no statement of another file's name:
  they need no deletion,
  and the round that makes the command stop counting them is brief (2).
  Brief (A) removes the check's by-line excuses and replaces them with the rule,
  which is the other half of the same decision.
- One stated sentence,
  and no brief:
  `Cargo.toml` declares a third test target,
  `native_candidates`
  (`src/native/candidate/candidate_consumer_tests.rs`),
  that no `mise.toml` task runs,
  so no gate compiles or runs it;
  the first round's report records that too.
  It belongs in `package/git-policy/cli/doc/how-to-write-this-packages-code-and-tests.md`,
  in "A filtered run counts only when it ran the tests you meant",
  as one sentence naming the target and the fact that no task runs it.
  Nobody has met the state
  (no log names a failure of that target),
  and nothing is lost by it.
- A decision owed:
  none was found.
  The two readings brief (2) makes are decided in the plan's section "Round 6 after its first merge";
  the treatment of the lifted libraries' statements is the same rule,
  and this page says which way the brief takes it.

## Decisions quoted, with path and lines

- `doc/planning/cli-git-source-layout-target-tree.md` lines 6882 to 6885,
  section "Removal of the flat re-exports":
  "126 non-index `pub use` lines re-export a name by name;
  ... because each is a hidden use the tree cannot show."
- the same page,
  lines 7848 to 7863,
  section "Round 6 after its first merge:
  what the command still counts,
  and what becomes of each kind":
  the restricted re-exports "go the same way as the public ones,
  and the count is not narrowed";
  the globs and the executable's test target "go too,
  for the same reason";
  "A re-export of the names of a module written inside the same file is not a re-export of another file's name";
  "A line inside a text literal is not a statement,
  and the command stops counting it";
  "The check widens with each kind,
  red first."
- the same page,
  lines 7800 to 7808,
  section "A tree-wide rewrite of paths is not held for a file it pushes over the line budget":
  a tree-wide rewrite "is not held for a file that crosses the budget only because its paths grew",
  its merge message names each such file,
  and round 2's closing brief takes every file then over.
- the same page,
  lines 7865 to 7868:
  the tool "starts from it and keeps it".
- the same page,
  lines 7736 to 7740,
  section "The lifts do not wait for the move of every folder":
  "A lift rewrites paths in the files that use the library,
  so each merges alone among the rounds that change the crate's Rust".
- the same page,
  lines 7704 to 7707:
  "A file that is lifted leaves the crate for its package,
  so moving it inside the crate first writes it twice".
- the same page,
  lines 7813 to 7818:
  the six controls of the executable's test target,
  and which four a read-only round is writing briefs for.
- the same page,
  lines 7809 to 7812:
  six files of `package/git-policy/cli.fuzz/src` were in the first round's diff and "are in scope".
- `package/git-policy/cli/src/native/source_guard/no_file_outside_an_index_re_exports_a_name_tests.rs`,
  line 35:
  "A file is an index file when it is the library root `lib.rs` or is named `mod.rs`";
  `EXCUSES` at line 121;
  the two entries at lines 122 to 138.
- `package/git-policy/cli/README.md`,
  lines 11331 to 11334:
  the rule,
  and "(re-exports written `pub(crate) use` or `pub(super) use`,
  and those of the executable's test files,
  still stand on 2026-12-08 and are the next round's to remove)";
  line 11356 to 11358:
  the `glob` allow-list line and "each of the three such re-exports left takes one line".
- `package/git-policy/cli/doc/how-to-write-this-packages-code-and-tests.md`,
  line 1204:
  "A line is added only where a release publishes a name on purpose:";
  line 1660:
  the whole `source_guard` module runs before a round reports;
  line 1412:
  "Write in the guard what a file would have to look like to be missed:";
  line 2963 and lines 3003 to 3005:
  the size budget and what a report owes it.
- `doc/handover/cli-git-rust-implementation.md`,
  lines 51 to 52:
  "Prioritize the split."
  and "Because we're losing tons of money and time on this."
- `AGENTS.md`,
  rules `SZ1` to `SZ3`,
  `LYD`,
  `LYF`,
  `GFP`,
  `WR6`,
  and `QWP` (the session's own note asked for this round's judgement on the lift question,
  and the answer is in the brief).

## Where a decision is older than the code it speaks of

- The plan's "Removal of the flat re-exports" speaks of "126 non-index `pub use` lines";
  the tree holds 319 lines of four kinds today,
  and that section's own newer sibling section says so.
  No task is written to undo the newer code:
  the brief quotes both and follows the newer one.
- The plan's step 6,
  lines 9203 to 9205,
  says the round "deletes the 53 flat re-exports and the 512 named ones";
  the first round deleted neither number,
  and the counts are now 264 and 48 in two targets.
- The plan's "Until its lift,
  a library's folders stand together under one folder named for the library,
  so the lift moves one folder" (lines 7401 to 7403,
  the sentence at 7402) is true of the tree after the move of every folder;
  today the files still stand in `src/native/`,
  and the lift brief of 2026-12-08 records that.
- The README's parenthesis was amended by the session on 2026-12-08 (`3786096264`) so that it is newer than the tree;
  the brief asks its round to mend it again once nothing stands.

## What this round could not judge by reading

- Whether an import a file loses with a deleted statement is found by the compiler on the first build after the rewrite:
  the first round met nine classes of red and closed them in its tool,
  and this round widens the tool to four new kinds.
  What settles it is the round's own `native:rented:check` runs,
  which the brief asks for,
  with the classes named in its report.
- Whether a `pub(super)` statement's published name resolves the way a use writes it in every file:
  23 such statements stand in 11 files,
  and none was resolved name by name here.
  What settles it:
  the tool's resolve step and the compiler.
- Whether the widened check's 312 is exactly the count the round will print:
  the reading here is by path,
  and a file the check reads through an inline `mod` body is read here too,
  but the check's own reader will count its own way.
  The brief asks its round to print both and to say which differs.
- What the two running rounds that read 0 unmerged files at 02:06 have not pushed yet:
  the version-bump round and the repair round.
  What settles it:
  reading `systemctl --user list-units 'pi-*'` and each round's working folder before the first edit,
  which the brief asks for.
- Whether the folder move's merge changes the count of statements:
  it renames files and changes no statement,
  which is what its branch's diff says (5,116 files,
  4,566 Rust),
  and the round's own reading will say.

## What the repository's linter says about these pages

Run from the worktree's root with the repository's own configuration on each of the three pages
(`.cache/toolchain-bin/monochromatic-lint --config monochromatic-lint.config.jsonc <path>`;
the counts as they stand,
taken after this page's last edit,
are in `keep/measurements-the-linters-reading-of-the-three-pages-2026-12-08.txt`):

- all three carry one class only,
  `markdown/semantic-line-breaks`,
  which asks a line to end at every break point a break is allowed at,
  that is,
  one clause per line;
- none carries `markdown/semantic-line-breaks-at-no-boundary` any more:
  the two briefs carried three findings of it,
  each a line break inside a quotation of a record,
  and the quotations' own line breaks were run together so that each page's breaks are its own;
- on `main`,
  `package/git-policy/cli/README.md` carries 509 findings of that second class and none of the first,
  and `doc/planning/cli-git-source-layout-target-tree.md` 153 of the second and none of the first.

So the repository's own documents break at every break point,
and these three pages break at a boundary under 120 characters instead.
The rule's own `--fix` rewrites a page to one clause per line
(measured on a copy of an earlier form of this page:
its 210 findings became 49 of the second class,
and the page grew from 213 lines to 417).
These pages are scratch,
and their bodies are pasted into the rounds' prompts as they stand,
so this round kept the readable wrap;
a repository page written from them should be run through `--fix` first.

## Seen on the way

- `Cargo.toml` declares a `native_candidates` test target that no task compiles or runs (one stated sentence above).
- One count of this round's own wrote a throwaway file to `/tmp/x` and deleted it at once (`rm /tmp/x`);
  no other write left the worktree and the scratch folder.

## Files of this round, under `keep/`

- `briefs.json` (the two briefs),
  and each brief rendered as a page beside it for reading;
- this report;
- the measurements:
  `measurements-files-and-statements-2026-12-08.txt`,
  `measurements-the-rewrite-set-of-the-round-2026-12-08.txt`,
  `measurements-by-the-crate-the-placement-gives-each-file.txt`,
  `measurements-the-lifted-libraries-statements-and-their-users.txt`,
  `measurements-the-gates-on-the-librarys-statements.txt`,
  `measurements-the-commands-line-under-the-two-rules.txt`,
  `measurements-the-lists-2026-12-08.txt`,
  `measurements-the-collision-with-each-unmerged-rust-branch.txt`
  (its branch attribution by `%D` misses a branch whose tip does not touch the path;
  the running rounds' numbers in this page were measured per branch instead),
  `measurements-the-rounds-running-now-and-what-they-change.txt`,
  `measurements-the-linters-reading-of-the-three-pages-2026-12-08.txt`,
  `measurements-the-quotations-checked-against-their-files.txt` (each of the 21 quotations of a record found in the file
  it is attributed to,
  its whitespace run together);
- the scripts that made them,
  under `scripts/`:
  the walk of a module tree,
  the count of the statements,
  the set of files a rewrite changes,
  the tables by crate,
  the reading of the placement,
  the re-wrap of prose,
  and the writer of the briefs (which checks every quotation before it writes).
