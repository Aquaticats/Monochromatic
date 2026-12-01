# cargo-shadow: what the match against the record of mount points costs, and what bounds the record

**Unapproved and non-final.**
The owner declares completion.
The round's branch is
`perf/cargo-shadow-cli-what-matching-a-path-against-the-record-of-mount-points-costs-is-measured-and-the-record-does-not-grow-without-end`,
made from `main` at `aef91246e6` and merged with `origin/main` three times at the end of the round
(section 7).

The logs,
the harness source,
the fixtures and the rendered pages this record names by a `keep/` path
lived in a scratch folder,
`${HOME}/temp/agent/cargo-shadow-cli-what-matching-a-path-against-the-record-of-mount-points-costs-is-measured-and-the-record-does-not-grow-without-end-scratch/keep`,
which expires a day after its last change;
nothing a number here rests on is only there,
because every run of both arms is in `the-cost-of-the-mount-match-measured-2026-12-01.tsv` and the
page beside it.

## What became of the two changes this round made

The bound and the line shape this round built were withdrawn before any release carried them.
A Claude Sonnet reader read the merge against the owner's bar for turning the cleanup service on and
found that dropping a line is a removal the bar counts,
that the reason written beside the figure was inverted,
that the seven-day figure carried no measurement of its own,
and that `0.1.5-alpha.27` to `0.1.5-alpha.29` take the second of the new line shape as part of the path,
so a line the newer copy wrote names nothing to an older copy on the same state directory.
The session took the drop and the shape back and kept the lookup mend
(`doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md`,
section "The mount record's seven-day drop in `cargo-shadow`:
what the session takes,
with the owner's veto open").
So sections 4 and 10 below describe what this round built and why,
and each carries a note of what stands today;
the measurement in sections 2 and 3 is what the lookup mend is kept for,
and nothing in it changed.

## 1. What was read, and what the read claims

Read whole in the worktree:
`package/pi-shared/subagent-driver/doc/rules-every-pi-brief-carries.md`;
finding M-4 of `package/cargo-shadow/cli/doc/second-pass-read-of-0.1.5-alpha.29-of-2026-12-01.md`,
with the read's "Not verified" and "Side effects" sections;
`.agents/skills/dum-dum-non-ts/SKILL.md`;
`src/lean_mounts.rs`,
`src/lean_mounts/absence.rs`,
`src/lean_mounts/one_folder_in_two_spellings.rs`,
`src/lean_mounts/remembered_mount_points.rs`,
`src/lean_mounts/declared_and_mounted.rs` and their tests;
the README's two places on the record (2185 to 2300 and 2855 to 2875);
`doc/how-a-pass-tells-a-file-system-that-is-not-mounted.md`.

M-4 says in its own words that "the spelling match scans a record that never shrinks,
and its cost was
not measured",
that "The cost per question is ancestors times names times two allocating lookups",
and it marks itself "read the code;
the size of this account's record and the cost were not measured".
The read's "Not verified" section repeats that nothing was run for any of H-1 to M-4.
This round reproduced it before changing anything (section 2).

The record M-4 names is `lean-mount-points` in this tool's state directory.
On this account on
2026-12-01 it held 40 mount points:
`wc -l /home/user/.local/state/cargo-shadow/lean-mount-points`
printed 41,
the header line and one line a mount point,
and those are the 40 distinct mount points of
`/proc/self/mountinfo` on the same day (`awk '{print $5}' /proc/self/mountinfo | sort -u | wc -l`
printed 40).

## 2. Step 1: the measurement, and step 2: is it inside the spread

### What was timed

The pass's own question,
`MountTable::absence_of`,
over fixture trees,
in one process a run,
which is the shape of a pass:
one table,
thousands of questions,
one process.

- `alpha28`:
  the tag `monochromatic-cargo-shadow-v0.1.5-alpha.28`,
  the release before the spelling
  match;
- `alpha29`:
  the crate at this branch's first commit,
  which is `main`,
  the release `0.1.5-alpha.29`
  whose match M-4 read;
- `fixed`:
  this branch.

All three expose the same public surface (`MountTable::from_parts`,
`MountTable::absence_of`,
`DeclaredMounts::Names(Vec<PathBuf>)`),
so one harness source file,
`src/bin/match-cost.rs`,
copied unchanged into each tree,
times all three.
Each arm is the crate's own release build
(`/usr/bin/cargo build --release --bin match-cost`) with the harness added,
and the measured work is
inside the library.

The fixtures,
built by `fixtures/make-fixture.ts` in the scratch folder,
which reads this machine's
mount table and makes trees of its own:

- `fixtures/pass`:
  4,000 tree folders,
  one question each:
  a third about a folder that is there,
  a third about a dependency file's lead that is gone,
  a third about a workspace that is not there;
- `fixtures/world`:
  the same shape with 400 questions;
- `mounted.tsv`:
  this machine's 40 mount points from `/proc/self/mountinfo`;
- `declared.tsv`:
  empty,
  because this machine's `/etc/fstab` names two rows and a register that names
  a folder ends a walk early;
- `record-40.tsv`:
  those 40 mount points,
  the size this account's own record holds;
- `record-4000.tsv`:
  those 40 and 3,960 mount points shaped like the overlay `merged` folders
  container runs leave.

Every run started in its own scope,
`systemd-run --user --scope --slice=agent-work.slice`,
with `MemoryMax=4G`,
`CPUQuota=200%`,
`TasksMax=256`,
`IOWeight=1` and `RuntimeMaxSec=900`.
Both arms of a
round ran one after the other,
so both met the same host state.

### The numbers

A pass of 4,000 questions,
one process,
five rounds,
`fixed` against `alpha28`,
measured twice:
once with this round's change alone (`keep/pass-cost-top-down-resolution-2026-12-01.log`),
and once after
the merge with `origin/main` at `402c10f8d2`,
which brought another round's change into the same walk
(`keep/pass-cost-after-the-merge-2026-12-01.log`).
The second is the branch's number.

After the merge:

- record of 40 mount points:
  `alpha28` 49.1,
  49.7,
  50.4,
  52.3,
  478.7 µs a question (197 to 209 ms a
  pass);
  `fixed` 41.3,
  43.8,
  45.7,
  46.2,
  47.4 µs (165 to 190 ms a pass,
  spread 1.15);
  the ratio of a
  pass is 0.086 to 0.954 round by round,
  **0.892 as the median**.
  The 478.7 µs run is the first run of
  that round,
  9.7 times the next value of the same arm,
  on a fixture the page cache had not seen;
  it is reported,
  not dropped,
  and it is what reaches down to 0.086;
- record of 4,000 mount points:
  `alpha28` 1,419.5,
  1,423.1,
  1,450.5,
  1,451.0,
  1,544.5 µs (5.68 to
  6.18 s a pass,
  spread 1.09);
  `fixed` 40.6,
  41.4,
  44.1,
  44.3,
  50.1 µs (162 to 200 ms a pass,
  spread 1.23);
  the ratio is 0.029 to 0.035,
  **0.029 as the median**.

Before the merge,
with this round's change alone:
record of 40 `alpha28` 41.8 to 52.0 µs against
`fixed` 34.1 to 37.3 µs (0.72 to 0.84,
median 0.80);
record of 4,000 `alpha28` 1,443.0 to 1,484.1 µs
against `fixed` 36.8 to 42.0 µs (0.025 to 0.029,
median 0.026).
So the other round's change costs
about a tenth of a question at the account's record and an eighth at the large one,
and the branch is
faster than the release before the spelling match at both sizes.

The release as it stands,
`alpha29` against `alpha28`,
400 questions a run,
three rounds (`keep/match-cost-2026-12-01.log`):

- record of 40:
  `alpha28` 43.0,
  46.8,
  45.1 µs;
  `alpha29` 1,520.3,
  1,816.7,
  1,535.7 µs;
  ratio 34.1 to 38.8,
  median 35.3;
- record of 4,000:
  `alpha28` 1,548.8,
  1,375.9,
  1,512.3 µs;
  `alpha29` 93,627.6,
  93,610.9,
  95,490.7 µs;
  ratio 60.5 to 68.0,
  median 63.1.

Asked twice in one process (the price a question once the folders are known),
400 questions,
five rounds (`keep/match-cost-final-2026-12-01.log`):
record of 40 `alpha28` 41.3 to 46.5 µs against
`fixed` 18.2 to 19.9 µs;
record of 4,000 `alpha28` 1,420.2 to 1,575.8 µs against `fixed` 19.3 to
22.4 µs.

So at the record this account holds the release after the spelling match cost 35 times the release
before it,
and at a record of 4,000 it cost 63 times;
this branch costs 0.892 and 0.029 of the release
before it,
which is 40 times and 2,200 times cheaper than the release it mends.

**Step 2's test is false**,
so the code changed:
the ratio was far outside the spread of the
unchanged arm (`alpha28`'s own run-to-run spread is 1.24 at the small record and 1.03 at the large
one;
the ratio between the two releases is 34 to 38 and 60 to 68).

All three arms answered every path the same way in every run (134 present,
133 gone,
133 open over
400 questions;
1,334,
1,333,
1,333 over 4,000),
which is the control that the arms weighed the same
questions.

### Sizes

40 is measured (this account's record).
4,000 is a projection:
a pass that reads a container's mount
namespace records that container's overlay `merged` folders and per-run tmpfs mounts,
no container mounts the same folder twice,
and the release dropped no line.
No count of this account's container
runs was taken,
so where a record reaches 4,000 is arithmetic on that mechanism and not a measurement;
the page says so in its own words.

## 3. Whether code changed

Yes.
Four commits:

- `88168049d6` perf(cargo-shadow/cli):
  the match is one lookup a folder,
  and a line the record itself
  says is over is dropped;
- `439443ae13` refactor(cargo-shadow/cli):
  the walk over a path's folders and one reading's prepared
  mount points move to files of their own (`absence.rs` was 297 code lines and the walk took it to
  351,
  over `rust/max-lines` of 300);
- `331ceb8272` perf(cargo-shadow/cli):
  the spelling question is answered from two hashed sets a reading
  prepares once,
  and a folder under a known folder is resolved from its parent;
- `b8e09606cc` perf(cargo-shadow/cli):
  a folder's own spelling is answered from the folder above it,
  and the walk keeps no answer of its own;
- `bbe7f09940` docs(cargo-shadow/cli):
  the measurement page,
  its table,
  and the two places that said
  the record drops nothing;
- `9a6525bd7e` fix(cargo-shadow/cli):
  a record line written before this release is taken as seen now,
  and the two tests of the record's shape follow it (the suite found them red:
  they read the bytes of a
  line,
  which now carry a second);
- `6431fdcff7` docs(cargo-shadow/cli):
  the two imports of `absence.rs` say what the rule asks now.

What makes the match cheaper:

- each reading prepares its own lines once,
  when it is read:
  a hash set of the spellings as written and
  a hash map from the spelling each resolves to back to the line's own spelling
  (`src/lean_mounts/one_folder_in_two_spellings.rs`,
  `Spellings`;
  `src/lean_mounts/a_reading_prepared_for_the_match.rs`,
  `Reading`).
  The record is never scanned per
  ancestor again,
  and the answer is still the reading's own spelling,
  which is what the sentence a
  person reads names;
- `resolved` answers a folder from the folder above it,
  with one `lstat` to be sure the folder is no
  symbolic link,
  and asks the folder above first,
  so a path ten folders below the last folder that
  exists costs one `canonicalize` and nine `lstat`s rather than ten failing `canonicalize` calls.
  Its answers are one counted pointer each,
  so a repeat ask allocates nothing;
- the walk keeps no per-path answers:
  a map per path measured 124.0 µs a question against 37.4 µs
  without it,
  and it was the only allocation left per ancestor.

Two experiments were measured and rejected,
and each commit message says so:
a hash map for the
thread's answers (37.4 against 37.5 µs a question),
and hash sets for the readings' lines (no
better at the large record).
The sorted types stay,
with the reason beside them.

## 4. What removes an entry from the record, and the control that holds it

**This section describes what this round built,
and the code no longer holds it.**
The bound was withdrawn with the line shape it wrote,
before any release carried either,
by the decision record named at the head of this page;
what stands today is the next section's own reading of it:
`remember` removes nothing,
a line is `mount <path>`,
and a record a build of the withdrawn shape wrote is read and written back plain.
The controls this section names are gone with the rule they held,
and the controls that replaced them are named in the measurement page's section "What the record holds".

What this round built was this.

A line of `lean-mount-points` then carried the second a pass last saw a file system mounted at it:
`mount 1795348800 /home/user/.cargo/build`.

A pass drops a line when **both** hold:

- its own mount point folder is not there at all any more (`lean_identity::missing`,
  the operating system's own `NotFound`),
  so nothing can be under it that a line would keep;
- no pass has seen a file system mounted there for seven days (`MOUNT_RECORD_STALE_SECONDS`,
  which is `GRACE_SECONDS`,
  the age at which this tool removes a tree,
  so a dropped line cannot have been
  keeping a tree the age rule would keep).

Everything else stays:

- a line whose mount point folder is there,
  however long its file system is away (a dataset unmounted
  for months leaves its mount point folder and a build may have written into it);
- a line of the older shape (no second) is taken as seen now,
  and the pass writes the record again in
  its own shape,
  so an upgraded record is one pass of a shape the drop rule can weigh.
  My first version weighed such a line by the record file's own modification time,
  and the package's own suite
  showed why that is wrong:
  it compares a time the file system wrote with the pass's own clock,
  and the two are different clocks as soon as a pass counts a step of the wall clock,
  so a fixture whose clock
  is ahead of the machine's dropped every older line at once;
- a pass that saw nothing new still writes nothing:
  a line's second is written down again only once it
  is a day old (`MOUNT_RECORD_STAMP_REFRESH_SECONDS`),
  which is what keeps the drop bounded while the
  file's own time still tells a change of state from an ordinary pass;
- a record this pass cannot read is still not overwritten,
  and one line names it.

The pass says one line when it drops a line:
how many,
that each names a folder that is not there any
more and that no pass has seen mounted for seven days,
so a path a ledger names below one of them reads
as gone,
that a mount point whose folder is there keeps its line however long its file system is away,
and that mounting one of these folders and running a pass adds its line again.

The controls,
in `src/lean_mounts/remembered_mount_points_tests.rs`:

- `a_line_whose_folder_is_gone_and_that_no_pass_saw_mounted_for_the_stale_period_is_dropped` (red
  before the drop existed,
  proved in section 6);
- `a_line_whose_folder_is_gone_and_that_a_pass_saw_mounted_inside_the_stale_period_is_kept`;
- `a_line_whose_folder_is_still_there_is_kept_however_long_its_file_system_is_away`;
- `a_line_of_the_older_shape_is_weighed_by_the_time_the_record_itself_shows`;
- `a_pass_writes_a_line_s_second_again_once_it_is_a_day_old`;
- and the earlier `a_pass_that_saw_nothing_new_leaves_the_record_as_it_was`,
  which still holds.

The README (2185 to 2300,
2855 to 2875) and
`doc/how-a-pass-tells-a-file-system-that-is-not-mounted.md` said "a pass adds the mount points it
reads and drops none" and "the record drops nothing";
this round made both say what removed a line and what that cost,
and the round that withdrew the bound put both back to what is true:
the record only grows,
and a person removes a line when nothing will be mounted there again.

### The one fault the second merge brought, and its mending

The merge of `origin/main` at `5f3ef45ebf` (the tenth commit of that round after the first merge)
added a guard that no lean source weighs an age against the raw wall clock.
It is red on this branch:
`lean_no_recursion_tests::no_lean_source_weighs_an_age_against_the_raw_wall_clock` named
`src/lean_mounts.rs` for calling `crate::lean_identity::now_seconds()`,
which this round's
`read_apart(state, now)` took as the second a line of the older shape is stamped with,
while `remember` weighs that same second against `crate::lean_clock::pass_now()`.
A clock standing ahead would have
stamped the line ahead of the pass weighing it,
and the line would have stayed until the step was put
back.
The call is `pass_now()` now,
the reasoning is written beside it,
and the guard is green
(`11 tests run: 11 passed` for the guard and the record's own eleven,
`6c2f32bb3a`).

## 5. The page

`package/cargo-shadow/cli/doc/the-cost-of-the-mount-match-measured-2026-12-01.md`,
with every run of it in
`package/cargo-shadow/cli/doc/the-cost-of-the-mount-match-measured-2026-12-01.tsv`
(76 rows of numbers,
one a repetition:
36 in the release series,
20 in this branch's series of 400
questions a run,
and 10 in each of the two pass series).

The page also records what it does not say:
the 4,000-entry record is a projection,
the fixture's folders are made by the round,
the host was busy so the ratio is given with each arm's spread,
and the harness is not part of the crate.

## 6. Tasks run, and what their output said

Every task ran in its own scope with the limits the brief names.

- `mise run //package/cargo-shadow/cli:lint:types` is not this package's task;
  the package has
  `lint` (`cargo check`) and `lint:clippy` (`cargo clippy --release --all-targets -- --deny warnings`).
  Both were run and both were clean:
  `Checking monochromatic-cargo-shadow v0.1.5-alpha.29`,
  then `Finished release profile`.
- `mise run //package/cargo-shadow/cli:test` (`cargo nextest run --release`),
  each read from its own
  `Summary` line:
  before the first merge `1328 tests run: 1328 passed, 27 skipped` (120.1 s);
  after it `1336 tests run: 1336 passed, 27 skipped` (101.3 s);
  whose last 30 lines are
  `keep/the-whole-suite-of-the-final-branch-2026-12-01.log`;
  then,
  at `b3c3cf1b52` after the second
  merge,
  `1346 tests run: 1345 passed, 1 failed`,
  the failure being the clock guard this round's
  `read_remembered` broke,
  quoted under the heading of its second merge above;
  and after the mending
  and a third merge with `origin/main` at `74171c4454`,
  `1349 tests run: 1349 passed, 27 skipped`
  (102.1 s),
  whose `Summary` line and last lines are
  `keep/the-whole-suite-after-the-third-merge-2026-12-01.log`.
  Every line names the test's own binary and
  name (`monochromatic-cargo-shadow::lean`,
  `monochromatic-cargo-shadow::shim`,
  `monochromatic-cargo-shadow::a_mount_point_that_holds_a_stray_file_is_not_read_as_gone_once_a_pass_saw_it_mounted`),
  and the two tests the first full run found red are named below.
- `cargo nextest run --lib -E "test(lean_mounts)"` on its own,
  after the last change:
  `47 tests run:
  47 passed, 1241 skipped`.
- The red-before control:
  with the drop loop removed from `remembered_mount_points.rs` in a copy of the
  tree (never in the worktree) and the crate built there,
  `cargo nextest run --lib -E
  'test(remembered_mount_points)'` answered `10 tests run: 8 passed, 2 failed, 1278 skipped`:
  `a_line_whose_folder_is_gone_and_that_no_pass_saw_mounted_for_the_stale_period_is_dropped`
  (panicked at `left: 0, right: 1` where the pass should have said one line went) and
  `a_line_of_the_older_shape_is_taken_as_seen_now_and_written_in_this_pass_s_shape`.
  Both pass here.
  The log is `keep/the-drop-control-red-without-the-drop-2026-12-01.log`.
- The first full suite of the branch found two tests red,
  and both were the shape of the record's line
  and not the rule:
  `a_mount_point_that_holds_a_stray_file_is_not_read_as_gone_once_a_pass_saw_it_mounted` looked for the
  bytes `mount <path>` in the record,
  and `a_pass_keeps_the_mount_points_it_reads_and_prints_the_note_of_a_record_it_could_not_read` took the
  rest of a line as the folder.
  Both were mended in `9a6525bd7e`,
  and the suite then ran green.
- The repository linter,
  from the worktree's root,
  on every file this branch changes
  (`/home/user/Monochromatic/.cache/toolchain-bin/monochromatic-lint`):
  no finding on any line this
  branch wrote.
  `rust/avoidable-closure` cannot run at all here
  (`core/processing-failure`:
  `cargo dylint exited with 1`,
  the compiler refusing
  `dylint_linting 6.4.0` with `error[E0603]: enum ErrorOutputType is private`),
  which is the state
  recorded on 2026-11-30 in
  `doc/troubleshooting/dylint-linting-does-not-build-against-the-locked-nightly.md`;
  the lock pins
  `nightly-2026-11-30` and the linter's finding is about that,
  not about these files.
  Seen for what it
  is:
  running the repository task `mise run lint:monochromatic-lint -- package/cargo-shadow/cli` stops
  in that crate's build,
  before it reads a file,
  so the same refusal meets every package on this
  machine.
  Two `markdown/semantic-line-breaks-at-no-boundary` warnings stand in
  `doc/how-a-pass-tells-a-file-system-that-is-not-mounted.md` on lines this branch did not write,
  and one in `src/lean_mounts/declared_and_mounted.rs` on the module doc's `awk` sentence,
  likewise pre-existing.
- `pandoc --from=gfm --to=html5` over the three Markdown files this branch changes
  (`README.md`,
  `doc/how-a-pass-tells-a-file-system-that-is-not-mounted.md`,
  `doc/the-cost-of-the-mount-match-measured-2026-12-01.md`),
  and each was read as rendered text:
  the page's headings,
  its lists of numbers and its note on the outlier read as written;
  the doc's record
  paragraph reads as one piece;
  the README's record bullet and its H-2 decision paragraph stand side by
  side without a seam.
  The rendered files are in the scratch folder
  (`rendered-page-final.html`,
  `rendered-how-a-pass-final.html`).

## 7. What this work rests on

`main` at `aef91246e6` when the worktree was made,
and `origin/main` merged three times at the end of
the round with plain `git merge origin/main`:
`402c10f8d2`,
`5f3ef45ebf` and `74171c4454`.
The merges were clean but for `README.md`,
`absence.rs` and `one_folder_in_two_spellings.rs` in the first,
where Git's own word-level resolution kept both sides' sentences.

The merge brought two changes of other rounds into the same files,
and both were kept:

- H-2 of the same read:
  the folders a path is asked about are taken under the spelling the path was
  given and under the spelling its links lead to (`ancestors_under_every_spelling` in
  `one_folder_in_two_spellings.rs`,
  which the walk takes for each of its three lists),
  and the two
  nearest-entry questions moved to `the_nearest_entry_that_is_there.rs`.
  The walk's three calls keep
  both spellings and still ask through the prepared `Spellings`,
  so the two changes compose:
  the prepared maps are keyed by the spellings the list hands in.
- `same_folder` and the registering `named_point` are gone with my change,
  since the prepared
  `Spellings::named_point` answers the same question without a scan per line;
  the tests of the two
  spellings ask through a prepared reading (`naming`,
  `named`) instead.
- the merge's README conflict took their text and mine side by side,
  and the record's paragraph now
  says both what H-2's decision added and what drops a line.

## 8. What I did not verify, and why

- The 4,000-mount-point record is a projection,
  not a size this account holds;
  no count of container
  runs was taken and no listing of this machine's containers was made.
- The fixture trees are folders this round made,
  not real build trees.
  The question reads no tree
  contents,
  but a real pass also lists trees and reads ledgers,
  and none of that is in these numbers.
- No real pass of the built binary was run against this machine's own state directory:
  that needs a
  user manager,
  units and a real mount table,
  and this round may start none of those.
  The harness asks
  the same question through the same public entry point.
- Whether a real account's record grows to 4,000,
  and how fast,
  is not measured.
- `rust/avoidable-closure` did not run here (section 6),
  so no closure finding about this branch is
  claimed either way.
- The record's new line shape was not exercised against a record written by the installed release on
  this machine:
  the account's own record is only read,
  never written,
  by a run.
  The older-shape case is
  a control over a fixture file whose modification time the control sets.

## 9. What I did not run, and why

- No container,
  no guest,
  no `mvm`,
  and nothing that mounts.
- No `systemctl`/`systemd-run` on any unit this round did not start,
  and no system manager request.
- No `mise run toolchain:install`,
  no `pnpm install`,
  no editor,
  no release and no workflow dispatch.
  A release of this branch is the owner's to start;
  the branch is pushed and the page is in it.
  The package's `build`,
  `package`,
  `publish:dry-run` and `release` tasks were not run:
  nothing here needs a
  built release binary,
  and a publish is not this round's to make.

## 10. What I chose that the brief did not decide

Both choices below were withdrawn with the rule they were about,
and they stand here as what this round chose.

- **The bound's length is seven days** (`GRACE_SECONDS`),
  not a new number:
  the record cannot be
  keeping a tree the age rule would keep,
  and the age rule's own reason is a measurement of
  2026-11-07.
  The way not taken:
  a bound on the number of lines,
  or a shorter grace.
  A count of lines
  cannot know which lines matter (a container's overlay folder and a detached dataset's mount point
  look alike),
  and a shorter grace would drop a line while the trees under it are still kept;
  both cost removal the crate forbids.
  Nothing stands beside the seven days today:
  a reader of the merge found the reason inverted,
  because a line keeps exactly the trees the age rule would otherwise remove,
  and `MOUNT_RECORD_STALE_SECONDS` is gone from `src/lean_policy.rs`.
- **A line's second is rewritten at most once a day**,
  so a pass that saw nothing new still writes
  nothing (the property the package already held),
  at the price of dropping a line six to seven days after the last pass that saw it.
  No line carries a second today,
  and `MOUNT_RECORD_STAMP_REFRESH_SECONDS` is gone with the rule.
- **The record keeps `Names(Vec<PathBuf>)`** rather than carrying the prepared spellings,
  so the module's public surface is unchanged;
  the preparation lives in `MountTable`.
- **The harness is not committed**:
  it is a measurement tool,
  not part of the crate,
  and the page says
  how to write it again.

## 11. Nothing of this round is left running

- No process of this round is left:
  a sweep of every process of the account for one whose working
  folder is this worktree found none (a `readlink /proc/<pid>/cwd` over the account's processes).
- Two `run-*.scope` units whose command is `mise run //package/cargo-shadow/cli:test` are running at
  08:35:21 and 08:38:03,
  which is after this round's last suite ended,
  and no process of either has this
  worktree as its folder:
  they belong to another round and this round did not touch them.
- Every scope this round started ended with its command;
  the last three were the linter,
  `cargo clippy` and the suite,
  and each printed its own result.
- The scratch folder is 241 MiB,
  of which the arms (four exports of the crate and their shared build
  cache),
  the fixtures (24,000 folders of three trees) and the logs sit outside `keep/`.
  `keep/` holds the report,
  the four measurement logs,
  the red control's log,
  the suite's summary,
  the table the page
  cites,
  the harness source,
  the fixture script and the two rendered pages,
  and the launcher deletes the
  rest when the run ends.
