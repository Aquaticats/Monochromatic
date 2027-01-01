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

## May the new mvm reach the internet, and root's copy be renewed: one touch of the key

Put here on 2027-01-01.
`mvm` is being rewritten in Rust,
and the new program is a file the firewall on this computer does not know yet.
When it asks Google or Amazon for a list of machines,
the firewall shows a question on your desktop,
and refuses when nobody answers.
That happened on 2027-01-01 at 11:17.
Until the answer no session starts the new program in a way that reaches the internet;
its tests use stand-ins,
and today's `mvm` works as before.

The change is one more program in the rule that already allows this repository's own programs
([what the rule is and why](../troubleshooting/opensnitch-1-8-auto-reject-blocks-toolchain-updates.md)).
It lets the new `mvm` connect to any address,
as the others of that rule may.
The rule's file belongs to root,
so it takes a touch of your security key.

With the same touch,
root's copy of the Git program would be renewed.
Root uses that copy only to mount and unmount worktrees,
and that part has changed since the copy was made.
The old copy still works with the new program.

Ranking:
both with one touch > the firewall alone > neither.
The first beats the second because the key is touched once either way.
The second beats the third because the new `mvm` cannot be compared with the real providers before it.

- Both with one touch (recommended).
- The firewall alone.
  Root's copy waits for another day.
- Neither.
  The new `mvm` stays with stand-ins.

## May a new version of cargo-shadow be released

Put here on 2027-01-01.
`cargo-shadow` is the program that stands in front of Cargo and refuses libraries younger than a day.
Your computer already runs a newer build from `main`.
Rented machines and everybody else get the released version,
0.1.5-alpha.74.

What its users gain:

- On a machine that has never downloaded the list of crates,
  the released version skips the check of a library's age and compiles anyway.
  The new one fetches what it needs or refuses.
  Rented machines are such machines.
- The first build in a new worktree takes over what the main checkout has compiled,
  instead of compiling it again.
- Two worktrees that have the same path one after the other no longer mix their compiled files.

Ranking:
release now > release with the next changes.
The first beats the second because the skipped check matters on every rented machine until then.

- Release now (recommended).
- Release with the next changes.

## How jobs of GitHub reach the Mac

Put here on 2026-12-31,
after the question tool had asked and run out without an answer.
Nothing is built before the answers;
until then Mac jobs run at GitHub or Namespace as they do now.
The owner asked for it that day:
GitHub's jobs are to run on the Mac through this computer's `mvm`
([the plan](../planning/github-jobs-on-the-mac-through-mvm.md#what-this-is-for)).

Tried:
a fresh macOS machine on the Mac passed all 2,604 tests of the player's desktop app in 9 minutes 25 seconds.
It had 4 processors and 3 GiB,
because `mvm` takes at most half of the memory that is free.
Namespace's Mac needed 2 minutes 44 seconds.
Preparing and testing took 24 minutes 51 seconds in all;
a kept machine with the tools in it would save the preparing
([the record](../planning/mvm-on-the-windows-computer-and-the-mac-evidence.md#desktop-macos-player-tests-in-a-fresh-machine-under-utm-on-the-mac)).

### Which way a job takes

Ranking:
a fresh machine per job > the program runs the job itself > GitHub's runner on the Mac.
The first beats the second because the job's steps stay as they are.
The second beats the third because the job stays away from your files on the Mac.

- A fresh machine per job (recommended).
  A small program on this computer asks GitHub whether a Mac job waits.
  It makes a fresh macOS machine with `mvm`,
  starts GitHub's own runner in it for that one job,
  and deletes the machine afterwards.
  For it:
  a job sees none of your files,
  and its logs,
  caches and uploads work as now.
  Against it:
  no job starts while this computer is off.
- The program runs the job itself.
  The same fresh machine,
  but our program runs the commands and reports the result to GitHub.
  For it:
  GitHub's runner is not needed.
  Against it:
  every step is written a second time,
  and GitHub offers no way to upload a file from outside a job.
- GitHub's runner on the Mac.
  It is installed once and takes jobs by itself.
  For it:
  the quickest to set up,
  and it works while this computer is off.
  Against it:
  a job runs as your user beside your files,
  and takes memory without asking `mvm`.

### How the program signs in to GitHub

GitHub gives out the sign-in for a one-job runner only to somebody who may change this repository's settings
(the right is called `Administration: write`).
The sign-in lies on this computer and never on the Mac.

Ranking:
an app of its own > a token for this repository > your own sign-in.
The first beats the second because its keys last an hour and nobody has to renew it.
The second beats the third because it reaches this repository alone.

- An app of its own (recommended).
  You make a GitHub App once,
  allow it this repository and that one right,
  and its key lies on this computer.
- A token for this repository.
  Made in a minute;
  it runs out on a day you choose and then has to be made again.
- Your own sign-in.
  Nothing to set up;
  the program could then do everything you can do at GitHub.

### When jobs may use the Mac

Ranking:
whenever memory is free > only while you do not use it.
The first ranks higher because `mvm` already leaves half of the free memory alone,
and a job that waits for you to leave can wait for hours.

- Whenever memory is free (recommended).
  One job at a time.
  You may notice it while you work on the Mac.
- Only while you do not use it.
  You never notice it;
  jobs wait,
  or go to GitHub's Mac after a while.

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
