# Readings behind the page on a landing's index reset

The numbers in `doc/planning/cli-git-landing-index-reset-reads-every-changed-path.md` come from these files.
Each was written on 2026-11-30 by the run of branch
`docs/git-policy-cli-the-landings-cost-is-measured-beside-native-git-its-cause-found-and-the-pages-questions-rebuilt-on-it`,
on one host under other sessions' work throughout.
Every absolute path below the home folder is written as `~`,
so no account name is kept here.

The page is unapproved and not final,
and so is every file here.

## What each file holds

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
- `measured-2026-11-30-command-lines.txt`:
  the exact commands,
  their exit statuses,
  the load average read beside them,
  and the two places this run departed from the shapes the page describes.

## What the fixtures were

- The plain shapes (the `git commit -a` one and the staged one):
  one repository whose base commit holds `a.txt`,
  `many/f0.txt` of 34,603,008 bytes,
  and `many/f1.txt` to `many/f4096.txt` of about twelve bytes each.
  Each pass rewrote the files it commits and committed them.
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
