# Readings behind the page on a landing's index reset

The numbers in `doc/planning/cli-git-landing-index-reset-reads-every-changed-path.md` come from these files.
The first files were written on 2026-11-30 by the run of branch
`docs/git-policy-cli-the-landings-cost-is-measured-beside-native-git-its-cause-found-and-the-pages-questions-rebuilt-on-it`,
and the rest later that day by the run of branch
`docs/git-policy-cli-the-landing-page-is-revised-against-its-second-gate-read-with-the-count-of-files-git-status-opens-after-a-wrapped-commit`,
each on one host under other sessions' work throughout.
Every absolute path below the home folder is written as `~`,
so no account name is kept here.

The files whose names begin `measured-2026-12-01-` are the round of 2026-12-01's,
with `walk-once-measure.py`,
`run-on-the-rented-machine.sh`,
`measure-alone-on-the-rented-machine.sh` and the two `counters-*.patch`,
which `walk-once-readme.md` describes.
That round mended the walk and measured it beside the walk it mends on a rented machine.

The page is unapproved and not final,
and so is every file here.

The files whose names begin `measured-2026-12-01-carried-stat-` and
`measured-2026-12-01-status-opens-`,
with `carried-stat-measure.py`,
`status-opens-probe.py`,
`run-the-measurement-on-the-rented-machine.sh` and
`build-a-release-binary-on-the-rented-machine.sh`,
are the round of 2026-12-01 that taught a landing to carry the stat data of the index a commit was staged through.
That round built two release binaries on one rented machine,
the build of `11cdf582ad` and the build of its own branch,
and ran them pass by pass in turn over the page's two shapes,
with native Git's own commit as the third arm.
No file here names the machine it ran on:
the outputs hold the guest's own build and fixture paths,
and no label,
address or identifier of a guest.


Every identifier of the version-4 shape in the measured outputs is masked,
the commit service's request identities as `<request id>` and the landing's private copy directory as
`<private copy id>`,
so that the branch's scan reads as clean for whoever reads it next;
none of them names a machine,
which the throwaway repositories they came from were never on.

The files whose names begin `measured-2026-12-02-staging-index-read-` are the round of 2026-12-02's,
with `harness-appended-to-index_reset_worktree_stat_carried_tests.rs.txt`,
`run-the-measurement-of-the-staging-index-read-on-the-rented-machine.sh`
and `summarize-the-staging-index-read.py`.
That round measured the carry's own read of the staging index for a commit of one path and for a commit of many,
on one rented machine it made and destroyed,
and the page's section "The carry's own read,
measured for a commit of one path and for a commit of many" holds its figures.

Unlike the files above,
the round of 2026-12-02's three logs name the machine that round rented,
which it destroyed before its last push,
and no other machine;
a destroyed machine's label may stand in evidence
(`doc/decision/owner-answers-of-2026-11-28-guests-swap-drives-removal-and-releases.md`,
"A destroyed machine's label may stay in evidence").
Every identifier of the version-4 shape in them is masked as `<identifier>`,
and none of them holds an address,
a project,
an account or a key.

## What each file holds

- `carried-stat-measure.py`:
  this round's measurement.
  Two builds over one fixture,
  one pass at a time alternating which build goes first,
  reading from the service's own answered line the time each landing held `.git/index.lock`
  (`lock_hold_ms`),
  the time its index update took (`index_update_ms`) and the time the whole landing took (`landing_ms`),
  and timing native Git's commit of the same state as the third arm.
  It prints every pass's two command times.
  An arm and a shape then follow:
  the raw times,
  the paired differences and the ratios,
  whether each pair is inside `max(5,000 ms, 2 x native time)`,
  and the lock holds.
  The last block is the paired ratios of the two builds' passes.
- `measured-2026-12-01-carried-stat-two-builds.out`:
  that measurement's output:
  shape `a` is one wrapped `git commit --all` of 4,096 rewritten paths nobody had staged,
  and shape `b` one wrapped `git commit` of 4,096 paths a native `git add --all` staged first,
  four passes each.
- `status-opens-probe.py`:
  what a plain `git status` opens after one landing of 4,096 changed paths,
  counted from an `strace` trace of `openat`,
  in both arms.
  Its count reads both spellings of the call's first argument,
  an absolute path and a path below a directory's descriptor,
  and the same count answered 0 before that was fixed and 4,098 after,
  which is the reading's own control.
- `measured-2026-12-01-status-opens-after-a-carried-landing.out`:
  that probe's two lines.
- `build-a-release-binary-on-the-rented-machine.sh`:
  one release build of the tree the machine already holds,
  kept under the arm's name,
  giving every source of the crate the moment of the build first:
  a pushed tree keeps the worktree's own file times,
  so a tree pushed after another arm's build is older than that build's outputs
  and cargo would answer "up to date" and keep the other arm's binary.
- `run-the-measurement-on-the-rented-machine.sh`:
  the words this round's measurement was started with inside the machine.

- `harness-appended-to-index_reset_worktree_stat_carried_tests.rs.txt`:
  the round of 2026-12-02's measurement,
  as one test appended to `src/native/index/index_reset_worktree_stat_carried_tests.rs` and never committed.
  It copies one fixture of 34,036 tracked files twice a pass,
  stages the changed paths into an index of each copy's own,
  and times the landing's own seam in both arms,
  alternating which arm goes first.
- `run-the-measurement-of-the-staging-index-read-on-the-rented-machine.sh`:
  the words that measurement was run with inside the machine.
  It restores the tree's copy of the controls' file from `/mnt/shared/tests-pushed.rs`,
  appended the harness after it,
  and runs the test binary `cargo test --no-run` names,
  because nextest ends a test at five minutes and this fixture is built in the same run.
- `summarize-the-staging-index-read.py`:
  the summary of one run,
  read from its own `SCRATCH-` lines:
  each arm's readings and spread,
  the paired differences and ratios,
  the staging index's read alone,
  and the figure at which the carry pays for itself.
- `measured-2026-12-02-staging-index-read-first-round.out`,
  `measured-2026-12-02-staging-index-read-second-round.out` and
  `measured-2026-12-02-staging-index-read-after-the-mend.out`:
  three rounds of the same shapes on one machine,
  24 passes of a change list of one path and 8 of a change list of 4,096.
  The second has the two-second settle before each timed pair and times the staging index's read after both landings,
  and the third is the mended tree's,
  where the one-path landing reads no staging index.
- `measured-2026-12-02-the-count-of-256-paths-control-one-failed.out`:
  the first test run of the mend,
  a count of 256 paths,
  322 tests run of which 7 passed and 1 failed,
  the failure being the carry's own happy-path control,
  whose fixture's index is three entries.
- `measured-2026-12-02-the-figure-control-red-with-the-gate-removed.out`:
  the figure's control over a tree whose gate is removed while the share was 160,
  1 failed of 2,
  `left: 0`,
  `right: 2` on "a change list short of the figure proves every path it writes".
- `measured-2026-12-02-the-figure-control-red-at-128.out`:
  the same control shown red at the share that ships,
  128,
  over a tree whose gate is `let carried_from: Option<&Path> = staging;`:
  1 failed of 2,
  `left: 0`,
  `right: 3`,
  with the many-path control passing in the same run.
  The two reds are the control shown failing without its code (`AGENTS.md` rule `GFP`).
- `gate-read-of-2026-11-30-a-second-pass-read.md`:
  the gate read of the page,
  written by a Claude Sonnet reviewer that is not independent of the run that asked for it.
  It moved here from the reviewer's scratch folder,
  which expires,
  and its text is unchanged apart from line breaks the repository's linter applied
  (whitespace only,
  rechecked with `monochromatic-lint`).
  It was searched for this host's name,
  an address and an account name,
  and holds none;
  its probes are cited by number from the page.
- `measured-2026-11-30-paired-commits-beside-native-git.out`:
  the three shapes the page measures,
  each as the wrapper's commit and native Git's commit of the same state,
  alternating,
  8 passes per shape,
  with every sample's elapsed milliseconds and then the run's own summary
  (the raw times,
  the paired differences,
  the ratios,
  and whether each pair is inside `max(5,000 ms, 2 x native time)`).
  It also holds each wrapper landing's `index_update_ms` and `landing_ms`,
  read from the commit service's own answered line.
- `measured-2026-11-30-walk-made-cheap.out`:
  the same three shapes,
  6 passes each,
  against one uncommitted build of the same release whose only change is the three cache hunks of the patch below.
  This is the control that says the per-name tree walk is what the other file's numbers are made of.
- `measured-2026-11-30-counters-per-landing.txt`:
  one landing's counters per shape,
  written on the service's standard error by a build of the run's own,
  with the same counters again for the cheap-walk build.
- `counters-and-a-cached-walk.patch.txt`:
  the difference between the worktree's sources and the build that counted and cached,
  one unified diff per file.
  The hunks that add `static` counters and the `SCRATCH-MEASURE` and `SCRATCH-PROOF` lines are the counters;
  the hunks that thread a `HashMap` through `entries_of`,
  `entries_at` and `tree_entries_at` are the control.
  The counters-only build the page also cites is this patch with those `HashMap` hunks left out.
- `landing-cost-beside-native-git.ts`:
  the script that made the measurement,
  run with `node`,
  and kept so a reader can repeat it.
  It starts the commit service itself for a repository of its own,
  which is how the package's binary tests and `native:perf` start one.
- `second-gate-read-of-2026-11-30-a-second-pass-read.md`:
  the second pass read of the page,
  written by Claude Sonnet as a second pass and not as a review by another vendor,
  answering the page it read.
  Its words are unchanged apart from the line breaks the repository's linter applied,
  which a whitespace-normalised comparison shows.
  It was searched for this host's name,
  an address and an account name and holds none.
- `measured-2026-11-30-status-probe.out`:
  the round of 2026-11-30 that counted what a plain `git status` reads after a wrapped commit,
  seven shapes in one pass each,
  with each shape's four arms (the landing's recorded entries and the same entries zeroed,
  each at the index's own time and at a time put past them),
  then the timing summary and the landing's own figures.
  Its first lines say which shape is which.
- `measured-2026-11-30-fix-rewrites-a-file-under-the-proof.json`:
  one 8 KiB file without a final newline,
  one wrapped `git commit -a`,
  the service under `strace`:
  the sizes before and after the commit,
  the fixer's own summary,
  the landed entry's zero stat data,
  and the lines of the trace that show the service reading 8,192 bytes.
  It is the diagnosis behind [issue 6788](https://github.com/Aquaticats/Monochromatic/issues/6788).
- `measured-2026-11-30-gitlink-probe.txt`:
  a gitlink written with `git update-index --cacheinfo`,
  and what the `git add --all` after it does to it.
- `gate-read-of-2026-11-30-question-5-of-the-six-wrapper-questions.md`:
  the gate read of six saved questions about the wrapper,
  written by a Claude Sonnet reader at about 19:50 (-05:00) on 2026-11-30.
  It moved here from the reader's scratch folder,
  which expires,
  and its text is unchanged apart from line breaks the repository's linter applied:
  its rendering is byte-identical to the file it was copied from,
  checked with `pandoc --from=gfm --to=html5` on both.
  It was searched for this host's name,
  an address and an account name,
  and holds none.
  Only its Question 5 section is about this page,
  and the page answers that section in "The gate read of the six saved questions,
  of 2026-11-30,
  on this question,
  finding by finding".
- `index-stat-carry-per-route.ts`:
  the script of the run of 2026-11-30 that measured what a commit's own staging index records,
  run with `node`.
  It copies every index file the wrapper stages a commit into,
  before the service removes the attempt's tree,
  and compares each entry's ten recorded fields with the file's `lstat` after the landing,
  then edits one file and compares again as its own control.
- `measured-2026-11-30-index-stat-carry-route-*.out`:
  that script's five runs:
  `a` is one wrapped `git commit --all` of 4,096 rewritten paths,
  `b` one wrapped `git commit --amend` of the same,
  `c` one wrapped `git commit` that concludes a merge,
  `d` an `--all` commit of 16 paths the wrapper's formatter rewrote,
  and `e` one wrapped `git merge --no-ff`.
  Each holds the captured versions of every index file the poller saw,
  with their sizes and digests,
  then the two counts of the comparison,
  the landed index's own count,
  and the control's.
- `measured-2026-11-30-index-stat-carry-command-lines.txt`:
  the exact commands of that measurement,
  the versions of the wrapper and of native Git,
  the load average read beside it,
  and what each route answered.
- `measured-2026-11-30-command-lines.txt`:
  the exact commands of both rounds,
  their exit statuses,
  the load average read beside them,
  the rounds of the second measurement that were cut and why,
  and the two places the first run departed from the shapes the page describes.

## What the fixtures were

- The plain shapes (the `git commit -a` one and the staged one):
  one repository whose base commit holds `a.txt`,
  `many/f0.txt` of 34,603,008 bytes,
  and `many/f1.txt` to `many/f4096.txt` of about twelve bytes each.
  Each pass rewrote the files it commits and committed them.
- The shapes the second round added,
  for the proof's byte bound and for the smallest case of it:
  4,096 files of 8 KiB (`cap`,
  which is exactly `CONTENT_LIMIT`),
  8,192 of 8 KiB (`past`),
  2,048 of 8 KiB (`half`) and one of 8 KiB (`one`),
  every file ending in a newline.
  The newline is not cosmetic:
  the first fixtures of these shapes ended in `x`,
  the wrapper's fixer added a final newline to each file during the commit,
  and the landing then recorded no stat data for any of them,
  which is issue 6788 and not a property of the bound.
- The record's shape:
  a repository whose base commit holds `a.txt`,
  `b.txt` and `c.txt`,
  and whose staged change list is 4,200 paths rebuilt in every pass:
  4,196 new files under `many/`,
  `c.txt` replaced by a directory holding `c.txt/inner.txt`,
  `run.sh` at mode 100755,
  a symbolic link `link`,
  and a gitlink `sub`.

Two departures from the record's own fixture are worth a reader's attention:

- The record's change list held a name that is not UTF-8 (`caf` and the byte `0xE9`).
  This host's filesystem refused to create it
  (`EILSEQ` from the run's own attempt,
  kept in the command-lines file),
  so this shape has no such name.
  The record's control ran in a fixture root that takes any name;
  the shape is otherwise the same,
  and it is past `MAX_CHANGES` either way.
- The runtime directory the commit service's socket binds in cannot live under this run's scratch folder,
  whose path is longer than a socket address holds.
  It is a directory of this run's own under `~/temp/agent/`,
  named `lc-` and three characters,
  created and removed by the run,
  and every service under it was started and stopped by the run.
