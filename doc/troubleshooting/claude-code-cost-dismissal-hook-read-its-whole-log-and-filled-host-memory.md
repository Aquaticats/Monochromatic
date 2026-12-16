# The cost-dismissal hook read its whole 318 MB log at every hook event and filled the host's memory on 2026-12-02

Unapproved and not final.
Written at 2026-12-02T22:04:53-05:00 by the coordinating session of the Git wrapper work,
to which the owner gave this incident that evening.
The cause was measured by another Claude Code session on this machine and was not run again by this one;
each sentence says whose reading it is.
What is open stands under "What is open".

## Symptom

On 2026-12-02 at about 21:50 -05:00 the host held 60 of 61 GiB of memory and 89 GiB of swap in use,
by the reading another session relayed.
That session counted 164 processes of this plugin's hook under four Claude Code sessions,
holding 101 GiB of memory and swap between them.
At 21:56:46-05:00,
after the sessions had stopped their polling loops,
this session read about 36 of 61.7 GiB in use,
13 GiB of swap,
and no such process older than five seconds.

## Root cause

Read by this session in the source:
`readRecordedKeys` in `package/claude-code-plugin/source/src/handler/cost-dismissal/shadow-record.ts`
reads the whole shadow log with `readFile`,
splits it into lines,
and then keeps the last `SEEN_LOG_LINES`,
which is 512.
The transcript read beside it,
`transcript-read.ts`,
already reads only the last `TAIL_BYTES` of its file.

Read by this session on disk:
the log,
`~/.local/state/monochromatic/cost-dismissal/shadow.jsonl`,
had grown to 318,906,348 bytes.
The plugin's manifest ran the hook at `PreToolUse`,
`PostToolUse` and `Stop`,
each with `async: true`.

Measured by the other session,
with its fixture kept in scratch
(`~/temp/agent/cost-dismissal-hook-memory-blowup-measurement-2026-12-02/`,
which expires):
one run of the hook against a copy of that log peaked at 846.1 MiB and took 0.65 s on a quiet host;
against a log of 2,000 lines it peaked at 17.6 MiB and took 45 ms.
The log holds about 1.6 million lines by its count,
one for every hook event of every session,
whether the event held a hit or not,
and nothing rotates it.

Reported by the other session from Claude Code's hooks reference,
and not read again by this one:
a timeout is not enforced on a command hook that runs with `async: true`,
so nothing waits for such a run and nothing ends it.

How the two met,
by the other session's account:
each of the four sessions ran a wait loop that made a tool call every quarter of a second to every second,
every tool call started two runs of the hook,
and each run held about 850 MiB while it read the log.
Once memory was full the runs slowed in swap and piled up.

## What was done

- At about 22:00 the other session renamed the log to
  `shadow.jsonl.set-aside-2026-12-02T22-00-because-its-whole-read-took-846-mib-per-hook` in the same folder.
  Nothing was deleted.
- The owner then said to this session:
  "For now turn off cost-dismissal entirely.
  In the long term we'll fix it."
  The plugin's manifest now registers no hook event,
  and its entry,
  `package/claude-code-plugin/cost-dismissal/src/index.ts`,
  builds to a file that imports nothing.
  A session that loaded the plugin before the change still starts that file at every event until it loads its plugins again;
  one such start,
  given a kept hook event,
  ended with status 0 in 13 ms and wrote nothing to the log.
  The handler,
  its parser and its writer are untouched.
- The hook was not started by the plugin's manifest on this machine.
  The project's local settings,
  `.claude/settings.local.json` in the main checkout,
  which Git ignores,
  named the command `cccd` at `PreToolUse`,
  `PostToolUse` and `Stop`,
  each with `async: true`;
  `cccd` is the link in `node_modules/.bin` to the plugin's built entry.
  This session took those three entries out at 2026-12-02T22:07:22-05:00 and left every other hook and key as it was.
  A watch of forty seconds then saw no start of the hook under any session,
  where the same watch,
  before the change,
  had seen starts under two.
- A Pi extension of the same name,
  `package/pi-plugin/cost-dismissal`,
  writes the same log and read it whole in the same way
  (`readFile` in its `src/index.ts`).
  Pi's settings name it,
  so every Pi run on this machine loaded it.
  Its default export now registers no handler,
  and what it registered before stays in the exported function `recordCostDismissals`.
  The built file,
  called with a stand-in host,
  registered nothing through its default export and four handlers through the kept function.
  A Pi run that started before the change keeps its handlers until it ends,
  so the log still gains lines from those runs,
  about 350 bytes a second when this was written.
- `CLAUDE.md` gained a sentence under its rule `RPQ`,
  written by the other session:
  a wait loop checks at most every five seconds,
  because each check is a tool call that starts hooks.

## What is not established

- Why the runs did not end before memory filled.
  The other session puts the shared onset at 21:36:50,
  which fits the moment the host filled,
  and says that this is not proven.
- Whether a session held in a question dialog keeps its hook runs standing.
  This session sat in one from about 21:37 to shortly before 21:56;
  nobody tested it.
- What the Pi extension of the same name cost.
  It read the same log whole at every event it recorded,
  inside every Pi run that loaded it,
  and this session had up to twenty-six such runs going that evening.
  Nobody measured the memory those reads held.

## What is open

The owner gave all of it to this session.

- The fix of the read:
  `readRecordedKeys` reads only the log's tail,
  with a control that fails on the old code.
- A heap cap and a deadline of its own for every hook this repository ships,
  since Claude Code ends none that runs with `async: true`.
- The log's growth:
  a line for every event,
  for hits only,
  or a size at which it is rotated.
  The owner answered on 2026-12-07:
  hits only,
  plus a size bound
  (`doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md`,
  section "The shadow log keeps only records with a new hit,
  under a size bound").
  Both writers now append only a record carrying a new hit and trim the log to
  its newest whole records past a bound measured from the hits-only rate
  (`package/claude-code-plugin/cost-dismissal/README.md`,
  section "What the log keeps").
  Nothing is turned on yet,
  so neither writer runs on this machine.
- Monitoring that needs no session to remember it,
  which the owner asked for in so many words:
  "And you gotta do the automatic monitoring for every session part too."
  The other session's leading thought was to extend `claude-cpu-watch`,
  which already samples memory pressure,
  so that it lists each Claude Code process's children,
  ends hook processes past an age,
  and tells the owner when memory runs short.
  Nothing of it is built or decided.
- Turning the hook on again,
  after the first three:
  restore the entry and the manifest's `hooks` from the commit before the one that turned it off,
  put the three `cccd` entries back into the project's local settings,
  and call `recordCostDismissals` from the Pi extension's default export.
- A guard against polling,
  which the owner asked for the same evening:
  "Also make our Claude Code block an identical command called within no other events of another saying "poll blocked"."
  A writer builds it in the guardrail plugin;
  nothing of it is merged.
  The owner decided its two open points the same evening:
  it covers every tool,
  and any entry at all between the two calls lets the second one through
  (`doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md`,
  section "Two answers of 2026-12-02 on the guardrail's block of polls").
  A count of that day's transcripts found 6,209 identical consecutive tool calls with nothing between them but the first call's own result,
  which is the shape the block denies.

## The block of polls is merged and does not fire in a live session yet, measured at 2026-12-03T01:44:57-05:00

The round that makes the guardrail deny a poll merged on 2026-12-03 as `c99c6d28ca`,
after a merge owner on Claude Sonnet rebuilt the bundle on the merged tree,
found it byte for byte the committed one,
and ran its own pipe tests of the built bundle.
The coordinating session then tried it in its own session,
Claude Code 2.1.335,
at 01:37 on 2026-12-03:
two Bash calls with the same command and the same description,
one straight after the other,
with nothing said between them.
The second call came back with its result.
It was not denied.

The rows of that session's transcript from the first call to the second,
by kind,
read by a script that prints kinds and never a message's text:

- the first call's own `tool_use` row;
- two `attachment` rows of kind `hook_success` for `PreToolUse` that name the first call;
- the first call's `tool_result` row;
- one row of type `api-request`;
- one row of type `data-flow-records`;
- the second call's `tool_use` row.

The merged block counts every row kind it does not know as an entry,
and `data-flow-records` is a kind it does not know.
The row holds no message:
its keys are `type`,
`v`,
`sessionId` and `records`.
The last 40 MB of that transcript hold 2,591 such rows against 674 `api-request` rows,
so one stands between almost any two calls,
and in such a session the block denies nothing.
It denies no call wrongly either:
every other call of the session went through as before.

What is done about it:
a follow-up round is queued,
`claude-code-plugin-guardrail-the-block-of-polls-denies-a-poll-in-a-live-session-whatever-rows-the-harness-adds`.
It turns the block's question round,
from "is this row known as part of the call" to "is this row an entry",
gives a row kind the block has never seen one warning line instead of the power to switch the block off,
and takes out of the denial's words the advice to change the call's `description`,
which named the way round the block.
The reading that a harness row holding no message is no entry is the session's,
open to the owner's veto,
as the merged round's same reading of `api-request` rows is.

Subagent transcripts carry the same row kind:
one of 2026-12-02 held two such rows among 343,
read by kind on 2026-12-03.

Fixed by the follow-up round named in section `The block of polls is merged and does not fire in a live session yet, measured at 2026-12-03T01:44:57-05:00`,
which landed as `53d7fd56c3`;
section `The block of polls counts what an entry is, measured at 2026-12-03T03:20:24-05:00` records what it measured.

## The block of polls counts what an entry is, measured at 2026-12-03T03:20:24-05:00

Branch `fix/claude-code-plugin-guardrail-the-block-of-polls-denies-a-poll-in-a-live-session-whatever-rows-the-harness-adds`,
unapproved and non-final.
The block now asks which row is an entry,
from a list of the six things a person or the harness puts in the conversation,
and reads every other row as the harness's own bookkeeping.
A row kind none of those lists holds is no entry either,
and the thread's record keeps the kinds it warned about,
so standard error gets one line naming each such kind once in a record's life.
The lists are in `package/claude-code-plugin/source/src/handler/guardrail-poll-row-kinds.ts`,
each kind read off this project's 16 transcripts of 2026-12-03
(1,545,638 rows,
printed as kinds,
keys and counts and never a message's text).

`data-flow-records` is bookkeeping there,
so the six rows of the live session above are a call,
its two hook records,
its result,
the request row and one bookkeeping row:
no entry stands between the two calls,
and the second call is denied.
That shape is a unit test and a pipe test of the built bundle,
and the same control is red on the sources before the fix.
Of the 6,920 identical consecutive calls in those transcripts,
6,501 have nothing but the first call's own rows between them,
and none of the rows between any of them is a kind nothing has classified.

Not established:
no live Claude Code session was run against this branch,
so whether the harness has written a call's own row when the hook reads the transcript size is still open,
as it was at the merge above;
if it has,
an ordinary repeat is allowed,
which lets a poll through and never denies wrongly.
The coordinating session owns that proof.

## The cost-dismissal log is still written by Pi runs older than the turn-off, measured at 2026-12-03T01:44:57-05:00

A new `shadow.jsonl` stands beside the log that was set aside,
1,461,034 bytes at that time.
Its records carry Pi's event names (`tool_call`,
`tool_result`,
`turn_end`) and Pi's tool names,
so they come from the Pi extension and not from the Claude Code hook,
which no settings file names any more.
A Pi run loads its extensions when it starts,
so a run that started before the extension was emptied on 2026-12-02 keeps the old one until it ends;
one such round had been running for more than six hours at this reading.
At this size the old extension's reading of the log costs little.
The file stops growing when the last such run has ended.

## The watcher sees every session and the host's memory, and its positive control fired, measured at 2026-12-03T02:05:45-05:00

The round that makes the watcher of `package/claude-cpu-cap/daemon` see each Claude Code session's descendants,
a hook run that stays open,
and the host's memory running short merged on 2026-12-03 as `f80349d61d`.
Its limits stand in `src/paths.ts`,
each beside the measurement that set it:
600 descendants of one session,
8,192 MiB summed over them,
30 seconds for the oldest hook run,
and 85 percent of the host's memory taken.
It ends,
signals and limits no watched process;
whether it may end a stuck hook run is an open question for the owner.

The coordinating session then followed `doc/runbook/claude-cpu-cap.md`.
It stopped the user unit `claude-cpu-watch.service` at 02:04:20,
ran one pass by hand with the limits for a hook run's age and for memory taken set to 0,
and started the unit again at 02:05:05.
The pass printed five `ALERT` lines within seven seconds of its start:
one for each of the four Claude Code sessions then running,
each with its count of descendants and their resident memory,
and one for the host,
`memory-taken-percent=45.9 (limit 0)`,
which counts the ZFS cache above its minimum as room.
It printed no `NOTIFICATION-NOT-SENT` line,
so the one desktop notification of that episode was handed to the desktop;
nobody has yet said they saw it.
The restarted unit's first journal line is `WATCHER-STARTED` with the session limits in it,
so the unit runs the merged code.

Two things this showed that are not defects of the watcher.
Each session's line says "no hook run could be told".
The session first recorded here that no hook run was open at that moment;
that was an inference and is withdrawn.
The watcher writes those words whenever a pass finds no process that meets its test for a hook run
(`package/claude-cpu-cap/daemon/src/session-alert-text.ts`),
whether none was open or none could be told from a tool command,
and a limit of 0 fires at an age of 0.0 either way.
So this control showed the alert path and each session's reading.
It did not show a hook run being seen on the live host;
the round's own controls show that on a planted process root only.
The words say the same for two different states,
and a round that tells them apart is owed.
And the unit's definition on disk is newer than the one the user manager holds
(`NeedDaemonReload=yes`,
the file last changed on 2026-11-17),
so the manager runs the older definition until its next reload or the next login;
this session reloads no manager.

Not established:
an alert from ordinary work,
since none has fired by itself yet.

## The alert line tells its three states apart and a live watch saw hook runs, recorded at 2026-12-03T22:43:02-05:00

A round told the states apart,
merged as `6fa32ccdcd`.
A session's alert line now ends in one of four clauses:
`oldest hook run <n> s (<program>)`,
`no hook run open`,
`no hook run told: this host has no claude-code-bash cgroup, so a hook run cannot be told from a tool command`,
or `no hook run told: the cgroup line of <n> children could not be read`
(`package/claude-cpu-cap/daemon/src/session-alert-text.ts`,
`hookRunText`).
The second is the state a person reads as nothing stuck;
the third is a host where a tool command cannot be told from a hook run;
the fourth is a child in a session of its own,
the way Claude Code starts a command hook,
whose `cgroup` file could not be read,
which `readTextOrEmpty` answers for a file that is gone and for one with no `0::` line.
The fourth's shape is what a round of 2026-12-04 found (it replaced an age test,
which read any child that started 60
seconds or more after its session as a hook run and would also have read a late server so);
the package README's "What a hook run is,
and what a pass does when it cannot tell" is the current statement,
and the page beside it,
`package/claude-cpu-cap/daemon/doc/measurement-of-the-progress-real-hook-runs-make-2026-12-04.md`,
is the measurement behind it.
Three controls ask each state for its own words and were red first,
on the one sentence `no hook run could be told` (commit `15704b8c82`).
The clause's value is still 0 when no run was judged,
so the runbook's positive control of a limit at 0 fires as it says,
and the words beside the clause say which state that 0 is.

That round also read this host live,
which no control had done before.
It ran the package's own reading functions over the real process table for 150 seconds,
at 50 ms polls,
and took 2 626 polls in all,
starting nothing and signalling nothing.
A process met the hook-run test in 61 of those polls,
and 66 distinct processes met it:
61 read `node`,
2 `node-MainThread`,
2 `git` and one `monochromatic-git-policy-cli`.
Every one of them was outside the `claude-code-bash` cgroup,
and each was 0.0 to 0.3 seconds old when it was seen,
which is the tens of milliseconds section `The alert line tells its three states apart and a live watch saw hook runs, recorded at 2026-12-03T22:43:02-05:00` measures hook runs at.
A pass reads a program's name and nothing more of it,
so what those 66 processes were doing is not recorded here.

The watch counted what the test excluded as well,
each direct child once,
by the first condition it failed:
15 756 started too soon after their session to be a hook run,
11 103 were inside the tool cgroup,
16 had a `cgroup` line that could not be read,
and none was left unjudged for want of a reading,
so the 26 952 children seen in 7 878 session-polls were all accounted for.
Those 16 are the fourth clause,
met by a live host rather than a planted one:
they left 10 session readings naming children not classified instead of `no hook run open`,
which is the state this record was missing.

Not established:
what the 66 processes were,
since no command line is read;
and an alert from ordinary work,
which still has not fired by itself,
because this reading ended no process and wrote no line to the journal.

## The block of polls: what a replay and two probes showed, and what the owner decided, recorded at 2026-12-03T22:21:39-05:00

The cause named in the section on the failed live proof was an inference when it was written.
It has since been shown,
and it was half of the cause.

The replay.
The real rows that stood between the two identical calls of that proof were run through the bundle on `main`,
with a throwaway home folder,
in both orders a harness can write them.
When a call's own row is not yet in the transcript as its hook reads,
the second call is allowed with the rows as they stood and denied as soon as the `data-flow-records` row is taken out.
When a call's own row is already there,
the second call is allowed in every variant:
that row carries another id than the previous call's,
so the block counts it as another call.

The probes,
in the same live session of Claude Code 2.1.335.
At a call's hook the record held the file's size,
and neither the call's own row nor the sentence written just before the call in the same message stood in the file.
A sampling of the file every 0.05 seconds from the command's start found the message's thinking block,
its sentence and its call written by the first sample.
So a call's own message is written after its hook has read,
and the bytes added between two calls' hooks begin with the first call's own message.

What follows from that.
A thinking block or sentence that came before the first call lies inside those bytes and is counted as an entry between the two calls,
so a model that thinks before each call gets nearly every poll through.
And a sentence or thought written in the same message as the repeated call cannot be seen at all.

The second round on the block
(`fix/claude-code-plugin-guardrail-the-block-of-polls-denies-a-poll-in-a-live-session-whatever-rows-the-harness-adds`)
was read and verified by a merge owner on 2026-12-03 and is not merged.
Its bundle classes the harness's rows as bookkeeping and warns once on a row kind it has never seen,
and it has both defects named here.
A third round builds on its branch:
only what stands after the previous call's own row counts,
and this call's own row never does.

The owner's decision of 2026-12-03 on the case the hook cannot see,
through the question tool:
"Deny it,
state the limit (Recommended)"
(`doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md`,
"The block of polls denies a repeated call that follows only a sentence or thought in its own message").

Not established:
whether another version of Claude Code writes a call's message before its hook reads.
The third round makes the block's answer the same in both orders,
so the question stops mattering to it.

## The watcher sees real hook runs, and its alert tells its states apart, recorded at 2026-12-03T22:58:58-05:00

The round owed in the section on the watcher's positive control merged on 2026-12-03 as `fce2e6f675`.
The alert line now gives each state its own words where it said "no hook run could be told" for all of them:
a hook run seen,
none open on a host that can tell,
a host that cannot tell,
and a child whose cgroup line cannot be read.

The same round took one reading of the live host,
read-only and with no load started:
2,626 polls of the real process table over 150 seconds found 66 distinct processes that met the watcher's test for a hook run,
each between 0.0 and 0.3 seconds old
(61 of them `node`).
So the test matches real hooks on this machine,
and a hook that stays open past the limit of 30 seconds is what the age limit watches for.
That is the sighting the positive control of 2026-12-03 did not give.

The session restarted the user unit `claude-cpu-watch.service` at 2026-12-03T22:53:14-05:00,
as `doc/runbook/claude-cpu-cap.md` says after a merge that changes the watcher;
it is active and wrote its `WATCHER-STARTED` line.

Not established:
an alert from ordinary work,
since none has fired by itself yet.

## The block of polls is live: the proof in a live session, recorded at 2026-12-03T23:36:58-05:00

The block merged on 2026-12-03 as `de99949b14`,
by the coordinating session's own hand,
after a merge owner on Claude Sonnet had rebuilt the bundle on the merged tree,
found it byte for byte the committed one,
and run its two matrices of piped calls with none failing
(63 calls for the order of the harness's writes,
56 for a hook asked twice about one call).
It carries three rounds:
the harness's bookkeeping rows are no entry;
only what stands after the previous call's own row counts as lying between two calls;
and a hook asked a second time about one and the same call answers what it answered the first time.
The last was added because the session's own piped test of the round before it showed such a second ask denied,
which would have denied every tool call of a session whose harness asked twice.

The proof,
in the coordinating session,
Claude Code 2.1.335,
straight after the merge:

- the same Bash call made twice in a row,
  with nothing between,
  at 23:36:33:
  the second came back denied,
  and the denial begins "poll blocked";
- one other call was made and went through;
- the same call again,
  at 23:36:41:
  it went through.

The limit the owner decided on 2026-12-03 stands in the package's README:
a repeated call that follows only a sentence or thought written in its own message is denied,
because Claude Code writes a call's message to the transcript after the hook has read it
(`doc/troubleshooting/claude-code-pretooluse-hook-reads-the-transcript-before-the-calls-own-message.md`).
Two identical calls inside one assistant message are denied too.

The way out,
if a live call is ever denied in a way that stops work:
a revert of the merge `de99949b14` by the owner's hand,
since a session whose calls are denied cannot make it.

## The dedup read of the shadow log reads only the log's tail, measured at 2026-12-04T01:58:36-05:00

Branch `fix/claude-code-plugin-cost-dismissal-the-dedup-read-of-the-shadow-log-is-bounded-to-its-tail`,
unapproved and non-final;
the owner declares completion.
This resolves the item "The fix of the read" under "What is open".
The hook stays turned off:
this branch repairs the handler,
and turning the hook on again is the later round the item "Turning the hook on again" names.

`readRecordedKeys` read its whole shadow log at every event the hook recorded.
It now stats the log,
starts at the log's size minus `SHADOW_TAIL_BYTES` clamped at 0,
reads only those bytes,
and drops the tail's first line when the read began after the log's first byte,
the shape `transcript-read.ts` already used for a transcript.
The window is still the last `SEEN_LOG_LINES` records of what was read,
so the answer is the answer the whole-file read gave.

`SHADOW_TAIL_BYTES` is 1 MiB,
in `package/claude-code-plugin/source/src/handler/cost-dismissal/shadow-record.ts` beside the measurement that set it.
The window needs 512 records of 917 bytes,
which is 469,504 bytes;
917 is the largest of the 1,597,436 records of the log this page's incident was measured against,
read on 2026-12-04 in one pass over that file,
which held 199.6 bytes on average and 135 at the smallest.
The bound is a constant of its own rather than `transcript-read.ts`'s `TAIL_BYTES` of 256 KiB,
because 256 KiB does not hold 469,504 bytes.

The peak resident set of one hook run,
read by `process.resourceUsage().maxRSS` in a stand-in entry that imports `createCostDismissalHandler`
and runs one planted `PreToolUse` event,
against planted logs whose lines come from the handler's own writer:

- a log of 1,090,000 records and 300,022,500 bytes:
  853,256 KiB (833.3 MiB) before,
  79,276 KiB (77.4 MiB) after;
- a log of 2,000 records and 550,500 bytes:
  77,636 KiB (75.8 MiB) before,
  78,684 KiB (76.8 MiB) after,
  which is node's own baseline in both states.

The same entry reported 75.8 MiB for the small log and 833.3 MiB for the large one before the change,
so the figure moves with the log's size and not with the instrument;
after the change the large log costs what the small one does.

Two controls stand in `shadow-record.unit.test.ts`:
the answer is the last `SEEN_LOG_LINES` complete records and nothing before them,
and the read touches no more than `SHADOW_TAIL_BYTES`,
read through a seam that answers the tail text and its byte count.
Before the change the byte control failed,
reporting 2,135,806 bytes read against the 1,048,576 bound.
The window control cannot fail on the whole-file read,
whose answer is the same answer;
it fails against a bound too small to hold the window,
where it saw 13 keys instead of 512.

Not established:
no live Claude Code session ran the built hook against this branch,
since no settings file names the hook any more;
and the log's growth,
the item "The log's growth" under "What is open",
is untouched.

## The Pi extension's seed reads the log's tail, and its whole read is measured, recorded at 2026-12-04T02:12:00-05:00

The Pi extension of the same name (`package/pi-plugin/cost-dismissal`) seeded its seen set from the whole log too,
and the reading in section `The Pi extension's seed reads the log's tail, and its whole read is measured, recorded at 2026-12-04T02:12:00-05:00` of what its loads cost was a gap this section closes.
Its seed now reads the log's last 512 KiB,
and drops a partial leading record,
which is `readShadowLogTail` in `package/pi-plugin/cost-dismissal/src/shadow-log-tail.ts`.
The bound holds the 512 records the Claude Code `cccd` handler's `SEEN_LOG_LINES` window keeps,
at the largest record measured in the set-aside log,
which is 917 bytes.

Measured by the same round on planted reflink copies of that set-aside log,
one load of the built entry with a stand-in host that registers the four handlers and fires one `tool_call`,
and the peak read from the child's own `process.resourceUsage().maxRSS`:

- 318,906,348 bytes gave 862.1 MiB before the change,
  60.7 to 62.6 MiB after it in four readings;
- 2,000 records gave 65.3 MiB before,
  60.8 to 61.8 MiB after.

So a load of that log held about 862 MiB,
close to the 846.1 MiB a Claude Code hook run of the same log peaked at,
and the gap between the arms is about 400 times the run-to-run spread the after readings show.

What the window costs,
stated in the seed's own doc and in the package's README:
a hit recorded before it is forgotten,
so an event that carries it again records it a second time.

Two things this record leaves where they stand:
the record a call carrying no hit appends,
which the owner's growth question covers,
and turning the Pi extension on again,
which is a later round.
