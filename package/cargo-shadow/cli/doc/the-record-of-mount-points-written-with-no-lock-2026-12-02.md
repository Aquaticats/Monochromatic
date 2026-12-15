# The record of mount points is read, extended and written with no lock

**Historical behavior through 0.1.5-alpha.52.**
The current [mount writer](../src/lean_mounts/the_mount_git_confirmed.rs) holds a nonblocking kernel lock on a stable sibling file.
The kernel releases the claim on close across PID namespaces.
Readers still use the original text format.
Earlier writers can still race a current writer.
The [confirmed removal procedure](../../../../doc/troubleshooting/cargo-cleanup-after-a-zfs-worktree-removal.md#what-a-confirmed-removal-changes)
describes when a pass can retire an entry.

**Unapproved and non-final.**
The owner declares completion.
Written on 2026-12-02 by the round whose branch is
`fix/cargo-shadow-cli-issue-6881-four-lows-one-carry-over-and-one-sentence-of-the-read-of-0-1-5-alpha-31-are-mended-or-stated`,
on the tree of commit `1e7b3756120c4712cdedc93ae04e8eef80cc07d5`.

## The state this page is about

`lean-mount-points` in the tool's state directory holds one mount point a line,
and a pass of this tool adds the mount points of the table it read and removes none
(`src/lean_mounts/remembered_mount_points.rs`).
Every write is atomic:
the whole text goes into a staging name this pass made for itself
(`<record>.<process number>-<count>.new`,
created with `O_EXCL`),
and one `rename` gives it the record's name,
so a reader never sees half a record and two passes never share a staging file.

The read,
the extension and the write are three steps and no lock stands between them.
Two passes on one state directory can therefore both read the record,
each add a point the other did not see,
and write in turn,
and the later `rename` replaces the file the earlier one wrote:
the point the earlier pass added is gone.

This is L-11 of the second-pass read of `0.1.5-alpha.29`,
marked left there and by the read of `0.1.5-alpha.31`,
and the carry-over of issue 6881.
`README.md` said no pass drops a line,
and said it twice,
so the sentence and the code disagreed.

Two passes at once on one state directory are what `L-1` of the same read reaches across PID namespaces:
two copies of the tool in two containers that share the home folder.
Nothing in this tool starts a second pass against a state directory in use,
but nothing stops a second copy either.

## The ways, each with how it works and what it gives up

Each way was weighed before one was taken.
The repository's rule is that concurrency is lock-free first
(`AGENTS.md` rule `NLK`),
and a lock that cannot be avoided covers the smallest unit.

### A line a file: one folder of the record, one owner per mount point

How it works:
the record becomes a folder,
each mount point one file in it,
named for the folder it holds,
written into a staging name and renamed over its own name.
Two passes that add different mount points write two different names,
so neither replaces the other,
and a point two passes both add holds the same bytes whichever rename lands last.

What it gives up:
the record's shape changes,
so a person no longer reads one file,
and a release before the change reads nothing at that name,
which is why the migration of an existing `lean-mount-points` into the folder would have to be carried by the
same release;
the frozen parsers this crate keeps for its own earlier releases cannot read a folder at all,
which is `the_parser_of_0_1_5_alpha_30_reads_every_folder_this_writer_wrote_and_ignores_the_mark`
and the one beside it (issue 6844);
a host with thousands of mounts gets thousands of files in one folder,
each with a staging name the reaper has to know;
and the mark of a whole record loses its meaning,
because a file written by one rename is whole whatever happens.

Cost:
a round of its own,
and one that reopens the states issue 6844 closed.

### An append-only record

How it works:
a pass writes only the lines it adds,
appending them with `O_APPEND`,
which places one write at the end of a regular file atomically,
so two appenders lose nothing and the reader takes the lines as a set either way.

What it gives up:
the record's mark of being whole is its last line,
and a line appended after the mark leaves a text whose last line is a mount point,
which this version reads as a record that carries no mark,
and the answer it takes for such a text writes the whole file again with the mark,
which is the read-modify-write the way removes.
Moving the mark to the front,
or giving every line a length,
is a format change no earlier release reads.

Cost:
a round,
and a format no earlier release reads.

### A lock beside the record

How it works:
a pass creates `lean-mount-points.lock` with `O_EXCL`,
writes its own process number into it,
reads and writes the record,
and removes the lock;
a pass that finds the lock waits with a bound,
and a lock whose writer is gone is removed the way a staging file of a dead pass is.

What it gives up:
a lock is what `AGENTS.md` rule `NLK` ranks after lock-free,
the lock file is one more name the reaper has to read and remove,
and its liveness read is the one `L-1` of the same second-pass read shows is wrong across PID namespaces,
so a lock broken while its writer lives lets two writers in again.
A pass also waits for another,
which nothing does today.

Cost:
a smaller change than the two above,
and a lock this repository's rule asks to avoid.

### Re-read before the rename and check after it

How it works:
the pass re-reads the record immediately before its rename,
merges what it read again with what it is about to write,
renames,
reads the file back,
and repeats while a point it wrote is missing.

What it gives up:
the window,
and not the property.
Written out,
two passes can both read the record before either of them writes,
and then write one after the other,
so the second writer verifies its own line and finishes while the first writer's line is gone,
which is the loss this page is about.
The way buys a smaller window,
and it costs one more read of the record every pass that writes,
and a bounded number of retries that has to say something when it runs out.

Cost:
a smaller window and no proof.

### State the limit

How it works:
the two sentences that said no pass drops a line say when one can,
and they name this page,
which weighs the ways and says what each costs.

What it gives up:
a line can still be lost,
and a mount point lost that way is a folder this tool no longer knows:
the pass that runs while its file system is away reads the workspaces below it as gone,
and a tree idle past its bar is removed.

Cost:
none in code,
and the loss stays.

## What was taken, and why

The limit is stated.
A line is lost only by two passes on one state directory that both read the record before either writes it,
which this tool never starts and a second copy in another container can.
The three ways that close it each cost a format no earlier release reads,
or a lock that the same second-pass read shows cannot be trusted for liveness,
and the fourth buys a smaller window rather than the property,
so a format change or a lock is a decision for the owner and not a mend this round takes.

The sentences that now state it are in `README.md`,
in the passage on the record and in the passage on the bar for turning the cleanup service on,
and in the doc comment of `remember` in `src/lean_mounts/remembered_mount_points.rs`.

## What this page does not say

- No control carries the statement:
  a lost line is a race,
  and a control that produced it by repeating two passes would be the repeated-load loop this machine bans.
- The loss was not produced here.
  It is traced from the source:
  the read of the record in `read_apart`,
  the merge in `remember`,
  and the single `rename` in `save_staged` (`src/lean_progress.rs`),
  with nothing between them that a second pass must respect.
- Two passes at once on one state directory were not run,
  in this host's namespaces or across two of them.
