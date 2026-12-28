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

## With the next touch of the key: may a finished worktree go with a file `main` has since deleted

A worktree is a copy of the whole repository folder,
ignored files included.
When its branch is on `main`,
the commit service removes it,
but not while it holds an ignored file that `main` does not hold with the same bytes.
An unchanged copy of a file that `main` still has does not keep it.
An unchanged copy of a file that `main` has deleted since keeps it for good,
because that copy can be the last one.

On 2026-12-28 nine finished worktrees stood for this reason alone:
each held `package/file-manager/variant-qt/.qmlls.ini`,
three lines a Qt build writes,
inherited from the main folder and never changed.
They were removed by hand.

- A:
  an ignored file that came with the copy and was never changed keeps no finished worktree,
  whether `main` still has it or not.
  Pro:
  finished worktrees go by themselves again.
  Con:
  when somebody deletes an ignored file from the main folder by mistake,
  a finished worktree no longer keeps a last copy of it.
  A worktree still in use keeps its copy as before.
- B:
  as today.
  Pro:
  such a last copy stays until a person looks.
  Con:
  every ignored file deleted from `main` holds every worktree made before,
  until each is removed by hand.

Ranking:
A > B,
because the file is no work of that worktree,
and a copy that exists by chance in some finished worktrees is no backup to count on.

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
