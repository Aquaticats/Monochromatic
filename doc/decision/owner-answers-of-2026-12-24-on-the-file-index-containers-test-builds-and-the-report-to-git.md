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
