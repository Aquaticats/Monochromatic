# The line that reads a worktree's relink queue state

Recorded 2026-12-07T17:28:39-05:00.
Unapproved and non-final;
the owner declares completion.

## What was owed, and what this round did

Issue 6339 records three things owed,
and the brief of this round says all three are on `main`:
the add and a person's own install no longer leave a worktree whose copy can never finish,
the queue's own states say whether a relink has finished,
and one stale worktree no longer warns every command of every other session.
The launcher's own line was what was left,
and the README said so and said the line was owed.

The launcher now prints one line after `dependencies:`.
It names the state of this worktree's relink among the wrapper's four queue folders,
and the folder it read.
Four state words are possible,
and two answers beside them are not a state:

```text
relink: pending for this worktree, in the queue at <git-common-dir>/monochromatic-git-policy-cli/work (issue 6339)
relink: claimed for this worktree, in the queue at <git-common-dir>/monochromatic-git-policy-cli/work (issue 6339)
relink: done for this worktree, in the queue at <git-common-dir>/monochromatic-git-policy-cli/work (issue 6339)
relink: failed for this worktree, in the queue at <git-common-dir>/monochromatic-git-policy-cli/work (issue 6339)
relink: the queue at <git-common-dir>/monochromatic-git-policy-cli/work holds no record naming this worktree (issue 6339)
relink: the state could not be read: <what failed> (issue 6339)
```

## Which record it reads, and why that one

The wrapper queues a `relink` record whose own `repository` field names the worktree it was handed over for
(`package/git-policy/cli/src/native/landing/work_item_record.rs`,
`WorkItem`,
and `package/git-policy/cli/src/native/repair/package_repair_relink_work_item.rs`,
`item_of`).
The launcher finds that record by reading the four folders under the common Git directory.
It compares each `relink-…` record's `repository` field with the worktree the add made,
and prefers the record's `repositoryHex` bytes when the record carries them.

The other reading was the record's name as the add's own success line prints it,
which would make the add's output reach the caller of `worktree-of-a-run.ts`.
It was not taken.
The add's line is read by people and by the wrapper's own tests,
and threading an identifier through it would change a line this round was told not to touch.
The record also answers the question by itself,
and it answers a spelling the add's line does not:
the reader compares the path as the launcher holds it with the path the file system resolves it to,
so a checkout reached through a symbolic link still finds its record.

The newest record naming the worktree decides,
ordered by the record's own `created` field
(`package/git-policy/cli/src/native/foundation/iso_time.rs`).
A worktree removed and added again at one path is two records,
and only the later one is about the worktree standing there now.

## What it costs, and what it does not do

The launcher does not wait for the relink and installs nothing.
The session's determination of 2026-12-07 holds.
Its veto is open,
and the line only reads and prints.
A run's first commands can still read `node_modules` while the relink writes it,
which is the cost that determination accepted and the README still states.

The question to git carries the same two-minute bound every other git question of this launcher has.
The pass over the queue is one listing of four folders and one read of each `relink-…` record.
On this repository's queue on 2026-12-07 that was 4,337 relink records:
each of three warm passes took 167 to 199 ms,
the first cold pass took 3.3 s,
and 29,405 entries stood in the four folders together.

## One real launch on this machine, and the line it printed

A launch of this branch's launcher made a real worktree with the real wrapper.
The wrapper handed a real relink record to the commit service,
and the launcher printed:

```text
worktree add: status 0 (new branch probe/issue-6339-the-launcher-line at main)
dependencies: the worktree add copies node_modules and relinks it; this launcher installs nothing (issue 6339)
relink: claimed for this worktree, in the queue at /home/user/Monochromatic/.git/monochromatic-git-policy-cli/work (issue 6339)
```

The add's own line names the record it wrote:
`relink-4243c1bb328196a73206b6837e16589de6af80ae`.
That record stands in `done` now and names the worktree the launch made.
The launcher's `claimed` was the truth at the moment it read,
and the service finished the record afterwards.
The run itself started and took one turn,
which Pi aborted when the run reached its turn cap of one.
The three lines above show one of the things issue 6339 is owed,
the launcher's line naming the relink's queue state for the worktree it added;
the issue stays open for the rest of what it is owed.

## What stays open

- A run's first commands can still read `node_modules` during the relink.
  The launcher does not wait,
  by the determination quoted above.
- A worktree this launcher found already there took no add of its own.
  The line reads the queue for it and prints whatever record names it,
  and the launcher still installs nothing for it.
- The driver reads no queue of its own.
  The read and its wording are exported from this package as `relinkQueueStateOf` and `relinkQueueLineOf`,
  so the driver's own reading has one place to build on rather than a second copy of the four folder names and the record's fields.
  This round put it in two files of its own for that reason,
  and the launcher only prints what they answer.
- A record this reader cannot read is counted,
  and the line says how many beside the state it printed.
  A queue with no readable record naming the worktree is said as a state it could not read.
- The control that holds all of this runs the launcher through its own stand-ins,
  with one record in each of the four folders,
  a worktree no record names,
  and a queue git cannot name
  (`package/pi-shared/subagent-driver/src/start-pi-run-in-a-worktree.unit.test.ts`).
