# The owner's answers of 2026-12-24 on the file index, stopped containers, test builds and the report to Git

Recorded 2026-12-24T16:10-05:00.
The session asked four questions that had waited in [questions for the owner](../handover/questions-for-the-owner.md);
each answer covers what its option said and nothing more.

## The nightly file index of `locate` skips the folders agents build in

The owner chose "A:
Skip four folders (Recommended)".
The option had named `.claude/worktrees` and `.claude/cli-git-trash` of this repository,
`~/.cargo/build` and `~/temp`,
one line in `/etc/updatedb.conf`,
and a copy of the old file beside it;
`locate` no longer finds files in those four.

Done at 16:05:34 that day
([the page with the measurements](../troubleshooting/plocate-updatedb-walks-every-git-worktree-for-hours.md)).
`.claude/cli-git-trash` stands only while the Git wrapper has something in its trash,
and it did not at that moment.

## A stopped container goes seven days after it ended

The owner chose "A:
Seven days after they ended (Recommended)".
The option had said that this is the time named images and volumes already get,
and what it gives up:
a container the owner wants to start again after more than a week is gone with its files.
It holds for every stopped container,
also for one this repository did not make.

## The test helpers of the wrapper lose the debug information of what they only use

The owner chose "A:
Leave it out in both test packages (Recommended)",
for `cli.container-tests` and `cli.e2e`.
A crash of a helper still names its own file and line;
in the list of callers,
code from used packages shows only the names of functions.
The wrapper itself is not touched.

What the option had promised and what came of it,
measured on the same day in both packages
([the numbers](../../package/git-policy/cli.container-tests/doc/what-makes-one-build-four-gigabytes.md)):
a build of all tests writes about two thirds less,
26.6 GiB before and 9.3 GiB after for the container tests.
The "faster builds" of the option did not show in wall time;
a rebuild after a change to the wrapper takes about a fifth less processor time.

## The defect of Git with push options is reported by the owner

Asked whether to report it,
the owner answered in their own words:

> You write everything anyway EXCEPT the actual report,
> and I'll write in my own words.

So a session prepares all of it:
the facts,
a recreation,
the patch with its test,
and how to send it.
It writes no text of the report,
no subject line and no commit message for the patch,
and sends nothing.

The facts,
the recreation and the patch stand with [the page](../troubleshooting/git-push-dry-run-with-push-options-ends-without-a-word.md),
and [the runbook](../runbook/report-gits-push-option-defect-from-a-fastmail-address.md) says how to send it.
It recommends the report alone first,
because of what the Git project says about AI help.

## A tool of its own cleans up after Podman

Recorded 2026-12-24T16:42-05:00.
While the rule for stopped containers was being built into `cargo-shadow`,
the owner wrote,
unasked:

> Also,
> cargo-shadow shouldn't be responsible for cleaning up podman state beyond its own builds.
> Make a different tool or something that does that.

So what `cargo-shadow lean run` does for Podman's images,
volumes,
containers and helper processes moves to another tool,
and `cargo-shadow` keeps only what its own builds leave.
The bars decided before stay as they are:
a day for an image without a name and for the working container of an ended build,
seven days for images with a name,
for volumes and,
since that day,
for stopped containers.

Asked the same day what the tool is called and how often it runs,
the owner chose "podman-lean"
(over `podman-leftover-cleanup`,
which the session had recommended,
and `container-cleanup`)
and "Once an hour (Recommended)".
The question had said that `podman-lean` is short and close to `cargo-shadow lean`,
and that the word alone does not say that something is deleted.
It had said of the hour that a user timer of its own starts one pass,
and that unused images can stay up to an hour longer than today when the drive fills up fast.

## The filling of a new worktree's build folders: it stays, and it is filtered

Asked at 2026-12-24T18:23:52-05:00,
answered at 2026-12-24T18:27:12-05:00.

The question said that the filling of build folders stretches the drive's write cycles to 49 s,
that one of 38 fillings had been used,
and offered to stop the filling (recommended by Claude),
to fill on request,
to keep a file system of its own for each build folder,
or to fill in portions.
The owner chose none of them:

> Somehow I feel like all of these options are not good...surely there is a better way?
> And one of the reasons we built the pre-copying is because agents frequently rebuild everything or simply declare blocked,
> which is worse.
> And what about filtering?

What the question had left out,
and what was found after it:

- The count of one in 38 was skewed by Claude's own briefs,
  which tell every writer to build in a folder outside (`CARGO_BUILD_BUILD_DIR`),
  so that no writer ever met a filling.
- The filling clones the whole build folder of the main checkout and cleans the worktree's own packages out afterwards.
  Of 1,967,003 blocks cloned for all workspaces,
  47,392 are libraries a new worktree can use;
  the rest are old test programs,
  `incremental` folders and local packages.
- Cargo's `-Zshared-object-storage` (merged on 2026-12-07) stores equal results once and does not yet reuse them for another
  workspace's build ([rust-lang/cargo#5931](https://github.com/rust-lang/cargo/issues/5931)),
  so it saves room and no time.
- One build folder for all worktrees waits on one lock,
  and Cargo's finer locks can stop two builds for good
  ([rust-lang/cargo#17508](https://github.com/rust-lang/cargo/issues/17508)).

So the filling stays for every new worktree and leaves out what the worktree cannot use
(`perf/git-policy-cli-a-new-worktree-gets-only-the-finished-libraries-it-can-use`,
**Written by Claude** from the owner's hint).
Once it is released,
the briefs of writers stop naming a build folder of their own.

## The old scratch folder on the second drive goes, and the daily cleanup covers it

Asked at 2026-12-24T18:40:34-05:00,
answered at 2026-12-24T18:42:01-05:00:
"A:
Delete,
and clean daily (Recommended)"
(over deleting once and over leaving it).

`/mnt/encrypted/temp` was `~/temp` until that moved to the drive of the home folder,
and no rule had reached it since:
5,879 folders,
nearly all of November,
314 GB.
Before the question the session had looked through 1,980 repositories in it for commits that exist nowhere else
and found one,
made by a test.
The question said that reports nobody had copied into the repository would be gone.

The rule is `~/.config/user-tmpfiles.d/scratch-on-the-second-drive.conf`:
what is older than 24 hours by every timestamp goes,
as in `~/temp`.
