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
and one caller hands it the paths a correction committed (`service_prepare_changes_config_and_pathspec_steps.rs`).
Nothing sorts it either.

A landing past `MAX_CHANGES` (4,096) derives its names from the repository,
because the change list it would have sent is longer than its request may carry (`change_list_of`,
`service_prepare_changes_config_and_pathspec_steps.rs`).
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

One round on one rented `c3-16-flex` machine (`wc-r1`),
three passes a shape,
two release builds of this branch's crate at `28c6e467c7`:
the one-pass selection,
and the rule of every entry against every name which is the control arm.
Both builds carry the same measurement code,
which prints one line a landing with the entries the scan read,
the names it asked about them,
the questions it asked and its own milliseconds,
and neither the code nor the print is committed (`measurement-one-pass.patch`,
`measurement-every-entry.patch`).
The two builds differ in the selection alone,
and the run printed `diff -u` of the two instrumented selection files to show it (`measured-2026-12-01-select-run.out`,
lines 4 to 300).

**The unchanged build against itself first.**
The same call ran the control arm twice,
one build on both arms,
three passes a shape,
so its ratio is the machine's own spread and nothing else:

- shape `a` (4,098 entries,
  4,096 names):
  ratios 1.0526 to 1.1964,
and its six scans were 49.051,
51.823,
52.016,
54.549,
55.518 and 58.687 ms;
- shape `b` (4,098 entries,
  4,097 names):
  ratios 0.8453 to 1.0165,
six scans 48.997 to 61.547 ms;
- shape `c` (4,201 entries,
  4,200 names):
  ratios 0.9700 to 1.0323,
six scans 51.103 to 55.414 ms.

So a difference smaller than about a fifth of the pair is this machine's noise,
which is why every figure below is a paired ratio of the two arms in one pass.

**The change list ten times as long:
tried,
and refused before the scan.**
Two shapes carried it,
and neither measured the scan,
which is the finding this round files rather than a figure:

- one whose commit adds 41,000 files,
so the index the landing updates holds 41,000 entries as well;
- one whose commit deletes 41,000 files (`gone/` in the evidence's `select-measure.py`),
so the change list is 41,000 names while the index keeps the plain fixture's 4,098 entries,
which is the shape issue 6831 is titled for.

In both,
the service's own log shows Git's own reset doing the work:
`git reset --no-refresh ... --pathspec-from-file=-` for 24.4 seconds of `index_update_ms` in the first shape,
and `git reset=500.919` in the `steps` of a landing of the second,
while the measurement build's `SCRATCH-MEASURE` line was never printed,
so the in-process update had declined before the scan.
A diagnostic build says its name at every declining step of the reset,
and `diagnose-the-decline-in-a-measurement-build.py` is its program.
The four lines it printed are kept in `measured-2026-12-01-the-ten-times-shape-refused.out`,
and the chain it answered is:

```text
SCRATCH-DECLINE walk_pair
SCRATCH-DECLINE changed_paths flatten_pair
SCRATCH-DECLINE names_of changed_paths
SCRATCH-DECLINE names_of
```

So a change list of 41,000 paths is refused in `names_of`,
through `changed_paths` and `flatten_pair`,
by `walk_pair` (`repo_read/repo_read_tree.rs`),
which is the tree walk the round of issue 6744 mended and not this round's file.
Which line of `walk_pair` refuses it is not found:
its depth limit is 256 and its entry limit is 4,000,000,
both far above the 41,000 entries this shape hands it,
and a second diagnostic that marked every `?` inside the reset,
`changed_paths`,
`names_of` and `walk_pair` narrowed it no further than `walk_pair` itself.
A shape whose change list is ten times as long therefore cannot be landed in process today,
and this round did not change that walk:
the issue's first done-sentence is open,
and no `Closes` line is written.

**The scan before the mend,
per landing.**
The control arm asked 8,398,848 questions on shape `a`,
8,398,850 on shape `b`,
and 8,830,498 on shape `c`,
which is the entries times the names the issue names,
and the last of the three is issue 6744's own count for the record's shape to the digit.
Its scans took 49.231,
48.729 and 49.778 ms on shape `a`,
48.778,
50.869 and 52.176 ms on shape `b`,
and 55.931,
54.710 and 56.937 ms on shape `c`.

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
(`index_reset_selection_tests.rs`) counts the questions with a test-only counter (`selection_questions`),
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

Its whole output is kept in `red-run-2026-12-01T1508-the-counting-control-and-the-set.txt` in the run's scratch folder,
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
on a fixture whose first commit holds `a`,
`a.txt`,
`ab/c`,
`d/x`,
`d/y` and `z`,
and compares the two index files beyond the stat data the landing records.
It passed in the same call before the mend and after it.

## The measurement after, as ratios

The same round,
the one-pass build against the control arm,
three passes a shape,
each pass's two landings taken one after the other:

- shape `a`:
scans 0.193,
0.172 and 0.176 ms against 49.231,
48.729 and 49.778 ms,
a paired ratio of 0.0035 to 0.0039,
which is 257 to 286 times shorter;
- shape `b`:
0.204,
0.287 and 0.213 ms against 48.778,
50.869 and 52.176 ms,
a ratio of 0.0041 to 0.0056,
which is 179 to 244 times shorter;
- shape `c`:
0.220,
0.182 and 0.187 ms against 55.931,
54.710 and 56.937 ms,
a ratio of 0.0033 to 0.0039,
which is 254 to 300 times shorter.

No pass of one arm comes near a pass of the other:
the widest ratio,
0.0056,
is a hundred and fifty times smaller than the widest spread of one build against itself (1.1964),
so the difference is not the machine's noise.
The questions per landing fell with it,
from 8,398,848 to 8,193 on shape `a`,
from 8,398,850 to 8,194 on shape `b`,
and from 8,830,498 to 8,400 on shape `c`,
which is one per entry plus one per name or fewer.

The scan is not the whole landing,
and what the landing spends beside it sets the rest:
`index_update_ms` fell from 86,
80 and 82 ms to 45,
31 and 31 ms on shape `a`,
because the scan was about half of that update there,
while on shapes `b` and `c` the update's own records show a smaller change
(the tables of `measured-2026-12-01-select-run.out` hold every landing's `index_update_ms` and `lock_hold_ms`).
This round claims only the scan's own milliseconds and questions:
the rest of the landing is another round's business.

## The format check

`mise run //package/git-policy/cli:format:rust -- --check` printed nothing after its own command line and exited 0,
on the tree of `cf5eb91b73`,
which is the tree the last commit of this round changed and nothing after it did.
Before that run the same task rewrote one line,
`a_change_list_of_a_file_a_directory_a_prefix_an_absent_and_a_repeated_name_resets_what_git_resets`,
whose signature stood past the line the root `rustfmt.toml` allows,
so it is now one break longer,
and no other file of this round's Rust changed.
Both runs' whole output is kept as `format-2026-12-01T1755-write.txt` and `format-2026-12-01T1757-check.txt`
in the run's scratch folder.

## The checks on the rented machine

Every call below ran on the round's one machine and pushed this worktree's tree to it,
with its whole output kept in the run's scratch folder.
The tree they ran on is the merge of `origin/main` at `c0809408c7` into this branch (`2f0023e6f9`),
and the last test call ran before the format task's one reflow,
whose only effect on the compile is a test signature's line break:

- `native:rented:check` at 2026-12-01T17:30,
  `Finished dev profile` in 1m 26s,
  5,129 MiB at its highest;
- `native:rented:clippy` at 2026-12-01T17:35,
  `Finished dev profile` in 1m 37s,
  clean under `-D warnings`,
  6,162 MiB at its highest;
- `native:rented:test` with the `index_reset` and `source_guard` filters at 2026-12-01T17:41,
  `191/365 tests run: 190 passed, 1 failed`,
  which stopped that run at the failure;
  the run repeated with `--no-fail-fast` at 2026-12-01T17:50,
  `365 tests run: 364 passed, 1 failed, 11722 skipped`,
  7,544 MiB at its highest.

The one failure is another round's control and not this one's:
`source_guard::every_test_wait_is_bounded_tests::every_test_wait_is_bounded`,
whose message names a wait its ledger does not hold at `worktree/worktree_process_mount_namespace_tests.rs:379`,
and that file was last changed on `main` by `5dd869a073` at 13:43 today,
which this merge brought in.
This round changed no file under `worktree/` and no ledger line.
Every control of this round's passes:
the two selection controls,
the landing control,
and the whole `index_reset` family,
which is 102 of 102 in its own earlier run on the tree of `28c6e467c7`.
The failing control is reported here and not mended:
another round owns that file.

A final `native:rented:check` ran on the tree of `cf5eb91b73` after the reflow and passed,
and then the machine was destroyed.

## What was not verified, and why

- **The change list ten times as long was not measured,
  and no after-figure for it exists.**
  It is refused by `walk_pair` before the scan,
  as the section above says,
  and this round did not change that walk.
  Which line of `walk_pair` refuses 41,000 entries is not found,
  and a follow-up owes it.
- **The selected set is compared with the rule it replaces on two shapes,
  and with `git reset` on one landing,
  and not on a landing of every shape.**
  The unit control reads six entries and five names,
  which hold each kind the brief lists.
  The landing control reads a fixture whose first commit holds `a`,
  `a.txt`,
  `ab/c`,
  `d/x`,
  `d/y` and `z`.
  A landing of 4,098 entries was not compared path by path with the rule;
  its scan's answer is compared by the differential controls of `index_reset_file_tests.rs`,
  which run every case of that file on both routes.
- **The old rule's answer over 41,000 names was not checked against the one pass.**
  The one-pass rule was matched against the rule of every entry against every name on 20,000 random cases of paths
  and names over the alphabet `a`,
  `b` and `/`,
  in a model written here and not in the crate,
  which is a model and not a run.
- **The 24.4 seconds the first long shape spent inside its lock are Git's own reset's,
  and not this crate's.**
  The figure is context for why the shape was replaced,
  and nothing in this round claims it.
- **A machine's own load was not measured beside the two arms.**
  The spread of one build against itself (ratios 0.8453 to 1.1964) is what the round uses for its floor,
  and it is the only reading of that load this round has.

## What this round chose that the brief did not decide

- **Where the selection lives:
  a sibling file of the same folder.**
Taken:
`package/git-policy/cli/src/native/index/index_reset_selection.rs` with its controls beside it,
because `index_reset.rs` was already at the line limit the package's linter enforces,
and the round's own first attempt at 329 code lines was refused with `rust/max-lines`.
The way not taken is a selection written inside `index_reset.rs`,
which costs a split of another concern out of that file first,
and moves a reader away from the rule the reset applies.
- **The names are put in path order inside the selection,
  not by its callers.**
Taken:
`selected_paths` builds a borrowed slice per name and sorts only when the list is not already sorted,
because two of the three `IndexPaths` shapes hand it unsorted names,
and a caller precondition would turn a forgotten sort into a wrong selection rather than a slow one.
The way not taken is `names: &[Vec<u8>]` documented as sorted,
which costs nothing at run time and risks a silent wrong answer from the one route that forgets.
- **The counted event is one name asked about one entry's path,
  not one byte compared.**
Taken:
`place_of` asks the counter once per question,
so the count is the growth the issue names.
The way not taken is a byte comparison count,
which needs a counter inside each comparison and reports a number no reader can check against a list length.
- **The counter is a test build's,
  and the release executable counts nothing.**
Taken:
`selection_questions` and `note_selection_question` are `#[cfg(test)]`,
with a no-op release half,
exactly as the walk's `walk_work` is.
The way not taken is an atomic counter in every release build,
which costs one atomic add per question for a number no shipped path reads.
- **The measurement build is a patch,
  never a commit.**
Taken:
two patches in the evidence folder add the counter and the printed line,
and the second puts the old rule back,
so the two builds differ in the selection alone.
The way not taken is measurement code behind a feature in the crate,
which puts a print on the service's standard error in a shipped build.
- **The scan's own time is measured inside the release build,
  not by a stopwatch over the command.**
Taken:
each build prints the selection's own milliseconds and its questions per landing.
The way not taken is timing the whole commit and subtracting a second run's,
which cannot separate the selection from the proof and the write.

## What was not run, and why

- `native:rented:test:binary`:
this round changed no line the executable's own target reaches,
and that target was not run.
- The whole library's `native:rented:test` with no filter:
not run;
the `index_reset` family and the whole `source_guard` module were run on the merged tree instead,
and the two controls the package's guide says a rented machine cannot run were not run anywhere.
- `cargo fmt --check` on the machine:
the format check runs on this workstation,
because `rustfmt` compiles nothing,
and its exit status is in the section above.
- The release of the crate:
not run,
and none is asked for.
- A mutation campaign:
paused by the project's rules,
and none was run.

## Processes, units, containers and guests

The round's one machine was `wc-r1`,
made by the round's first `native:rented:check`,
and destroyed by `mise run //package/git-policy/cli:native:rented:destroy -- wc-r1`,
whose answer was `'wc-r1' is destroyed and nothing of it is left`,
and whose log the clock last wrote at 2026-12-01T18:07:29-05:00.
The listing the round's prefix is read with,
`mise exec -- mvm --backend ovh list --prefix wc-`,
answered `no VM begins this round's prefix`,
and the clock last wrote its file at 2026-12-01T18:08:39-05:00,
which is the last thing this round asked the provider.

No container was started,
and no unit of this round's stands:
every call ran as `systemd-run --user --scope --slice=agent-work.slice` with its own caps,
and a scope ends with the call that made it.
No process of this round's is running,
and the two services the measurement started were stopped by the script that started them,
waiting for each to end.

Unapproved and non-final:
the owner declares completion,
and this page,
its evidence folder and the branch's commits are what the round leaves for that reading.
