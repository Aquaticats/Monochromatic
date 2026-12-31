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

## Which program starts the helpers in the tests of mvm

Asked on 2026-12-31;
the owner answered "Not sure yet."
Not urgent.

The tests of `mvm` start small TypeScript programs that play `ssh` and the like.
One test file starts 985 of them in a run.
`mvm` itself runs under Node in every choice.
One start of the `ssh` helper on the owner's computer,
thirty runs each in turns on 2026-12-31:

- Node,
  as before:
  71 to 79 ms.
- Node,
  with the helper bundled into one file:
  34 ms.
- Bun:
  13 to 14 ms.
- A small client that asks a helper which keeps running:
  4.5 ms.

One test file uses Bun on `main` since 2026-12-31
(`package/mvm/cli/src/backend/hyper-v/windows-machine.unit.test.ts`);
at GitHub it fell from 212 to 273 seconds to 80 to 97.
The change for the other files waits on the branch
`perf/mvm-cli-every-stand-in-starts-under-bun` and does not land before the answer.

Measured on this computer on 2026-12-31 at 03:15 to 03:20,
one run each,
the thirty test files that are slowest at GitHub,
four at once:

- Node:
  1,680 seconds of computing time,
  over after 274 seconds.
- Bun,
  from that branch:
  741 seconds of computing time,
  over after 149 seconds.

The choices,
best first:

- Bun,
  and Node where Bun is missing (recommended).
  For it:
  the fastest of the three,
  with no build step before the tests;
  the helpers use no Bun APIs.
  Against it:
  a second runtime in the tests,
  which can behave differently with signals or streams.
- Node with bundled helpers.
  For it:
  no second runtime,
  and half the start time.
  Against it:
  slower than Bun,
  and a forgotten build step would test an old helper.
- Node as before.
  For it:
  the helpers run on what `mvm` runs on.
  Against it:
  the slowest test file is in the job that ends last.

A helper that keeps running is left out:
tests of how `mvm` ends a program would prove less.

On the same day the owner asked whether `mvm` should be rewritten in Rust.
The answer given was "not now":
about 130,000 lines of program code that changed in 1,981 commits within 30 days
(2,715 with merges,
which is the number the owner was told first;
more than half fell on 2026-12-25 and 2026-12-26),
and its time goes into waiting for machines and networks.
In Rust this question would go away.
The owner then asked whether a rewrite would speed up the tests.
Calculated from the number of programs those thirty files start,
and from what one start costs:
all of `mvm` in Rust would save about 840 of 1,442 seconds,
Bun for the helpers alone about 620.
The Rust number is calculated and not measured,
because no such program exists.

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
