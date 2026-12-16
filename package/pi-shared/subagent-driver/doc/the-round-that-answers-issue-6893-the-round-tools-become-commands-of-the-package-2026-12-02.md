# The round that answers issue 6893: the tools that start, hold and wait for rounds become commands of the package

Unapproved and non-final.
Written by the round itself,
which is an agent;
the owner declares completion.
Every claim about behaviour below says what it rests on:
a real invocation of a command of this branch,
the producer's source,
or a stand-in.

One line for the record:
this run was ended at 09:57 on 2026-11-30 (-05:00) because every model provider the run could use was held at once,
and it was resumed at 09:57 on 2026-12-02 from the worktree,
the branch and the scratch folder it left,
with nothing of its work lost.

## What this round was asked for

Issue 6893 (`gh issue view 6893`).
The coordinating session starts,
holds,
waits for and resumes Pi rounds with scripts under `~/temp/agent/briefs-script-of-2026-11-29/`,
where the day-old cleaner removed two of them under running work on 2026-12-02:
between 05:20:55 and 05:25:55 the batch launcher went,
eleven batches were logged as starting and started nothing,
and the starter's own output filter threw away the launcher's `No such file or directory`.
The issue's own words for the harm:
"Time:
eleven rounds stood unstarted for up to 32 minutes,
and one brief helper had to be rebuilt from a prompt written the same day.
No work of a round was lost."

This round makes those tools commands of this package,
with tests and controls,
and puts the frame of a round's brief into the repository.
It switches no unit over:
the session does that after the branch merges.

## What each of the eight scratch tools does, and how each fails silently today

The eight files were read whole,
in place,
and never edited,
moved or run.
Each section gives its inputs,
what it reads and writes,
what it prints,
and every way it can fail without a line that says so.

### `start-held-batches-at-the-writers-pace-several-a-pass.sh.txt`

The one thing a systemd user unit of the session runs,
every five minutes.

Inputs:
none;
every path is written into the file.
Reads:
the listing of `waiting/`,
each held file's content (the batch's name),
the answer of `whether-a-held-batch-may-start-this-pass.py`,
`systemctl --user list-units --type=service --state=running` for the count of running rounds,
and the resume loop's log (through the gate).
Writes:
the held file moved from `waiting/` to `started/`,
and its own lines to the unit's log.

Prints:
`starting the held batch <name> (<why>)`,
`holding <n> batch(es), first <file> (<why>)`,
`the held file <file> left the folder after this pass listed it; nothing is started for it`,
and `local main was not fast-forwarded; the starter works from main as it is`.

How it fails silently:

- Its own filter on the launcher's output keeps three kinds of line,
which are the words `' starting '`,
`FAILED TO START` and `rounds not yet started`,
and discards everything else.
On 2026-12-02 the launcher was gone,
the shell answered `No such file or directory`,
and the filter threw it away.
This is the defect the issue was filed for,
and `start-held-batches-at-the-writers-pace.unit.test.ts` holds its control,
named below.
- It reads no exit status of the launcher at all:
the pipeline is `bash ... | grep ...`,
`set -u` stands without `pipefail`,
so the status of a launcher that failed is `grep`'s.
- It moves the held file whether or not the batch started (`if [ -e "$H/waiting/$F" ]; then mv ...`),
so a batch that never started leaves the queue with no trace but the log line.
- A gate that cannot run reads as "no":
`A=$(python3 ... 2>&1)` captures the traceback,
`head -1` is not `yes`,
and the traceback becomes the 240-character "why" of a batch held for ever.
- An unreachable service manager reads as no rounds running:
`grep --count '^pi-'` over a failed `systemctl` gives 0,
which is "fewer than 25",
which starts four batches a pass.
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

Inputs:
the batch's name,
as an argument.
Reads:
`<runs>/batch-of-2026-11-29-<name>.json` for its length,
`ps -eo comm=,args=` for a `git worktree add` in flight,
`systemctl --user list-units` for the rounds going,
the run folders `<runs>/<name>-[0-9]*`,
and the modification times of `<name>-start-failure.log`.
Writes:
nothing itself;
it starts a batch's unit through `mise run`.
Prints:
`starting <batch> (<n> rounds; <m> running)`,
`the start of <batch> ended with status <s>`,
`FAILED TO START: <name> (see <name>-start-failure.log)`,
and `<batch>: <n> of <m> rounds not yet started, <k> failed to start; <r> rounds running`.

How it fails silently:

- The two lines that would say a start went wrong,
`the start of <batch> ended with status <s>` and `FAILED TO START: ...`,
are exactly what the starter's filter drops for the first and keeps for the second only when the round itself left a failure log.
- A list file that is not there gives `n` empty,
`room=$((64 - n))` prints an arithmetic error and leaves `room` empty,
and `[ "$(rounds)" -le "" ]` errors on every pass of the wait loop:
the launcher spins until its unit's `RuntimeMaxSec` ends it,
printing its errors on standard error,
which the starter's filter drops.
- An unreachable service manager reads as no rounds running,
which is room for every batch.
- A round that starts and ends without writing a start-failure log reads as "not yet started" for the whole forty minutes.
- A failure log written in the same second the start began fails `[ "$(written_at ...)" -ge "$began" ]` and is read as another start's.

### `whether-a-held-batch-may-start-this-pass.py`

The test a pass puts to the pools.

Inputs:
one argument,
the resume loop's log.
Reads:
the modification time and `modelError` of every `<runs>/*/summary.json` inside a 900-second window,
the resume loop's newest line about a cut round,
and `systemctl --user is-active <the resume loop's unit>`.
Writes:
nothing.
Prints:
`yes` or `no`,
then one line that says why,
and exits 0 whatever it said.

How it fails silently:

- A log it cannot read is caught (`except OSError`) and read as "the resume loop wrote no line about a cut round",
which is the quiet state.
- A summary it cannot parse is skipped,
so a cut round with a broken summary is not counted.
- Its two refusal texts are the whole test:
a provider that refuses with a new text reads as no cut.
- Its exit status is 0 for both answers,
so a caller that reads the status learns nothing.

### `wait-until-a-held-batch-has-waited-past-one-pass.py`

The overflow finder:
which held batch the pool refuses,
and has refused past one pass.

Inputs:
the waiting folder,
a bound in seconds,
the gate's path,
the log.
Reads:
the modification times in the waiting folder,
and the gate's answer.
Writes:
nothing.
Prints:
`OVERFLOW CANDIDATE: <file> has waited <n> seconds, and the pool refuses it: <why>`,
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

Inputs:
an order,
a batch name,
and the starts of round names.
Reads:
`<runs>/<start>*-prompt.md` for the branch each round names,
the batch list's existence,
`git fetch origin`,
and `git log origin/main --merges --grep="Merge branch '<branch>'"`.
Writes:
the held file,
under a dotted name renamed into place,
in the waiting folder.
Prints:
`the batch <b> waits for the merges of <n> rounds`,
`<branch> merged as <h> | <n> left`,
`the batch <b> is held at order <o>`,
and `no prompt names a branch for <start>`.

How it fails silently:

- A failed `git fetch` is swallowed,
so a hold can read a stale `origin/main` for ever.
- The merge test is the text `Merge branch '<branch>'` in a merge commit's message:
a squash merge,
a rebase,
or a merge message in another shape never matches,
and the hold waits with no line about why.
- It has no bound at all:
the unit's deadline is the only thing that ends it.
- `assert os.path.isfile(...)` and `assert len(entries) == 1` end it with a traceback,
not a line.
- Opening a missing waiting folder raises after the merges have happened,
so a batch that was waited for is never released.
- The order is not padded,
which is the starter's lexical sort again.

### `wait-for-the-rounds-the-session-acts-on.py`

One bounded wait on the rounds a session must act on.

Inputs:
a bound in seconds,
then items (`merged:<start>`,
`ended:<start>`,
`ended-count:<n>:<start>`,
`merged-after:<merge>:<start>`).
Reads:
the prompt files for branches,
the run folders for `summary.json`,
`git fetch`,
and `git log` over `origin/main`.
Writes:
nothing.
Prints:
one line for each item that is true,
then ends;
or `none of <n> items came true before the bound of <n> seconds`.

How it fails silently:

- A round whose prompt names no branch is skipped (`if not b: continue`) and never fires,
with no line that says why.
- An item kind it does not know falls into the merged branch.
- A failed `git fetch` is swallowed.
- A `merged-after` naming a commit that is not one gives an empty answer for ever.
- An item split on its first colon breaks a round name that holds one.

### `resume-one-ended-round-with-a-note-from-the-session.py`

The resume of one ended round,
with a note.

Inputs:
a text that begins a round's name,
a file holding the note,
and a slug.
Reads:
every `<runs>/batch-of-*.json` to find that round's entry,
the run folders' numbers,
the newest run's `summary.json`,
and `systemctl --user is-active --quiet pi-<name>.service`.
Writes:
the resume prompt and a batch file of one entry that names `sessionOf`.
Prints:
`resumes: <name> | run <n+1> | note of <n> words` and `BATCH <name>`.

How it fails silently:

- A service manager that cannot answer exits non-zero,
which this reads as "the round is not running":
a live round is resumed again and two writers hold one branch.
This is the worst of the eight.
- `assert len(entries) == 1` and `assert ... returncode != 0, "the round runs"` end it with a traceback,
not a line.
- A run folder whose number is not a number raises in the middle.
- The batch file's name is fixed at `batch-of-2026-11-29-`,
so a second day's resume of the same slug writes over the first.
- The prompt it writes is a fixed string in the script:
the scratch cleaner takes it,
and no file of the repository holds it.

### `brief-a-wrapper-round-from-a-kept-prompt.py`

The frame of a wrapper round's brief,
read from an earlier kept prompt.

Inputs:
none;
it is read and called by a batch script,
which gives it a name,
a branch,
a title,
a body,
the report items,
the cpu and the memory.
Reads:
`<runs>/<a kept prompt>.md` as the frame,
`briefs-script-of-2026-11-29/one-round-a-forced-removal-...py` for the rented-machine paragraph and the report items,
`<runs>/batch-of-2026-11-29-<that round>.json` for the entry,
every prompt in the runs folder for the rented-machine prefixes already used,
and the package guide's path.
Writes:
`<runs>/<name>-prompt.md`,
under a dotted name renamed into place,
and appends the entry to `BATCH` for its caller to write.

How it fails silently:

- The frame is a kept prompt in scratch,
not a file of the repository:
this is the second loss issue 6893 records,
and it is why this helper was written on 2026-12-02.
- Every check is an `assert`,
so a frame whose words drifted,
or a sentence it quotes from a package file that changed,
ends the script with a traceback and no line.
- A prefix it cannot read past (`errors="replace"`) or a prefix written in a shape its regular expression misses is handed out twice:
two rounds on one rented machine's prefix.
- A prompt written while its entry never reaches a batch file stands alone,
and nothing says so.

## The commands this round built

Each is a bin and a `mise` task of `package/pi-shared/subagent-driver`,
named for what it does as the package's other tasks are named.
Each entry is `src/<its name>.ts`,
the logic it shares with a test is a module beside it,
and the package's `README.md` says what each does,
its options and what it prints.

Each command,
its task name,
and the script it replaces:

- `start-held-batches-at-the-writers-pace` replaces `start-held-batches-at-the-writers-pace-several-a-pass.sh.txt`
- `start-batches-in-turn-and-say-which-rounds-did-not-start` replaces `start-batches-in-turn-and-say-which-rounds-did-not-start.sh.txt`
- `say-whether-a-held-batch-may-start-this-pass` replaces `whether-a-held-batch-may-start-this-pass.py`
- `name-held-batches-the-pool-refuses-past-one-pass` replaces `wait-until-a-held-batch-has-waited-past-one-pass.py`
- `hold-a-batch-until-every-named-round-has-merged` replaces `hold-a-batch-until-every-named-round-has-merged.py`
- `wait-for-the-rounds-a-session-acts-on` replaces `wait-for-the-rounds-the-session-acts-on.py`
- `resume-one-ended-round-with-a-note-from-the-session` replaces `resume-one-ended-round-with-a-note-from-the-session.py`
- `write-a-prompt-and-its-batch-entry-from-a-frame` replaces `brief-a-wrapper-round-from-a-kept-prompt.py`

What each extends rather than duplicates:

- The launcher starts a batch through `start-a-batch-in-its-own-unit`,
and that command starts the runs through `start-pi-runs-from-a-batch-list`;
the launcher adds only the wait for room and the line for each round that did not start.
- The starter runs the gate and the launcher as the two commands above,
named by their built files,
so one owner of starting a batch stays one owner.
- The wait and the hold are one module,
`rounds-that-merged.ts`:
a hold is a wait that asks until every item has come true,
and it is the same merge reading.
- The resume writes the prompt and the batch list the driver already reads,
and refuses a round whose state cannot be read,
which is what its own script got wrong.
- A prompt is written by the frame module out of the three frame files,
and every round's brief is checked for the sentences it must carry before it is written.

What the project's own pages decided,
quoted,
and kept:

- `package/pi-shared/subagent-driver/README.md`,
section "`start-a-batch-in-its-own-unit`":
"The unit is named `launch-<the list's name>`,
never `pi-*`:
the slot count reads every `pi-*` unit as a run."
The launcher and the starter keep that,
and the commands count a run by its `pi-` name.
- `package/pi-shared/subagent-driver/README.md`,
section "`start-pi-runs-from-a-batch-list`":
"The command exits 0 only when every entry started",
and "The whole of what a failed start printed is appended to `<runs-folder>/<name>-start-failure.log`".
The launcher reads that same file to tell a round that failed from one that has not started.
- `doc/decision/writer-rounds-take-qwen-first-through-the-virtual-writer.md`:
"The owner,
2026-11-26,
asked how the driver's pool gate counts a run on the virtual writer,
answered "No count (Recommended)"",
and `src/virtual-writer-run-holds-no-slot-in-any-pool.unit.test.ts` holds it.
The starter keeps it:
it asks the gate and counts no pool of its own,
and a batch entry the frame command writes names the virtual writer unless the caller names another.
- `doc/handover/agents-at-once-on-this-machine.md`,
section "The cap now":
"On the new drive 20 is not a cap.
... Until that search has found the drive's ceiling,
no run waits for a disk cap:
each provider pool's measured limit bounds its own runs."
The page sets that paragraph in bold,
and the words above are its own,
so the starter reads no number of its own for the cap,
which is the page's own reading of what bounds a run now;
the launcher's `--most-rounds-at-once` is the only place a machine-wide count stands,
and its default is named below with what it rests on.
- The project's rule of 2026-11-03,
"We should never invoke ourselves recursively."
(quoted in `doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md`),
and rule `SPG`:
the starter and the launcher refuse at their first line when the environment says a copy of them started them (`MONOCHROMATIC_ROUND_TOOL_STARTED_BY`),
which is a control below.
The other commands start nothing,
and the README says of each what it starts.

## The controls

Each control is a test of the branch,
named as the package's tests are named,
and each is shown red before its change where a scratch script has the defect.

### (a) and (b): a launcher that is missing, and one that exits non-zero

Test file `src/start-held-batches-at-the-writers-pace.unit.test.ts`.
The red run is kept at `keep/control-a-and-b-red-with-the-scripts-behaviour-2026-12-02.log`,
and the green run at `keep/control-a-b-c-green-after-the-change-2026-12-02.log`.
The red is the session's own behaviour planted back into the command:
it filters the launcher's output down to three kinds of line,
says nothing about a start that failed,
and moves the batch's file anyway,
which is what `start-held-batches-at-the-writers-pace-several-a-pass.sh.txt` does today.
The three tests that failed red,
and pass green:

- `a launcher that is not there ends its batch as not started, names why, and leaves the file in the waiting folder`
- `a launcher that exits non-zero ends its batch as not started, names what it printed, and leaves the file where it is`
- `a launcher whose own line says a round failed to start carries that line as the reason`

Red,
the first two fail with `expected [] to have a length of 1` and `expected 'starting the held batch a-round (the ...' to include 'NOT STARTED: a-round (Error: the batc...'`,
and the third with the same missing line:
no `NOT STARTED:` line is printed at all,
and the file is moved.
Green,
the pass prints one line,
which a real invocation shows as:

```text
NOT STARTED: a-round (Error: Cannot find module '/pkg/src/start-batches-in-turn-and-say-which-rounds-did-not-start.ts'); its file 98-a-round stays in the waiting folder
```

and `98-a-round` is still in the waiting folder.

### (c): a batch that starts is moved and logged once

Test `a batch that starts has its file moved once and its start logged once, and the next pass finds nothing held`,
in the same file and the same two logs.
It holds that two held batches are each logged as starting once,
each moved once,
that the folder of started batches holds exactly the two files,
and that the second pass starts neither of them again.

### (d): a hold releases only when every round it names has merged

Tests `a hold releases only when every round it names has merged, and a round that ended unmerged does not release it` in `src/rounds-that-merged.unit.test.ts` (the module),
and `does not hold the batch when one round it names ended unmerged, and says which one did not merge` in `src/hold-a-batch-until-every-named-round-has-merged.unit.test.ts` (the command,
with a stand-in `git`).
The round that ended unmerged has a `summary.json` and no merge,
and the hold prints `the batch a-batch is not held: merged:ended-unmerged-round did not merge before the bound of 1 seconds, so nothing starts for it.` and leaves the waiting folder empty.
Red before the change:
the script has no such control,
and its merge reading is the one thing it does right,
so this control is red by construction against the script's shape rather than against a run of it:
a hold that released on a summary would release every round that ended.

### (e): a wait that names several rounds says which one fired

Tests `a wait for several rounds names each one that fired, in the items' order` in `src/rounds-that-merged.unit.test.ts`,
and `a wait that names several rounds says which one fired, by the round's own name` and `names each of two rounds that came true in one pass, one line each` in `src/wait-for-the-rounds-a-session-acts-on.unit.test.ts`.
Each line names its round:

```text
MERGED: a-round as abc1234 2026-12-01T07:00:00-05:00
MERGED: b-round as abc1234 2026-12-01T07:00:00-05:00
```

Red before the change:
`waitForTheRounds` gave its lines in the order its reads finished,
so the two lines came back in either order and the test failed with `the same entries sit in another order` (the whole run is kept at `keep/unit-suite-whole-run-after-the-lint-cleanup-2026-12-02.log`,
which is the first whole run of this branch and also holds the two failures its own assertions had).
Green,
the lines come in the order the caller named the items.

### The other controls these commands hold

- `refuses to be started by a copy of itself, and starts nothing` (`src/start-held-batches-at-the-writers-pace.unit.test.ts`):
the environment says a copy of the command started it,
and it answers `was started by a copy of itself, which the project forbids` and starts nothing.
- `a gate that cannot answer holds the queue and says what the gate did, never reading it as yes` (same file):
the gate exits 1,
the pass prints `the gate could not answer (Error: the gate is gone)`,
and the held file stays.
- `stops and says what the gate did when the gate cannot answer, rather than naming a batch on its silence` (`src/held-batches-the-pool-refuses.unit.test.ts`).
- `refuses a round whose newest run wrote no summary, and a round the manager says runs now` (`src/a-resume-of-one-ended-round.unit.test.ts`):
a manager that cannot answer is `RoundStateUnreadableError`,
and the command refuses to resume the round.

## The frames of a brief, and the command that writes a prompt from one

The three frames live in the package as words:

- `src/briefs/wrapper-round-on-a-rented-machine-frame.ts`
- `src/briefs/read-only-round-frame.ts`
- `src/briefs/round-on-a-package-of-this-repository-frame.ts`

Each is the session's own text,
taken from the three prompts it wrote on 2026-12-02 (`git-policy-cli-a-forced-removal-...-prompt.md`,
`routing-open-issues-...-prompt.md` and `pi-shared-subagent-driver-a-call-named-as-open-too-long-...-prompt.md`,
under `~/temp/agent/pi-runs`),
with the account's paths and each round's own name made placeholders (`@TITLE@`,
`@NAME@`,
`@BRANCH@`,
`@WORKTREE@`,
`@SCRATCH@`,
`@TEMP_ROOT@`,
`@CHECKOUT@`,
`@BODY@`,
`@REPORT@`) and nothing else changed.
The check that they keep every word is the build of the files themselves:
putting each prompt's own parts back into its frame gave the prompt again,
character for character,
and the tool that built them refused to write a file when it did not (`keep/the-frames-rebuild-their-prompts-2026-12-02.txt` holds that run's three lines).

`write-a-prompt-and-its-batch-entry-from-a-frame` writes a round's prompt out of one frame,
a title,
a name,
a branch,
a body file and a report file,
and the batch list of one entry that names it.
Test `src/frames-of-a-round.unit.test.ts` holds,
for all three frames,
that the prompt carries the ban on synthetic host load,
the rule that Git is run as the plain word,
the run's own scratch folder and the line that says scratch under the temporary folder expires:

- `carries the ban on synthetic host load, the plain-git sentence and the scratch-folder lines, from wrapper-round-on-a-rented-machine`
- `carries the ban on synthetic host load, the plain-git sentence and the scratch-folder lines, from read-only-round`
- `carries the ban on synthetic host load, the plain-git sentence and the scratch-folder lines, from round-on-a-package-of-this-repository`

and a fourth,
`keeps a read-only round off every machine, and says nothing of a machine to a round that needs none`,
holds that only the read-only frame carries `Start no guest and no machine, on any backend, and run no `virsh` that changes anything.` A prompt the frame would write without one of those sentences is refused rather than written.

A choice this round made that the brief did not decide:
the report items are their own file (`--report`),
because in every prompt the session wrote they stand after the rules of a round and before the closing line,
and one body file would have put the rules after them or made the command read prose for a marker.
The way not taken costs one more file per brief;
this way costs the caller nothing but naming it.

## The README section a session follows to switch

Section "Moving the session's queue from its scratch scripts to these commands" in `package/pi-shared/subagent-driver/README.md`.
In order it says:
stop the stopgap unit that keeps the scratch tools alive;
stop the unit that runs the pass;
start the pass again from the main checkout at `origin/main`,
with the unit command line written out whole;
watch the first pass;
then replace the hold and wait scripts and write the next brief from a frame.
It gives the way to see that a held batch still starts:
put a file in the waiting folder whose content names a batch list that is not there,
and the pass prints one `NOT STARTED:` line naming it and why,
the file stays in the waiting folder,
and the pass after it takes the same batch again.

Nothing in this round stops,
starts or changes a unit of the account:
the switch is the session's,
after the branch merges.

## Every number carried over, and what it rests on

- 300 seconds between two passes (`--pass-seconds`,
`PASS_SECONDS`):
the session's own `sleep 300` in the script,
which the unit's five-minute timetable fixes.
No measurement of it is on record.
- 4 batches a pass and 25 rounds running (`PASS_PACE`):
the script's own header:
"The 25 comes from a measurement of 2026-12-01:
with one provider answering,
about 33 rounds ran without a run being ended for want of room,
and the difference is left for rounds the resume loop starts again",
and "one a pass kept ready work waiting half an hour for no reason".
- 86,400 seconds (`RUN_DEADLINE_SECONDS`,
`WAIT_DEADLINE_SECONDS`,
hold's `BOUND_SECONDS`):
the script had no bound but its unit's deadline;
two days is the longest a batch's own unit may last (`BATCH_UNIT_SECONDS` in `batch-run-as-a-unit.ts`),
and the bound keeps "nothing may wait for ever" true without waiting for a whole day twice.
A day is this round's reading of that page,
not a measurement.
- 64 rounds at once (`MOST_ROUNDS_AT_ONCE`):
the session's own `room=$((64 - n))`,
which its comment cites to `doc/handover/agents-at-once-on-this-machine.md`.
That page's section "The cap now" sets no machine-wide count any more,
so 64 is the session's setting with no measurement on record,
kept because it is what the queue was started under;
the command's comment says so.
- 11 seconds between looks and forty-one seconds between the two worktree-add readings (`PERIOD_SECONDS`):
the script's own `sleep 11` and `sleep 41`,
which its comment explains ("seen twice forty-one seconds apart").
No measurement is on record for either.
- 2,400 seconds for the wait for a batch's rounds (`START_DEADLINE_SECONDS`):
the script's own `deadline=$((began + 2400))`,
"for at most forty minutes".
The log of 2026-12-01 and 2026-12-02 shows every batch's rounds started within about a minute,
so the bound is the script's,
not a measured need.
- 900 seconds for the window the pool's cuts are counted over (`CUT_WINDOW_SECONDS`):
the script's own `WINDOW_SECONDS = 900`,
"the resume loop's own window",
and the owner's decision of 2026-12-01 quoted in `doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md` ("a quarter of an hour with no ended run").
- 420 seconds for how old the resume loop's line may be (`CUT_LINE_AGE_SECONDS`):
the script's own `LINE_AGE_SECONDS = 420`,
"a pass comes every five minutes or so".
- 400 seconds before a held batch is weighed (`HELD_SECONDS`):
the owner's word of 2026-12-01,
"a held batch that still waits 400 seconds after it was held,
which is one pass of the unit that starts held batches and the time that pass takes",
and the script's own worked example (21:02:14 to 21:06:26 for four batches).
- 120 seconds between two reads of `origin/main` (hold's `PERIOD_SECONDS`) and 60 seconds between two looks of the wait (`wait-for-the-rounds-a-session-acts-on`'s `PERIOD_SECONDS`):
the scripts' own `sleep 120` and `sleep 60`.
No measurement is on record for either.
- 20 seconds between two lookings at the waiting folder (the overflow command's `PERIOD_SECONDS`):
the script's own `time.sleep(20)`.
No measurement is on record.
- 3,600 seconds for the overflow command's own bound and 200 characters of the gate's line:
3,600 is this round's choice (an hour,
longer than any pass,
short enough to answer within a turn),
and 200 is the script's own `[:200]` cut.

## The tasks this round ran, with the names their output gave

- `mise run //package/pi-shared/subagent-driver:lint:types`:
exits 0 with no `error TS` line,
after the lint cleanup and again after the last merge of `main`.
- `mise run //package/pi-shared/subagent-driver:lint:oxlint`:
the package's own lint was red on the files this round wrote at its first run,
151 warnings and 50 errors,
and 25 errors and 33 warnings after the autofix,
and now reports `Found 0 warnings and 0 errors.` (`keep/lint-oxlint-final-2026-12-02.log`).
Those two red runs' own logs were written under the scratch folder's root,
which the launcher cleared when the run was resumed,
so their counts stand in this report and the files are gone;
what a reader can still read is the final run's line and the whole suite's log,
which holds the same rule names in its own output.
- `mise run //package/pi-shared/subagent-driver:test:unit`:
the whole suite,
once,
is in `keep/unit-suite-whole-run-after-the-report-2026-12-02.log`.
It holds 372 `[PASS]` lines and 14 `[FAIL]` lines,
and the task ends non-zero.
Two of the failures are this round's own tests reaching their 120-second bound on the `node` they start:
`a gate that cannot answer holds the queue and says what the gate did, never reading it as yes`,
at 121.8 s,
and `a pass that finds a held file gone after it listed the queue says so and starts nothing for it`,
at 122.3 s.
This report first put those two down to the host's contention,
on a reading of 0.6 s for each when the file ran alone.
That reading did not reproduce,
and the sentence was wrong:
it came from a file-alone run taken at 08:39:49-05:00,
before commit `4eede954a0` (2026-12-02T11:36:43-05:00) changed the loop's shape,
and the file was never run alone again after that change.
The cause is the command's own sleep,
and it is mended in this round:
see "The resume that answers the note on two tests of the pass file".
The other twelve are other modules' tests of `mise` and of a watched run,
failing at their own 120-second bounds in that same whole run.
Each new test's suite and test names are read from that output:
`heldBatchesOf`,
`heldBatchesIn`,
`holdBatch`,
`markBatchStarted`,
`orderOfHeldFile`,
`isHeldFileName`,
`batchNameOfHeldFile`,
`heldFileLeftLineOf`,
`cutsInWindow`,
`waitingRoundsOf`,
`mayStartThisPass`,
`whyLineOf`,
`resumeLoopIsActive`,
`summariesInWindow`,
`say-whether-a-held-batch-may-start-this-pass`,
`roomForBatch`,
`addsInFlightOf`,
`roundsGoingOf`,
`mayStartNow`,
`standingOfRound`,
`the lines a turn prints`,
`startOneBatchInTurn`,
`start-batches-in-turn-and-say-which-rounds-did-not-start`,
`branchInPrompt`,
`mergeOfBranch`,
`mergeLogCallOf`,
`mergeAfterLogCallOf`,
`itemsOf`,
`the lines a wait prints`,
`waitForTheRounds`,
`hold-a-batch-until-every-named-round-has-merged`,
`wait-for-the-rounds-a-session-acts-on`,
`newestRunNumberOf`,
`resumeBatchNameOf`,
`resumeEntryOf`,
`resumePromptOf`,
`roundStandingNow`,
`resume-one-ended-round-with-a-note-from-the-session`,
`the two lines the command prints`,
`name-held-batches-the-pool-refuses-past-one-pass`,
`isRoundFrameName`,
`a prompt written from each frame`,
`sentencesMissingFrom`,
`write-a-prompt-and-its-batch-entry-from-a-frame`,
and `start-held-batches-at-the-writers-pace`.

## What rests on what

- The commands' behaviour rests on real invocations:
every test runs the command as a program with `node <entry>.ts`,
the way the package's other command tests do,
and reads its printed lines and status.
- The programs a command runs are stand-ins the tests write:
`systemctl`,
`ps`,
`mise`,
`systemd-run`,
`git`,
and the gate and launcher themselves.
No test starts Pi,
a unit of this account's service manager,
or anything under `~/temp/agent`.
- The two refusal texts the gate counts a cut by are the producers' own:
`no eligible writer-pool member` is the opening of the text `doc/troubleshooting/pi-virtual-writer-a-request-that-finds-every-member-held-ends-the-run.md` quotes from a real run,
and `concurrent flex request limit` is the provider's 429 body kept in `src/retries-of-a-model-error.unit.test.ts`.
- The standby the tests rely on for the launcher's reason (a Node program that cannot be found ends with `Error: Cannot find module '<path>'` and a code frame that ends in `}`) is a real capture of this machine's Node,
read on 2026-12-02 while this round wrote the reason reader.

## The repository's linter on every file this round changed

`/home/user/Monochromatic/.cache/toolchain-bin/monochromatic-lint` was run from the worktree's root on the 35 files this branch changes under `package/pi-shared/subagent-driver`.
It answers 43 findings,
every one of them on a line this round did not write:
the package's `README.md` at 66,
165,
181,
300,
590,
1095,
1098,
1115,
1424,
1549,
1715,
1766,
1775,
1778,
2117,
2823,
2824,
3234,
3367,
3372,
3389,
3409,
3519,
3541,
3603,
3605,
3877,
3883,
3889,
3894,
3897,
3981,
4083,
4258,
4439,
4446,
4480,
4521,
4696,
4698,
4820,
4823 and 4829,
which are the same 43 findings the same linter gives the `README.md` of the commit this branch was made from (measured by linting a copy of that file inside the package's folder).
The section this round added to it,
from line 2180 to 2619,
has none,
and neither does any TypeScript file this round wrote.

## Which commit of `main` this work rests on

`20ae6b88a15293c41a13909f2d766ff9b205ab53` (`git merge-base HEAD origin/main` after the last `git merge origin/main` of this round),
whose own commit time is `2026-12-02T11:37:44-05:00`.

## What this round did not verify, and why

- No unit of the account's service manager was started,
stopped or read:
the brief forbids it,
so the pass's own line as a unit,
the queue a real unit reads,
and the switch section's command line are not exercised.
What a `systemd-run` unit does with that command line rests on the page the command line was copied from and on the package's own `start-a-batch-in-its-own-unit`,
not on a run.
- The commands have not been run against the session's real queue,
runs folder or resume log:
they read the same paths the scripts read,
and every test reads a folder of its own.
`--checkout-folder` is a seam this round added for that reason.
- The frame command's prompt has not been given to a real Pi run,
so what a run makes of a prompt written from a frame is unverified;
what is held is that the words are the session's own and the sentences it must carry are there.
- The merge reading is the text `Merge branch '<branch>'`,
which is what every merge of this repository has;
a squash merge or a rebase would not be seen,
which the script had too and the README says.
- The gate was not asked of real provider pools in a real pass:
its reading rests on the two producers' texts and on the resume loop's log format,
which is the session's own and not a package's.

## Anything else this round chose that the brief did not decide

- The machine-wide cap is the launcher's `--most-rounds-at-once`,
with 64 as its default,
rather than an option the starter must be given.
The way not taken is to require both commands to be told the cap;
that costs the session one more option on the pass's command line and would have made the starter the owner of a number the brief says it may not carry.
- Fast-forwarding the main checkout is not done by any command.
The way not taken is what the script did (`git fetch` then `git merge --ff-only` inside the pass):
a command that writes the shared checkout is a command that changes another session's tree,
so the switch section starts the pass from `origin/main` instead and the pass reads the checkout as it stands.
The cost is that the session must merge before it restarts the unit,
or the pass runs the code it finds.
- `--gate` and `--launcher` are options rather than fixed paths.
The way not taken is the script's fixed names;
the cost is two more options on the unit's command line,
and the gain is a test without a unit and a session that can point at a built copy.
- The starter reads the queue before it asks the gate,
so a file the session takes out while the gate answers is a file the pass says it found gone,
rather than one it never saw.
That is the mend the session made to its own script at 21:36 on 2026-12-01,
kept.
- `start-batches-in-turn-and-say-which-rounds-did-not-start` takes `--batch`,
not a positional name,
and reads `<runs>/batch-of-2026-11-29-<name>.json` as the script did.
The way not taken is a path per batch;
the cost of this way is a name that begins with the date of the queue,
which the README says.

## What this round did not run, and why

- No container,
no guest,
no rented machine:
nothing this round built needs one,
and the brief forbids a call to a provider's API.
- No `mise run toolchain:install` and no `pnpm install`:
the brief forbids both in a worktree.
Nothing was missing.
- No editor,
no service manager of its own,
no `sudo`,
and no ZFS command.
- The whole unit suite was run twice:
once before the lint cleanup (`keep/unit-suite-whole-run-after-the-lint-cleanup-2026-12-02.log`),
whose failures were two of this round's own assertions and two timeouts in another round's `notification-of-a-named-call` tests,
and once after (`keep/unit-suite-whole-run-after-the-report-2026-12-02.log`).
The repeated full run is the one the brief asks for before the end,
not a loop.
- `doc/rules-every-pi-brief-carries.md` was read whole at the start and its "Committing" section again after the merge of 2026-11-30's two rules;
this branch adds no workspace package and changes no `package.json` dependency,
so no `pnpm-lock.yaml` regeneration was owed,
and no lint configuration was changed.

## Nothing of this round is left running

Every build,
lint,
test and probe ran in a `systemd-run --user --scope --slice=agent-work.slice` with `MemoryMax`,
`CPUQuota`,
`TasksMax` and `IOWeight=1`.
No process,
unit,
container or guest of this round is left:
`ps` and `systemctl --user list-units` are read at the end and their answers are in `keep/nothing-of-this-round-is-left-2026-12-02.txt`.

## The resume that answers the note on two tests of the pass file

This round was resumed with one note from the coordinating session:
the test file of `start-held-batches-at-the-writers-pace` shows two tests failing when the file runs alone,
each at 120.1 s,
and this report's sentence that they passed alone did not reproduce.
Everything else of the round met its bar and nothing else was reworked.

### The cause, confirmed on the branch first

`mise run //package/pi-shared/subagent-driver:test:unit -- package/pi-shared/subagent-driver/src/start-held-batches-at-the-writers-pace.unit.test.ts`,
run alone on the branch before any edit,
is kept at `keep/start-held-batches-file-alone-red-before-the-mend-2026-12-02.log`.
It holds the two failures at 120.1 s each:

- `a pass that finds a held file gone after it listed the queue says so and starts nothing for it`;
- `a gate that cannot answer holds the queue and says what the gate did, never reading it as yes`.

The cause is the command's own shape,
which the note read at lines 553 to 556:
after every pass,
the last one a caller had asked for included,
the loop did `if (Date.now() >= deadline) break; await wait(passSeconds * 1000)`,
so a run asked for one pass slept the shipped 300 seconds and started nothing,
and a test that bounds the child at 120 seconds ended it.

### The mend is the command's, not the test's

`a-pass-of-held-batches.ts` gains `millisecondsBeforeTheNextPass`,
which answers the milliseconds to wait before the next pass,
or nothing when the run has ended,
and the command asks it after every pass.
A run the caller counted with `--passes` ends when its last pass has ended and waits for nothing after it.
A run that names no count is the unit's own,
and it is unchanged:
it makes a pass every `--pass-seconds` and ends at `--deadline-seconds`,
which is what the shipped five-minute timetable and 86,400-second deadline still say.
The README's paragraph on `--passes` says the same,
and the command's own module doc says it too.

### The control, red before the change

`a run asked for one pass ends at its own exit, far inside the interval between two passes`,
in the same test file:
it runs the command with `--passes=1` and no `--pass-seconds`,
bounds its child at 30 seconds,
which is far below the 300-second interval,
and reads the command's own exit,
not a wall-clock figure of mine.
Red,
with the pre-mend loop planted back into the command,
at 30.1 s:
`expected true to equal false`,
where the true is `killedByTheBound`;
`keep/control-the-counted-run-ends-red-before-the-mend-2026-12-02.log` holds it,
and the same run shows the two tests the note names failing again at 120.1 s,
which is a third reading of the one cause.
Green after the mend:
`keep/start-held-batches-file-alone-green-after-the-mend-2026-12-02.log`,
`Found 0 warnings and 0 errors.` from `lint:oxlint`,
and the file alone in 12.37 s with no `[FAIL]` line,
holding the suites `millisecondsBeforeTheNextPass` and `start-held-batches-at-the-writers-pace`.

The module's own test,
`ends a counted run with its last pass, waits the whole interval between two passes of the unit's own run, and ends at the deadline either way`,
holds both halves of the decision beside each other:
a counted run waits for nothing,
the unit's run waits the whole interval,
and either ends at the deadline.

### The whole suite once after the mend, and each red file alone

`mise run //package/pi-shared/subagent-driver:test:unit`,
once,
on the mended tree,
is kept at `keep/unit-suite-whole-run-after-the-mend-2026-12-02.log`:
372 `[PASS]` lines and 29 `[FAIL]` lines,
and the task ends non-zero.
The file the note names is green in it,
with both tests it named and the new control passing.
The red ones are eight `a task of this package` tests of `mise` (`list-launchers-whose-unit-has-ended`,
`list-processes-whose-command-line-holds-text`,
`list-running-units-whose-worktree-is-gone`,
`retry-pi-run-start-until-a-pool-has-room`,
`start-pi-run-in-a-worktree`,
`start-pi-runs-from-a-batch-list`,
`write-a-brief-for-a-review`,
`write-a-fix-brief-for-each-review`,
each `hands --help to its command, which prints its usage line and exits zero`),
two of `drive-pi-subagent` (`a final reply that settled on a model error still ends on that failure with a zero idle window`,
`ends a run at its wall clock while the build it left still runs, and says on the feed what it waited for`),
one of `endReasonOfRun` (`waits for the state, the commands and the first prompt under the bound a starting Pi gets, not the one an answer owed mid-run gets`),
two of `runNotificationProcess` (`keeps the standard error of an executable that refused, and its status`,
`reports the exit status and no standard error of an executable that exited zero`),
one of `the entry an old link points at` (`lets through a systemctl that names --user and reads a unit of the run's own manager, which is the incident's call`,
at 67.9 s) and one of `the guard of a run` (`puts --no-ask-password in front of a call that only reads the system manager`,
at 87.6 s).
Each of those files was then run alone,
each in its own scope,
and every one is green alone:

- `tasks-hand-every-word-to-their-command.unit.test.ts`:
0 `[FAIL]`,
74.20 s (`keep/alone-tasks-hand-every-word-to-their-command-2026-12-02.log`);
- `drive-pi-subagent.unit.test.ts`:
0 `[FAIL]`,
123.69 s (`keep/alone-drive-pi-subagent-2026-12-02.log`);
- `end-reasons.unit.test.ts`:
0 `[FAIL]`,
9.83 s (`keep/alone-end-reasons-2026-12-02.log`);
- `take-the-first-prompt.unit.test.ts`:
0 `[FAIL]`,
11.38 s (`keep/alone-take-the-first-prompt-2026-12-02.log`);
- `notification-of-a-named-call.unit.test.ts`:
0 `[FAIL]`,
11.48 s (`keep/alone-notification-of-a-named-call-2026-12-02.log`);
- `the-old-stand-in-entry-answers-as-main-does.unit.test.ts`:
0 `[FAIL]`,
10.03 s (`keep/alone-the-old-stand-in-entry-answers-as-main-does-2026-12-02.log`);
- `system-manager-guard-of-a-run.unit.test.ts`:
0 `[FAIL]`,
11.11 s (`keep/alone-system-manager-guard-of-a-run-2026-12-02.log`).

So all of them are red only in the whole run,
where their own `mise`,
`node` and process work waits behind the rest of the suite;
none is red alone,
and none of them is a file this round wrote.

### The merge and the last checks

`origin/main` was merged into the branch twice in this resume:
once before the first edit,
at commit `086c175b32`,
and once before the end,
at commit `53e9c44544`,
whose own commit time is `2026-12-02T20:12:35-05:00`,
and again for every move of `main` it saw while the last checks ran,
the last of them at merge commit `e3bedb34ec`
(`2026-12-02T20:42:44-05:00`);
other rounds merge into `main` all the while,
and none of their files is one this round touched.
As of the last merge this resume took,
the work rests on `main`'s `4cb0ee75f9`,
which is the merge base of this branch and `origin/main` at that moment
(`git merge-base HEAD origin/main`).
After the last merge,
`mise run //package/pi-shared/subagent-driver:lint:types` exits 0 with no `error TS` line,
`lint:oxlint` answers `Found 0 warnings and 0 errors.`,
and the pass file alone is green again in 11.73 s and in 17.03 s after the last of those merges,
with no `[FAIL]` line
(`keep/start-held-batches-file-alone-after-the-last-merge-2026-12-02.log`).

### What this resume added and removed outside test files

77 lines added and 2 removed outside test files,
by `git diff --numstat 086c175b32..HEAD` over the whole resume:

- `package/pi-shared/subagent-driver/README.md`:
9 added and none removed,
the paragraph on `--passes`;
- `src/a-pass-of-held-batches.ts`:
48 added and none removed,
`millisecondsBeforeTheNextPass` with its doc;
- `src/index-of-the-round-tools.ts`:
1 added and none removed,
the export;
- `src/start-held-batches-at-the-writers-pace.ts`:
19 added and 2 removed,
the call and the module doc.

The test file gains 131 lines and removes none,
and this report's own page is 191 lines added and 6 removed,
which is a record and not code.

### What this resume did not verify

- The unit's own run was not started:
no unit of this account is this round's to start,
so "the unit's run is unchanged" rests on the code shape (a run whose count is `0` still takes the interval and still ends at its deadline) and on the module test that holds that half of the decision.
A real pass of the unit was not watched.
- Why the seven other files are slower in the whole suite than alone was not measured:
what is shown is that each is green alone and red in the whole run,
which names them as contention and not as this round's.
