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
- How Claude Code on this machine comes to load the plugin.
  This session searched the user's settings,
  the project's settings,
  Claude Code's own plugin list and the start flags of every running session,
  and found the plugin named in none of them.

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
  This is a question for the owner and has not been asked.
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
  restore the entry and the manifest's `hooks` from the commit before the one that turned it off.
