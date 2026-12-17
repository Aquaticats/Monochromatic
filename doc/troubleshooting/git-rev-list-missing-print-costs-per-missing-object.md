# Git 2.56.1 pays about 200 microseconds for every object `rev-list --missing=print` reports gone

Note 2026-12-16T23:25:58-05:00:
`package/git-policy/cli/src/native/landing/service_object_questions_left_to_git.rs` is now `package/git-policy/cli/src/waiting_your_turn_to_change_git_files/asking_git_what_the_object_reader_would_not_answer/service_object_questions_left_to_git.rs`,
moved 2026-12-08 in `0438c730a8` and moved again
2026-12-10 in `cc9762a824`.
`package/git-policy/cli/src/native/push/child_watch_step_bounds_and_errors.rs` is now `package/starting-and-watching-programs/core-rust/src/watching_a_started_program_until_it_stops_making_progress/watch_step_limits_and_errors.rs`,
moved 2026-12-08 in `0438c730a8` and moved again
2026-12-09 in `b5e650de3c`.
`package/git-policy/cli/src/native/worktree/worktree_clone_conversion_size_read_git_read.rs` is now `package/git-policy/cli/src/extra_working_folders_for_one_project/making_a_worktree_quickly/worktree_clone_conversion_size_read_git_read.rs`,
moved 2026-12-08 in `0438c730a8` and moved again
2026-12-10 in `3bfda14f60`.

**Unapproved and non-final.**
This note records what Git 2.56.1 does with a list of object names that are gone,
measured on 2026-11-28 in the wrapper gate's own image,
and what a caller that only needs one gone object can do instead.
It was written for issue 6684:
a landing control that asks about 51,151 absent names crossed the wrapper's own 120-second bound for a Git step
on a GitHub-hosted runner,
while the same control passes on this project's machine.
Nothing here is filed upstream,
and the owner has not approved or finalized this note.

## Symptom

A Git step that should read nothing but object names crosses a step bound.
The wrapper's own sentence for that ending is built by `step_ended_at_its_ceiling_text`
in `package/git-policy/cli/src/native/push/child_watch_step_bounds_and_errors.rs`:

```text
{waiting_for} ran for {seconds} seconds, the longest the wrapper lets one step run, and was ended
```

The failing run's log holds that sentence with the step's own words in place of the fields,
quoted in `doc/planning/github-hosted-runners-for-package-checks-and-a-guest.md`,
"The trial run of 2026-11-28":

```text
ran for 120 seconds, the longest the wrapper lets one step run, and was ended
```

The same command over the same list answered in 10.3 seconds in the gate's image held to four CPUs on 2026-11-28,
so the bound is not the thing to read first:
the command's cost is what crosses it on a machine that gives the step less of a CPU.

## Root cause

Git's cost is per name that Git has to report gone,
and it is not the cost of reading the object store:

- the walk over 51,151 absent 40-digit names took 9.41 to 9.53 seconds,
  three rounds,
  in the gate's image held to four CPUs,
  with the names and the repository on the fixture tmpfs;
- the same names through one `git cat-file --batch-check` took 0.46 to 0.48 seconds,
  the same three rounds and the same filesystem;
- 51,151 copies of one name the store *does* hold went through the same walk in 26 milliseconds
  on the image's own overlay filesystem,
  so the cost follows names Git cannot read,
  not names in general;
- on the image's overlay filesystem the walk's cost grows faster than the list:
  6,400 absent names 786 ms,
  12,800 1,900 ms,
  25,600 5,144 ms,
  51,151 15,033 ms.
  That is 1.4 to 1.7 times the cost per name at each doubling,
  and the run-to-run spread of one size is wide:
  the same 51,151 names took 9.7 to 15.0 seconds across the probes in section `Root cause`,
  so only the trend is worth quoting.

The mechanism inside Git was not traced in its source.
What the probes exclude is the walk's own bookkeeping and its output:

- `--no-walk=unsorted` and `--no-walk`,
  which stop the commit-date ordering of the revision list:
  9,767 ms and 9,927 ms against 10,593 ms for `--missing=print --stdin` alone
  (empty repository on the fixture tmpfs,
  51,151 absent names);
- `--objects`,
  added to a plain `--missing=print --stdin`:
  11,681 ms against 10,593 ms;
- `--quiet`,
  which drops the `?` lines:
  13,701 ms against 14,294 ms for the wrapper's own command line;
- the syscall time of one run was 0.94 seconds of its 11.2 seconds,
  so the cost is inside Git's own work,
  not in file system lookups.

Two documented facts matter to a caller and are worth stating apart from the cost:

- `rev-list --objects --missing=print --stdin` never fetches.
  It printed `?<name>` for a promised-but-absent object in a partial clone,
  with and without `GIT_NO_LAZY_FETCH=1`.
- `cat-file --batch-check` does fetch in a partial clone.
  In a partial clone whose cone left a blob out,
  and whose promisor remote was a local path,
  it printed the object as present (`<oid> blob 4`) without `GIT_NO_LAZY_FETCH`,
  and `<oid> missing` with it.
  So the cheap ask answers the same store differently unless that variable is set.

## Verification

Version:
`git version 2.56.1`,
the release the gate image installs:
`pacman`'s package on the image built 2026-11-28T17:10:36-05:00.

Harness:
one container per round,
from the gate's own image with the wrapper's test binary baked in and nothing mounted from the host:

```sh
# inputs baked into the image; the fixture root is the tmpfs the gate gives its suite
podman run --rm --cpus 4 --memory 4g --pids-limit 1024 --blkio-weight 10 --network=none \
  --tmpfs /work/package/git-policy/cli/target/gate-fixtures:rw,size=768m,mode=1777 \
  --env CLI_GIT_TEST_ROOT=/work/package/git-policy/cli/target/gate-fixtures <image> \
  sh -c 'cd /work/package/git-policy/cli/target/gate-fixtures/probe/r && git init --quiet &&
         seq -f "%040g" 1 51151 > ../names &&
         time git rev-list --objects --no-object-names --missing=print --stdin < ../names > /dev/null'
```

Catalogs:

- names the store does not hold:
  the walk pays per name (the figures in section `Verification`).
- names the store holds:
  51,151 copies of one present blob cost the walk 26 ms.
- a present tree naming a blob the store never had:
  `git mktree --missing` builds the tree,
  and the walk still prints `?<blob>`,
  with and without `--no-walk=unsorted`,
  so a walk remains the only ask that answers what lies below a tree.

## Verified workarounds

1. Ask presence first,
   and walk only when every name is present.
   One `cat-file --batch-check` over all the names answers whether a name is itself gone,
   in 0.46 to 0.48 seconds where the walk took 9.4 to 9.5,
   and the walk is then asked only about a store that still holds every name.
   Tradeoffs:
   one more Git process per question;
   the partial clone above answers present unless the variable below is set;
   and two asks are not atomic against a store that changes between them,
   which the single ask was not against a store that changed during it either.
   This is what the wrapper does now
   (`package/git-policy/cli/src/native/landing/service_object_questions_left_to_git.rs`,
   `objects_missing`).
2. Carry `GIT_NO_LAZY_FETCH=1` on any ask that reads an object's type,
   so a partial clone answers missing instead of fetching the object the question is about.
   The wrapper's early size read already does this for the same reason
   (`package/git-policy/cli/src/native/worktree/worktree_clone_conversion_size_read_git_read.rs`,
   `NO_LAZY_FETCH`,
   which records the Git releases that honour the variable).
   Tradeoffs:
   a Git older than the May 2024 maintenance releases ignores it and can still fetch,
   and that window is what the wrapper's own note records.
3. Hand the walk slices of the names and stop at the first slice whose output holds a `?`.
   Tradeoffs:
   each ask is then smaller than one command line,
   so a control that proves a request too large for one command line still reaches Git no longer proves that;
   the process count grows with the request when nothing is missing;
   and the slices lose the walk's deduplication across them.
   The wrapper does not do this.

## What does not work

- `--no-walk=unsorted`,
  `--no-walk`:
  9,767 ms and 9,927 ms against 10,593 ms,
  inside the spread of the sizes around them.
- `--quiet`:
  13,701 ms,
  no cheaper than printing the lines.
- Asking `--missing=print --stdin` without `--objects`:
  10,593 ms,
  so the object traversal is not the cost.
- `cat-file --batch-check` in a partial clone without `GIT_NO_LAZY_FETCH`:
  it fetched and answered present,
  which is a different answer and a network write.

## Upstream filing decision

Not filed,
and nothing here is ready to file.
Walked against the six constraints on 2026-11-28:

1. Is it upstream's fault?
   Unknown.
   The cost is measured and so is the cheaper ask,
   but no line of Git's source was read to name the code path that pays it,
   so what is recorded is a behaviour,
   not a diagnosis upstream could act on.
2. Can upstream fix it?
   Not known before the code path is named.
3. Are they supporting this use case?
   Unchecked.
   No search of Git's tracker,
   documentation or tests was run for a batch of absent names.
4. Would they welcome our contribution?
   Unchecked.
   `Documentation/SubmittingPatches` was not read for this round,
   and no trust or blocklist system of that project was searched.
5. Will they likely fix it?
   Unchecked.
   No duplicate search of Git's tracker and no look at commits in the path was run.
6. Has a minimal fix been prototyped?
   No.
   The workaround in section `Upstream filing decision` is a caller-side change in this repository,
   not a change to Git.

So nothing is filed,
no draft is kept,
and a later round that wants to file this must first trace the code path,
search the tracker for a duplicate,
read that project's contribution rules and trust system,
and prototype a change in a fork.
