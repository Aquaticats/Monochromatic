# The owner's answers of 2026-12-15: the backup client, dead issues, the documentation pass, the watcher fix and a CPU sign

Status:
the owner's answers,
recorded at 2026-12-15T15:03:02-05:00 by the Claude Code session the owner asked that day to cut the backlog.
Each answer is quoted as the question tool returned it.
What the session did about each is stated beside it and is unapproved and non-final.

The first four answers came between 2026-12-15T14:37:09-05:00 and 2026-12-15T14:41:24-05:00,
and the second four between 2026-12-15T14:56:27-05:00 and 2026-12-15T14:59:48-05:00;
those are the session's clock readings on either side of each dialog.

## Where the Kopia repository lives: pCloud through `pcloudcc`, built from source

Asked where the workstation's Kopia repository should live,
with four options
(pCloud through the kept `pcloudcc` binary,
a new Garage S3 bucket,
another S3 provider,
pCloud through an `rclone` mount),
the owner typed:

> Keep pcloud,
> pcloudcc.
> We are supposed to install from source and fix anything not working ourselves by forking it.

So the repository stays on pCloud through the pCloud console client,
and the client is built from its source,
with what does not work fixed in a fork.
The kept 2.0.1 binary is not what gets installed.

What the session did:
it started a round that builds the upstream source in a capped container and records what the build takes,
and it marked the Steps of `doc/runbook/turn-the-workstations-kopia-backup-back-on.md` that install the kept binary as superseded.
The runbook is rewritten when the round has reported.

### No rule in `AGENTS.md` for it: "No rule. This is very situation specific."

The session found no rule in `AGENTS.md` that states the owner's sentence,
and proposed one:
"A third-party program this machine runs that the distribution does not package is built from its source,
never installed as a kept binary;
what does not work is fixed in a fork under the owner's account."
The owner answered:

> No rule.
> This is very situation specific.

So the sentence binds the pCloud client and nothing else,
and this record is where it stands.

## Closing the issues the reading found dead

Reading rounds of 2026-12-15 marked 326 open issues as dead:
214 of the 1,134 outside the review of 2026-10-31 as no longer holding,
and 112 of the review's own whose cited paths are gone.
Asked whether they may be closed,
the owner chose:

> Sample,
> then close both (Recommended)

The option's words:
twenty drawn at random from each set and checked by hand against the issue and the tree;
all forty right,
then all 326 closed,
each with one comment naming its evidence and its record;
any wrong,
nothing closed and the count brought back.

The hand check found one wrong,
so nothing was closed and the session asked again with the count:
every one of the 32 it read of the 112 holds
(the twenty drawn,
and all fourteen outside the one cluster of the deleted TypeScript `file-enforcer`),
19 of the 20 drawn from the 214 are right,
and 20 of the 214 say in their own words that something remains.
The owner chose:

> Close the 112 and the 194 (Recommended)

The option's words:
306 closed with the comment the owner had seen,
a fix as completed,
a removed subject and the 112 as not planned;
the 20 that name a remainder stay open,
and the eight of those that wait only for the owner's sign-off come back as a question of their own.

What the session did:
it wrote the 306 comments to files,
scanned each for private shapes,
and started a unit that closes one issue every sixteen seconds,
skipping any issue that changed since the morning's export.
The record of the check and of each close is
`doc/audit/the-hand-check-of-the-dead-issue-verdicts-and-the-closes-of-2026-12-15.md`.

## The review's open issues whose paths still stand: "Documentation only (Recommended)"

The review of 2026-10-31 left 3,615 open issues whose cited paths all stand,
1,976 of them labelled `documentation`.
Samples of twenty per label found 5,
0 and 1 dead among the documentation,
bug and enhancement issues.
Asked whether rounds should read the rest,
the owner chose:

> Documentation only (Recommended)

What the session did:
it started 98 rounds of twenty over the 1,956 unread documentation issues,
at most twenty running at once,
each given its issues' texts in a file so that no round asks GitHub for them.
The first rounds took about a fifth of the tokens the owner was quoted.

### What becomes of those that still hold: "Close what loses nothing (Recommended)"

Asked what becomes of the review's issues that still hold,
the owner chose:

> Close what loses nothing (Recommended)

The option's words:
among issues a round found still holding,
one that no run met and that loses nothing a user meets is closed as not planned,
with a comment naming its record and the sizing rule;
one a run met,
or that costs a user work,
time or a wrong result,
stays open.
It applies only to issues a round has read.

What the session did:
each round's brief now names the two facts in fixed words
(`met by a run` or `a reader's observation`;
`work`,
`a wrong result`,
`time` or `nothing a user meets`),
so that a script applies the owner's rule to what the rounds wrote.

## The hardware watcher's false reset record: "Merge as it is"

A round's fix for issue 6967 stopped the watcher attesting a reset from a short read of the previous boot's journal,
and made such an ending a symptom shown at normal urgency.
Asked whether to merge it and then make it stay on screen,
to merge it as it is,
or to leave `main` as it is,
the owner typed:

> Merge as it is,
> because KDE notification center doesn't really lose notifications.

What the session did:
it merged the branch as `5284fe34db`,
restarted the watcher at 2026-12-15T14:43:05-05:00 and closed issue 6967
(`doc/runbook/hardware-error-watch-on-this-machine.md`,
"The watcher restarted on the fix for issue 6967").

## A kernel line for CPU 2, twice since the firmware change: "Trace it (Recommended)"

The restart showed a kernel line the journal never held,
`clocksource: Watchdog remote CPU 2 read timed out`,
written at 2026-12-15T08:53:48-05:00;
the watcher's log holds the same line for the same CPU from 2026-11-29T06:01:25-05:00.
Both came after the owner's firmware change of 2026-11-29.
Told of it and asked what should follow,
the owner chose:

> Trace it (Recommended)

The option's words:
one read-only round on what the kernel source says the line means and what can cause it,
and on what this machine's records hold about both moments,
changing nothing on the machine.

What the session did:
it started that round,
and filed the gap that hid the line for 5 hours 49 minutes as issue 6970.

### Told what the trace found: keep watching, and read what others report

Added at 2026-12-15T15:27:32-05:00.
The trace found that the line means CPU 2 missed a 50 microsecond handshake with the boot CPU,
which the kernel logs at info level,
once per boot,
and then tries again
([the troubleshooting record](../troubleshooting/linux-clocksource-watchdog-remote-cpu-read-timed-out-is-a-50-microsecond-handshake-miss.md)).
Asked whether to keep watching,
to arm a root trace,
or to treat the line as noise,
the owner typed,
between 2026-12-15T15:20:04-05:00 and 2026-12-15T15:22:31-05:00:

> Keep watching,
> and check what others are saying,
> especially with CO and PBO.

and a little later,
between 2026-12-15T15:22:31-05:00 and 2026-12-15T15:23:47-05:00:

> Oh and:
> Find out why it's info instead of something worse or less worse.

CO is AMD's Curve Optimizer and PBO is Precision Boost Overdrive.

What the session did:
it started one read-only round on what others report about the line with those two settings,
and another on why the kernel prints it at info level.
Nothing was changed on the machine.

## The eight issues that waited only for a sign-off

Reading rounds had kept eight issues out of the closes because their own record says the work is merged and only the owner's sign-off is missing.
A further round checked each one's claims against `origin/main`
([its record](../audit/eight-issues-that-wait-for-the-owners-sign-off-checked-against-main-2026-12-15.md)):
for four everything asked stands,
and for four a named part is missing.

Asked which of the first four to sign off,
the owner ticked all of them:

> 6326 mise task arguments,
> 6439 cargo-shadow status 69,
> 6474 owned test children,
> 6650 nested-scope control

Asked what becomes of the other four
(6376,
6380,
6420 and 6435),
the owner chose:

> Keep open,
> name remainder (Recommended)

Both answers came between 2026-12-15T15:25:46-05:00 and 2026-12-15T15:27:32-05:00.

What the session did:
it closed the four signed off,
each with a comment that names the check,
and left one comment on each of the other four saying what stands and what is missing.

## The parked questions, as the triage of 2026-12-15 left them

Six rounds classed the 161 groups of parked questions
([their files](../handover/questions-for-the-owner-sorted-2026-12-15/)):
forty parts need the owner,
and the rest are settled by a rule or a record,
are picks with the veto open,
or are overtaken.
The answers below came through the question tool;
each heading names the group it answers.

### Group 1, the upstream `oxlint` issue: "Keep holding"

Answered between 2026-12-15T15:30:37-05:00 and 2026-12-15T15:38:38-05:00,
the session's clock readings on either side of the dialog,
with the two parts after it.
Asked whether the session may file the drafted `oxlint` issue and its prototyped fix from the owner's account,
the issue alone,
or nothing,
the owner chose:

> Keep holding

So nothing is posted.
The draft and the patch stay in the troubleshooting record,
and the `--ignore-pattern '**/uses'` workaround stays in the lint commands.

### Group 4, part a, the leftover folders of landed worktrees: "Remove when no Git work"

Asked what should happen to the five folders a failed removal left,
about 20 GiB that the wrapper names once and never removes,
the owner chose,
against the session's first-ranked option of keeping them:

> Remove when no Git work

The option's words:
a later wrapper command looks at a kept folder again and removes it when every file in it is ignored or equals `main`.
The session did not ask the owner's reason:
the choice applies to a leftover folder the bar Git itself applies to a clean worktree,
and it spares the 9,692 files that no rule accounts for.

What the session did:
it filed issue 6971 for the wrapper's lane,
which another session holds,
and built nothing.

### Group 17, what `mvm destroy` does with a machine's shared files: "Pick stands (Recommended)"

Asked whether the pick of issue 6717 stands,
that a destroy removes the machine's folder with whatever its `shared` folder holds and prints the count first,
the owner chose:

> Pick stands (Recommended)

So the veto on that pick is closed.

## Who runs the backup runbook, and when the owner is asked

### "You run everything. You have sudo passwordless. And only ask me when I'm really needed."

Answered between 2026-12-15T15:39:20-05:00 and 2026-12-15T15:41:40-05:00,
the time of the record's commit before the dialog and the session's next clock reading,
together with the cleanup bar of Group 22.
Asked who runs which of the backup runbook's steps,
with the session's first-ranked option that the owner type the five steps needing `sudo` or the account name,
the owner typed:

> You run everything.
> You have sudo passwordless.
> And only ask me when I'm really needed.

What the session takes from it,
as its own reading:

- The runbook's `sudo` commands are the session's to run,
  and so is what running it turns up on this machine:
  reading the audit log for a denial,
  and widening an AppArmor profile's local file.
  The standing bound on `sudo` elsewhere is not lifted by these words.
- The account name is never typed or printed by the session:
  it was copied by a script from the unit file kept from the previous operating system into the new unit file.
- A question goes to the owner only when the work cannot go on without them.
  The parked questions of the triage are no longer brought four at a time;
  each stays written,
  ready to ask,
  in [the triage files](../handover/questions-for-the-owner-sorted-2026-12-15/),
  and one is asked when the work it decides is next.

The session proposes no rule text for `AGENTS.md` here and edits none:
the sentence is the owner's,
and the existing rules on asking already point the same way.

### Group 22, the cleanup bar of `cargo-shadow`: "Keep seven days"

Asked whether a build tree that lists dependency names the reader cannot resolve should wait for the twenty-one-day bar,
the session's first-ranked option,
or fall at seven idle days on one gone absolute path as today,
the owner chose:

> Keep seven days

So the present behaviour stands and is now a decided bar,
no longer one the README leaves for an owner to weigh.
The session did not ask for the owner's reason:
what the choice removes is build trees,
which a build makes again.
The package is another session's,
so its README's sentence is that session's to update.

### "I'll be your meat proxy for links you can't access."

Typed while the session worked,
between its clock readings of 2026-12-15T15:47:36-05:00 and 2026-12-15T15:50:05-05:00.
So a link that no route of the session reaches may be handed to the owner to open;
the session tries its own routes first.

### The login to pCloud by hand

Asked through the question tool to run one command in a terminal of their own,
because pCloud no longer accepts the session the client's database saved and a new login needs the account's password,
the owner ran it and answered,
between 2026-12-15T15:52:25-05:00 and 2026-12-15T15:55:19-05:00:

> Down:
> Everything Downloaded| Up:
> Everything Uploaded,
> status is SCANNING
> fusermount:
> failed to open mountpoint for reading:
> Permission denied
> Down:
> Everything Downloaded| Up:
> Everything Uploaded,
> status is READY
> fusermount:
> failed to open mountpoint for reading:
> Permission denied
>
> Should I press Ctrl+C anyway?

The session answered yes in its running text.
The login had succeeded:
after the client ended at 2026-12-15T15:56:10-05:00 the database held a new session and no password.
The mount had been refused by the `fusermount` AppArmor profile,
which the session widened
([the record](../troubleshooting/cachyos-apparmor-enforcement-workload-tuning.md)).

### "It's fine to reinit kopia's pcloud repo if the data is in fact broken."

Typed while the session worked,
between its clock readings of 2026-12-15T15:58:39-05:00 and 2026-12-15T15:59:21-05:00,
after the session had said that Kopia could not open the repository through the new mount:

> It's fine to reinit kopia's pcloud repo if the data is in fact broken.

The permission has a condition,
and at the time it was given the condition was not met:
for the one index file Kopia could not decrypt,
the checksum pCloud's server holds differs from the bytes the mount returned,
while three other files of the repository matched exactly.
So the stored data was not shown broken;
the client's read of that file was.
The session initializes nothing unless the bytes the server itself sends fail Kopia.

Settled the same afternoon:
the repository is kept.
One of pCloud's two download hosts sends a corrupt copy of one index file;
the other sends the stored bytes,
and with those Kopia opens the repository with its 539 snapshots
([the record](../troubleshooting/pcloud-download-host-sends-a-corrupt-copy-of-one-kopia-index-file.md)).

### "I don't really want to unlock anything manually?"

Typed while the session worked,
after the session had written that the owner keeps unlocking the encrypted drive by hand and pCloud then starts by itself:

> I don't really want to unlock anything manually?

The session had taken "by hand" from the backup runbook,
and the runbook was wrong:
since 2026-11-28 `mount-860.service` unlocks and mounts the drive when the account's user manager starts,
with a key file on the encrypted system disk.
The runbook is corrected.
`pcloud.service` is now enabled and bound to that mount,
so it starts when the drive appears,
at every boot,
with nothing for the owner to do.
That has not been seen across a boot yet.

### "\"creating several worktrees at once fails (issue 6969)\" - we should fix that asap."

Typed while the session worked,
after its clock reading of 2026-12-15T16:27:29-05:00,
about a sentence of the session's own report on what holds parallel rounds back:

> "creating several worktrees at once fails (issue 6969)" - we should fix that asap.

So the session took the fix itself,
though the Git wrapper is another session's lane:
no commit to the package's behaviour had been made since that morning,
and nobody had taken the issue.
The cause and the repair are in
[the record](../troubleshooting/openzfs-snapshot-request-succeeds-and-still-lists-the-eagain-of-its-first-run.md).

### "Assume all other sessions are dead."

Typed while the session worked,
after its clock reading of 2026-12-15T17:21:19-05:00.

So what the session had left alone as another session's is its own to carry on:
the Git wrapper,
`chromapm` and the shadow tools,
`package/music-player`,
`package/ssg`,
the line-break sweep and `package/cpu-temperature/cli`,
with their handover pages,
worktrees and open work.
The session reads each before it builds on it or removes it,
and keeps what stands nowhere else.
Programs that still run are left running:
the message says whose the work is,
not that anything is to be stopped.

It was about the sessions of that moment,
and is no standing rule.
On 2026-12-16,
recorded at 20:38:14-05:00,
the owner wrote:
"Bro I'm not just running one coding agent session."
and:
"\"assume other sessions are dead\" is back then."
So other sessions are alive unless the owner says otherwise,
Claude Code's and those of other programs alike,
and `package/music-player` is not this session's alone:
that evening another session was building its icon and its mode buttons.
Before this session hands out work in a package,
it looks at who commits there on `main` and leaves what another session is working on to it.

## Translation repair is paused, and the slowdowns are to be fixed

The owner wrote on 2026-12-15,
recorded 2026-12-15T18:18:52-05:00:
"Put any translation repair work in package-paused.
And fix the slowdowns."

- The 36 packages of `package/translation-repair/` moved to `package-paused/translation-repair/` by the steps of `package-paused/README.md`,
  which lists what waits for them when they come back.
  The session read the sentence as being about the packages and the work on them:
  the family's plans,
  audits and handovers stay under `doc/`,
  and no new round starts on them.
- The slowdowns are those of making worktrees,
  which the session had reported just before:
  issue 6974 and what it names.

## The LFS Worker, `inset`, and the template editor's font

Three questions waited in `doc/handover/questions-for-the-owner.md`.
The owner answered them through the question tool on 2026-12-15,
recorded 2026-12-15T20:14:12-05:00.

### The live LFS Worker takes the upload check now: "Deploy now (Recommended)"

The check of issue 1265 was on `main` and the live Worker did not have it.
The session deployed it at 2026-12-15T20:12:02-05:00.
Before the deploy the Worker took 64 wrong bytes under a name that is not their checksum and stored them.
After it the same request is refused with `400 Digest mismatch` and nothing is stored,
the right bytes of a stored object are taken as before,
and a write without a credential is refused with `401`.
The object the first check stored was deleted with its row in the index.

### CSS does not use `inset`

Asked whether checked CSS may use `inset` (issue 2249),
where the session had recommended allowing it,
the owner answered:
"Ban it.
The reason:
-block and -inline is more predictable than setting all 4.
We frequently need -block and -inline to be different anyway.
If they need to be the same,
then stating it twice makes it more intentional."

So styles write `inset-block` and `inset-inline`,
and the CSS skill,
the type that bans `inset` and the four places that use it follow.
The answer names `inset` alone:
no other shorthand is decided by it.

### The template editor has no monospace font

Asked which font draws the code in the music player's template editor (issue 5205),
the owner asked back:
"Should we really use monospace font for the template editor?"
The session answered no and asked again,
and the owner chose "Inter,
no monospace (Recommended)".

So the template field,
the help line and the insert column take the app's own font on the desktop,
and the Android editor takes its normal text font.
The editor holds one template that wraps and has no columns to keep straight,
what is typed looks like the row it makes,
and nothing more has to be shipped.
The monospace face came from the plan of the editor's study,
which the owner accepted as a whole on 2026-10-06;
no record shows the font chosen by itself.

## Four answers on the firewall's kernel program, the Playwright image, Cargo's build folder and the wrapper's encryption library (recorded 2026-12-15T20:47:55-05:00)

Each was answered in the question tool by picking an option.

### The firewall's kernel program is rebuilt by a pacman hook

The owner picked "Rebuild hook (Recommended)".
The option's text,
quoted:
"A pacman hook runs whenever new kernel headers are installed.
It builds your patched recipe in ~/aur as your user,
against the new kernel,
and installs the result.
I would also build it once now for 7.3.9-1."
What it gives up,
as the question said:
a root hook and a compile in every kernel update,
the build tool `bc` has to stay installed,
and an OpenSnitch restarted between the update and the reboot loads the build for the new kernel.
The ways compared:
`doc/troubleshooting/shelly-3-4-2-no-rebuild-of-a-aur-package-whose-recipe-compiles-against-kernel-headers.md`.

Built and installed by 2026-12-15T21:55:04-05:00:
`package/config/opensnitch-ebpf-module-rebuild` and
`doc/runbook/rebuild-opensnitch-ebpf-module-on-kernel-headers-change.md`.
`bc` is installed as a package of its own,
and the three objects name `7.3.9-1-cachyos`,
the kernel of the next boot.
Not seen yet:
OpenSnitch loading them after that boot,
and the hook running in a real kernel update.

### The daily update moves the Playwright image

The owner picked "Daily update (Recommended)".
The option's text,
quoted:
"When the locked Playwright version moves,
the daily update rewrites the image version and its digest in the same commit.
I move it to 1.66.0 now."
Each Playwright release then publishes a new public image without a question.
It extends the answer of 2026-12-07 on the file's `bun` version.

### Cargo's build folder stays exempt from every worktree policy

The owner picked "Keep exemption (Recommended)".
This replaces item 4.5 of `doc/decision/cli-git-wrapper-owner-answers-2026-11-12.md`,
by which a discarding command there was to be refused with an opt-out;
that was never built.
A repository of one's own inside a build folder has no guard there,
as the README of `package/git-policy/cli` says.

### The wrapper moves from ring to aws-lc

The owner picked "Move to aws-lc",
against the recommendation to stay with `ring`.
The option's text,
quoted:
"The wrapper switches to the library rustls prefers,
and both silenced warnings go."
What it costs,
as the question said:
every build of the wrapper also compiles a C library and needs its build tools,
on each platform it is released for.

## Two answers on the guardrail's time and on plugin bundles (recorded 2026-12-16T09:20:34-05:00)

Both were asked together at about 2026-12-15T23:07-05:00 and answered by 2026-12-16T09:20:34-05:00.

### The watcher waits for the guardrail's own limit

Asked whether `guardrail` may take longer than 4 s when the machine stalls,
the owner picked "Wait for its limit (Recommended)".
The option's text,
quoted:
"The watcher leaves hooks that decide whether something may run alone until their own 45 seconds are over,
then ends them as today and logs that a command went through unchecked.
All other hooks keep the 4 seconds."
What it gives up,
as the question said:
a stuck guardrail can hold up a session for up to 45 s instead of 4.
This is an exception to
"A hook run makes no progress when nothing of it moved across two of the watcher's own intervals"
in the owner's answers of 2026-11-29,
and it leaves that rule as it is for every other hook.
The reason is in the watcher's log:
it ended two runs of `ccgr` on 2026-12-08 at 09:03 while the machine stood still,
and Claude Code runs a command whose hook gave no verdict.

#### What is built, and what Claude Code does without a verdict (recorded 2026-12-16T10:29:41-05:00)

Built and running since 2026-12-16:
a hook that decides writes down how long it may take,
the watcher leaves it alone until then,
and the hook's own limit starts before it touches the disk.

Measured on the same day with the installed Claude Code 2.1.348 and the built guardrail,
against a stand-in for the provider,
with one harmless command for each case:

- The registration as it is:
  the command ran when the guardrail was ended with `SIGTERM`,
  when it was killed with `SIGKILL`,
  and when its program file was missing.
  Claude Code showed a warning that the hook gave no usable answer.
- With `"onFailure": "block"` at the hook's entry:
  the command was refused in all three cases,
  with a message that names the hook and that setting.

So the registration decides what happens without a verdict,
and the watcher does not.
The registration is unchanged.

#### A command without a verdict keeps running (recorded 2026-12-16T15:39:56-05:00)

Asked whether Claude Code should refuse a command when the guardrail gives no answer at all,
the owner picked "Keep running it",
against the recommendation to refuse it.
The option's text,
quoted:
"nothing changes;
the command runs and Claude Code shows a warning that the hook gave no usable answer."
What it gives up,
as the question said:
when the computer is overloaded or the plugin is broken,
commands run without being judged,
and the warning may go unnoticed.
What it keeps:
a guardrail that is broken for good never stops a session.
So `"onFailure"` stays out of the registration of `package/claude-code-plugin/guardrail`.

### A check after each push compares each plugin bundle with its source

Asked what checks that a plugin's committed build matches its source (issue 6265),
the owner picked "Check after push (Recommended)".
The option's text,
quoted:
"The checks that run on GitHub after each push build every plugin again and compare the result with the committed file."
What it gives up:
an outdated build is noticed after the push,
and somebody still has to rebuild.
`file-enforcer` does not own these files,
and the Git wrapper refuses no commit for them.

## Two answers on generated files and on line breaks (recorded 2026-12-16T15:52:03-05:00)

Both were asked together on 2026-12-16,
with the options tried in copies of the repository.
The pages are `doc/planning/how-generated-files-are-applied-by-themselves.md`
and `doc/planning/whether-a-commit-inserts-missing-line-breaks.md`.

### Generated files are brought up to date at session start for now

Asked how generated files are brought up to date by themselves (issue 6266),
the owner wrote:

> At session start for now.
> file-enforcer should have a watch mode - we'll enable it and run it as a service at login once we are more confident in it.

The option "At session start" had this text,
quoted:
"the start hook of Claude Code and Pi runs file-enforcer once for the folder the session opens in."
What it gives up,
as the question said:
a session that runs for days never gets a later change,
and the first answer can still read the old copy,
because the hook does not hold the start up.
The watch mode the owner names exists (`file-enforcer watch`),
and nothing starts it.
Two things the trial saw stand before the service at login:
a source that was half saved emptied the copies for a moment,
and a merge conflict copied its markers into them.

### The program that runs the agents inserts missing line breaks

Asked whether a commit inserts missing line breaks in Markdown by itself (issue 6267),
the owner picked "When an agent ends",
against the recommendation that the commit does it.
The option's text,
quoted:
"the program that runs our agents repairs the Markdown an agent changed and adds one more commit to its branch."
What it gives up:
commits of the owner and of a coordinating session are not covered,
and the check after a push still finds what they miss.
The Git wrapper changes no text of a commit for this.

## The music player's old branches go from `origin` (recorded 2026-12-18T10:22:32-05:00)

The Codex session that worked on the music player ended
(the owner,
2026-12-18 05:00:
"The codex session is now dead.").
Asked about the five branches it left on `origin`,
the owner answered "Read them and decide what exactly to do.
Some need to be just removed."
An agent read each,
and `git merge-base --is-ancestor` showed every tip already in `main`,
so the coordinating session deleted all five from `origin`.

That left the other music-player branches on `origin`:
17 whose tips `main` already held,
and four that held commits `main` lacks,
`prototype/music-player-cover-picker`,
`prototype/music-player-first-run-access`,
`prototype/music-player-theme-compose`
(each 200 to 236 commits past `main`) and `test/music-player-ui-fix-variants-prototype`
(one commit past `main`).
Asked whether to delete only the merged ones,
all of them,
or none,
against the recommendation to delete only the merged ones,
the owner chose "Delete all 21,
prototypes too".
All 21 were deleted from `origin` on 2026-12-18 by 10:15 -05:00,
so the prototypes' commits no longer stand on any branch there.
`feat/the-music-player-cut-over-to-pants` was left,
being live work,
and has since landed.

## The wrapper's Beam runs use smaller machines (recorded 2026-12-18T10:54:20-05:00)

Beam's pricing page,
read 2026-12-18,
gives the Developer plan,
$20 a month including $20 of usage,
30 concurrent vCPUs,
and the Team plan,
$89 a month plus usage,
1,000;
a machine's memory and paused or stopped machines do not count.
At 10:47 -05:00 the account had 29 of its 30 vCPUs running,
one whole run of the Git wrapper's checks took two eight-vCPU machines,
and runs had waited up to 81 minutes for room that night.
Asked whether to move to Team,
stay and use smaller machines,
or leave it,
against the recommendation to move to Team,
the owner chose "Stay,
use smaller machines".
The option's text,
quoted:
"I make the wrapper's Beam runs ask for 4-vCPU machines so more fit under 30."
What it gives up:
each run is slower than on eight vCPUs,
and the 30-vCPU cap still binds when several agents check at once.
Built as `RENTED_GATE_BEAM_VCPUS` in `package/git-policy/cli/bin/native-rented-gate-machine-size.ts`:
Beam is asked for four vCPUs and the same sixteen gibibytes,
the memory a whole-library run needs;
libvirt keeps eight.

## Orphaned agent containers are stopped after their state is read (recorded 2026-12-18T13:20:56-05:00)

At 13:15 -05:00 `podman stats` failed for every container on this machine,
because one running container's network namespace file was no longer a mounted namespace.
That container,
a Pants comparison an agent had started at 13:08 the day before,
outlived its agent's run by about a day
(issue 7052 records why the driver's bound did not stop it).
Asked whether to keep it briefly and then stop it,
stop it at once,
or leave it,
the owner chose the recommended "Keep briefly,
then stop",
and added:
"I'm granting you standing permission to do things like this this session."
So for this session,
a container an agent started whose run has ended is stopped and removed by the coordinating session
once anything worth reading about its state has been read,
without asking again.
The permission covers stopping such orphans;
it does not cover containers a running agent or the owner started,
or `podman system migrate`,
`reset` or `prune`.

## A task is no programme (recorded 2026-12-18T14:21:15-05:00)

The coordinating session's task list held programmes such as the Pants migration and running work at Beam as tasks.
The owner wrote:
"Update your tasks list.
Initiatives are not tasks."
The session replaced each programme with its next checkable pieces,
and proposed a rule for `AGENTS.md`,
which the owner chose as "Add TKI (Recommended)".
Two changes from the proposal as asked:
the code is `TKP`,
because `TKI` reads first as an unrelated medical abbreviation,
which the code-naming rule (NCD) rejects;
and the wording was shortened to fit the 200-character limit of rule RLM,
so the programme's plan or decision record "keeps it" where the proposal said
"keep the programme in its plan or decision record".
The rule as first written:
"A task is one piece of work a check shows done.
A programme of many pieces (a migration,
a platform goal) is no task:
list its next checkable pieces as tasks;
its plan or decision record keeps it."

Minutes later the owner added:
"Purely reactive/passive things are not tasks."
The session had kept tasks such as landing each agent's work when it ends and checks that wait for a reboot.
It moved the reboot checks to `doc/handover/what-to-check-after-the-owners-next-reboot.md`,
dropped the waits and reactions from the task list,
and proposed a second rule beside TKP.
Asked to add it,
rewrite TKP for both,
or leave it,
the owner chose "Rewrite TKP for both" over the recommended separate rule.
Within the 200-character limit,
TKP now reads:
"A task is work one starts and a check shows done.
A programme is no task:
list its next checkable pieces;
its plan keeps it.
Waiting for or reacting to an event is no task;
the handover keeps it."

## pstore reaches the journal through systemd-pstore (recorded 2026-12-18T14:46:04-05:00)

The hardware-error watcher could not read pstore,
where a crashed kernel leaves its last record,
because `/sys/fs/pstore` is readable only by root.
Asked whether to enable `systemd-pstore.service`,
give the watcher a narrow sudo read,
or leave it,
the owner chose "Enable systemd-pstore (Recommended)".
The coordinating session ran `sudo --non-interactive systemctl --no-ask-password enable systemd-pstore.service` at 14:46:04,
which linked the unit into `sysinit.target.wants`.
From the next boot,
the unit copies each pstore record into the system journal,
which this account reads through the `wheel` group,
and clears pstore;
an agent makes `package/hardware-error/watch` read the records there.

## Refused GitHub connections are survived on our side (recorded 2026-12-18T15:09:14-05:00)

From 14:49:34 the commit service's pushes to GitHub failed with
`Failed to connect to github.com:443 after N ms: Could not connect to server`,
and from 14:57 to about 15:05 none went through.
The coordinating session first read this as the OpenSnitch fault of
`doc/troubleshooting/opensnitch-names-the-program-that-started-ssh-for-a-connection-ssh-makes.md`
and asked whether to log and restart the daemon.
The owner chose "Log,
then restart (Recommended)".
The debug log of 15:04:06 to 15:04:13 showed every git connection judged `allow`,
two of them failing all the same,
and the restart at 15:04:19 changed nothing,
so that reading was wrong:
the firewall daemon was not the cause.
Ten tries a second apart at 15:05 found `github.com` refusing 4,
while `api.github.com` and `codeload.github.com` refused none.

The owner then wrote:

> We need to fix even if ivpn is doing this,
> permanently.

So the fix makes our Git work survive a refused or reset connection whatever sends it:
the Git wrapper runs a network command again after a short wait when git reports a failure of the connection itself,
and the commit service retries such a push within seconds.
Moving to SSH was not taken,
since it changes how the owner's machine reaches GitHub.

The session had first said the traffic left through the VPN tunnel,
from an `ip route get` that carried no packet mark.
The owner answered:

> The VPN is supposed to send only reverse split tunnel out.
> If it doesn't now,
> we need to work around it.

Read at 2026-12-18T15:12:50-05:00,
the VPN runs in inverse split-tunnel mode with one browser in its group;
every other program's packets get mark `0xca6c`,
which the policy rule `from all fwmark 0xca6c lookup ivpn-exclude-tbl` sends out the physical link.
All three git connections to GitHub in the debug capture carried that mark,
and `ip route get` with the mark answers the physical link.
So the split tunnel works as the owner intends,
no workaround of it is needed,
and the refusals come on the direct path:
from GitHub's `github.com` front end or the network between,
which of the two is not known.
