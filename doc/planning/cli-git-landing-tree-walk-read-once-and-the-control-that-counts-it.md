# A landing reads the commit's tree once, not once for every changed path (issue 6744)

Unapproved and non-final:
the owner declares completion.
This is the report of the round that mended the walk,
with what was measured,
what was read,
what was chosen,
and what is open.

Worktree:
`/home/user/Monochromatic/.claude/worktrees/pi-git-policy-cli-issue-6744-a-landing-reads-the-commits-tree-once-and-not-once-for-every-changed-path`,
on the branch `fix/git-policy-cli-issue-6744-a-landing-reads-the-commits-tree-once-and-not-once-for-every-changed-path`.
The work rests on `main` at `238d7fb0e5`,
which is where the worktree was made from,
and the last merge of `origin/main` in it is `origin/main` at `19f9c00ee0`.

## The counters and the lock time before

The page's own counters,
for one landing of each of its three shapes,
were 8,192 and 8,194 and 8,397 tree reads,
16,789,504 and 16,793,603 and 17,631,617 entries parsed,
walk times of 2,517,
2,478 and 3,417 ms,
and `index_update_ms` 2,240 to 7,630 ms
(`doc/planning/cli-git-landing-index-reset-reads-every-changed-path.md`,
"Where the time goes").

This round reproduced every one of those counts on another machine,
in one round on a rented `c3-16-flex` machine on 2026-12-01,
4 passes a shape,
with a build of this branch carrying the counters and a second build carrying the walk from before the mend and the
same counters:

- `git commit -a`,
  4,096 names:
  `tree_reads=8192`,
  `tree_parsed_entries=16,789,504`,
  the walk 6,064 to 6,185 ms,
  `index_update_ms` 6,198 to 6,328,
  `lock_hold_ms` 6,204 to 6,334;
- the staged shape,
  4,097 names:
  `tree_reads=8194`,
  `tree_parsed_entries=16,793,603`,
  the walk 6,185 to 6,359 ms,
  `index_update_ms` 6,246 to 6,439;
- the record's shape,
  4,200 names:
  `tree_reads=8397`,
  `tree_parsed_entries=17,631,617`,
  the walk 6,427 to 6,584 ms,
  `index_update_ms` 6,491 to 6,648.

Both counts and both times are the page's to the digit on the counts,
and the walk is 6.1 to 6.6 seconds a landing on that machine against the 2.5 to 3.4 seconds the host of 2026-11-30
measured.
The lock time is the service's own `lock_hold_ms`,
never a stopwatch over a command:
it is within 10 ms of `index_update_ms` on every landing of the 24 this round ran,
so what the landing holds `.git/index.lock` for is the walk and the writing of the index file.

A second measurement of the time inside the lock was taken on this workstation,
against the installed release `0.6.1-alpha.57`,
whose `index_reset_tree.rs` is `main`'s:
one landing of the `-a` shape,
one pass,
`index_update_ms=2715` and `lock_hold_ms=2719`.
It is one landing and no counter,
so it is context and not a figure of this report's.

## Where the walk repeats, and why it was written that way

The repetition is three calls deep.
`tree_entries_at` in `package/git-policy/cli/src/native/index/index_reset_tree.rs` looped over the change list and
called `entries_at` once for every name.
`entries_at` started at the commit's root tree for every name and walked down that name's components,
calling `entries_of` for each tree on the way.
`entries_of` calls `ObjectDatabase::read` and `parse_tree`,
and neither keeps anything:
`read` (`src/native/repo_read/repo_read_odb.rs`) has no cache,
and `parse_tree` (`src/native/repo_read/repo_read_tree.rs`) builds a fresh vector with two vectors per entry.
A name under a directory of N entries therefore cost one read and one parse of that directory's whole tree,
and a change list of N such names cost N parses of N entries,
which is 4,096 x 4,099 = 16.8 million entries for the `-a` shape,
the number the counters report.

`git log` on the function answers why.
`577a2be1ac` (2026-11-03T09:07:51-05:00,
"perf(git-policy-cli):
update the landing's index in process instead of starting git reset") created the file in this shape,
for the command a person types,
`git reset <commit> -- <paths>`,
and its own doc line states the assumption:
"walking down the named paths reads a few small trees instead of listing a whole checkout".
For a handful of pathspecs that is true,
and a descent per name is the direct translation of what `git ls-tree <commit> -- <path>` answers.
Nothing changed the walk since except two renames and reformattings (`bb03693d34`,
`1018a46409`,
`b5afbc1c72`) and the file's split by role (`c4bbf4180a`,
2026-11-26,
"No behaviour changed").
The landing is what put the function in a shape it was not written for:
its names come from `names_of` (`index_reset_file_names_and_checksums.rs`),
one name for every changed path of the landed commit,
so the walk was quadratic in the size of a commit while being linear in a person's few pathspecs.

## The mend

`tree_entries_at` sorts the names and drops the repeats,
then descends the commit's tree once through a new `entries_below`.
That function answers every name that continues with one component from one read and one parse of that component's
tree:
`partition_point` finds the stretch of names that begins with the entry's name and a slash,
`binary_search` answers whether a name is exactly the entry's own path,
one `flatten_tree` answers a name that is a directory,
and the entry itself answers a name that is a file.
The answer is still sorted by path and de-duplicated,
so `reset_paths` and the attribute-directory read see exactly what they saw before.

Memory is the second half of the task.
The walk holds one tree's parsed entries at a time on its descent,
beside the sorted name list and the answer it builds,
so nothing grows with the count of trees the commit holds and nothing grows with the count of names beyond the list
itself.
`AGENTS.md` rule `RG2` asks a consumer of unbounded input for one linear pass:
the sort is O(names x log names),
the descent is O(entries of the trees the names need),
and the stack is the commit's depth rather than the names' count.
The way not taken is the page's own control,
a `HashMap` keyed by object name in front of `entries_of`:
it is three hunks and simpler to read,
and it measured `tree_reads=2` on 2026-11-30,
but it holds every tree it meets with two vectors per entry,
which for 4,099 entries is memory beyond the change list,
and it still clones and scans a directory's entries once per name.

The change is in commits `d226fd9250` (the walk and the control),
`cca01cf8a5` (the two closures Clippy wanted `return` in,
and the measurement's print removed from the tree) and
`f7f3c325ea` (the control's expected count derived from its own plan).

## The control, red first

`one_landing_of_a_directorys_paths_reads_that_directorys_tree_once`
(`src/native/index/index_reset_file_tests.rs`) runs one landing whose change list names 34 paths in two directories,
compares its index with `git reset` on a copy of the same repository,
and asserts the walk's own counts from a counter the code carries in a test build only
(`walk_work()` in `index_reset_tree.rs`,
counted per thread so another control's walk cannot disturb it).

The red and the green were taken in one call on the rented machine,
on two trees that differ in the walk and in nothing else:
the branch's tree with `index_reset_tree.rs` from `7a3ea8b1b0`,
which is `main`'s file before this round,
and the branch's tree.
The red is `the walk read 68 trees for 34 names`,
left 68,
right 3,
and the same control passes on the branch's tree.
Both runs are in
`doc/planning/cli-git-landing-index-reset-reads-every-changed-path-evidence/measured-2026-12-01-walk-once-red-and-green.out`,
with the counters of the measurement build printed beside the assertion.

A mistake in the control was found by the same harness and is kept as it stands:
the first version wrote the expected entry count as two constants and failed with
`the walk parsed 40 entries for 34 names`,
left 40,
right 42,
because the base fixture's `e` is a file and not a directory.
`f7f3c325ea` derives that number from the plan the scene is built with,
which is what rule `MGN` asks,
and the control has been green since.

## The measurement after, as a ratio to the unmended build

One round,
4 passes a shape,
two builds alternating which goes first in a pass,
native Git's commit of the same state as the third arm,
on one rented `c3-16-flex` machine.
Each landing's counters are on the service's standard error,
written by both builds for the measurement only,
and the lock time is the service's own `lock_hold_ms`.

- `git commit -a`,
  4,096 names:
  `tree_reads` 8,192 before and 2 after,
  `tree_parsed_entries` 16,789,504 before and 4,099 after,
  the walk 6,064 to 6,185 ms before and 3 to 4 ms after,
  `index_update_ms` 6,198 to 6,328 before and 140 to 153 after.
- the staged shape,
  4,097 names:
  8,194 and 16,793,603 and a walk of 6,185 to 6,359 ms before,
  2 and 4,099 and 3 ms after,
  `index_update_ms` 6,246 to 6,439 before and 63 to 67 after.
- the record's shape,
  4,200 names:
  8,397 and 17,631,617 and 6,427 to 6,584 ms before,
  2 and 4,202 and 3 ms after,
  `index_update_ms` 6,491 to 6,648 before and 64 to 65 after.

As a ratio of the mended landing to the unmended one in the same round,
the time inside `.git/index.lock` is

- 0.0223 to 0.0242 on the `-a` shape,
  which is 41.4 to 44.8 times shorter;
- 0.0100 to 0.0105 on the staged shape,
  which is 95.2 to 100.0 times shorter;
- 0.0096 to 0.0100 on the record's shape,
  which is 99.9 to 103.9 times shorter.

The walk's own ratio is 0.0005 to 0.0006 on the `-a` shape and about 0.0005 on the other two,
which is 1,546 to 2,054 times shorter and 2,062 to 2,195 times shorter.
The whole wrapped command falls from 7,936 to 8,123 ms to 1,901 to 2,006 ms on the `-a` shape,
from 7,288 to 7,502 ms to 1,058 to 1,104 ms on the staged shape,
and from 7,581 to 7,702 ms to 1,116 to 1,156 ms on the record's shape,
so the paired difference against native Git is inside `max(5,000 ms, 2 x native time)` in 4 of 4 passes on every shape,
where the unmended build was outside it in 12 of 12.
The spread of the mended arm is small enough that the ratio is not noise:
its four `index_update_ms` on the `-a` shape are 142,
140,
141 and 153,
and the unmended arm's are 6,202,
6,198,
6,320 and 6,328,
so no pass of one arm comes near a pass of the other.

The output is kept whole in
`doc/planning/cli-git-landing-index-reset-reads-every-changed-path-evidence/measured-2026-12-01-walk-once-two-builds.out`,
and the two counter patches,
the scripts and the way to repeat the run are in `walk-once-readme.md` beside it.

## The page's passage, before and after

Before,
in `doc/planning/cli-git-landing-index-reset-reads-every-changed-path.md`,
in its section "The walk,
and the control that proves it is the walk":

> `tree_entries_at` calls `entries_at` once for each name of the change list,
> and each call starts at the root tree and reads and parses every tree on the way down.
> `ObjectDatabase::read` holds no cache,
> and `parse_tree` builds a fresh `Vec<TreeEntry>` with two `Vec`s per entry.
> A name under one directory of N entries therefore costs one read and one parse of that directory's whole tree,
> and a change list of N such names costs N parses of N entries.

After,
that section says what the walk did until 2026-12-01,
why `577a2be1ac` wrote it that way,
what it does now,
the counters of the three shapes before and after from one round,
the control's name and its red and green,
and it marks the 2026-11-30 cheap-walk control as that day's measurement.
The page's Status paragraph gains the round,
and "The defect the first round filed,
and the mend of the walk" says that the walk's half is met and the scan's is not,
so nothing on the page claims more than this round measured.
The evidence folder gains the two counter patches,
the measurement script,
the two run scripts,
their output,
the control's two runs,
and `walk-once-readme.md`,
which says what each one is.

## The machine of this round

The round's prefix is `xk-`.
Two machines carried it and both are destroyed:
`xk-r1`,
made at 2026-12-01T05:38:49-05:00 and destroyed at 07:26:24-05:00,
and `xk-r2`,
made and destroyed in the last run of the round.
The listing the round shows at its end,
`mise exec -- mvm --backend ovh list --prefix xk-`,
answers that no VM begins this round's prefix,
and the round destroyed each machine with `mise run //package/git-policy/cli:native:rented:destroy -- xk-r1`,
which waits until the provider's listing lets the machine go
and answered that nothing of it is left.
No label of a living machine,
address,
identifier,
project,
account or key stands in any file this round committed:
the branch scan,
`mise run //package/mvm/cli:scan:branch -- --base origin/main --backend ovh`,
read the branch's whole tree with 7 machines alive in the listing and answered "nothing of a refusing class",
and the two output files were searched here for the 8-4-4-4-12 hexadecimal shape and for an address before they were
committed,
where the only hits were nextest's own run identifiers,
written as `<identifier>`.

The provider refused every listing and every create from 05:01 to 05:37 with
`OVHcloud GET /v1/cloud/project/<project>/instance answered 500: Internal server error`,
then answered a listing,
made `xk-r1`,
and refused the shared-folder step that follows the create,
so that call ended nonzero and named the machine as one to check for.
A later listing found it,
`mvm --backend ovh destroy xk-r1` ended it,
and the round built a second machine after that.
Each attempt is in the round's keep folder with its time.

## What the merged tree was checked with

The merge of `origin/main` at `19f9c00ee0` brought 47 files of this crate from another round,
so the round made a second machine,
`xk-r2`,
and ran the same checks there on the merged tree:

- `native:rented:check` at 2026-12-01T07:49:16-05:00,
  1m 50s of build,
  5,713 MiB at its highest;
- `native:rented:clippy` at 2026-12-01T07:52:29-05:00,
  1m 01s of build,
  clean under `-D warnings`;
- `native:rented:test -- xk-r2 index_reset --no-fail-fast` at 2026-12-01T07:56:43-05:00,
  `Summary [1.352s] 89 tests run: 89 passed, 11862 skipped`;
- `native:rented:destroy` at 2026-12-01T07:57:39-05:00,
  `'xk-r2' is destroyed and nothing of it is left`.

## What was not verified, and why

- The whole library's and the executable's test targets were not run:
  this round changed two files of `src/native/index/`,
  and the controls that can reach them are the `index_reset` family,
  which was run whole
  (89 controls,
  89 passed).
  The crate's check and Clippy did cover every target,
  so the rest compiles and lints,
  and no control outside `index_reset` was run.
- The two controls the package's guide says run on this workstation,
  the ZFS one and the namespace one,
  were not run:
  neither can be reached by a change in `src/native/index/`,
  and this round started no test on the workstation.
- `cargo fmt --check` was not run.
  The branch's Rust was written as edits that keep the root `rustfmt.toml`'s layout by hand,
  and the check is owed;
  `cargo fmt` itself compiles nothing,
  so a later round can run it here.
- The measurement's own second run,
  which writes the counters through both builds,
  was taken once:
  one round of 4 passes a shape,
  no repeat,
  so its spread is the four passes' own and nothing more.
- A probe that would have counted tree reads with `strace` instead of counters measured nothing and was abandoned:
  the service started under `strace` exited 3 before it read an object,
  the client's landing still happened,
  and the count of that landing was therefore taken by no process this round was tracing.
  What the trace shows and what it does not are named here rather than explained away.
- The evidence files are unapproved and non-final,
  and no figure here is a whole library's or a release's.

## What this run chose that the brief did not decide

- **The counter lives in a test build only,
  not in a shipped build.**
  Taken:
  `walk_work()` and `note_tree_read` are `#[cfg(test)]`,
  so the release executable counts nothing and pays one call it does not need.
  The way not taken is a `static` counter compiled into every build and read by a binary control from the service's
  log;
  it costs an atomic add on every production tree read,
  and it would let an executable-level control read a landing's counts where this round's library control reads them.
- **The walk is one descent with binary searches over a sorted name list,
  not a tree cache.**
  Taken and its cost are in "The mend".
  The way not taken is the page's `HashMap` of parsed trees,
  which is simpler to read,
  measured `tree_reads=2` on 2026-11-30,
  and holds every tree the walk meets.
- **The change list keeps its order-insensitive contract.**
  Taken:
  the answer is sorted and de-duplicated exactly as before,
  because `reset_paths` and the attribute-directory read rely on a path-ordered list.
  The way not taken is to hand back the descent's order and sort once at the end,
  which would move a contract into a caller and gain nothing measurable.
- **The measurement is written in Python rather than in the page's TypeScript.**
  Taken,
  because the preparation of a rented machine installs no Node and the image's own interpreter is there.
  The way not taken is to install Node on the machine for it,
  which adds a package the preparation deliberately leaves out and a version nothing pins.
- **The second machine was made under a new label,
  `xk-r2`.**
  Taken,
  because a released label can stand on another branch's machine,
  which this project's rule about machine names explains.
  The way not taken is to reuse `xk-r1`,
  which the create would have refused had the listing shown it,
  and which would have made this round's evidence ambiguous about which machine it measured.

## What was not run, and why

- `native:rented:test:binary`:
  this round changed no line the executable's own target reaches,
  and the target was not run.
- The whole library's `native:rented:test` with no filter:
  not run for the same reason,
  and the `index_reset` family was run whole instead.
- `native:perf`:
  not run;
  the page's rule was read from the paired commits of this round's own measurement instead,
  which is the same comparison the rule states.
- The release of the crate:
  not run,
  and none is asked for.

## Processes, units, containers and guests

Nothing of this round is left.
The two machines are destroyed,
each destroy answering that nothing of it is left,
and the round's last read of its own prefix answered `no VM begins this round's prefix`
(`mise exec -- mvm --backend ovh list --prefix xk-`,
2026-12-01T08:04:25-05:00).
The commit services the round started were ended by the scripts that started them,
each waits for its process,
and the one a smoke run left on this workstation was found by its own command line and ended with `SIGTERM`,
after which nothing listened on its socket.
No container was started,
no unit of this round stands,
and no process of this round's is running.

## Commits of this round

- `6eb0a00153` (2026-12-01T05:01:05-05:00):
  this file,
  before any other work.
- `d226fd9250`:
  the walk reads each tree once,
  with the control that counts it.
- `cca01cf8a5`:
  the two closures say `return`,
  and the measurement's print leaves the tree.
- `f7f3c325ea`:
  the control's expected entry count comes from its own plan.
- `10b0c20f2f`:
  the page records the crate's check,
  Clippy and controls on the rented machine.
- `9939343697`:
  the page carries the walk's mend,
  its counts before and after,
  and its control,
  with the evidence folder's files.
- `43d27d6f34`:
  the merge of `origin/main` at `19f9c00ee0`.

The files this round changed are `package/git-policy/cli/src/native/index/index_reset_tree.rs`,
`package/git-policy/cli/src/native/index/index_reset_file_tests.rs`,
`doc/planning/cli-git-landing-index-reset-reads-every-changed-path.md`,
`doc/planning/cli-git-landing-index-reset-reads-every-changed-path-evidence/` and this file.
`index_reset_file_reset.rs` carries no difference from `main` in the end:
the measurement's print was put there for the measurement and removed again.
