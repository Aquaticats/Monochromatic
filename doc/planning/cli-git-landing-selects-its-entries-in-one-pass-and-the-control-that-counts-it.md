# A landing selects its index entries in one pass over the entries and the names (issue 6831)

Unapproved and non-final:
the owner declares completion.
This is the report of the round that mends the scan,
with what was read,
what was measured before and after,
what was chosen,
and what is open.

Worktree:
`/home/user/Monochromatic/.claude/worktrees/pi-git-policy-cli-issue-6831-a-landing-selects-its-index-entries-in-one-pass-over-entries-and-names`,
on the branch `perf/git-policy-cli-issue-6831-a-landing-selects-its-index-entries-in-one-pass-over-entries-and-names`.
The work rests on `main` at `fcec072cb9`,
which is the commit the worktree was made from.
Its evidence folder is
`doc/planning/cli-git-landing-selects-its-entries-in-one-pass-and-the-control-that-counts-it-evidence/`.

## What `selected` selects, in which order the entries and the names arrive, and who calls it

Read from the source of this branch before the first edit,
and the rule itself is unchanged by this round.

`selected` (`package/git-policy/cli/src/native/index/index_reset.rs` on `main`),
now `place_of` in `package/git-policy/cli/src/native/index/index_reset_selection.rs`,
answers that a name takes an entry's path when the two are equal byte for byte,
or when the path begins with the name and then a `/`.
So a name takes the entry whose path is exactly the name,
and it takes every entry below the name taken as a directory.
It is no glob and no prefix match on less than a whole component:
the name `a` takes `a/` and everything under it,
and it takes neither `a.txt` nor `ab/c`,
because the byte after the name is not a `/` in either.
An empty name,
or a name ending in `/`,
never reaches the scan:
`reset_paths` declines such a name before it.

**The order the entries arrive in.**
The scan is a loop over `index.entries` (`reset_paths`),
and that vector is in the index file's own path order,
which is byte order.
Every lookup in the file relies on that order already:
`first_at` binary-searches it,
and `take_entries` and `put` take a position from `first_at` and read forward.
Two entries of one path (unmerged stages) stand beside each other in that vector.

**The order the names arrive in.**
`reset_paths` takes `names: &[Vec<u8>]` and does not sort it,
and the three shapes of `IndexPaths` (`service_land_follow_index_reset.rs`) hand it three different orders:

- `IndexPaths::Derived` is `changed_paths` (`index_reset_tree.rs`),
  which sorts its paths and drops the repeats,
  so this list arrives in path order without repeats;
  it is the landing's own change list,
  and the shape issue 6744 counted.
- `IndexPaths::Listed` is the request's paths,
  handed on by `names_of` (`index_reset_file_names_and_checksums.rs`) in the order the person gave them.
- `IndexPaths::Named` is `named.to_vec()`,
  and one caller hands it the paths a correction committed
  (`service_prepare_changes_config_and_pathspec_steps.rs`).
  Nothing sorts it either.

A landing past `MAX_CHANGES` (4,096) derives its names from the repository,
because the change list it would have sent is longer than its request may carry
(`change_list_of`, `service_prepare_changes_config_and_pathspec_steps.rs`).
So the callee could rely on neither order in the names,
and the selection must not depend on one.

**Every caller.**
`selected` was private to `index_reset.rs`,
and `reset_paths` was its only caller;
the selection now lives in `index_reset_selection.rs`,
and `reset_paths` calls `selected_paths` once.
`reset_paths` has one production caller and the controls:

- `reset_file` (`index_reset_file_reset.rs`),
  reached as `build_index` (`service_land_follow.rs`) calls `reset_in_process`,
  which calls `reset_index_file` (`index_reset_file.rs`),
  which calls `reset_file_guarded`,
  which calls `reset_file`;
  that is the landing's index build,
  the one step that holds `.git/index.lock`.
- Fourteen call sites in `index_reset_tests.rs`,
  which drive `reset_paths` on an index held in memory.

## The measurement before

<!-- filled after the measurement run -->

## The one-pass selection and the reason for its bound

The selection is `selected_paths` (`index_reset_selection.rs`),
called once by `reset_paths` in place of the loop that asked `selected` for every entry.

It reads the two lists once each:

- the names are copied into a list of borrowed slices,
  one slice per name and no byte of a name,
  and that list is sorted only when it is not already in path order;
  a landing's own change list arrives sorted,
  so the landing's scan pays the order check and no sort.
- then one pass over the entries in path order,
  with a pointer into the names that only moves forward.
  For each entry the current name is asked once,
  and each answer is one of three:
  `Placement::Takes` (the name is the path or a directory above it),
  `Placement::Behind` (the name is before the path and above nothing below it),
  `Placement::After` (the name is after the path).

**Why that bound holds.**
A name that is behind an entry's path and is no directory above it is behind every later entry as well:
every later entry sorts after that path,
and a name that a later entry begins with would sort before that later entry,
which the path already sorts after.
So such a name is dropped for the whole scan,
which is what the forward pointer does.
Each turn of the inner loop therefore either drops one name for good,
which happens at most once for each name,
or ends the entry's turn,
which happens at most once for each entry.
A call asks at most one question per entry plus one per name,
whatever length the two lists have,
and it holds one borrowed slice per name and one index,
so the stack is constant and no list is rebuilt.
An entry's path is copied only when it is taken.
The sort the names may need costs names times the logarithm of names at worst,
and a landing's own list is already in that order.

## The controls, and their red runs

Three controls were written before the mend,
two of which pass on both trees and one of which is red on the rule the mend replaces.
All three ran on the rented machine,
in one call,
on the tree of the commit that made the selection one function
(`7ff84d5994`).

`the_selection_asks_about_each_entry_and_name_once_not_about_every_name_for_an_entry`
(`index_reset_selection_tests.rs`) counts the questions with a test-only counter
(`selection_questions`),
which a build without the controls pays one no-op call for and counts nothing,
and asserts at most one per entry plus one per name.
Its shape is 120 entries in one directory and every twelfth entry's path as the change list,
so the rule of every entry against every name does many times the work a pass does.
Red on that tree:

```text
FAIL index::index_reset_selection::tests::the_selection_asks_about_each_entry_and_name_once_not_about_every_name_for_an_entry
the selection asked 1155 questions of 120 entries and 10 names
Summary [0.142s] 3 tests run: 2 passed, 1 failed, 12040 skipped
```

Its whole output is kept in
`red-run-2026-12-01T1508-the-counting-control-and-the-set.txt`
in the run's scratch folder,
which is deleted a day after the round's last change,
and the counts the report needs are quoted here.

`the_selection_takes_what_the_rule_of_every_entry_against_every_name_took`
compares the selection with the rule it replaces,
written out in the control's own file,
for a change list holding a file's name,
a directory's name,
a name that is only the beginning of two other paths (`a` beside `a.txt` and `ab/c`),
a name the index does not hold,
and a name given twice.
It passed in the same call before the mend and after it,
and it also asserts the set a reader of that list expects.

`a_change_list_of_a_file_a_directory_a_prefix_an_absent_and_a_repeated_name_resets_what_git_resets`
(`index_reset_file_tests.rs`) runs a landing of that same list against `git reset --no-refresh` on a copy of the
same repository,
on a fixture whose first commit holds `a`, `a.txt`, `ab/c`, `d/x`, `d/y` and `z`,
and compares the two index files beyond the stat data the landing records.
It passed in the same call before the mend and after it.

## The measurement after, as ratios

<!-- filled after the measurement run -->

## The format check

<!-- filled after the format run -->

## The checks on the rented machine

<!-- filled after the checks -->

## What was not verified, and why

<!-- filled at the end -->

## What this round chose that the brief did not decide

- **Where the selection lives: a sibling file of the same folder.**
  Taken:
  `package/git-policy/cli/src/native/index/index_reset_selection.rs` with its controls beside it,
  because `index_reset.rs` was already at the line limit the package's linter enforces,
  and the round's own first attempt at 329 code lines was refused with `rust/max-lines`.
  The way not taken is a selection written inside `index_reset.rs`,
  which costs a split of another concern out of that file first,
  and moves a reader away from the rule the reset applies.
- **The names are put in path order inside the selection, not by its callers.**
  Taken:
  `selected_paths` builds a borrowed slice per name and sorts only when the list is not already sorted,
  because two of the three `IndexPaths` shapes hand it unsorted names,
  and a caller precondition would turn a forgotten sort into a wrong selection rather than a slow one.
  The way not taken is `names: &[Vec<u8>]` documented as sorted,
  which costs nothing at run time and risks a silent wrong answer from the one route that forgets.
- **The counted event is one name asked about one entry's path, not one byte compared.**
  Taken:
  `place_of` asks the counter once per question,
  so the count is the growth the issue names.
  The way not taken is a byte comparison count,
  which needs a counter inside each comparison and reports a number no reader can check against a list length.
- **The counter is a test build's, and the release executable counts nothing.**
  Taken:
  `selection_questions` and `note_selection_question` are `#[cfg(test)]`,
  with a no-op release half,
  exactly as the walk's `walk_work` is.
  The way not taken is an atomic counter in every release build,
  which costs one atomic add per question for a number no shipped path reads.
- **The measurement build is a patch, never a commit.**
  Taken:
  two patches in the evidence folder add the counter and the printed line,
  and the second puts the old rule back,
  so the two builds differ in the selection alone.
  The way not taken is measurement code behind a feature in the crate,
  which puts a print on the service's standard error in a shipped build.
- **The scan's own time is measured inside the release build, not by a stopwatch over the command.**
  Taken:
  each build prints the selection's own milliseconds and its questions per landing.
  The way not taken is timing the whole commit and subtracting a second run's,
  which cannot separate the selection from the proof and the write.

## What was not run, and why

<!-- filled at the end -->

## Processes, units, containers and guests

<!-- filled at the end -->
