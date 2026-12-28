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

## Should the Cargo repair carry the keyed build folder or the newer of the two

The wrapper's Cargo repair clones the build directory `cargo metadata` reports
(`package/git-policy/cli/README.md`).
Measured on 2026-11-08:
with the shadow on `PATH` that was the toolchain-keyed folder (929 MiB),
and with the shadow off `PATH` Cargo's hash-shaped folder (2.0 KiB),
so without the shadow the repair cannot carry the source checkout's keyed build state.
The record names two ways:
this program carrying cargo-shadow's keying rule,
which crosses the boundary that keeps the rule in cargo-shadow,
or carrying whichever of the two build folders holds newer state,
which keeps the rule where it is and still needs this answer.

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
