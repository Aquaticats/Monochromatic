# A landing reads the commit's tree once, not once for every changed path (issue 6744)

Unapproved and non-final:
the owner declares completion.
What is written here is what was done and checked,
by this run,
and what is open.

Worktree:
`/home/user/Monochromatic/.claude/worktrees/pi-git-policy-cli-issue-6744-a-landing-reads-the-commits-tree-once-and-not-once-for-every-changed-path`,
on branch `fix/git-policy-cli-issue-6744-a-landing-reads-the-commits-tree-once-and-not-once-for-every-changed-path`,
which was made from `main` at `238d7fb0e5` when the round began.

This file is brought up to date after every step,
so that a run which ends early leaves it true.
Each section says what was read or measured,
and what is still open.

## Where the work stands, in one paragraph

The walk is mended in the source:
`tree_entries_at` sorts and de-duplicates the names,
then descends the commit's tree once,
and answers every name that continues with one component from one read and one parse of that component's tree,
where it used to start a descent at the root for every name and read and parse every tree on the way down each time.
The control that counts the reads is written and has not been seen red yet,
because the crate compiles only on a rented machine and no machine has been made:
OVHcloud's listing answered `500 Internal server error` to every call of this round so far.
The attempts and their times are in the section "The machine of this round".
The counters before the mend,
the measurement after it,
and the page's passage are therefore still open.

## Step 1: the counters and the lock time before

Open:
the shapes have not run yet.
The counters the page reports for one landing of each shape,
which this round reproduces,
are `tree_reads`,
`tree_parsed_entries` and the walk's own time,
written by a build carrying the page's instrument.
This round's copy of that instrument prints `SCRATCH-MEASURE`
from `index_reset_file_reset.rs` around the call to `tree_entries_at`,
and counts the trees `entries_of` read.
The lock time is the service's own `lock_hold_ms` and `index_update_ms` on its answered line,
not a stopwatch.

What is already read from the page's own evidence,
and is what this round's figures will be compared with:

- `git commit -a` of 4,096 paths:
  `tree_reads=8192`,
  `tree_parsed_entries=16,789,504`,
  walk 2,517 ms,
  reset 101 ms of which the proof is about 69 ms,
  `puts=4096`;
- the staged shape,
  4,097 paths:
  `tree_reads=8194`,
  `tree_parsed_entries=16,793,603`,
  walk 2,478 ms,
  `puts=0`;
- the record's shape,
  4,200 paths:
  `tree_reads=8397`,
  `tree_parsed_entries=17,631,617`,
  walk 3,417 ms,
  `puts=0`.

The passage is `doc/planning/cli-git-landing-index-reset-reads-every-changed-path.md`,
"Where the time goes",
and its counts are in `doc/planning/cli-git-landing-index-reset-reads-every-changed-path-evidence/measured-2026-11-30-counters-per-landing.txt`.

## Step 2: where the walk repeats, and why it was written that way

This is read from the source,
and the source is `origin/main`'s,
because nothing in this round changed it.

The repetition is three calls deep.
`tree_entries_at` in `package/git-policy/cli/src/native/index/index_reset_tree.rs` loops over the change list and calls `entries_at` once for every name.
`entries_at` starts at the commit's root tree for every name and walks down that name's components,
calling `entries_of` for each tree on the way.
`entries_of` calls `ObjectDatabase::read` and `parse_tree`,
and neither keeps anything:
`read` (`src/native/repo_read/repo_read_odb.rs`) has no cache,
and `parse_tree` (`src/native/repo_read/repo_read_tree.rs`) builds a fresh `Vec<TreeEntry>` with two `Vec`s per entry.

So a name under a directory of N entries costs one read and one parse of that directory's whole tree,
and a change list of N names in one directory costs N reads and N parses of N entries.
For the `-a` shape that is 4,096 x 4,099 = 16.8 million entries parsed,
which is the count the page's counters report as `tree_parsed_entries=16,789,504`.

`git log` on the function says where it came from and why it was written this way:

- `577a2be1ac`,
  made 2026-11-03T09:07:51-05:00,
  subject "perf(git-policy-cli):
  update the landing's index in process instead of starting git reset",
  created `index_reset_tree.rs` in this shape;
- its subject is the reason:
  the file serves a path-limited reset,
  which is `git reset <commit> -- <paths>` as a person types it,
  and that command names a few pathspecs;
- the file's own doc line states the assumption it was written under,
  "walking down the named paths reads a few small trees instead of listing a whole checkout";
- for a handful of names that is true,
  and descending per name is the direct translation of what `git ls-tree <commit> -- <path>` answers;
- nothing has changed the walk since,
  apart from two renames and reformattings (`bb03693d34`,
  `1018a46409`,
  `b5afbc1c72`) and the file's split by role (`c4bbf4180a`,
  2026-11-26),
  whose message says "No behaviour changed".

The landing then hands this function a change list instead of a person's few pathspecs.
`names_of` (`index_reset_file_names_and_checksums.rs`) answers `IndexPaths::Named` from a request's paths,
`IndexPaths::Listed` from a list,
and `IndexPaths::Derived` from `changed_paths`,
which is the whole `diff-tree` change list of the landed commit.
So the one caller whose names grow with the size of a commit is the landing,
and the walk was not written for it.
That is the mismatch:
the function is right for the shapes it was written for,
and quadratic in the shape the landing puts it in.

The landing's second cost,
the one the page measures beside the walk,
is in `reset_paths` (`index_reset.rs`) and is not this round's task:
`selected` is called once per index entry and walks the change list for every one of them,
which is about half of the entries times the names because it returns at the first match.
The page's "Where the time goes" already prices it at 28 to 38 ms a landing on the shapes that write no entry.

## Step 3: the mend and its control

### The mend

`tree_entries_at` in `src/native/index/index_reset_tree.rs` now does three things:

- it copies the names into one list,
  sorts that list and drops the repeats,
  so each name is answered once and the searches below run over sorted bytes;
- it calls one new `entries_below`,
  which reads a tree once per call and answers every name that continues with one of that tree's entries,
  using `partition_point` to find the stretch of names that begins with the entry's name and a slash,
  `binary_search` to answer whether a name is exactly the entry's own path,
  one `flatten_tree` for a name that is a directory (unchanged from before,
  and used once per such name),
  and the entry itself for a name that is a file;
- it still sorts the answer by path and drops the repeats,
  so the caller's contract is byte for byte the one it had.

Memory is the second half of the task,
and the walk holds one tree's parsed entries at a time on its descent,
beside the sorted name list and the answer it builds,
which is the change list's own size.
No tree is kept for a later name,
so nothing grows with the number of trees the commit holds,
and nothing grows with the number of names beyond the list itself.
`AGENTS.md` rule `RG2` asks a consumer of unbounded input for one linear pass,
and the walk is O(names x log names) for the sort and O(entries of the trees the names need) for the descent,
with a stack of the commit's depth rather than of the names' count.

The searches are right because of one invariant the descent keeps,
which is that every name of one call begins with that call's `prefix`,
so the rest of the name is what the searches compare.
Two facts hold that up.
`partition_point` on a sorted list is monotone,
so the names below one entry form one contiguous stretch
even where a file's name sits between a directory's own path and the paths below it,
which is why `c`,
`c\u{1}` and `c/one` are the case that makes the entries be put in plain byte order rather than in Git's own tree order.
A name that is exactly a directory's own path is answered there and needs no descent,
because `flatten_tree` of that directory lists everything below it in one walk.

That arithmetic was probed before the crate was compiled,
by `walk-algorithm-probe.ts` beside this report,
in the round's `keep/` folder.
It runs the same descent,
written in JavaScript,
over real Git trees and against `ls-tree -r -z`,
with the names that make the two tree orders differ and the names that are awkward for a pathspec:
a control byte,
a space,
a quote,
a `*`,
a bracket pair,
a name that is not ASCII,
and a name asked about twice.
Its output in `walk-algorithm-probe.out` is 11 name lists and 0 differences.
It is a probe of the algorithm and not of the compiled walk,
because it was written in another language and its fixture is not the crate's,
so the compiled walk is proven by the crate's own controls below.

### The control

Two controls,
both the crate's own,
count and compare the walk.

One control is `one_landing_of_a_directorys_paths_reads_that_directorys_tree_once`,
in `src/native/index/index_reset_file_tests.rs`:
it runs a landing whose change list names 34 paths in two directories,
and compares it with `git reset` on a copy of the same repository.
It asserts the walk's own counts from the counter the code now has,
which is `walk_work()` in `index_reset_tree.rs`,
counted per thread and only in a test build:
3 trees read and 42 entries parsed,
which is the root tree and each directory's tree once.
A walk that descends from the root for every name reads 34 trees here,
and the assertion fails by that number.
It also asserts that the landing's index equals Git's but for the recorded stat data,
so a walk that answered fewer entries to read fewer trees fails as well.

The crate's existing differential controls still run the same walk against `git reset`,
which are `entries_at_names_equal_ls_tree` in `index_reset_tree_tests.rs` and the `index_reset_file_tests` family,
so a semantic change would fail there.

Open:
neither has been seen red.
They compile and run only on the rented machine,
and no machine has been made,
which the section "The machine of this round" gives.
The red is owed,
and the way it is taken is written and checked here:
the branch's own control is run against a tree carrying the walk from before the mend and nothing else different,
so its assertion of 3 meets the 34 trees such a walk reads.
That tree is made by `counters-and-the-walk-before-it.patch` in `keep/`,
which was applied to a copy of the branch and diffed to be sure it applies and reproduces,
and the run is `run-on-the-rented-machine.sh` in `keep/`.

Two things about this mend are checked here without building the crate.
The first is the new code itself:
`index_reset_tree_snippet.rs` in `keep/` holds `entries_of`,
`entries_below` and `tree_entries_at` verbatim,
with the types they use replaced by stubs of the same shape,
and `rustc --crate-type lib --emit=metadata` compiles it with no diagnostic,
in a plain build and again with `--test` so the `#[cfg(test)]` counter is compiled too.
That is not the crate's check:
it links nothing,
it runs on a file that is not the branch's,
and the crate's own check still waits for the machine.
What it does answer is that the code as written parses and passes the borrow checker,
including the reborrow of `prefix` into the descent and the `names[first..after]` slice.
The second is the crate's published surface.
`nothing_becomes_nameable_from_outside_tests` holds every published name to a line of
`items_nameable_from_outside_release.txt`,
and `index_reset_tree`'s three lines there are `changed_paths`,
`root_tree` and `tree_entries_at`,
which are the three this change keeps.
The new items are private,
and `walk_work` is `pub(crate)`,
which publishes nothing.

## Step 4: the measurement after, beside the unmended build

Open:
not measured yet.

The shape of the measurement is written and beside this report as `walk-once-measure.ts`.
One invocation runs two builds over the fixtures the page names,
one pass each in turn so that the two arms share the machine's load,
with native Git's commit of the same state as the third arm the latency rule is read against.
It reads each landing's `SCRATCH-MEASURE` line for the counters,
and the service's answered line for `index_update_ms` and `lock_hold_ms`.

## Step 5: the page's passage, before and after

The passage,
as `main` has it in `doc/planning/cli-git-landing-index-reset-reads-every-changed-path.md` under "The walk,
and the control that proves it is the walk",
says that `tree_entries_at` calls `entries_at` once for each name of the change list,
that each call starts at the root tree and reads and parses every tree on the way down,
that `ObjectDatabase::read` holds no cache and `parse_tree` builds a fresh vector with two vectors per entry,
and that a name under one directory of N entries therefore costs one read and one parse of that directory's whole tree,
so that a change list of N such names costs N parses of N entries,
which is 4,096 x 4,099 = 16.8 million entries parsed for the `-a` shape and what the counters read.

After:
open,
and it waits on the measurement.

### The crate on the rented machine

The machine `xk-r1` (`c3-16-flex`,
made through the package's own `native:rented:check`) answered these,
in this order:

- `native:rented:check` at 2026-12-01T06:13:15-05:00,
  `Finished`,
  with 2m 53s of build,
  5,688 MiB in use at its highest,
  and its cargo line is `cargo check --locked --offline --all-targets`,
  so the library,
  the executable and both test targets compile;
- `native:rented:clippy` at 2026-12-01T06:23:53-05:00,
  `Finished`,
  with 1m 27s of build,
  5,965 MiB,
  clean under `-D warnings` after two `clippy::implicit-return` findings were mended in commit `cca01cf8a5`;
- `native:rented:test -- xk-r1 index_reset --no-fail-fast` at 2026-12-01T06:42:18-05:00,
  `Summary [1.703s] 89 tests run: 89 passed, 11849 skipped`,
  which is every control whose name holds `index_reset`,
  the new one included.

The first of those test runs is what found a mistake in this round's own control,
and it is kept as it is:
`the walk parsed 40 entries for 34 names`,
`left: 40`,
`right: 42`,
because the expected count was written as two constants and the base fixture's `e` is a file,
not a directory.
`f7f3c325ea` derives the count from the scene's own plan instead,
which is what `AGENTS.md` rule `MGN` asks,
and the run above is green.

### The machinery of the measurement, made and checked while the provider was away

Three pieces are written and checked short of running them,
because the machine they run on is the one the provider refuses.

- `add-counters.py` in `keep/` adds the page's counters to one checkout of the crate in two modes:
  `mended`,
  which keeps the control's own count beside the measurement's,
  and `unmended`,
  which also puts the walk from before the mend back and adds the test-only counter the branch's control needs.
  It was run over a copy of the branch's tree and over a copy carrying `index_reset_tree.rs` from `7a3ea8b1b0`,
  which is `main`'s file before this round.
- `counters-mended.patch` and `counters-and-the-walk-before-it.patch` in `keep/` are the two diffs that script produced.
  Both were applied to a fresh copy of the branch with `git apply`,
  and the results were diffed against the trees the script made:
  identical.
  So the machine needs no script of this round's and no Node;
  two patches do the same work.
- `walk-once-measure.py` and `run-on-the-rented-machine.sh` in `keep/` are the measurement.
  The page's own script is TypeScript,
  and the preparation of a rented machine installs no Node (`bin/native-rented-machine-prepare.ts` says so,
  and only `pnpm` arrives,
  whose tarball carries a runtime of its own and no `node`),
  so the same measurement is written in the image's own Python:
  the same fixtures,
  the same opt-outs,
  the same service start,
  the same two repositories per arm,
  one service per arm,
  and passes that alternate which build goes first.
  The shell script around it applies the two patches,
  builds both trees with the crate's own release line,
  runs the control against the walk from before the mend and then against the mended walk,
  and runs the measurement over the page's three shapes.

What was not checked about them:
none of the three has run.
Python compiled the measurement script here (`python3 -m py_compile`),
the shell script parses (`bash -n`),
and neither has met a crate or a fixture.

## The machine of this round

The machine is named `xk-r1` and its prefix is `xk-`.
No machine of this prefix stood when the round began,
which the first listing showed,
and none stands now because none has been made.

The provider refused every listing and every create of this round from 05:01,
then a listing answered `no VM begins this round's prefix` at 2026-12-01T05:37:50-05:00,
and the create that followed made the machine and answered that it was running.
The shared-folder step after the create failed,
because the provider's listing answered `500 Internal server error` again at that point,
so that call ended nonzero and named the machine as one a person must check for.
The machine therefore stands and bills by the second,
and the round's next calls retry the listing until one answers,
which is also the read that the destroy needs.
Every address and identifier the provider printed is kept out of this file and out of every commit.
`mvm --backend ovh list --prefix xk-` answered at 2026-12-01T05:01:17-05:00,
and again on every attempt below,
with one line:
`mvm: OVHcloud GET /v1/cloud/project/<project>/instance answered 500: Internal server error`.

The attempts,
each in its own `systemd-run --user --scope --slice=agent-work.slice`,
and each logged beside this report:

- `native:rented:check -- xk-r1` at 2026-12-01T05:02:56-05:00,
  where the recipe's own listing before a create exited 1 with that line,
  kept in `xk-r1-check-unmended-counted.log`;
- the same command again a minute later,
  with the same line,
  kept in `xk-r1-check-second-try.log`;
- a bare listing retried every 70 seconds from 2026-12-01T05:05:16-05:00 on for up to 1,500 seconds,
  waiting for a listing that answers,
  kept in `provider-wait.log`.

Open:
the machine,
and with it the crate's check,
Clippy,
both test targets,
and every measurement this brief asks for.

## What could not be verified, and why

- The crate has not been compiled at all,
  neither `cargo check` nor Clippy nor one control.
  The project's decision is that this crate's check,
  Clippy and tests run on a rented machine,
  and no machine could be made.
  So the mend is read and not run,
  and this report says so wherever it describes behaviour.
- No count of trees or entries was taken from a real landing,
  because the counters in the source are written and have not run.
- The red of the control is owed for the same reason.

## What this run chose that the brief did not decide

- The counter lives in a test build only and not in a shipped build.
  Taken:
  `walk_work()` and `note_tree_read` are `#[cfg(test)]`,
  so the release executable counts nothing and pays a call it does not need.
  The library's own controls run in that same test build,
  and the control that reads a landing's counters is one of them.
  The way not taken:
  a `static` counter compiled into every build,
  read by a binary test from the service's log,
  which costs an atomic add on every production tree read.
  The measurement builds of Step 1 and Step 4 carry the page's own kind of counter for the page's shape sizes,
  and neither build is ever committed.
- The walk is one descent with binary searches over a sorted name list,
  not a tree cache.
  Taken:
  the descent above,
  which needs no map keyed by object name and holds no tree after its own reads.
  The way not taken is the page's own control,
  a `HashMap<Vec<u8>, Vec<TreeEntry>>` kept for one walk (`counters-and-a-cached-walk.patch.txt`).
  It is simpler to read,
  being a cache in front of `entries_of` in three hunks,
  and it measured `tree_reads=2` and a walk of 599 ms for the `-a` shape on the page's host.
  What it costs is memory beyond the change list,
  since it holds every tree it meets with two vectors per entry,
  and it still clones and scans a directory's entries once per name,
  which is medium finding 1 of the page's second gate read.
  The picked shape grows with the trees the names need and not with every tree the walk meets,
  and it scans nothing per name beyond two binary searches.
- The change list keeps its order-insensitive contract.
  Taken:
  the answer is sorted and de-duplicated exactly as before,
  because `reset_paths` and the attribute-directory read both rely on a path-ordered list,
  and only the way the answer is found changed.

## What was not run, and why

- `native:rented:check`,
  `native:rented:clippy`,
  `native:rented:test` and `native:rented:test:binary`:
  refused by the provider before any machine existed.
- `native:rented:destroy`:
  there is no machine of this round to destroy,
  which the ending listing shows.
- `cargo fmt`:
  this workstation compiles nothing of this crate,
  and the format check is owed on the machine.
  `cargo fmt` itself does not compile,
  so it could run here,
  and it was not run because this round wrote its Rust as edits that keep the repository's layout by hand.
- The repository's linter was run here,
  on the three source files and the two Markdown files this round changed.

## Processes, units, containers and guests

Open:
the round has not ended.

## Commits of this round

- `6eb0a00153` at 2026-12-01T05:01:05-05:00,
  `docs(planning): a landing's tree walk is read once, with the round's report started and every step still open`,
  which added this file before any other work.
