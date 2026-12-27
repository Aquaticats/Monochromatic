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

## May the Git wrapper's exemption in the lint check go before the package is split up

Written down on 2026-12-27T18:39:38-05:00,
asked once with the question tool that day,
with no answer in two hours.

On 2026-12-06 you chose "Exempt the two (Recommended)":
the lint check on GitHub has ignored two rules in `package/git-policy/cli` since then,
until that package is split up.
The rules are about files of more than 300 code lines,
and about folders that use each other in a loop.
On that day there were 52 such findings.
On 2026-12-27 `main` has none,
and the exemption hid five new ones on a branch,
so GitHub showed that branch green.

- Remove it now (recommended).
  Pro:
  a new finding of the two rules turns the run red,
  as in every other package.
  Con:
  whoever changes the wrapper has to fix such a finding right away,
  also while the split is still ahead.
  First,
  because no old finding is left to protect.
- Keep it until the split.
  Pro:
  the work on the split can pass through long files and loops without a red run.
  Con:
  new findings stay hidden in green runs.
  Second,
  because it protects findings that no longer exist.

The removal is ready on `ci/push-checks-no-lint-finding-of-the-git-wrapper-is-exempt`
and not on `main`.

## How should the bold labels on the website look

Written down on 2026-12-27T12:58:38-05:00,
asked twice with the question tool that day,
and both times the window closed before an answer.
38 linter errors wait for it,
all of them on these pages.

The rule of 2026-12-27 on bold labels also reports the pages "About",
"Portfolio" and "Contact" of the website,
in English and Catalan.
Everywhere else the labels are cleaned up.
A visitor sees,
for example:
"**UI/UX Design**:
user research,
personas,
wireframing" and "**Email**:
the address".

- Keep them bold (recommended).
  The linter settings get one exception:
  this one rule is off for the folder with the page texts,
  `package/ssg/aquati.cat/src/content`,
  and for nothing else.
  Pro:
  visitors see no change,
  and the lists stay easy to skim.
  Con:
  a topic that hides in bold on these pages is no longer reported.
- Plain labels:
  "UI/UX Design:
  user research,
  personas,
  wireframing".
  Pro:
  no exception to the rule.
  Con:
  the lists are harder to skim,
  and visitors see the change.
- Headings,
  each with its text below it.
  Pro:
  every topic is in the outline of the page,
  which helps people who use a screen reader.
  Con:
  the pages get much longer,
  and "Email" becomes a heading over a single link.

Ranking:
bold > plain > headings.
Bold beats plain because visitors skim these lists,
and the rule is about the outline of our documents,
not about the look of a page.
Plain beats headings because these lists are short entries and not chapters.

Answer:

## Should async-prompt replace the prompts of fish and zsh

Written down on 2026-12-27T11:34:00-05:00,
not asked with the question tool yet.
Nothing waits for it.

`async-prompt` can put itself into every shell now.
The owner said on 2026-12-27 that tools with a hook go "across every shell",
and this one would take the place of a prompt somebody has set up:
fish shows Pure with a clock of the owner's own on the first line
(`_pure_print_prompt_rows`),
and zsh shows Powerlevel10k.
bash has `async-prompt` already,
and PowerShell has no prompt of its own,
so it gets it without a question.

- Leave fish and zsh as they are (what Claude would do until the owner has looked at it there).
  For it:
  the clock and what `~/.p10k.zsh` sets stay.
  Against it:
  two shells keep a prompt that is not ours.
- Try it in one new terminal first:
  `async-prompt init fish | source` in fish,
  `eval "$(async-prompt init zsh)"` in zsh.
  It lasts until that terminal is closed and changes no file.
  For it:
  the owner sees it before deciding.
  Against it:
  a line to type.
- Put it into both.
  For it:
  one prompt in all four shells.
  Against it:
  Pure and Powerlevel10k no longer show,
  and the clock is gone unless `async-prompt` is set up to draw one.

The first is before the second because nothing is lost by waiting,
and the second before the third because it shows the result before anything changes.

## Should the commands of agents get a project's tools after cd, and our versions of cargo and search first

Written down on 2026-12-27T12:53:00-05:00,
not asked with the question tool yet.
Nothing waits for it.

The owner's `~/.bashrc` ends on its sixth line for a shell without a prompt
(`[[ $- != *i* ]] && return`),
and Claude Code runs each command in such a shell.
So the hook of `chromapm` does not count there,
and neither did the files `.cache/path.*` before it.
A command of Claude has the `PATH` of the terminal that Claude was started in:
started in the checkout,
`pants` is there everywhere,
and it is the one of the main checkout,
also after `cd` into a worktree.
`cargo` is the system's.
Tried on copies on 2026-12-27 with the line of `chromapm` above that sixth line:
after `cd` into a worktree `cargo` was the `cargo-shadow` of that worktree,
`pants` was there,
and `cd` into a missing folder still failed as it should.

- Leave it (what holds now).
  For it:
  running agents see no change.
  Against it:
  an agent whose Claude was started outside the checkout finds no `pants` after `cd`,
  and no agent of Claude uses `cargo-shadow`,
  `search-shadow` or `pnpm-shadow` by itself.
- Let `chromapm init` put its line above such a line,
  for bash.
  For it:
  agents get the tools of the worktree they stand in,
  and our versions of `cargo`,
  `pnpm` and the search tools first,
  which is what those were made for.
  Against it:
  it changes how every command of every agent finds these programs,
  all at once,
  and a mistake in one of them would reach all of them.

The first stands before the second because that change is large,
and nobody has asked for it on this computer.
The second is what the three programs were built for,
so it is the better end once the owner wants it.

## May copies of fresh files stop waiting for the disk

Asked with the question tool on 2026-12-27T08:02:49-05:00 and not answered.
Nothing waits for it.

On the owner's computer `cp` of a tiny file that was just written took 139,
108 and 37 seconds on that morning,
while the disk was busy;
the same copy without cloning took 3 to 4 milliseconds each time.
`cp` clones on ZFS,
and a clone of a file that is not on the disk yet waits until ZFS has written what it collected.
On a quiet disk nobody notices.
`zfs_bclone_wait_dirty` decides it:
1 waits,
which is what ZFS brings,
and with 0 the clone gives up at once and `cp` copies the bytes
([what was measured](../troubleshooting/zfs-block-cloning-waits-for-a-freshly-written-source-to-sync.md)).
Both ways to change it need the owner's key or password.

- Set it to 0 now and for good (what Claude would do).
  For it:
  no program waits for the disk only to copy a fresh file,
  also after a restart,
  and one line in `/etc/modprobe.d/zfs.conf` takes it back.
  Against it:
  a fresh file that is copied takes its space twice.
- Set it to 0 until the next restart.
  For it:
  the owner can watch it first.
  Against it:
  after a restart the wait is back,
  and nobody remembers why.
- Leave it.
  For it:
  every copy stays a clone and saves space.
  Against it:
  on a busy disk programs that copy fresh files wait for a minute or more.

The first is before the second because it solves it for good,
and the second before the third because it helps at once.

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
  and trials that need a signed build wait.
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
