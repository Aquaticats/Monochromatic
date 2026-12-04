# Report: which decided removal rules `main` applies, for issue 6381

Unapproved and non-final:
the owner declares completion.
Read,
not built:
no `cargo`,
no `mise run`,
no test,
no container,
no guest,
no rented machine.

Outputs,
both kept now in the evidence folder of the routing of 2026-12-02
(`doc/planning/cli-git-the-open-issues-routed-on-2026-12-02-what-was-read-and-what-was-done-evidence/`):

- `doc/planning/cli-git-the-open-issues-routed-on-2026-12-02-what-was-read-and-what-was-done-evidence/issue-6381-mpm-shadow-table.md`
- `doc/planning/cli-git-the-open-issues-routed-on-2026-12-02-what-was-read-and-what-was-done-evidence/issue-6381-mpm-shadow-report.md`

Beside them in `keep/` are the lint and quote-check logs,
each named with the run that wrote it,
and both files' rendered HTML (`table.md.html`,
`report.md.html`).
The last log of each kind,
by its `-run-N` suffix,
was written against the text as it stands.

Sources read in a worktree made from `main` at `ec77d5ed490c40fa8a16b810913fef95e55d3f73`,
which `origin/main` was merged into again at `20ae6b88a15293c41a13909f2d766ff9b205ab53` (2026-12-02T10:06:55-05:00);
`git diff --name-only ec77d5ed49 20ae6b88a1 -- package/mpm-shadow` answers nothing,
so the citations stand on `main` at that tip too.
Nothing was committed:
this task changes no file of the repository.
The branch read is `origin/feat/mpm-shadow-cli-removal-of-old-versions-with-a-control-for-each-state-and-main-merged`
at `23047b7e4016058af9b557809bbc379a60c44789`.
The issue is 6381,
read with `gh issue view 6381 --comments`.

## The count of rules, by state

- `APPLIED`: 2.
- `DIFFERS`: 2.
- `ABSENT`: 6.
- Total:
  the 10 bullets of the named list in
  `doc/decision/mpm-shadow-and-cargo-shadow-owner-answers-2026-11-15.md` that concern `mpm-shadow`
  (the two that name `cargo-shadow` are left out).

One more decided bullet of the same record,
under "Rounds fifteen to seventeen",
names `mpm-shadow` and is outside the named list:
the ten-second wait and refusal on the lock of the launchers and links.
It is noted apart and not counted.

## Each `DIFFERS` and `ABSENT` rule, one line each

- `DIFFERS` newest two plus pinned:
  `main` keeps one version of its own tools and deletes a pinned older one of them,
  and keeps no recent version of any other tool a lock does not name.
- `DIFFERS` flat downloads:
  `main` deletes a version's downloads with the version and leaves every flat-named download where it is.
- `ABSENT` hidden processes (the age rule):
  nothing on `main` asks the process table about a version,
  so a version a process works inside is deleted.
- `ABSENT` the three limits (24 GiB,
  one hour,
  two seconds):
  the removal has no size,
  age or time bound at all.
- `ABSENT` a control group around a launched program:
  no control group anywhere,
  no exception list,
  and the runner ends only the program it started.
- `ABSENT` a `current` link that names an unfinished version:
  the launcher runs whatever file stands under `current`,
  and never asks whether the version finished.
- `ABSENT` lock files read again before each deletion:
  `prune --toolchain` reads every lock once,
  before it plans,
  and `install`'s own-tool removal reads none.
- `ABSENT` an install that meets a removal of its archives:
  no lock or claim covers the archives,
  nothing waits,
  nothing refuses.

`APPLIED` are rule 4 (a damaged row in a lock file:
`prune --toolchain` refuses the whole command and names the file
and the row,
though no control drives a bad row) and rule 10 (the good copy held aside is put back once the installer
is proven dead,
with a control and two negative controls).

## Where removals run, and what waits on them

Every removal on `main` runs inside a command a person typed,
and that command waits for it.
Nothing runs on a timer or a task (`package/mpm-shadow/cli/README.md:1874`).

- `prune --toolchain`,
  `prune --managers` and plain `prune`:
  the person waits.
- `install` and `install --global`:
  the person waits,
  and the removals are the newest-only deletion of each own tool's older versions,
  the old copies in `$CARGO_HOME/bin`,
  the older managed copies in the other toolchain root,
  the manager installs no lock asks for,
  the links no row declares,
  and its own staged leftovers.
- `update`:
  waits on the newest-only deletion when it installs a prerequisite;
  it never runs the old-copy step or the manager retirement.
- A run through the shim (`mpm`):
  the person waits while the shim deletes the superseded cached copies of this
  repository's own crates from cargo's registry,
  and a start removes its own start-name folder.

So the answer to "does anything remove without a person asking" is:
not on a timer,
but yes inside `install` and inside any `mpm` run.
That is the waiting path issue 6381 is about.

## Where the measured cost came from

Nobody has split the 33.918 to 34.782 times by a step.
The handover note `e3457b4240` gives the ratios and says the next run would split the total by logged steps;
that run had not happened when the note was written,
and no later committed record replaces it.
What the branch's `doc/toolchain-version-cleanup.md` does measure is what a pass costs in other settings:
9.3 s for a first pass's size walk on a store nothing has measured,
then 1 ms afterwards,
30 ms for `git worktree list`,
0.27 to 0.7 s for 164 lock files and 0.15 s for the process table.
None of those is measured on the cost fixture.

One measurement would settle it,
as rule `SLW` asks:
one counter per step of the pass and of the sync around it,
on that same fixture,
with the two binaries and a same-binary control arm interleaved,
over more rounds than one,
and `main`'s time printed beside each step's.
The doc's own figures make the first pass's size walk the hypothesis,
not a finding.

## The plan, in a few lines

1. Move the removal off the waiting path:
   one pass in its own module,
   run in the foreground by `prune --toolchain`,
   and started by `install` without waiting (a detached child after the report,
   bounded by the work limit,
   with the store marker as the hint a later run finishes what a kill left).
2. Rule 2's limits with rule 3's retention (two newest distinct names by last write across both roots,
   every pin,
   this run's install,
   `current`,
   a holder,
   the age floor).
3. Rule 1's holder scan,
   then rule 5's control group with its named exception list.
4. Rule 7's re-read,
   rule 4's whole-file lock read and rule 9's flat downloads inside the same pass.
5. Rule 6's launcher refusal and rule 8's archive claim last,
   because each needs a state only the pass creates.

Two controls the branch does not have and the plan needs:
one that `install` does not wait on the pass,
and one that `prune --toolchain` and the pass decide a version the same way.
The branch's three new modules and their tests survive as they stand;
17 of its 24 files were also changed on `main` since its merge base (652 commits,
414 files),
so every seam into existing code is written again against today's layout.

## What is the owner's to decide

- How the pass runs when nobody asks and nothing waits:
  a detached child of `install`,
  a transient user scope where a service manager is there,
  or the daily update's timer.
  No record says which.
- Whether rule 5's control group is built,
  or the rule is met by the named exception list alone.
- Rule 6:
  whether the launcher refuses an unfinished `current` with words,
  or the pass keeps taking the link away so the launcher's existing missing-program sentence is what a person reads.
  The branch's doc asks this and no record answers it.
- Whether `install`'s own removals stay on its waiting path or move into the same pass,
  since they count against the issue's bar.

## Points I could not settle by reading, and what would settle each

- Which step of the cost fixture the 34 times came from:
  no record splits it;
  one instrumented run settles it.
- Whether rule 6's state stands on this machine without a person's edit:
  a probe with `current` pointing at a copy
  that carries no completion marker,
  and a start through the launcher,
  settles it.
- Whether two installs of one archive version meet at one `<file>.download` name:
  the name is the target's plus `.download`,
  so the code path is shared;
  a probe with two installs of one version in a throwaway store settles it.
- Whether `prune --toolchain` can meet a version another run is still installing:
  the copies are listed before any lock is read;
  a probe settles the states that listing cannot see.
- What the 2026-12-02 routing verdict rested on,
  the one that judged 6381 done because `prune --toolchain` exists:
  the verdict is in no record I read.
  The issue's comments and this survey's count stand against it,
  and the coordinating session holds the verdict.
- The words a refusing launcher should print for an unfinished `current`:
  the record says "with words" and names none.

## What I chose that the brief did not decide

- I judged each rule against `prune --toolchain` alone where that is the only lock-reading removal on `main`,
  and said so in rule 4 rather than treating the missing new pass as a second gap.
- I kept the two `cargo-shadow` bullets out of the count,
  as instructed,
  and noted the launcher-lock bullet apart rather
  than counting it,
  since it is outside the named list.
- I read rule 3's own text as two parts (recent names,
  then pins) and marked `DIFFERS` for the part `main` gets wrong,
  rather than `ABSENT`.
- I wrote no probe,
  although the brief allows one small one on a throwaway repository:
  each open point above needs a real store or two real installs,
  which the brief's "build and run nothing" keeps out of this round.
- I put each quotation in a fenced `text` block whose first line is its citation,
  so a quoted line keeps its source's length and the prose wrap never touches it.

## What I did not read, and why

- I did not read the branch's 2,429-line `store_trim.rs` or its 2,673-line test file whole;
  I read their head doc,
  the lines each control's name points at,
  and the doc `toolchain-version-cleanup.md` whole.
  The rest is implementation detail that does not change a state in the table.
- I did not read the 652 commits on `main` since the branch's merge base;
  I measured their count and which files they touch,
  which is what "still applies" needed.
- I did not open `doc/handover/questions-for-the-owner.md` beyond searching it for `prune`,
  because the brief's sources are the record,
  the issue,
  the README and the code.
- I did not run the package's tests or build it,
  so no statement here about behaviour rests on a run:
  each rests on the producer's source,
  the README's own sentence,
  or the issue's reproduced observations,
  and the table says which.

## Nothing of mine is left running

No process,
`systemd-run` unit,
container or guest of mine exists:
I started no long-running process,
no unit,
no container and no guest,
so there is nothing to stop.
The repository's linter was run from the worktree's root on the two files this report names,
with this worktree's `monochromatic-lint.config.jsonc` and `--fix`,
and its last run printed no finding;
each file was rendered with `pandoc --from=gfm --to=html5` and read.
