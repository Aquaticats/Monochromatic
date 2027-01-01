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

## How many processors may be rented at Google at once

Put here on 2027-01-01,
because only you can answer for your account.
Nothing waits for it except speed:
runs that find no room wait or end red.

Google lets all machines of the account have 128 processors together.
You asked for that number on 2026-12-25.
In the night to 2027-01-01 it was full:
112 were in use when a run asked for 32 more.
From now on the large test runs of every agent's branch rent there too,
with 16 or 32 processors each.

A higher limit costs nothing by itself;
only what runs is paid.
What it changes is how much could be spent at once if something went wrong:
128 spot processors cost about half a dollar an hour,
512 about two,
and machines nobody takes back about ten times that.

Ranking:
512 > 256 > stay at 128.
The first beats the second because Google may cut down what one asks for,
and asking twice costs another wait.
The second beats the third because the limit was full in the first night.

- Ask for 512 (recommended).
  An agent sends the request through Google's own quota service;
  Google decides,
  sometimes at once and sometimes after days.
- Ask for 256.
  The same,
  with half the amount that could run at once.
- Stay at 128.
  Runs then go on to other providers when Google is full,
  which costs about twice as much there.

Answer:

## How much memory this computer keeps for files

Put here on 2027-01-01,
after the question tool had asked on 2026-12-31 and run out without an answer.
Nothing was changed.

ZFS keeps files it has read in memory,
so they need not come from the disk again.
It may use up to 65 GB,
but it aims for 2,
measured twice:
on 2026-12-31 in the evening and on 2027-01-01 at 04:02.
Both times about 16,000 to 18,000 reads a second went to the disk instead,
and half of the time every running program stood waiting for it.

The cause is a setting of yours from November:
always keep 8 GB free,
so that a virtual machine can start.
Only 4 to 5 GB are free,
so ZFS gives up its file memory until nothing is left to give.

Ranking:
2 GB free and at least 8 GB for files > only 2 GB free > leave the settings.
The first beats the second because other programs could otherwise still push the file memory down to nothing.
The second beats the third because the third leaves the cause in place.

- Keep 2 GB free,
  and at least 8 GB for files (recommended).
  Tried first,
  ten minutes with the old and ten with the new setting,
  twice each;
  taken back when the disk reads do not clearly drop.
  Against it:
  a large virtual machine may have to wait until memory becomes free.
- Keep 2 GB free,
  and no lower bound for files.
- Leave the settings,
  and only clear out the 5 GB that lie in `/tmp`,
  which is memory too.

Answer:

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

## Freya or Slint for the desktop window of the music player

Put here on 2026-12-31 while the owner slept;
nothing waits for it.
The owner wanted Freya tried beside Slint and the trial thrown away
([D220](../../package/music-player/design/decisions.md)).
The trial is measured.
A page with the comparison,
the pictures and the choices is on the owner's computer:
`~/Downloads/Freya beside Slint/index.html`.

Found:
Freya starts about one frame sooner without a graphics card (75 ms against 93),
needs a little less memory and is the smaller program.
Typing Chinese,
the screen reader,
names in every script and the Mac are even.
A list of 100,000 songs scrolls smoothly in both.
The trial stopped answering there at first,
which was our trial's mistake and not Freya's.
On Windows its real window had drawn nothing after 60 seconds,
and it cannot be built without X11 today.
The records:
[typing Chinese](../audit/music-player-typing-chinese-with-fcitx-in-the-freya-window-2026-12-31.md),
[screen reader and names](../audit/music-player-freya-window-beside-slint-window-screen-reader-and-names-2026-12-31.md),
[start, memory and scrolling](../audit/music-player-freya-beside-slint-start-memory-scrolling-2026-12-31.md),
[Windows and the Mac](../audit/the-freya-window-beside-the-slint-window-on-windows-and-the-mac.md).

- Stay with Slint and delete the trial (recommended).
  Nothing a person would notice is lost,
  and the records stay.
- Stay with Slint and measure again when Freya has a release that builds without X11.
  Its weak points may go by then;
  the records make a second look cheap without this note too.
- Move the desktop window to Freya.
  First somebody has to find out why the window stays empty on Windows,
  and take X11 out of a copy of Freya.
  The Android screens are generated from the `.slint` files,
  so the generator would have to write Freya from them as well,
  or each app gets screens of its own again.

## Our font axis property for Slint: in which form is it offered

Put here on 2026-12-31 while the owner slept;
nothing waits for it.
The owner said yes to a pull request once the property runs in the player,
and wanted to read the text first.
The text,
and what has to be true before it is sent,
is in [our font axis property, offered to Slint](../planning/our-font-axis-property-offered-to-slint.md).

New since that yes:
Slint's maintainers want such settings as a list,
which ours is,
but one of them wants all font properties gathered into one value first,
and their rules ask to talk about a new public property before it is built.

Ranking:
a draft pull request that asks > an issue that asks > waiting.
The first beats the second because they can try the code while they answer.
The second beats the third because we learn whether our copy has to last.

- A draft pull request whose first paragraph asks about the form (recommended).
  They see what it does and answer with the code in front of them.
  They may say no to work that is already done.
- An issue that asks,
  and the code after their answer.
  It follows their rules to the letter.
  It takes one more round,
  and the code stays unseen until then.
- Wait until Slint has its single font value.
  Nothing is sent.
  Our copy of Slint has to be kept up for longer.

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
