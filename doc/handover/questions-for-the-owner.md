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
On Windows its real window had drawn nothing after 60 seconds,
it cannot be built without X11 today,
and the trial stops answering in a list of 100,000 songs;
whether Freya or our trial is the reason is being found out.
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
  mend the long list and take X11 out of a copy of Freya.
  The Android screens are generated from the `.slint` files,
  so the generator would have to write Freya from them as well,
  or each app gets screens of its own again.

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
