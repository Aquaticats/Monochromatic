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

## Format the configuration files once, or drop the check that wants them formatted

Put here on 2026-12-26 by the session that sets up CI.
**Written by Claude**.

`dprint` is the program that gives TOML,
JSON,
YAML,
CSS,
HTML and SVG files one layout.
The task `//:lint.dprint` says which files do not have it.
No job has ever run that task,
so nobody saw its answer:
1,244 files on 2026-12-26,
among them 563 drawings (SVG),
221 JSON,
138 TOML,
130 HTML,
42 YAML and 19 CSS files.
Until this is answered the task stays as it is,
named in the list of tasks no job runs.

- **Format the configuration files once and check them from then on (recommended).**
  TOML,
  JSON,
  YAML and CSS are formatted in one commit,
  drawings and HTML pages are left out,
  and every push that changes such a file is checked.
  For it:
  these are the files people and agents edit by hand,
  and the check takes seconds.
  Against it:
  one commit changes about 420 files,
  and branches that are being written then can conflict with it.
- **Drop the check.**
  `//:format` still formats when somebody runs it.
  For it:
  nothing to do and no conflicts.
  Against it:
  the layout of these files keeps drifting,
  and no push says so.
- **Format everything.**
  For it:
  one rule with no exception.
  Against it:
  693 drawings and pages change as well,
  which nobody edits by hand line by line.

Ranking:
format the configuration files > drop the check > format everything,
because a check on files people edit saves later noise for one commit's price,
and changing the drawings buys nothing that dropping the check would lose.

## May GitHub ask before it runs a workflow for any outside contributor

Put here on 2026-12-26 by the session that moves the push checks to Namespace machines.
**Written by Claude**.

A pull request from somebody's fork brings its own copy of the workflow files,
and a workflow file names the machine it runs on.
Since the owner connected Namespace to this repository,
such a file can name a Namespace machine.
It would then use the plan's minutes,
and it would hold the token every job there gets for the owner's Namespace account.
Nothing in our own workflow files can prevent that,
because the pull request brings different ones.

GitHub asks the owner before it runs a workflow only for people who never had a change accepted here
(`first_time_contributors`).
GitHub's documentation warns that with this setting
[a user that has had any commit or pull request merged does not require approval](https://docs.github.com/en/repositories/managing-your-repositorys-settings-and-features/enabling-features-for-your-repository/managing-github-actions-settings-for-a-repository#:~:text=a%20user%20that%20has%20had%20any%20commit%20or%20pull%20request%20merged%20into%20the%20repository%20will%20not%20require%20approval).
One outside person has had a change accepted so far.
Namespace's pages on caches and runners name no protection against pull requests from forks.

- **Ask for everybody outside (recommended).**
  The setting becomes `all_external_contributors`.
  For it:
  no outside file runs on any machine before the owner has looked at it.
  Against it:
  one click for each pull request of a person who contributed before,
  and nothing runs until then.
- **Leave it.**
  For it:
  nothing to click.
  Against it:
  one accepted typo fix is enough to use the plan and to get the token.

Ranking:
ask for everybody outside > leave it,
because outside pull requests are rare here and the token is worth more than a click.
A session can set it with one command once the owner says yes.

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

- **Later.**
  The runbook stays ready,
  and trials that need a signed build wait.
  For it:
  no fee and no paperwork yet.
  Against it:
  macOS warns everybody who opens the app.
- **Start now.**
  The owner follows the runbook,
  after a session has brought its old `mise` commands up to date.
  For it:
  an app that opens without a warning.
  Against it:
  the yearly fee,
  the paperwork and some days of waiting.
- **Never sign.**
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
