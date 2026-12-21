# Why Git test services held merged ZFS worktrees

## Reproducing issue 7135 at 2026-12-20T22:15:39-05:00

Codex tried normal removal of the merged `async-prompt-cli-reading-git-status` worktree.
The wrapper found mount copies in system services and open files in commit services.
The mount in `systemd-udevd` had `master:569`,
matching the checkout mount's `shared:569`.
Four Git services still held test logs open on file descriptors 1 and 2.
Their files belonged to disposable repositories inside the worktree.
Unlinking the files does not close the descriptors.

Codex checked the [permission to retire orphaned test services][permission] against each process.
The checks covered user,
executable,
process start time,
parent,
test paths and service identity.
The creator was gone.
The service was idle with no children or connected clients.
Codex checked the open files,
listener and journal before asking it to retire.
The greeting had to identify the installed release and the process start time still had to match.

After those services exited,
`git worktree remove` succeeded without force.
The same `systemd-udevd` process was alive and its mount copy had gone.
This identifies the open files as holders in this case.
It does not prove every mount in a separate namespace follows the original unmount.

## Checking the other merged clones at 2026-12-20T23:27:08-05:00

The first journal check excluded three services with retry plans.
Codex checked each plan's repository,
Git directory,
branch,
object and parent.
All referred to initial test commits.
Two repositories had only wrapper state left.
The remaining repository's only reflog entry matched its initial commit and it had no remote.
No plan could send work to a real destination.

Counting unique process IDs and worktree paths in the retirement records gave 154 services across 13 worktrees.
Codex verified each exit after the service's own retirement request.
Normal removal succeeded for all those worktrees.
No system service was stopped.
The incomplete add in issue 7134 was separate and its copied draft stayed in place.

## Checking the correction at 2026-12-20T23:23:20-05:00

Codex originally read the absence of a process note as preventing any stop at an abstract address.
In a disposable repository,
`git monochromatic-git-policy-cli service status` reported a running service at an abstract name.
`git monochromatic-git-policy-cli service stop` reported that it "was asked to leave and has left."
The process exited.
`stop_at_the_address` in `management_service_stop.rs` asks before it considers a signal.
Only a signal needs the process note.
A separate disposable service also exited on its own after its repository went away.
This experiment did not establish a general failure of idle retirement.

The [prompt fixture][fixture] asks its own wrapped commit service to leave before the test removes its repository.
The wrapper now names open files before mount copies and explains how to check the distinction.
Codex checked the merged change in `9737ec261d3`.
The prompt suite passed 317 tests and no matching fixture service remained in that worktree.
The removal selection passed 23 tests.
The combined removal and recovery selection passed 44 tests on `main`.
The installed wrapper at that check was `0.6.1-alpha.123` and predates the diagnostic change.
The permission covers the cleanup.
This record cites no acceptance of the implementation.

[permission]: ../../../../doc/decision/ownership-of-mvm-git-pi-chromapm-and-the-shadows.md
[fixture]: ../../../async-prompt/cli/tests/finish_fixture_commit/mod.rs

## Published wrapper check at 2026-12-21T00:09:56-05:00

Codex dispatched [Git alpha.124][release] after the [guest checks][guest] and host selection.
The alpha used the [landing check exception][alpha].
Codex checked the [published archive][publish] against the release checksum,
the GitHub asset digest and the build attestation for `ec8b99707ce`.
The `native.install` target moved the checkout and machine-global locks to `0.6.1-alpha.124`.
The checkout lock commit was `a8928a809d7`.
The installed program matched the executable inside the archive.

Following the [handler procedure][handler],
Codex compared the root-owned temporary file with the installed executable before the rename
and checked the destination afterwards.
The account and handler both reported `0.6.1-alpha.124`.
The handler was owned by `root:root` with mode `0755`.
No manual backup was made.
The doctor reported `zfs: handler-installation: pass` and identified the copied administration in issue 7134.
The overall report also contained findings about older slot records.
The preserved worktree stayed mounted.

Codex added a detached ZFS worktree at the lock commit.
The add took 135.978 seconds including the pointer exchange.
The doctor ran concurrently for part of that interval.
This observation has no paired control and cannot assign the elapsed time to the scans in issue 7138.
The registration held the requested commit,
the relink job completed and the launcher ran Node from the new worktree.

Codex held the disposable worktree's `README.md` open on descriptor 9 in the parent shell.
The child running `git worktree remove` inherited no copy of that descriptor.
Removal exited 1 and the path still existed.
The report said "Check open files and working directories first."
It named the parent shell before the namespace copies and disclosed 83 incomplete namespace reads.
After that descriptor closed,
normal removal succeeded and cleared the registration,
binding,
clone dataset and origin snapshot.
No service was stopped to pass this check.

## Ordinary removal at 2026-12-21T00:14:45-05:00

Codex checked the merged PowerShell prompt test worktree at `89a91e31fd4`.
It included the fixture change in `17c4ca674f3`.
The tracked diff and dry run for untracked files were empty.
Codex checked the ignored listing,
working directories and pending commands.
The installed wrapper removed the worktree and its registration,
released the lock and removed the origin snapshot.
This used no force and required no service stop.
Codex closed issue 7135 with this [ordinary outcome][outcome] and the controlled refusal.

[outcome]: https://github.com/Aquaticats/Monochromatic/issues/7135

[release]: https://github.com/Aquaticats/Monochromatic/actions/runs/50731149546
[guest]: checking-interrupted-zfs-adds-on-a-real-guest-2026-12-20.md
[alpha]: ../../../../doc/decision/owner-answers-of-2026-12-19-the-end-of-mise-and-the-file-enforcer-watch-at-login.md
[publish]: https://github.com/Aquaticats/Monochromatic/actions/runs/50731358482
[handler]: ../../../../doc/runbook/zfs-checkout-migration-and-boot-setup.md#the-release-that-unmounts-at-the-slot
