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

## May `file-enforcer` get a pre-release, so the nested session can be released

Written by Claude on 2027-01-01.
It waits here because the music player's alpha does not depend on it.

You said yes to version 0.8.0 of `monochromatic-nested-wayland-session`.
It stopped before anything was published:
its `Cargo.toml` names two test helpers of ours with a version,
and cargo looks for them on crates.io,
where they never go.
Without the version the crate can be packed
(tried on 2027-01-01).
The version is there because `file-enforcer` demands it.
That is mended on `main`,
but the check that runs on each push still uses the released `file-enforcer`,
`0.1.4-alpha.14`,
which would turn red for everybody once the line is changed.

- **Release `0.1.4-alpha.15` of `file-enforcer` (recommended)**:
  a pre-release on GitHub only.
  After it the nested session is released,
  and so can 21 other crates of ours be that would stop at the same place.
- **Leave it**:
  nothing changes for anybody,
  and the nested session stays at 0.7.1
  until `file-enforcer` is released for another reason.

Ranking:
release it,
then leave it,
because only the first lets the version you said yes to come out.

Your rule lets a session publish a pre-release by itself only for a critical bug,
and whether this is one is yours to say.

## How jobs of GitHub reach the Mac

Nothing to answer now.
On 2027-01-01 the owner chose how the program signs in (an app of its own)
and when jobs may use the Mac (whenever memory is free).
On which way a job takes they said:

> I suggest to prototype each option.
> Even when a vendor says something works,
> we can't just take them at their word.

The three ways are being tried that day
([the plan](../planning/github-jobs-on-the-mac-through-mvm.md#what-the-owner-answered-on-2027-01-01)).
The question comes back with what really happened.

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
