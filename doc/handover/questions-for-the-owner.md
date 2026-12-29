# Questions for the owner

Open questions that no session is asking right now,
newest first.
This file is open in Zed,
which reloads it when it changes on disk and the tab has no unsaved edits.
Write your answer under a question and save;
a session re-reads this file before every update,
so a saved answer is never overwritten.
An answered question moves to the canonical doc it belongs to and leaves this file.

What belongs here,
in the owner's words:

- 2026-12-15:
  "And only ask me when I'm really needed."
- "Please make any non-destructive options (when they are the ones I would likely have picked) yourself from now on for
  this session."
  So this file holds only choices that are destructive,
  reach outside this machine,
  or where the likely pick is unclear.
- 2026-12-17:
  "Do not ask me "what do you still want" on things that don't have adverse interactions.
  Assume I want everything.
  But don't start working on them now."
  So the issue of such a wish stays open,
  and nobody starts on it unasked.

Entries that left this file are kept whole:
[moved out on 2026-12-25](questions-for-the-owner-moved-out-2026-12-25/README.md),
[sorted on 2026-12-15](questions-for-the-owner-sorted-2026-12-15/README.md).

## May version 152 of the Git program be released and installed

Its changes are on `main`,
and the run of `main` that tests everything listed under "What it brings" is green since 2026-12-29 16:20
([52612964797](https://github.com/Aquaticats/Monochromatic/actions/runs/52612964797)).
A reading of the whole version then found faults.
They get mended first;
a yes given now is used once the mends are on `main` and its run is green.

What it brings:

- Removing a worktree answers sooner,
  also right after it was made.
  The folder is renamed,
  and the files are deleted afterwards in the background,
  so the disk space is free a little later.
  In 19 removals in turns on a rented machine,
  1,000 files each,
  the new version took 0.06 to 0.08 seconds and version 151 took 0.07 to 0.10.
  Where every single deletion takes a millisecond longer,
  it was 0.2 to 0.6 seconds against 1.3.
- Making a worktree leaves out a step that has nothing to do
  when the main folder already stands at the wanted commit.
  The gain is estimated at about half a second of six;
  it gets measured after the installation.
- A worktree can be removed while the program's own cleanup is removing it.
- A branch that follows another name is backed up under its own name.
- No false alarm any more that a commit is only on this computer.
- A new worktree carries no trash of an earlier one along,
  and prints no lines about steps that need nothing.
- A background service that starts no longer takes the cleanup of finished worktrees away from one that is still
  running it,
  and work that was put off is not lost when it is looked at too early.
  Version 151 has both faults.

What gets mended before the release:

- After a restart of the computer at the wrong moment,
  the folder of a removed ordinary worktree stayed on the disk.
  The mend is on `main` since 2026-12-29 16:17.
- When a branch follows another remote than `origin`,
  the backup went to that remote,
  though the answer of 2026-12-29 names only `origin`.
  The mend is on `main` since 2026-12-29 16:12.
- When `origin` already holds a branch of the same name that the local branch never had,
  the backup merges it into the local branch by itself.
- When a backup fails and another branch at the remote already holds the commit,
  nothing says that it failed.
- A typed removal of a worktree can wait up to 50 seconds for another removal of the same worktree,
  and does not look again afterwards.
  A file written in that time would be deleted with the worktree.
- A typed removal also waits behind the command that takes a removal back,
  and then removes the worktree that command has just restored.
- An older version that still runs beside the new one cannot read who is removing a worktree,
  and advises deleting that note by hand.
- Removing a worktree on ZFS deletes a commit that no branch names,
  without a word.

The last one was seen in a trial with the installed version 151,
which has it too.
The others were read in the source,
and none of them has been met in use.

One test of the cleanup was red once on 2026-12-29.
Its log and the source explain it:
a background service that started took the cleanup away from the one that was running it,
which is one of the two faults of version 151 that this version mends.

Choices:

- Release and install as soon as these mends are on a green `main`.
  For it:
  removals,
  backups and the background work get better,
  and three known faults of version 151 end.
  Against it:
  parts that are new on this computer can hold faults nobody has read or tested.
- Stay at version 151 for now.
  For it:
  nothing changes on this computer.
  Against it:
  the known faults of version 151 stay,
  the one that deletes a commit among them.

Ranking:
release after these mends > stay,
because version 151 can lose work in a way that is known,
and the new version ends that.

## May the part of the Git program that runs as root be updated

It stands at version 149,
and needs one touch of the security key,
which blinks for about half a minute.
Asked on 2026-12-28 and 2026-12-29 with no answer.
Nothing is broken meanwhile.

- With version 152,
  in one touch.
  For it:
  one touch in place of two.
  Against it:
  it waits for that release.
- Now,
  to version 151.
  For it:
  the older part goes sooner.
  Against it:
  a second touch for version 152.

Ranking:
with version 152 > now,
because one touch does both.

## May two leftovers in the main folder be deleted

Git lists them as unknown at every `git status`,
and no session here made them knowingly:

- `limit`,
  an empty file of 2026-12-24 21:54;
- `.local/`,
  a folder of 2026-12-20 22:38 that holds one small file GitHub's command-line tool writes for itself.

Deleting them ends the two lines.
Keeping them costs nothing but those lines.
Ranking:
delete > keep,
because one is empty and the tool writes the other again when it needs it.

## Shall the three videos of `wfwc` be filmed again with PowerShell 7

Asked through the question tool twice on 2026-12-28;
both times the tool's time ran out with no answer.
Nothing waits for it.

The README of our Windows firewall tool
([`package/windows-firewall/command-app/README.md`](../../package/windows-firewall/command-app/README.md))
has three videos that show the old Windows PowerShell 5.1:
allowing a program from the list,
the first start,
and answering the window when a program is stopped.
They are recorded in a throwaway Windows Server 2025,
never on the owner's computer.

- Film and replace.
  Three new videos are uploaded publicly to GitHub,
  as a comment on issue 7260,
  and the links in the README change.
  For it:
  the README shows the PowerShell our tools are made for.
  Against it:
  three more public files,
  and a Windows machine runs for the filming.
- Leave them.
  For it:
  no work,
  and nothing new is published.
  Against it:
  the README keeps showing a PowerShell our tools no longer support.

Ranking:
film and replace > leave them,
because the owner decided that our tools mean PowerShell 7 and the README is the first thing a user sees;
the commands in the old videos are still right,
so leaving them breaks nothing.

## Ask on 2027-01-31: does the owner want the Apple developer account

Asked on 2026-12-25;
the owner answered "Ask me again on Jan 31st."
No session asks before that day.
A user timer on the owner's computer,
`remind-to-ask-about-the-apple-developer-account-2027-01-31.timer`,
shows a notification that morning,
or at the next login after it.
Delete the timer and its service once the question is answered.

A Mac opens the music player without a warning only when the app is signed,
and signing needs an account that only the owner can open.
The plan is an organization account,
so that the organization's name shows and not the owner's.
It costs 99 USD a year,
and needs a registered Canadian entity and its D-U-N-S number,
which is free and can take several business days
([the runbook](../../package/music-player/desktop-app/HANDOVER.macos-signing-credentials.md)).

- Later.
  The runbook stays ready,
  and only trials that need Apple's own signature wait;
  notifications and media keys do not.
  For it:
  no fee and no paperwork yet.
  Against it:
  macOS warns everybody who opens the app.
- Start now.
  The owner follows the runbook,
  after a session has brought its old `mise` commands up to date.
  For it:
  an app that opens without a warning.
  Against it:
  the yearly fee,
  the paperwork and some days of waiting.
- Never sign.
  The signing code goes.
  For it:
  less to maintain.
  Against it:
  everybody on a Mac has to get past the warning for good.

The ranking of 2026-12-25 was later > start now > never,
because the player still changed a lot and nothing else depended on the account.
Check on the day whether that still holds.

## Waiting for new drafts: may the reports to other projects be posted

The owner said on 2026-12-25 that all of them need editing and updates first
([the answer and the list](../decision/owner-answers-of-2026-12-25-on-the-questions-backlog.md#reports-to-other-projects)).
Each is asked through the question tool,
with its full text,
once its draft is up to date.
