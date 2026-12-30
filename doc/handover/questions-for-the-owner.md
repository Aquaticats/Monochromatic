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

## May version 0.8.0 of the scanner forbidden-strings be released

Written on 2026-12-30.
Not urgent.

`forbidden-strings` looks for texts that must not stand in a repository,
such as secrets.
Its last release is 0.7.0.

What its users get:

- `--all` respects `.gitignore` in a folder that is no Git repository too.
- A rule that could never match,
  because of how it is written,
  is refused with its line.
  Until now it was accepted and did nothing.
- A rule file is compiled several times faster:
  259 rules take 13.8 seconds instead of 103.3 on eight processors.
- The README says how to install it and how to check a download.

What they have to know:
rule files with such a rule stop working until the line is changed,
and a repository that has a `forbidden-strings.append.txt` uses it by default.
That is why it would be 0.8.0 and not 0.7.1.
[The changelog](../../package/forbidden-strings/cli/CHANGELOG.md) says how to rewrite each form.

What was checked:
a dry run of the release on 2026-12-30 was green,
with the programs for all its systems built and 407 tests passed.
Each changed behavior was compared with 0.7.0 side by side.
Nothing has to be installed on this computer:
the scanner is built into the Git program.

The choices,
best first:

- Release it (recommended).
  For it:
  the four things above,
  and four issues that wait for it can be closed.
  Against it:
  a user with one of the refused rules has to change a line.
- Wait for more changes.
  For it:
  one release fewer.
  Against it:
  users go on with rules that silently do nothing.

Releasing ranks first because the planned changes are in and a rule that does nothing is worse than one that is refused.

## Shall Pi sessions still get the limits planned in August

Written on 2026-12-30.
Not urgent.

In August you confirmed a plan that keeps a Pi session from using up this computer
([the plan](../planning/pi-resource-limited-execution.md),
[issue 470](https://github.com/Aquaticats/Monochromatic/issues/470)).
Nothing of it is in use,
and two things have changed since:

- The Pi runs that agents start have a limit for memory,
  processors and time each.
  Only a Pi you start by hand in a terminal has none.
- The plan gives each command at most 4 GB of memory and two processors,
  whatever the command is.
  Later rules say the opposite:
  each command is sized to what it does,
  and a real job may use almost the whole computer.

The choices,
best first:

- One limit for the whole session,
  taken from the memory and processors of the computer when Pi starts,
  and none for the single command (recommended).
  For it:
  a session that runs away ends alone,
  and a large build still runs.
  Against it:
  one command can use up what its session has,
  and a command that starts a unit of its own is outside the limit.
- Build nothing,
  and close the issue.
  For it:
  no work,
  and the runs of agents are limited already.
  Against it:
  a Pi started by hand can still use up the memory.
- Build the plan as it stands.
  For it:
  a single command cannot use up its session.
  Against it:
  every command that needs more than 4 GB is ended,
  and the numbers were chosen when the computer had half the processors.

One limit ranks before none because the session started by hand is the only one without a limit.
None ranks before the plan as it stands because fixed small limits would end builds the later rules allow.

## May version 154 of the Git program be released and installed

Written on 2026-12-30.
Not urgent.

What you get:

- Leftovers of interrupted and of removed worktrees go away by themselves.
- `doctor` names only what needs a person,
  and gives a count for the rest.
- A notice about a saved merge whose branch is gone is told once and then removed.
- The rules of a repository are compiled once and kept,
  not again for every new worktree.

What was checked:
the whole test run of `main` is green,
and another model read the whole version and found no path that deletes something in use.
A rehearsal of the release ran the long tests.
Its release check was green.
One storage test was red,
because the test itself looked too early in two places;
the program had done its part.
Both are mended,
ten rounds in a row were green,
and so is the run of `main` with it.

The choices,
best first:

- Release it and install it for your account (recommended).
  For it:
  the four things above.
  Against it:
  nothing known.
  Root keeps version 152,
  because nothing root runs has changed,
  so no key touch is needed.
- Wait for more changes.
  For it:
  one release fewer.
  Against it:
  leftovers stay until then.

Releasing ranks first because the planned changes are in and waiting gains nothing.

## May cargo-shadow be released and installed with the repaired updater

Written on 2026-12-30.
Needed before the next nightly update,
or that night no Rust library moves.

The nightly update of the Rust libraries stopped whole when one library was refused.
The repair is on `main` since 2026-12-30 08:10
([issue 7335](https://github.com/Aquaticats/Monochromatic/issues/7335)):
now only the library that brought the refused one in stays at its version,
and everything else moves.
Tried on this repository,
it moved 32 versions and held one library back for the refused `sqlstate`.
Those 32 versions are on `main` too,
and the whole test run with them was green.
The nightly update runs the installed program,
which does not have the repair yet.

The choices,
best first:

- Release `0.1.5-alpha.74` and install it (recommended).
  For it:
  the libraries move again every night,
  also when a later library is refused.
  Against it:
  nothing known;
  besides this repair the release holds only newer versions of the libraries the program is built from.
- Wait for more changes.
  For it:
  one release fewer.
  Against it:
  every night until then ends without an update.

Release ranks first because waiting costs an update each night and gains nothing.

## May the number of file watches for containers be set back to normal

Written on 2026-12-30.
Not urgent.

Since 2026-12-28 no program in a Podman container on this computer can watch files for changes.
A trial of the music player set the number of watches to 0,
and all containers share that number
([what happened](../troubleshooting/rootless-podman-containers-share-the-limits-in-proc-sys-user.md)).
Programs outside containers are not touched.
It waits for the owner because it is a setting of the running system.

The choices,
best first:

- Set it back now (recommended):
  `podman unshare sh -c 'echo 2147483647 > /proc/sys/user/max_inotify_watches'`.
  For it:
  containers see changes again at once,
  and the number is the one every new namespace starts with.
  Against it:
  nothing known.
- Leave it until the next restart,
  which sets it back by itself.
  For it:
  nobody does anything.
  Against it:
  until then a test or a recording that watches files in a container fails here or shows wrong results.

Setting it back ranks first because it takes a second and ends wrong results;
waiting gains nothing.

## May the new version of the library sqlstate be used, although it names another source than before

Written on 2026-12-30.
Not urgent.
The repaired updater holds back only what brings this library in,
and today that is one library,
`jsonschema` 0.68.0.

The nightly update refuses a library whose new version names another source than the one before,
because that is how a library that was taken over would look.
In the nights of 2026-12-29 and 2026-12-30 it met `sqlstate` 0.2.0
([issue 7335](https://github.com/Aquaticats/Monochromatic/issues/7335)).
None of our programs uses it today.
The new version of `email_address`,
0.3.1,
brings it in together with the database library `diesel`.

What was checked on 2026-12-30:

- Version 0.1.0 came from `lucis-fluxum/sqlstate-rs` in 2021.
  Version 0.2.0 names `diesel-rs/diesel` and was published on 2026-11-13 by `weiznich`,
  the only owner of the library at crates.io now.
- Every file of the published version equals the one at commit `1a1d315e42da` of `diesel-rs/diesel`.
  That commit is signed and lies on the main branch of the project.
- It has no build script,
  and its source uses no unsafe code,
  no files,
  no network and no other programs.

The choices,
best first:

- Allow exactly this version (recommended).
  One line in `rust-catalog.toml`,
  as for the four libraries of 2026-12-25.
  For it:
  the checks found an ordinary handover to a known project,
  and the library that waits for it moves again.
  Against it:
  `diesel` stands in our lock files,
  although nothing of ours talks to a database.
- Stay with the old `email_address`.
  For it:
  two libraries fewer in the lock files.
  Against it:
  every later version of `email_address` and of what needs it waits as well,
  fixes included.

Allow ranks first because the evidence is good and nothing has to wait;
staying gains only shorter lock files.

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
