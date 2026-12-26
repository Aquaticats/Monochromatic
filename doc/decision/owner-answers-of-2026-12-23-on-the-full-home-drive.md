# The owner's answers of 2026-12-23 on the full home drive

Recorded 2026-12-23T14:37:00-05:00.
The home drive was full at 12:47 and at 13:25 that day,
and programs of every session failed to write.

## What is left of the checkout's move on 2026-12-13

Asked what should happen to the old checkout in `/home/.checkout-recovery.thjr3wsHBn` (225 GB)
and the snapshot `zpcachyos/ROOT/cos/home@before-checkout-migration-2026-12-13` (52 GB more),
the owner chose "A:
Delete both (Recommended)".
The question had said that the state of the home folder of 2026-12-13 is gone for good with the snapshot,
and that the runbook asked to keep both until the move was verified,
which it was on 2026-12-15.

## The cleanup of build folders has to be stronger

The session had said that `cargo-shadow lean run` works and falls behind,
mostly because of the session's own parallel builds.
The owner answered:

> no,
> that just implies cargo-shadow isn't cleaning up aggressively enough.

What the session found then:
96,027 build folders stood under `~/.cargo/build`,
60,056 of them not changed for over two days.
The program kept a folder for seven days,
and for twenty-one when nothing named its workspace.
Those two numbers were a session's picks with the owner's veto open
(`package/cargo-shadow/cli/src/lean_policy.rs`);
the owner's own words of 2026-11-28 were "once it was not built for a day"
([answers of that day](owner-answers-of-2026-11-28-guests-swap-drives-removal-and-releases.md)).
A pass also needs 0.7 seconds for each folder,
which is 19 hours for that many.

So the rule is:

- a build folder goes whole once it was not built for a day,
  whatever is known about its workspace;
- when the drive is short of room,
  folders no build holds go before that,
  the one not built for the longest time first,
  until there is room again;
- neither may wait for a pass that takes hours.

The session's own pick,
open to the owner's veto,
is what "short of room" means:
less free room than the drive lost within one pass on 2026-12-22,
343.5 GiB between 07:17 and 10:22
(`journalctl --user --unit=cargo-shadow-lean.service`).

## The build folders of a worktree that is gone go at the next pass

Measured on 2026-12-24 at 00:21:
657 GB of the 1,189 GB of build folders belonged to 110 worktrees that no longer existed
([whose the folders are](../../package/cargo-shadow/cli/doc/why-one-day-makes-thousands-of-build-folders.md)).
They waited for the bar of one day.
Cargo puts the path of the project into the folder's name,
so only a new worktree at exactly the same path could use such a folder again.

Asked when `cargo-shadow` should delete them,
the owner chose "A:
At the next pass (Recommended)"
(recorded 2026-12-24T00:45:37-05:00).
The question had said that a pass starts about every 25 minutes,
that a worktree made again at the same path starts its first build from nothing,
and that a folder a running program uses still stays.
The options not taken were three hours,
and a day as before.

The bar of one day still holds for the folder of a workspace that exists,
and for one whose workspace nothing names.

## A program that hides what it runs keeps nothing

Three cleanups kept everything because some process of the account could not be read:
`chromapm store prune` deleted no old version,
the Git wrapper left landed worktrees in place,
and the processes were always the same kind,
a browser,
the window manager,
a password manager.
The session had proposed to tell those apart by their name,
command line and start.
The owner answered:

> On processes:
> We can never enumerate all the browsers and the like.

So no name and no kind of program decides,
in any cleanup of this repository.
Only evidence that a process uses a thing keeps it:
a readable program,
working folder,
open file or mapping inside it,
a held lock,
or a command line that names it.
What keeps a removal from doing harm is the removal itself:
what it checks about the files,
and that it renames before it deletes.

Extended on 2026-12-25 to a cleanup that runs in a container or sandbox,
where it cannot see the programs outside.
The commit service removed nothing there,
a precaution the session had added after a release review
and never put to the owner.
Told that this cleanup is stricter,
"if it can't see every program,
it removes nothing",
the owner answered:

> no,
> too strict.

So not seeing every program keeps nothing either.
Until a release of the wrapper carries that,
its commit service still waits in a container.

## systemd-tmpfiles

The owner asked "And is systemd-tmpfiles not working?"
and then wrote "Fix systemd-tmpfiles."
Every run of the account's daily clean of `~/temp` since at least 2026-12-19 had ended with status 73.
The cause and the repair are in
[its own page](../troubleshooting/systemd-tmpfiles-cannot-empty-a-folder-its-owner-may-not-write-to.md).

## AppArmor

The owner wrote "And widen apparmor."
and then "Also check other packages for this flags.d pattern and maybe update the apparmor rule in AGENTS.md".
What was widened,
and that one profile only had been taken back by an update,
is in the [tuning record](../troubleshooting/cachyos-apparmor-enforcement-workload-tuning.md).
`AGENTS.md` holds no rule on AppArmor;
it stands in the skill `troubleshooting-doc`,
which loads at every denial,
and now names the place an update keeps.
