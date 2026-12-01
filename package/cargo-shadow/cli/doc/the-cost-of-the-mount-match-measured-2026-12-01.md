# What a pass's match against the record of mount points costs

**Unapproved and non-final.**
The owner declares completion.
Measured on 2026-12-01 on this workstation,
by the round whose branch is
`perf/cargo-shadow-cli-what-matching-a-path-against-the-record-of-mount-points-costs-is-measured-and-the-record-does-not-grow-without-end`.
The numbers are in `the-cost-of-the-mount-match-measured-2026-12-01.tsv`,
every run of the logs below,
one row a repetition.
The bound that branch built was withdrawn by a later round before any release carried it,
and its record is `the-round-that-measured-the-mount-match-and-bounded-the-record-2026-12-01.md`;
nothing measured here changed with that withdrawal,
because the lookup mend is what the numbers are about.

## The finding this answers

The second-pass read of `0.1.5-alpha.29` names it as M-4
(`second-pass-read-of-0.1.5-alpha.29-of-2026-12-01.md`):
the spelling match scans a record that never shrinks,
with a lookup that allocates for each ancestor and each name,
and no measurement of its cost is cited anywhere.
The read marks itself as reasoned from code with nothing run,
so this round reproduced it before changing anything.

## What the record holds

A line of `lean-mount-points` is `mount <path>`,
one to a line,
and a pass adds the mount points of the table it read and removes no line.
The record therefore only grows:
a folder that will never hold a file system again keeps every absence below it open until a person removes its line,
and dropping a line is a person's decision about a file system the tool cannot see
(Low 4 of the second-pass read of `0.1.5-alpha.27`).
That is the state the record exists for:
a dataset unmounted for months leaves its mount point folder,
and what a build wrote into the bare mount point must not read as a folder a workspace was deleted from.

This round weighed a record that never shrinks,
so a bound on it was measured too:
the merge before this one dropped a line whose own folder was gone and that no pass had seen a file system mounted at
for seven days,
and wrote each line's last sighting into it.
That bound was withdrawn before a release carried it,
with the line shape it wrote,
and the decision is in
`doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md`,
section "The mount record's seven-day drop in `cargo-shadow`:
what the session takes,
with the owner's veto open".
Whether the record is ever bounded at all is that decision's open question,
and the numbers below are what a bound would have to be weighed against:
a bound on the record is not what this page measures,
this page measures what the match costs at a record of 40 lines and at a projection of 4,000.

A record a build of the withdrawn shape wrote is read by the tool of today:
a line `mount <ten digits> <path>` names the folder after its second,
and the pass writes the whole file again as one line a folder.
The control of that is
`a_line_a_build_of_the_withdrawn_shape_wrote_names_its_folder_and_is_written_back_in_the_plain_shape`,
and the control that a line over a gone folder stays a line is
`a_line_over_a_gone_folder_and_older_than_the_bar_keeps_a_ledger_path_below_it_reading_as_a_mount_a_pass_saw`,
both in `src/lean_mounts/remembered_mount_points_tests.rs`;
`the_parser_of_the_last_published_alpha_reads_every_folder_this_writer_wrote`
holds the writer to the reader of `0.1.5-alpha.29`.

## What was timed

The pass's own question:
`MountTable::absence_of`,
over a fixture of trees and of paths under them,
with one table per process,
which is the shape of a pass.
Two arms of the same crate,
built the same way with `/usr/bin/cargo build --release`:

- the tag `monochromatic-cargo-shadow-v0.1.5-alpha.28`,
  the release before the spelling match;
- this branch,
  and for the first series its first commit,
  which is `main` and the release `0.1.5-alpha.29`.

Both arms expose the same public surface,
so one harness source file,
`src/bin/match-cost.rs`,
copied unchanged into both trees,
times both.
The harness reads the three readings from files and asks every path in order,
then prints the total and the nanoseconds a question for each repetition.

The fixture is written by a script that reads this machine's mount table and makes trees under a folder of its own:

- 4,000 tree folders for the pass series,
  each holding `package/crate/target/debug` and `package/crate/src`,
  and one question for every tree:
  a third about a folder that is there,
  a third about a dependency file's lead that is gone,
  a third about a workspace that is not there;
- the same trees with 400 questions for the first series;
- `mounted.tsv`,
  this machine's 40 mount points from `/proc/self/mountinfo`;
- an empty register,
  because this machine's `/etc/fstab` names two rows and a register that names a folder ends a walk early;
- `record-40.tsv`,
  the record of the size this account's own record holds (40 mount points,
  `wc -l` on `$XDG_STATE_HOME/cargo-shadow/lean-mount-points`:
  41 lines,
  the header and 40 mount points,
  2026-12-01);
- `record-4000.tsv`,
  the same 40 and 3,960 mount points shaped like the overlay `merged` folders container runs leave,
  which is what a record that drops nothing accumulates
  (`the-cost-of-the-mount-match-measured-2026-12-01.tsv` and the harness read them as lines of the record this crate's
  reader reads).

## How it was run

Every run is one process and one table.
Each series ran the two arms one after the other in a round,
five rounds (three in the first series),
so both arms met the same host state.
Every run started in its own scope,
`systemd-run --user --scope --slice=agent-work.slice`,
with `MemoryMax=4G`,
`CPUQuota=200%`,
`TasksMax=256`,
`IOWeight=1` and `RuntimeMaxSec=900`.

The first repetition of a run asks paths the process has not asked about before,
so it is a pass's own cost;
the later repetitions are the same paths again,
and their answer is the price a question has once the folders are known.
Both are given,
because a pass asks thousands of questions about folders it has not asked about.

## The numbers

Nanoseconds a question,
as the harness printed them,
over five runs an arm for the pass series and three for the first series,
with the spread of each arm over its own runs.

### A pass of 4,000 questions, this branch against alpha.28

Measured twice:
once with this round's change alone,
and once again after the merge with `origin/main` at `402c10f8d2`,
which brought another round's change into the same walk,
where every folder is asked about under the spelling the path was given and under the spelling its links lead to
(H-2 of the same read).
The second is the branch's own number,
and the first shows what the other round's change costs.

Record of 40 mount points (this account's own),
after the merge:

- alpha.28:
  49.1,
  49.7,
  50.4,
  52.3,
  478.7 µs (spread 9.74,
  see the note below)
- this branch:
  41.3,
  43.8,
  45.7,
  46.2,
  47.4 µs (spread 1.15)
- a pass:
  alpha.28 197 to 209 ms,
  this branch 165 to 190 ms;
- ratio of a pass,
  0.086 to 0.954 round by round,
  0.892 as the median.

Record of 4,000 mount points,
after the merge:

- alpha.28:
  1,419.5,
  1,423.1,
  1,450.5,
  1,451.0,
  1,544.5 µs (spread 1.09)
- this branch:
  40.6,
  41.4,
  44.1,
  44.3,
  50.1 µs (spread 1.23)
- a pass:
  alpha.28 5.68 to 6.18 s,
  this branch 162 to 200 ms;
- ratio of a pass,
  0.029 to 0.035 round by round,
  0.029 as the median.

Before the merge,
with this round's change alone:

- record of 40:
  alpha.28 41.8 to 52.0 µs against this branch 34.1 to 37.3 µs,
  a pass of 0.72 to 0.84,
  0.80 as the median;
- record of 4,000:
  alpha.28 1,443.0 to 1,484.1 µs against this branch 36.8 to 42.0 µs,
  a pass of 0.025 to 0.029,
  0.026 as the median.

So the other round's change costs this walk about a tenth of a question at the account's record
and about an eighth at the record of 4,000,
which is what asking a second chain of folders costs,
and the branch is still faster than the release before the spelling match at both sizes.

Note on the outlier:
the first alpha.28 run of the after-the-merge round is 478.7 µs a question,
which is 9.7 times the next value of the same arm.
It is the first run of that round,
and it reads a fixture of 4,000 trees whose folders the page cache had not seen yet;
every later run of both arms is within 1.23 of its own median.
It is reported rather than dropped,
and it is why that round's ratio spread runs down to 0.086.

### The release as it stands, alpha.29 against alpha.28

This is the cost M-4 could not see,
over 400 questions a run and three repetitions of each run.
It is 400 questions and not 4,000,
because the release's price a question at the larger record makes a pass of 4,000
37 s and the question was already answered.

Record of 40 mount points:

- alpha.28:
  43.0,
  46.8,
  45.1 µs (spread 1.09)
- alpha.29:
  1,520.3,
  1,816.7,
  1,535.7 µs (spread 1.19)
- ratio,
  34.1 to 38.8 round by round,
  35.3 as the median.

Record of 4,000 mount points:

- alpha.28:
  1,548.8,
  1,375.9,
  1,512.3 µs (spread 1.13)
- alpha.29:
  93,627.6,
  93,610.9,
  95,490.7 µs (spread 1.02)
- ratio,
  60.5 to 68.0 round by round,
  63.1 as the median.

So the release after the spelling match cost 35 times the release before it at the record this account holds,
and 63 times at a record of 4,000,
against this branch's 0.892 and 0.029 of alpha.28.

### The same paths asked twice in one process

400 questions a run and two repetitions,
five runs an arm,
which is what the path a question costs once the folders are known:

- record of 40:
  alpha.28 41.3 to 46.5 µs,
  this branch 18.2 to 19.9 µs;
- record of 4,000:
  alpha.28 1,420.2 to 1,575.8 µs,
  this branch 19.3 to 22.4 µs.

Every run of both arms answered every path the same way
(134 present,
133 gone,
133 open over 400 questions;
1,334 present,
1,333 gone,
1,333 open over 4,000),
which is the control that both arms weighed the same questions.

## What changed to make the match cheaper

- One reading of mount points is prepared once when it is read
  (`src/lean_mounts/a_reading_prepared_for_the_match.rs`,
  `src/lean_mounts/one_folder_in_two_spellings.rs`):
  a hash set of the spellings as the file wrote them,
  and a hash map from the spelling each resolves to back to the line's own spelling.
  A question is then one hash of the folder's bytes rather than a comparison with every line.
- `resolved` asks the folder above first and builds a folder's answer from its parent's,
  with one `lstat` to be sure the folder is no symbolic link,
  so a path ten folders below the last folder that exists costs one `canonicalize` and nine `lstat`s
  rather than ten failing `canonicalize` calls.
  Its own answer is one counted pointer,
  and the thread's map of answers is a hash map.
- The walk over a path's ancestors keeps no answers of its own:
  the resolve above already answers a folder once,
  and a map per path measured the same as none at 400 questions and worse at 4,000.

## What this measurement does not say

- The 4,000-mount-point record is a projection,
  not a size this account holds.
  What it rests on:
  a pass that reads a container's mount namespace records that container's overlay `merged` folders and per-run tmpfs mounts,
  no container mounts the same folder twice,
  and the release dropped no line,
  so the record grows with every one of those runs.
  The tool of today keeps no bound either,
  so that growth is unchanged.
  What it does not rest on is a count of this account's runs:
  the account's own record held 40 mount points on 2026-11-30 and on 2026-12-01,
  and no listing of container runs was taken.
  Where a record reaches 4,000 is therefore a projection and nothing here measures it.
- The fixture's folders are made by this round under its own scratch folder and are not real build trees:
  what a tree holds is not read by the question,
  and the question is what was timed.
- The host was busy with other rounds throughout,
  which is why both arms ran in the same round and the ratio is
  given with each arm's own spread rather than as an absolute time.
- The harness is not part of the crate and is not committed:
  it is one `src/bin/match-cost.rs` copied unchanged into each arm,
  reading three readings and one list of paths from files and asking every path in order,
  and a round that wants these numbers again writes that file again.
  The binary both arms ran is the crate's own release build,
  which is what a pass runs.
