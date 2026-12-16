# A linked worktree's index second no longer decides the report of a run

The control
`subvolume::subvolume_index_files::parallel_tests::the_lines_of_a_run_are_the_ones_recorded_before_the_step`,
asks one report of a refresh over a checkout and the three linked worktrees inside it:
the checkout's own index first,
then each worktree's by path,
and the number of entries each rewrite made.
It was green in a run of its own module and red twice in whole library runs,
because the stat state it read was written by `git worktree add` and by the clock,
rather than by its fixture.
This branch writes that state in the fixture,
so the report is the same on every run.

Unapproved and non-final:
the owner declares completion.

## What a whole library run read

A whole library run at tip `2e84212f35` failed it with
`worktrees/w2/index: 3 of 7 entries refreshed` against the recorded `0 of 7`,
at the assertion whose message is "the report of a run is no longer the one recorded before this step".
Another round reported a whole library run at commit `ecb93e193a` that read a `w1` index as `6 of 7`;
no kept log of that run stands.
The session's survey of this machine's kept logs counted 136 runs that pass the control,
and 2 that fail it,
both of them whole runs.
Those two readings are the session's account of its own logs;
the mechanism below is read from the code and measured here.

## The cause, with file and line

An entry of an index is counted by a refresh only when the file it records is provably older
than the index file itself.
`rewrite_index_stat_with` in `subvolume/subvolume_index.rs` skips an entry whose stored
modification second is not older than the index file's own second:
the rule is `stored_seconds >= index_seconds`,
at lines 171 to 175.
The same function counts each entry it rewrites,
which is `updated += 1` at line 211,
and leaves the empty file out before either rule sees it,
which is `stored_size == 0` at line 165.
The index file's own second is what the refresh reads from it,
at `subvolume/subvolume_index_files.rs` line 203.

The checkout's own index is decided by the fixture.
`make_checkout` at `subvolume/subvolume_test_support_fixtures.rs` line 117 writes its files,
backdates them a quarter of an hour (`backdate`,
line 53),
and only then stages and commits them,
so every entry is provably older than the index and only the empty file is left out.
That is why its line always read `6 of 7`.

A linked worktree's index was not decided by the fixture.
`git worktree add` writes that index in the same act as the files it checks out,
so which side of a wall-clock second each of the two writings falls on is the clock's choice.
When the second is the same for both,
every entry is as new as the index:
all of them are racy,
a refresh finds nothing to rewrite,
and the line reads the recorded `0 of 7`.
When the boundary falls between the writings,
the entries written before it are strictly older,
and a refresh counts them:
`6 of 7` when every countable file fell before it,
and `3 of 7` when three did.
A whole library run on a loaded machine can cross that boundary:
a merge owner's search of the kept logs found one real red of this control in 412 whole library runs;
the 15 kept runs of the module alone pass it.

The fixture module already knew this state,
and its remedy,
for another fixture.
`checkout_moved_behind_a_link` backdates a worktree's files and refreshes its index,
and says why at line 217:
"The worktree's tracked files are old and its index is fresh,
so it is quiet."
The package's record of the same class of defect in another fixture is
`git-policy-cli-a-fault-trace-sweep-counts-one-thread-and-a-racy-index-changes-the-route.md`,
in its section "The racy index changes the route as well".

## Measured with plain Git and no build of the crate

`probe-the-second-and-the-count.py` beside this page makes the fixture's checkout with real Git,
adds the same three linked worktrees,
and reads each index with `git ls-files --debug` and `git ls-files --stage`,
beside the index file's own second,
which is exactly what the refresh reads.
Its output is `the-second-and-the-count-measured-with-plain-git.txt` beside this page.
On one workstation it read:

- the checkout's own index:
  `6 of 7`;
- each worktree's index as `git worktree add` left it:
  `0 of 7`,
  every countable entry racy;
- the whole-add boundary,
  planted:
  `6 of 7`,
  the shape another round reported at `ecb93e193a`,
  of which no kept log stands;
- the three-file boundary,
  planted:
  `3 of 7`,
  the count the whole run at `2e84212f35` met in one worktree,
  `w2`;
- the fixture's own state,
  three rounds a second apart:
  `6 of 7` each time.

Every second the probe writes is a quarter of an hour before the clock,
so its counts do not depend on how fast the machine ran.

## The state this branch writes

The fixture now writes every linked worktree's index a quarter of an hour after its files:
`settle_every_index` in `subvolume/subvolume_index_parallel_tests.rs` does it,
with the module's own `backdate` for the files,
and with `git update-index --refresh` for the index.
Every entry of every index is therefore provably older than its index:
no entry is racy by chance,
the rule that already decided the checkout's own index decides this one,
and the count each line carries is `6 of 7`,
the empty file being the one a rewrite never counts.

Why this state is exact:
the margin is a quarter of an hour rather than the second a clock crosses,
so no machine's speed can move a second of it;
the files' own modification times still equal the entries' stored ones,
so the refresh's own comparison (`same_time`) holds,
and the entries are rewritten rather than skipped;
and the empty file is left out by its stored size,
which no state of the clock changes.

The ways not taken:

- wait the second out and force the index,
  with `git update-index --force-write-index`,
  which is the recorded remedy's own route.
  It needs a wall-clock wait inside a fixture twelve controls call,
  it needs a bound of its own under `source_guard::every_test_wait_is_bounded`,
  and its margin is one second where this one is a quarter of an hour.
- put every index before its entries,
  so every entry is racy,
  every line reads `0 of 7`,
  and main's recorded count stays.
  It costs what the control is for:
  every worktree line would then be independent of the rewrite,
  so a rewrite that counted nothing would still produce it,
  and only the checkout's line would hold the rewrite's evidence.

`CHECKOUT_ENTRIES_REFRESHED` and `LINKED_ENTRIES_REFRESHED` are both the same number:
`TRACKED_FILES_IN_THE_FIXTURE_CHECKOUT - 1`,
and each doc comment beside them names what writes that state,
so a legitimate change to the fixture or to the rewrite breaks the controls that name them.

## What the controls prove now

`the_lines_of_a_run_are_the_ones_recorded_before_the_step` still asks the report line for line:
the checkout's index first,
then each worktree's by path,
then the count in each line.
Its expectation is now the state the fixture writes,
rather than the state a quiet clock left.

Two controls plant the two boundaries a whole library run met,
before the fixture settles the indexes,
and then ask the same report.
They are `the_lines_of_a_run_are_the_ones_recorded_after_the_whole_add_crossed_a_second`,
and `the_lines_of_a_run_are_the_ones_recorded_after_three_files_fell_in_the_earlier_second`.
Both were red at the recorded-lines assertion before the settling existed,
which is the log `the-two-planted-controls-red-before-the-fixture-settled-every-index.txt` beside this page.

`a_boundary_with_no_settling_moves_the_report` is the reading's own proof:
it plants the three-file boundary and takes the settling out,
and the report it reads is `3 of 7`,
which differs from the recorded lines.
The other planted boundary,
the whole-add one,
cannot be told apart from the settled fixture,
because `6 of 7` is the count the settled fixture itself reports.
That is what rule `QPC` in `AGENTS.md` asks a probe to show,
and the three-file boundary is the one that can show it.
With the plant itself taken out for one run this control is red at its own assertion,
which is the log `the-positive-control-red-with-the-plant-taken-out.txt` beside this page.

The control still proves what it proved before.
The racy rule of `subvolume_index.rs` is unchanged,
the refresh's own behaviour is unchanged,
and neither of those two files is touched by this branch.

## What was not verified

The count of runs that met the control red is the session's survey of its own logs,
and not a measurement this branch took.
The two historical readings are named as the session's account,
and no log of them is kept here.
The greens and reds of this branch's own runs are in the round's report,
and in the commit message that lands this page,
rather than in this folder.
