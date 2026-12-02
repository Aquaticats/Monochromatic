# The round that answers issue 6893: the tools that start, hold and wait for rounds become commands of the package

Unapproved and non-final.
Written by the round itself,
which is an agent;
the owner declares completion.
Every claim about behaviour below says what it rests on:
a real invocation of a command of this branch,
the producer's source,
or a stand-in.

## What this round was asked for

Issue 6893 (`gh issue view 6893`).
The coordinating session starts, holds, waits for and resumes Pi rounds with scripts
under `~/temp/agent/briefs-script-of-2026-11-29/`,
where the day-old cleaner removed two of them under running work on 2026-12-02:
between 05:20:55 and 05:25:55 the batch launcher went,
eleven batches were logged as starting and started nothing,
and the starter's own output filter threw away the launcher's `No such file or directory`.
The issue's own words for the harm:
"Time: eleven rounds stood unstarted for up to 32 minutes,
and one brief helper had to be rebuilt from a prompt written the same day.
No work of a round was lost."

This round makes those tools commands of this package,
with tests and controls,
and puts the frame of a round's brief into the repository.
It switches no unit over:
the session does that after the branch merges.

## What each of the eight scratch tools does, and how each fails silently today

The eight files were read whole, in place, and never edited, moved or run.
Each section gives its inputs,
what it reads and writes,
what it prints,
and every way it can fail without a line that says so.

### `start-held-batches-at-the-writers-pace-several-a-pass.sh.txt`

The one thing a systemd user unit of the session runs,
every five minutes.

Inputs: none; every path is written into the file.
Reads: the listing of `waiting/`,
each held file's content (the batch's name),
the answer of `whether-a-held-batch-may-start-this-pass.py`,
`systemctl --user list-units --type=service --state=running`
for the count of running rounds,
and the resume loop's log (through the gate).
Writes: the held file moved from `waiting/` to `started/`,
and its own lines to the unit's log.

Prints: `starting the held batch <name> (<why>)`,
`holding <n> batch(es), first <file> (<why>)`,
`the held file <file> left the folder after this pass listed it; nothing is started for it`,
and `local main was not fast-forwarded; the starter works from main as it is`.

How it fails silently:

- Its own filter on the launcher's output keeps three kinds of line
  (` starting `, `FAILED TO START`, `rounds not yet started`) and discards everything else.
  On 2026-12-02 the launcher was gone,
  the shell answered `No such file or directory`,
  and the filter threw it away.
  This is the defect the issue was filed for.
- It reads no exit status of the launcher at all:
  the pipeline is `bash ... | grep ...`,
  `set -u` stands without `pipefail`,
  so the status of a launcher that failed is `grep`'s.
- It moves the held file whether or not the batch started
  (`if [ -e "$H/waiting/$F" ]; then mv ...`),
  so a batch that never started leaves the queue with no trace but the log line.
- A gate that cannot run reads as "no":
  `A=$(python3 ... 2>&1)` captures the traceback,
  `head -1` is not `yes`,
  and the traceback becomes the 240-character "why" of a batch held for ever.
- An unreachable service manager reads as no rounds running:
  `grep --count '^pi-'` over a failed `systemctl` gives 0,
  which is "fewer than 25", which starts four batches a pass.
- `ls "$H/waiting"` on a folder that is gone gives no count and no line.
- The `cd /home/user/Monochromatic || exit 2` ends the unit before any line is printed.
- `sort` over the file names is lexical,
  so an order number of three digits sorts before a two-digit one:
  the queue holds `100-survey-...` today,
  and a pass takes it before `98-` and `99-`.
- A failed `mv` is unchecked.

### `start-batches-in-turn-and-say-which-rounds-did-not-start.sh.txt`

The launcher the starter calls,
once per held batch.

Inputs: the batch's name, as an argument.
Reads: `<runs>/batch-of-2026-11-29-<name>.json` for its length,
`ps -eo comm=,args=` for a `git worktree add` in flight,
`systemctl --user list-units` for the rounds going,
the run folders `<runs>/<name>-[0-9]*`,
and the modification times of `<name>-start-failure.log`.
Writes: nothing itself; it starts a batch's unit through `mise run`.
Prints: `starting <batch> (<n> rounds; <m> running)`,
`the start of <batch> ended with status <s>`,
`FAILED TO START: <name> (see <name>-start-failure.log)`,
and `<batch>: <n> of <m> rounds not yet started, <k> failed to start; <r> rounds running`.

How it fails silently:

- The two lines that would say a start went wrong,
  `the start of <batch> ended with status <s>` and
  `FAILED TO START: ...`,
  are exactly what the starter's filter drops for the first
  and keeps for the second only when the round itself left a failure log.
- A list file that is not there gives `n` empty,
  `room=$((64 - n))` prints an arithmetic error and leaves `room` empty,
  and `[ "$(rounds)" -le "" ]` errors on every pass of the wait loop:
  the launcher spins until its unit's `RuntimeMaxSec` ends it,
  printing its errors on standard error,
  which the starter's filter drops.
- An unreachable service manager reads as no rounds running,
  which is room for every batch.
- A round that starts and ends without writing a start-failure log
  reads as "not yet started" for the whole forty minutes.
- A failure log written in the same second the start began
  fails `[ "$(written_at ...)" -ge "$began" ]`
  and is read as another start's.

### `whether-a-held-batch-may-start-this-pass.py`

The test a pass puts to the pools.

Inputs: one argument, the resume loop's log.
Reads: the modification time and `modelError` of every `<runs>/*/summary.json`
inside a 900-second window,
the resume loop's newest line about a cut round,
and `systemctl --user is-active <the resume loop's unit>`.
Writes: nothing.
Prints: `yes` or `no`,
then one line that says why,
and exits 0 whatever it said.

How it fails silently:

- A log it cannot read is caught (`except OSError`) and read as
  "the resume loop wrote no line about a cut round",
  which is the quiet state.
- A summary it cannot parse is skipped,
  so a cut round with a broken summary is not counted.
- Its two refusal texts are the whole test:
  a provider that refuses with a new text reads as no cut.
- Its exit status is 0 for both answers,
  so a caller that reads the status learns nothing.

### `wait-until-a-held-batch-has-waited-past-one-pass.py`

The overflow finder:
which held batch the pool refuses, and has refused past one pass.

Inputs: the waiting folder, a bound in seconds, the gate's path, the log.
Reads: the modification times in the waiting folder,
and the gate's answer.
Writes: nothing.
Prints: `OVERFLOW CANDIDATE: <file> has waited <n> seconds, and the pool refuses it: <why>`,
or `no held batch was refused by the pool past one pass before the bound of <n> seconds`.

How it fails silently:

- The gate's status is ignored and its traceback goes to standard error:
  a gate that crashes prints nothing on standard output,
  `answer` is empty,
  and the test `if answer and answer[0] != "yes"` is false,
  so a broken gate reads as "the pool allows it" and names no candidate.
- A file it cannot stat is skipped with no line.
- It ends 0 both when it found a candidate and when the bound passed.

### `hold-a-batch-until-every-named-round-has-merged.py`

The hold that keeps rounds which change the same files one after another.

Inputs: an order, a batch name, and the starts of round names.
Reads: `<runs>/<start>*-prompt.md` for the branch each round names,
the batch list's existence,
`git fetch origin`,
and `git log origin/main --merges --grep="Merge branch '<branch>'"`.
Writes: the held file,
under a dotted name renamed into place,
in the waiting folder.
Prints: `the batch <b> waits for the merges of <n> rounds`,
`<branch> merged as <h> | <n> left`,
`the batch <b> is held at order <o>`,
and `no prompt names a branch for <start>`.

How it fails silently:

- A failed `git fetch` is swallowed,
  so a hold can read a stale `origin/main` for ever.
- The merge test is the text `Merge branch '<branch>'` in a merge commit's message:
  a squash merge, a rebase, or a merge message in another shape never matches,
  and the hold waits with no line about why.
- It has no bound at all: the unit's deadline is the only thing that ends it.
- `assert os.path.isfile(...)` and `assert len(entries) == 1` end it with a traceback, not a line.
- Opening a missing waiting folder raises after the merges have happened,
  so a batch that was waited for is never released.
- The order is not padded, which is the starter's lexical sort again.

### `wait-for-the-rounds-the-session-acts-on.py`

One bounded wait on the rounds a session must act on.

Inputs: a bound in seconds, then items
(`merged:<start>`, `ended:<start>`, `ended-count:<n>:<start>`, `merged-after:<merge>:<start>`).
Reads: the prompt files for branches,
the run folders for `summary.json`,
`git fetch`,
and `git log` over `origin/main`.
Writes: nothing.
Prints: one line for each item that is true, then ends;
or `none of <n> items came true before the bound of <n> seconds`.

How it fails silently:

- A round whose prompt names no branch is skipped (`if not b: continue`)
  and never fires, with no line that says why.
- An item kind it does not know falls into the merged branch.
- A failed `git fetch` is swallowed.
- A `merged-after` naming a commit that is not one gives an empty answer for ever.
- An item split on its first colon breaks a round name that holds one.

### `resume-one-ended-round-with-a-note-from-the-session.py`

The resume of one ended round, with a note.

Inputs: a text that begins a round's name, a file holding the note, and a slug.
Reads: every `<runs>/batch-of-*.json` to find that round's entry,
the run folders' numbers,
the newest run's `summary.json`,
and `systemctl --user is-active --quiet pi-<name>.service`.
Writes: the resume prompt
and a batch file of one entry that names `sessionOf`.
Prints: `resumes: <name> | run <n+1> | note of <n> words` and `BATCH <name>`.

How it fails silently:

- A service manager that cannot answer exits non-zero,
  which this reads as "the round is not running":
  a live round is resumed again and two writers hold one branch.
  This is the worst of the eight.
- `assert len(entries) == 1` and `assert ... returncode != 0, "the round runs"`
  end it with a traceback, not a line.
- A run folder whose number is not a number raises in the middle.
- The batch file's name is fixed at `batch-of-2026-11-29-`,
  so a second day's resume of the same slug writes over the first.
- The prompt it writes is a fixed string in the script:
  the scratch cleaner takes it, and no file of the repository holds it.

### `brief-a-wrapper-round-from-a-kept-prompt.py`

The frame of a wrapper round's brief, read from an earlier kept prompt.

Inputs: none; it is read and called by a batch script,
which gives it a name, a branch, a title, a body, the report items, the cpu and the memory.
Reads: `<runs>/<a kept prompt>.md` as the frame,
`briefs-script-of-2026-11-29/one-round-a-forced-removal-...py` for the rented-machine paragraph
and the report items,
`<runs>/batch-of-2026-11-29-<that round>.json` for the entry,
every prompt in the runs folder for the rented-machine prefixes already used,
and the package guide's path.
Writes: `<runs>/<name>-prompt.md`,
under a dotted name renamed into place,
and appends the entry to `BATCH` for its caller to write.

How it fails silently:

- The frame is a kept prompt in scratch,
  not a file of the repository:
  this is the second loss issue 6893 records,
  and it is why this helper was written on 2026-12-02.
- Every check is an `assert`, so a frame whose words drifted,
  or a sentence it quotes from a package file that changed,
  ends the script with a traceback and no line.
- A prefix it cannot read past (`errors="replace"`)
  or a prefix written in a shape its regular expression misses
  is handed out twice:
  two rounds on one rented machine's prefix.
- A prompt written while its entry never reaches a batch file
  stands alone, and nothing says so.

## What this round changed

Filled in as the work landed.
