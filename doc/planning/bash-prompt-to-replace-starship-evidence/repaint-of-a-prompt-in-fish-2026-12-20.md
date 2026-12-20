# Repaint of a fish prompt when segment results arrive (2026-12-20)

State on 2026-12-20T12:48:00-05:00:
unapproved and non-final.
This file records one throwaway prototype's answer to one design question;
it makes no recommendation and changes no configuration.
Only the project declares work complete (rule `SGO`).

## Question

In fish,
can a prompt be shown at once and each of its segments be painted when its own result arrives,
while the user types,
with what fish itself offers for drawing its prompt again,
and what breaks it?

The owner's requirements in [the prompt planning record][planning],
section `What the owner requires`,
accept a broken display for asynchronous rendering,
require independent asynchronous segments,
expect a segment that does not fit to move as a whole,
require support for fish beside bash and zsh and pwsh,
and keep nothing running between prompts.

## What was done and checked

- Built two prototype images from `docker.io/cachyos/cachyos-v4:latest`,
  base image ID `0ea3e31874ba3bbdb924f792f5bbd4499b315e454b1d05984966fe8b49021c8d`,
  base digest `sha256:ccfae861f82927ce23c8892dc3f5708b43643437be580b2260236c890e0b47dd`,
  adding fish and tmux inside the container only.
  The first image was `localhost/fish-prompt-prototype:2026-12-20`,
  ID `e74aab7657e2dda89d3ce1943f7e543ee3bb9cac5a01b7631a7d60c361249c69`,
  digest `sha256:f47a6e23596c4bd30603575db8e612c2cd443c41f37c1d952717597a2b9c825a`.
  The second image for the typed-ahead case was `localhost/fish-typed-ahead-prototype:2026-12-20`,
  ID `8db27829c391afe90dfa4bbe91d36eb91184c2a6aae9f4baf8e003130159a448`,
  digest `sha256:98a2249b5ef1021749bac67d0a3b2de64acf660248ee79e5f1ce88d21d64b225`.
  Both were removed after their runs.
- Recorded inside the image:
  `fish, version 4.9.3` from `fish --version`,
  `tmux 3.8a` from `tmux -V`,
  and Python 3.14 from `/usr/lib/python3.14`.
- Ran every container with `podman run --rm --cpus=1 --memory=1g --pids-limit=256`,
  a throwaway `HOME` and `XDG_DATA_HOME` per case,
  `TERM=screen-256color`,
  and the case directory mounted at `/work`.
- Started each case in its own tmux server and pane (`tmux -L <server> new-session -d -s main -x <width> -y <height>`),
  put fish's config in `$XDG_CONFIG_HOME/fish/config.fish`,
  wrote a `jobs` file of segment id,
  delay and text,
  and started one external `python3` job per segment from `fish_prompt` on its first generation.
- Sent keys with `tmux send-keys` and read the screen with `tmux capture-pane -p`,
  plus the pane cursor from `tmux display-message -p '#{cursor_x} #{cursor_y}'`.
  The prototype's `fish_prompt` and handlers also appended timestamped lines to a `prompt.log`.
- For the typed-ahead case,
  sent all lines in one literal `tmux send-keys -l` write with carriage returns between lines,
  and logged `fish_preexec` and `fish_postexec` events to `prompt.log` beside the handler and `fish_prompt` entries.
  A timed external result job wrote to a timed directory,
  and either sent `SIGUSR1` or exited under a `--on-job-exit` handler.
  The positive control used the troubleshooting record's Enter-binding repaint and reproduced the merge on fish 4.9.3.
- Read fish's own documentation in the image:
  `fish_prompt(1)` says the function is executed when the prompt is shown,
  `bind(1)` in `/usr/share/fish/man/man1/bind.1` gives `repaint` this effect:
  "reexecutes the prompt functions and redraws the prompt".
  The release notes in `/usr/share/fish/man/man1/fish-doc.1` say prompts are truncated instead of replaced with `> `
  when wider than the terminal (#904),
  and fish 4.9 says repaint events no longer reset the completion pager and other transient UI states (#12683).
- Turned off fish autosuggestions with `set -g fish_autosuggestion_enabled 0`,
  so `capture-pane` text holds only the typed commandline and not a display-only suggestion suffix.
- Quoted every screen excerpt in this file from those captures,
  not from an expectation.
  Blank rows are omitted from excerpt blocks and their row numbers still show.
  `tmux capture-pane` trims trailing spaces,
  so the prompt `$ ` appears as `$` in captures.
  Every capture header gives the actual elapsed time from the `go` file and the one-based pane cursor row and column.
- Took every segment text as a made-up input fixture,
  not as another program's output.
  The command output in captures came from real commands run in that shell:
  `seq 1 20`,
  `out-1` through `out-6`,
  `one`,
  `two`,
  and `history-target-one`.
  The completion listing came from real files named `alpha-1` through `alpha-8`.
  The history search used seeded `fish_history` entries:
  `echo history-target-one` and `echo another-entry`.
- Touched no host shell file,
  installed nothing on the host,
  and wrote nothing outside this file in the checkout.

Who wrote and checked:
this Pi run wrote and checked this file;
no second reviewer or independent check ran.

## Limits

- `tmux` capture shows what tmux 3.8a held in its screen buffer,
  not what OdyTTY 0.17.5 draws.
  OdyTTY was not probed.
  Fish's left-ellipsis truncation of an over-wide prompt line,
  its cursor moves,
  its pager rows,
  and its clear-screen behaviour were observed as tmux renders them;
  another terminal may differ on those,
  on reflow,
  on autowrap,
  or on resize.
- Only fish 4.9.3 was run.
  Other fish releases were not run.
- Each segment job was a Python process started by `fish_prompt`.
  No Rust prompt program,
  configuration format,
  regex rule,
  or Unicode display-width calculation was tested;
  layout length used `string length` on ASCII fixture text.
- The prototype started jobs only for its first result-directory generation.
  Its `fish_preexec` cleanup rotated to a fresh empty result directory for the next prompt,
  so a recovery prompt showed a blank reserved row rather than new jobs;
  a real prompt program would start its own jobs for each prompt.
- A request to repaint while a foreground command ran was recorded,
  but signal coalescing from simultaneous jobs was not stress-tested.
  No repeated full test runs and no synthetic load were used.
- `fish_transient_prompt` and fish's `--final-rendering` prompt argument were not run.
- The job-exit and variable-event probes were separate small runs with their own configs,
  not part of the main case harness.
- The prototype did not replace any part of fish's line editor,
  and it did not run fish's `bind` hooks or a `before-enter` equivalent.
- The typed-ahead lines were plain literal keys from one `tmux send-keys -l` write,
  not a bracketed paste;
  the troubleshooting record says bracketed paste is not affected.
- In the typed-ahead case the timed result job was a separate external probe,
  not in `_job_pids`,
  so its three required arrivals happened in both cleanup variants.
  Cleanup's own killed job was the prompt-started `p1`,
  whose `PROMPT-JOB` appeared only without cleanup.
- The prompt-return and between-lines triggers used a marker file touched before a final `sleep 0.05`.
  The handler logged before the relevant `fish_postexec`,
  and the repaint's `fish_prompt` ran after that `fish_postexec` at prompt return;
  arrival at the first instruction after the prompt was drawn was not forced.
- One typed-ahead run's `fish.err` held `tcsetattr: I/O error` when its tmux server was killed at the end;
  the commands and captures were complete.

Open items:
OdyTTY's rendering,
other fish releases,
Unicode display width,
a real prompt program's layout,
per-prompt job spawning,
bracketed-paste typed-ahead lines,
and `fish_transient_prompt`.

## Prototype code

The container image:

```dockerfile
# prototype Dockerfile
FROM docker.io/cachyos/cachyos-v4:latest
RUN pacman --sync --refresh --noconfirm fish tmux || true
RUN fish --version && tmux -V
```

The fish config used for all main cases.
It draws the prompt from the result files,
asks fish to repaint from a `SIGUSR1` handler,
starts the external segment jobs once per first generation,
and can kill them and rotate the result directory on `fish_preexec` when `cleanup_on` exists.

```fish
# prototype config.fish
# Prototype config for a fish prompt repainted when segment results arrive.
set -g fish_greeting ''
set -g fish_autosuggestion_enabled 0
set -g _root_pid $fish_pid
set -g _gen 1
set -g _seg_dir $PROTO/results
mkdir --parents $_seg_dir

function _log --argument-names text
    printf '%s %s\n' (date +%s.%3N) $text >> $PROTO/prompt.log
end

function _seg_repaint --on-signal SIGUSR1
    _log 'SIGUSR1 handler: commandline --function repaint'
    commandline --function repaint
end

function _seg_cleanup --on-event fish_preexec
    if test -f $PROTO/cleanup_on
        _log "preexec cleanup: killing job pids $_job_pids generation $_gen"
        for p in $_job_pids
            kill $p 2>/dev/null
        end
        set -e _job_pids
        set -g _gen (math $_gen + 1)
        set -g _seg_dir $PROTO/results-$_gen
        mkdir --parents $_seg_dir
    end
end

function _seg_start_jobs
    if test "$_gen" = 1
    if test -f $PROTO/jobs
        if not test -f $_seg_dir/started
            touch $_seg_dir/started
            set -g _job_pids
            for line in (cat $PROTO/jobs)
                set -l fields (string split --max 2 '|' -- $line)
                if test (count $fields) -eq 3
                    python3 /work/keep/proto/seg_job.py $_seg_dir $fields[1] $fields[2] $_root_pid $fields[3] &
                    set -a _job_pids $last_pid
                end
            end
            _log "started jobs for generation $_gen: pids $_job_pids"
        end
    end
    end
end

function fish_prompt --argument-names final_rendering
    _seg_start_jobs
    set -l parts
    for id in (string split ' ' -- $SEG_ORDER)
        set -l path $_seg_dir/$id
        if test -f $path
            set -a parts (cat $path)
        end
    end
    set -l width $COLUMNS
    if not string match --quiet --regex '^[0-9]+$' -- "$width"
        set width 80
    end
    set -l limit (math $width - 1)
    set -l rows
    if test "$LAYOUT" = wrap
        set -l current ''
        for part in $parts
            set -l piece (string replace --all -- \n ' ' $part)
            if test "$TRUNCATE" = 1
                set piece (string sub --length $limit -- $piece)
            end
            if test -z "$current"
                set current $piece
            else
                set -l joined_len (math (string length -- "$current") + 3 + (string length -- "$piece"))
                if test $joined_len -le $limit
                    set current "$current | $piece"
                else
                    set -a rows "$current"
                    set current $piece
                end
            end
        end
        set -a rows "$current"
    else
        set -l joined (string join ' | ' -- $parts)
        if test "$TRUNCATE" = 1
            set joined (string sub --length $limit -- $joined)
        end
        set -a rows "$joined"
    end
    set -l reserved $RESERVED_ROWS
    if test (count $rows) -gt $reserved
        set reserved (count $rows)
    end
    _log "fish_prompt gen $_gen dir $_seg_dir parts count "(count $parts)" rows count "(count $rows)" reserved $reserved width $width"
    set -l r 1
    while test $r -le $reserved
        if test $r -le (count $rows)
            printf '%s\n' $rows[$r]
        else
            printf '\n'
        end
        set r (math $r + 1)
    end
    printf '$ '
end
```

The segment job.
It waits for `go`,
sleeps its delay,
writes its result atomically,
and signals fish with `SIGUSR1`.

```python
# prototype seg_job.py
#!/usr/bin/env python3
"""Prototype segment job: wait for go, sleep, write result, signal the shell."""
import os
import signal
import sys
import time

seg_dir = sys.argv[1]
seg_id = sys.argv[2]
delay = float(sys.argv[3])
parent_pid = int(sys.argv[4])
text = sys.argv[5]

while not os.path.exists(os.path.join(seg_dir, 'go')):
    time.sleep(0.01)
time.sleep(delay)
tmp = os.path.join(seg_dir, seg_id + '.tmp')
with open(tmp, 'w', encoding='utf-8') as handle:
    handle.write(text)
os.replace(tmp, os.path.join(seg_dir, seg_id))
os.kill(parent_pid, signal.SIGUSR1)
```

The harness created a fresh case directory with `cfg/fish/config.fish`,
`home/data`,
`results`,
and `jobs`,
copied the config,
and started one pane like this (`84` by `24` shown for the typing case):

```bash
# representative commands inside the container for one case
# case directory: /work/work/<run>/segments-typing
mkdir --parents /work/work/<run>/segments-typing/results
cp /work/keep/proto/config.fish /work/work/<run>/segments-typing/cfg/fish/config.fish
tmux -L fp1 new-session -d -s main -x 84 -y 24 -c /work/work/<run>/segments-typing \
  "exec env -i HOME=/work/work/<run>/segments-typing/home \
   TERM=screen-256color PATH=/usr/bin:/bin \
   XDG_CONFIG_HOME=/work/work/<run>/segments-typing/cfg \
   XDG_DATA_HOME=/work/work/<run>/segments-typing/home/data \
   PROTO=/work/work/<run>/segments-typing \
   SEG_ORDER='s1 s2 s3' LAYOUT=single RESERVED_ROWS=1 TRUNCATE=1 CLEANUP=1 \
   fish --interactive 2>/work/work/<run>/segments-typing/fish.err"
tmux -L fp1 send-keys -t main -l 'echo '
tmux -L fp1 capture-pane -p -t main
tmux -L fp1 kill-server
```

The harness set `cleanup_on` when a case enabled preexec cleanup,
created `alpha-1` through `alpha-8` for the completion case,
and seeded `$XDG_DATA_HOME/fish/fish_history` with `echo history-target-one`,
and `echo another-entry`,
for the history case.
Cases were run with the timings named in section `Case results`;
the pane width was `80` by `24` unless a case says otherwise.

The job-exit probe used a job that wrote its result and exited without a signal,
and a per-job `--on-job-exit` handler instead of the signal handler.
The variable probe set `seg_done` from a background fish function and watched `--on-variable seg_done`:

```fish
# probe job-exit config, segment start and handler
if not test -f $_seg_dir/started
    touch $_seg_dir/started
    for line in (cat $PROTO/jobs)
        set -l fields (string split --max 2 '|' -- $line)
        if test (count $fields) -eq 3
            python3 /work/keep/proto/seg_job_nosignal.py $_seg_dir $fields[1] $fields[2] $fields[3] &
            set -l job_pid $last_pid
            function _repaint_on_exit_$job_pid --on-job-exit $job_pid
                commandline --function repaint
            end
        end
    end
end

# probe variable config, handler and background fish setter
function _on_var --on-variable seg_done
    echo "handler-fired seg_done=$seg_done" >> $PROTO/var.log
    commandline --function repaint
end

function _setter
    set -g seg_done 1
    echo "child-set seg_done=$seg_done" >> $PROTO/var.log
end

if not test -f $PROTO/started
    touch $PROTO/started
    _setter &
end
```

The typed-ahead case added its own config,
a timed result job,
and two positive-control configs.
The harness created `cfg/fish/config.fish`,
`home/data`,
`results`,
`timed`,
and `jobs` with `p1|0.6|PROMPT-JOB`,
wrote `cleanup_on` when cleanup was on,
set `MODE` to `signal` or `exit`,
set `MOMENT` to `during`,
`return`,
or `between`,
and touched `typed-go` and `results/go` before the paste.
The paste was one literal `tmux send-keys -l` write,
with each of its lines ended by a carriage return:

```text
# typed-ahead paste, lines ended by tmux send-keys carriage returns
sleep 1.2; touch $PROTO/line1-done; sleep 0.05
ran one; touch $PROTO/line2-done; sleep 0.05
ran two
ran three
```

The positive-control configs:

```fish
# control_plain_config.fish
set -g fish_greeting ''
function fish_prompt
    printf 'P> '
end
function ran
    echo "RAN:$argv"
    echo "$argv" >> $PROTO/ran.log
end
```

```fish
# control_repaint_config.fish
set -g fish_greeting ''
function fish_prompt
    printf 'P> '
end
function ran
    echo "RAN:$argv"
    echo "$argv" >> $PROTO/ran.log
end
function on_enter
    commandline -f repaint
    commandline -f execute
end
bind enter on_enter
```

The positive control paste inside the container:

```bash
# positive control: one literal send-keys write of four lines
tmux -L pc new-session -d -s main -x 80 -y 24 -c "$CASE" \
  "exec env -i HOME=$CASE/home TERM=screen-256color PATH=/usr/bin:/bin \
   XDG_CONFIG_HOME=$CASE/cfg XDG_DATA_HOME=$CASE/home/data PROTO=$CASE fish --interactive"
tmux -L pc send-keys -t main -l 'sleep 1'$'\r''ran one'$'\r''ran two'$'\r''ran three'$'\r'
```

The timed result job used by the typed-ahead case:

```python
# timed_segment.py
#!/usr/bin/env python3
"""Timed segment result for the typed-ahead case: write a result, signal or exit."""
import os
import signal
import sys
import time

proto_dir = sys.argv[1]
seg_id = sys.argv[2]
mode = sys.argv[3]
parent_pid = int(sys.argv[4])
trigger_kind = sys.argv[5]
trigger_arg = sys.argv[6]
text = sys.argv[7]

while not os.path.exists(os.path.join(proto_dir, 'typed-go')):
    time.sleep(0.005)
if trigger_kind == 'delay':
    time.sleep(float(trigger_arg))
elif trigger_kind == 'file':
    target = os.path.join(proto_dir, trigger_arg)
    while not os.path.exists(target):
        time.sleep(0.002)
    time.sleep(0.002)
timed_dir = os.path.join(proto_dir, 'timed')
os.makedirs(timed_dir, exist_ok=True)
tmp = os.path.join(timed_dir, seg_id + '.tmp')
with open(tmp, 'w', encoding='utf-8') as handle:
    handle.write(text)
os.replace(tmp, os.path.join(timed_dir, seg_id))
with open(os.path.join(proto_dir, 'timed.log'), 'a', encoding='utf-8') as handle:
    handle.write(f'{time.time():.3f} {seg_id} written\n')
if mode == 'signal':
    os.kill(parent_pid, signal.SIGUSR1)
```

The typed-ahead config:

```fish
# config_typed_ahead.fish
# Prototype config for the typed-ahead case, based on the recorded fish prototype.
set -g fish_greeting ''
set -g fish_autosuggestion_enabled 0
set -g _root_pid $fish_pid
set -g _gen 1
set -g _seg_dir $PROTO/results
set -g _timed_dir $PROTO/timed
mkdir --parents $_seg_dir $_timed_dir

function _log --argument-names text
    printf '%s %s\n' (date +%s.%3N) $text >> $PROTO/prompt.log
end

function ran
    echo "RAN:$argv"
    echo "$argv" >> $PROTO/ran.log
end

function _log_preexec --on-event fish_preexec
    _log "fish_preexec event: $argv"
end

function _log_postexec --on-event fish_postexec
    _log "fish_postexec event: $argv"
end

function _seg_repaint --on-signal SIGUSR1
    _log 'SIGUSR1 handler: commandline --function repaint'
    commandline --function repaint
end

function _seg_cleanup --on-event fish_preexec
    if test -f $PROTO/cleanup_on
        _log "preexec cleanup: killing job pids $_job_pids generation $_gen"
        for p in $_job_pids
            kill $p 2>/dev/null
        end
        set -e _job_pids
        set -g _gen (math $_gen + 1)
        set -g _seg_dir $PROTO/results-$_gen
        mkdir --parents $_seg_dir
    end
end

function _seg_start_jobs
    if test "$_gen" = 1
        if test -f $PROTO/jobs
            if not test -f $_seg_dir/started
                touch $_seg_dir/started
                set -g _job_pids
                for line in (cat $PROTO/jobs)
                    set -l fields (string split --max 2 '|' -- $line)
                    if test (count $fields) -eq 3
                        python3 /work/keep/proto/seg_job.py $_seg_dir $fields[1] $fields[2] $_root_pid $fields[3] &
                        set -a _job_pids $last_pid
                    end
                end
                _log "started jobs for generation $_gen: pids $_job_pids"
            end
        end
    end
end

function fish_prompt --argument-names final_rendering
    _seg_start_jobs
    set -l parts
    for id in (string split ' ' -- $TIMED_ORDER)
        set -l path $_timed_dir/$id
        if test -f $path
            set -a parts (cat $path)
        end
    end
    for id in (string split ' ' -- $SEG_ORDER)
        set -l path $_seg_dir/$id
        if test -f $path
            set -a parts (cat $path)
        end
    end
    set -l joined (string join ' | ' -- $parts)
    if test -z "$joined"
        printf '\n'
    else
        printf '%s\n' $joined
    end
    _log "fish_prompt gen $_gen joined $joined"
    printf '$ '
end

set -l _trigger_kind file
set -l _trigger_arg ''
set -l _timed_text ''
if test "$MOMENT" = during
    set _trigger_kind delay
    set _trigger_arg 0.35
    set _timed_text 'DURING-COMMAND'
else if test "$MOMENT" = return
    set _trigger_arg 'line1-done'
    set _timed_text 'AT-PROMPT-RETURN'
else if test "$MOMENT" = between
    set _trigger_arg 'line2-done'
    set _timed_text 'BETWEEN-LINES'
end

if test "$MODE" = exit
    python3 /work/keep/proto/timed_segment.py $PROTO $MOMENT exit 0 $_trigger_kind $_trigger_arg $_timed_text &
    set -g _timed_pid $last_pid
    function _repaint_on_exit --on-job-exit $_timed_pid
        _log "job-exit handler $MOMENT: commandline --function repaint"
        commandline --function repaint
    end
else
    python3 /work/keep/proto/timed_segment.py $PROTO $MOMENT signal $_root_pid $_trigger_kind $_trigger_arg $_timed_text &
    set -g _timed_pid $last_pid
end
```

## What fish itself offers

- `fish_prompt` is a shell function fish executes whenever it draws a prompt.
  Fish reexecutes it on a new prompt and on a repaint.
  In the typing case the prompt log recorded `fish_prompt` at `-0.151` s for the first prompt,
  then at `+0.616` s,
  `+1.165` s,
  and `+1.666` s,
  each of those after a `SIGUSR1` handler entry and after the matching result file appeared.
- `commandline --function repaint` queues fish's own repaint input function,
  which according to `bind(1)` "reexecutes the prompt functions and redraws the prompt".
  A background process can ask for it through a signal handler:
  `function _seg_repaint --on-signal SIGUSR1; commandline --function repaint; end`,
  and a job sends `kill -USR1 $fish_pid`.
  This worked while fish waited at the prompt and while the user typed.
- Fish's `--on-job-exit <pid>` handler also worked for external segment jobs that write and exit,
  with no signal at all.
  In the job-exit probe the screen showed `CLOCK 12:00` after the first job exited,
  then `CLOCK 12:00 | GIT main` after the second,
  then `CLOCK 12:00 | GIT main | USER me` after the third,
  while typed text went from `echo hel` to `echo hello` to `echo hello!`:

  ```text
  # screen capture: job-exit probe, 80x24
  after s1:
  CLOCK 12:00
  $
  after s2:
  CLOCK 12:00 | GIT main
  $ echo hel
  after s3:
  CLOCK 12:00 | GIT main | USER me
  $ echo hello
  after a later key:
  CLOCK 12:00 | GIT main | USER me
  $ echo hello!
  ```

- Fish's `--on-variable` handler fires for a variable changed inside fish.
  The variable probe's `var.log` held `handler-fired seg_done=1` before `child-set seg_done=1`,
  and the parent shell printed `seg_done=1`:

  ```text
  # screen capture: variable probe, 80x24
  parent shell after typing echo seg_done=$seg_done:
  seg_done=1
  ```

  A background fish function could set the global variable and trigger the handler,
  but an external segment program cannot set a fish variable,
  so a prompt whose segment jobs are external child processes cannot use a variable event as its arrival channel.
- Fish itself repaints and reexecutes `fish_prompt` on its own UI events,
  without a signal.
  Ctrl+L calls fish's `clear-screen` binding,
  and the clear-screen case's prompt log recorded `fish_prompt` at `+0.710` s with no handler entry.
  Resizing the tmux window reexecuted `fish_prompt` with `width 30` at `+0.910` s,
  with no handler entry.
  Starting a new prompt also reexecutes `fish_prompt`.
- Fish clips any prompt line wider than the terminal from the left,
  adding a leading `…`,
  as its documentation for #904 says ("Prompts will now be truncated").
  This happened without breaking the prompt row or the typed line.
- Fish reaps background child jobs itself and raises `--on-job-exit` for them.
  In the typing case the children of the fish process were the jobs for `s1`,
  `s2`,
  and `s3`,
  all in state `S (sleeping)` at the initial prompt;
  after the first segment the children held only the jobs for `s2` and `s3`,
  and after the third segment the children list was empty;
  no zombie child appeared.
  In an early probe not in the recorded captures,
  a `fish_prompt` that read a result file stayed unchanged after a job wrote the file and exited,
  until a handler called repaint;
  fish did not reprint the prompt for the job exit alone.

## Case results

### Segments finishing at different times while typing

Done:
`80` by `24` pane,
single layout with one reserved segment row,
segment `s1` at `0.6` s (`CLOCK 12:00`),
`s2` at `1.1` s (`GIT main`),
`s3` at `1.6` s (`USER me`).
Typed `echo ` at `+0.10` s,
`hel` at `+0.35` s,
`lo` at `+0.72` s,
` world` at `+1.50` s,
and `!` at `+1.85` s.
Each segment painted when its own result file appeared.

```text
# screen capture: segments-typing, 80x24
after s1, t+0.70 [at +0.70 s, cursor row 2 col 11]:
 1|CLOCK 12:00
 2|$ echo hel
after s2, t+1.20 [at +1.20 s, cursor row 2 col 13]:
 1|CLOCK 12:00 | GIT main
 2|$ echo hello
after s3, t+1.69 [at +1.69 s, cursor row 2 col 19]:
 1|CLOCK 12:00 | GIT main | USER me
 2|$ echo hello world
after a later key [at +2.00 s, cursor row 2 col 20]:
 1|CLOCK 12:00 | GIT main | USER me
 2|$ echo hello world!
```

Outcome:
right.
Each segment appeared on its own arrival,
the typed line and cursor stayed on the prompt row,
and typing continued afterward.
No mending was needed.
The prompt log had handler entries at `+0.607` s,
`+1.119` s,
and `+1.646` s,
and `fish_prompt` entries after them at `+0.616` s,
`+1.165` s,
and `+1.666` s.

### A segment finishing after Enter and at the next prompt

Done:
`80` by `24` pane,
single layout with one reserved row.
`s1` finished at `0.5` s with `OLD-SEGMENT`;
`s2` finished at `1.6` s with `LATE-OLD`.
Typed `echo done`,
pressed Enter at about `+0.62` s,
waited for the new prompt,
then typed `x`.
Then pressed Ctrl+C (`clear-commandline`),
typed `true`,
and pressed Enter for the next prompt.

```text
# screen capture: segment-after-enter, 80x24
after s1, t+0.59 [at +0.59 s, cursor row 2 col 3]:
 1|OLD-SEGMENT
 2|$
after Enter, new prompt, t+0.85 [at +0.85 s, cursor row 5 col 3]:
 1|OLD-SEGMENT
 2|$ echo done
 3|done
 4|OLD-SEGMENT
 5|$
late old segment, t+1.68 [at +1.68 s, cursor row 5 col 4]:
 1|OLD-SEGMENT
 2|$ echo done
 3|done
 4|OLD-SEGMENT | LATE-OLD
 5|$ x
next prompt after recovery [at +2.05 s, cursor row 7 col 3]:
 1|OLD-SEGMENT
 2|$ echo done
 3|done
 4|OLD-SEGMENT | LATE-OLD
 5|$ true
 6|OLD-SEGMENT | LATE-OLD
 7|$
```

At the new prompt,
the children of fish still held `pid 89 state S (sleeping) python3 .../seg_job.py ... s2 1.6 72 LATE-OLD`.
The prompt log had `fish_prompt` entries at `+0.655` s for the new prompt,
`+1.622` s after the late `SIGUSR1` handler,
and `+1.828` s for the next prompt.

Outcome:
wrong and staying without preexec cleanup.
The old prompt's job kept running as a fish child after Enter,
and its late signal repainted the current prompt,
adding `LATE-OLD` on the row over the prompt.
The typed `x` was not overwritten,
unlike the bash prototype's cursor-anchored writer,
but fish runs `fish_prompt` at every new prompt,
so the shared result files made `OLD-SEGMENT | LATE-OLD` appear again on the next prompt as well.
The section `Preexec cleanup kills the prompt's jobs` records the variant that prevents this.

### A segment finishing while a command prints output

Done:
`80` by `24` pane,
single layout with one reserved row.
`s1` at `0.5` s was `BEFORE`;
`s2` at `1.0` s was `DURING-OUTPUT`.
Typed `for i in 1 2 3 4 5 6; echo out-$i; sleep 0.2; end`,
then pressed Enter at about `+0.66` s.

```text
# screen capture: segment-during-command-output, 80x24
after s1 [at +0.59 s, cursor row 2 col 3]:
 1|BEFORE
 2|$
s2 while command prints, t+1.10 [at +1.10 s, cursor row 6 col 1]:
 1|BEFORE
 2|$ for i in 1 2 3 4 5 6; echo out-$i; sleep 0.2; end
 3|out-1
 4|out-2
 5|out-3
while command still prints, t+1.35 [at +1.35 s, cursor row 7 col 1]:
 1|BEFORE
 2|$ for i in 1 2 3 4 5 6; echo out-$i; sleep 0.2; end
 3|out-1
 4|out-2
 5|out-3
 6|out-4
after command returned to prompt, t+2.11 [at +2.11 s, cursor row 10 col 3]:
 1|BEFORE
 2|$ for i in 1 2 3 4 5 6; echo out-$i; sleep 0.2; end
 3|out-1
 4|out-2
 5|out-3
 6|out-4
 7|out-5
 8|out-6
 9|BEFORE | DURING-OUTPUT
10|$
next prompt after recovery [at +2.50 s, cursor row 12 col 3]:
 1|BEFORE
 2|$ for i in 1 2 3 4 5 6; echo out-$i; sleep 0.2; end
 3|out-1
 4|out-2
 5|out-3
 6|out-4
 7|out-5
 8|out-6
 9|BEFORE | DURING-OUTPUT
10|$ true
11|BEFORE | DURING-OUTPUT
12|$
```

The prompt log recorded the `SIGUSR1` handler at `+1.068` s while the command was printing,
then `fish_prompt` entries only at `+1.912` and `+1.919` s,
after the command returned,
and another at `+2.306` s for the next prompt.

Outcome:
the command's output was right;
the new prompt was wrong and stayed wrong if the old prompt's results were not cleared.
Fish deferred the handler's repaint until its reader resumed,
so no output row was overwritten and `out-2` was kept;
the bash prototype's writer replaced `out-2` with its first line.
The new prompt then showed `BEFORE | DURING-OUTPUT`,
which mixes the finished command's prompt with the previous prompt's segment,
because both read one shared results directory.
No screen corruption appeared,
and the next prompt repeated the old segment line.

### Clear screen (Ctrl+L)

Done:
`80` by `24` pane,
single layout with one reserved row.
`s1` at `0.5` s was `LEFT`;
`s2` at `1.2` s was `RIGHT`.
Pressed Ctrl+L at `+0.70` s.

```text
# screen capture: clear-screen, 80x24
after s1, t+0.59 [at +0.59 s, cursor row 2 col 3]:
 1|LEFT
 2|$
after Ctrl+L, t+0.82 [at +0.82 s, cursor row 2 col 3]:
 1|LEFT
 2|$
after s2 arrived, t+1.29 [at +1.29 s, cursor row 2 col 3]:
 1|LEFT | RIGHT
 2|$
next prompt after recovery [at +1.80 s, cursor row 4 col 3]:
 1|LEFT | RIGHT
 2|$ true
 4|$
```

The prompt log recorded `fish_prompt` at `+0.710` s when Ctrl+L was pressed,
with no signal handler entry.

Outcome:
right.
Fish cleared the screen and redrew the whole current prompt,
including `LEFT` on the row over the prompt,
without waiting for another segment result.
The bash prototype lost its first line at Ctrl+L until the next segment arrived or the next prompt;
fish did not.

### Completion listing (Tab)

Done:
`80` by `24` pane,
single layout with one reserved row,
working directory holding `alpha-1` through `alpha-8`.
`s1` at `0.4` s was `LEFT`;
`s2` at `1.4` s was `RIGHT`.
Typed `ls alpha-` at `+0.70` s and pressed Tab at `+0.80` s.

```text
# screen capture: completion-listing, 80x24
after s1 [at +0.50 s, cursor row 2 col 3]:
 1|LEFT
 2|$
after Tab, t+1.07 [at +1.07 s, cursor row 2 col 12]:
 1|LEFT
 2|$ ls alpha-
 3|alpha-1  alpha-3  alpha-5  alpha-7
 4|alpha-2  alpha-4  alpha-6  alpha-8
after s2 while listing shown, t+1.50 [at +1.50 s, cursor row 2 col 12]:
 1|LEFT | RIGHT
 2|$ ls alpha-
 3|alpha-1  alpha-3  alpha-5  alpha-7
 4|alpha-2  alpha-4  alpha-6  alpha-8
next prompt after recovery [at +2.10 s, cursor row 4 col 3]:
 1|LEFT | RIGHT
 2|$ true
 4|$
```

Outcome:
right.
The repaint updated the row over the prompt from `LEFT` to `LEFT | RIGHT`
and left the typed line,
the cursor at row 2 column 12,
and the completion pager rows intact.
The next prompt after Escape and Ctrl+C recovered to a clean prompt.
The bash prototype's completion listing redefined the prompt prefix and detached the first line;
fish's 4.9 repaint kept the pager and other transient UI state,
as the release note for #12683 says.

### History search (Ctrl+R)

Done:
`80` by `24` pane,
single layout with one reserved row,
seeded history entries `echo history-target-one` and `echo another-entry`.
`s1` at `0.4` s was `LEFT`;
`s2` at `1.4` s was `RIGHT`.
Pressed Ctrl+R at `+0.60` s and typed `target` at `+0.65` s.
Pressed Enter at `+1.60` s to close the search pager,
then Enter again at `+1.80` s to run the found command.

```text
# screen capture: history-search, 80x24
after s1 [at +0.50 s, cursor row 2 col 3]:
 1|LEFT
 2|$
during history search, t+0.78 [at +0.78 s, cursor row 3 col 15]:
 1|LEFT
 2|$ echo history-target-one
 3|search: target
 4|► echo history-target-one
after s2 during history search, t+1.50 [at +1.50 s, cursor row 3 col 15]:
 1|LEFT | RIGHT
 2|$ echo history-target-one
 3|search: target
 4|► echo history-target-one
after first Enter on search, t+1.72 [at +1.72 s, cursor row 2 col 26]:
 1|LEFT | RIGHT
 2|$ echo history-target-one
after second Enter, t+2.05 [at +2.05 s, cursor row 5 col 3]:
 1|LEFT | RIGHT
 2|$ echo history-target-one
 3|history-target-one
 5|$
next prompt after recovery [at +2.50 s, cursor row 7 col 3]:
 1|LEFT | RIGHT
 2|$ echo history-target-one
 3|history-target-one
 5|$ true
 7|$
```

Outcome:
right.
Fish's history search pager kept its `search: target` row and its selected entry row across the repaint,
and the row over the prompt gained `RIGHT`.
Unlike the bash prototype's one Enter,
fish's history pager used the first Enter to accept the entry into the commandline
and the second Enter to execute it.
The next prompt was clean after preexec cleanup.

### A typed line long enough to wrap

Done:
`80` by `24` pane,
single layout with one reserved row.
`s1` at `0.4` s was `LEFT`;
`s2` at `1.5` s was `LATE-SEGMENT`.
Typed `echo ` plus `90` `x` characters at `+0.50` s,
so the cursor moved to the continuation row.
Pressed Ctrl+C at `+1.70` s to clear the line.

```text
# screen capture: long-typed-line-wrap, 80x24
after s1 [at +0.50 s, cursor row 2 col 3]:
 1|LEFT
 2|$
after typing a wrapped line, t+0.65 [at +0.65 s, cursor row 3 col 18]:
 1|LEFT
 2|$ echo xxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxx
 3|xxxxxxxxxxxxxxxxx
after s2 with cursor on wrapped row, t+1.59 [at +1.59 s, cursor row 3 col 18]:
 1|LEFT | LATE-SEGMENT
 2|$ echo xxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxx
 3|xxxxxxxxxxxxxxxxx
after Ctrl+C clears line, t+1.82 [at +1.82 s, cursor row 2 col 3]:
 1|LEFT | LATE-SEGMENT
 2|$
next prompt after recovery [at +2.20 s, cursor row 4 col 3]:
 1|LEFT | LATE-SEGMENT
 2|$ true
 4|$
```

Outcome:
right.
The repaint updated the row over the prompt while the cursor stayed at row 3 column 18 on the wrapped continuation row,
and both wrapped rows of the typed text were kept.
Ctrl+C cleared the commandline to the prompt row.
The bash prototype's writer saved the cursor on the continuation row and painted over the start of the typed line;
fish redrew from its own line buffer,
so it did not lose text.

### A command of several lines

Done:
`80` by `24` pane,
single layout with one reserved row.
`s1` at `0.4` s was `LEFT`;
`s2` at `1.2` s was `LATE-SEGMENT`.
Typed `echo "one`,
pressed Alt+Enter to insert a newline in fish's editor,
then after `s2` typed `two"` and pressed Enter.
The blank continuation row is row 3 at the captures before `two"` was typed,
as the cursor positions show.

```text
# screen capture: multiline-command, 80x24
after s1 [at +0.50 s, cursor row 2 col 3]:
 1|LEFT
 2|$
at continuation line, t+0.75 [at +0.75 s, cursor row 3 col 3]:
 1|LEFT
 2|$ echo "one
after s2 during continuation, t+1.30 [at +1.30 s, cursor row 3 col 3]:
 1|LEFT | LATE-SEGMENT
 2|$ echo "one
after the multiline command and new prompt, t+1.67 [at +1.67 s, cursor row 7 col 3]:
 1|LEFT | LATE-SEGMENT
 2|$ echo "one
 3|  two"
 4|one
 5|two
 7|$
next prompt after recovery [at +2.05 s, cursor row 9 col 3]:
 1|LEFT | LATE-SEGMENT
 2|$ echo "one
 3|  two"
 4|one
 5|two
 7|$ true
 9|$
```

Outcome:
right.
The repaint updated the row over the prompt while the multiline commandline stayed on rows 2 and 3,
and the continuation line kept its cursor at row 3 column 3.
After typing `two"` and pressing Enter,
the shell ran the command and printed `one` and `two`.
The bash prototype's PS2 continuation replaced the displayed command text with the segment line;
fish did not.
Fish's Alt+Enter inserted the newline and displayed the continuation with two leading spaces.

### Change of window size

Done:
`80` by `24` pane,
single layout with one reserved row and no truncation in the prompt function.
`s1` at `0.5` s was `ALPHA-123456789`;
`s2` at `1.3` s was `BETA-123456789`.
Typed `typed` at `+0.65` s,
resized the tmux window to `30` by `24` at `+0.90` s,
then typed `!` at `+1.55` s.

```text
# screen capture: window-resize, 80x24 then 30x24
after s1 at 80 columns, t+0.59 [at +0.59 s, cursor row 2 col 3]:
 1|ALPHA-123456789
 2|$
after resize to 30 columns, before s2, t+1.01 [at +1.01 s, cursor row 2 col 8]:
 1|ALPHA-123456789
 2|$ typed
after s2 at 30 columns, t+1.43 [at +1.43 s, cursor row 2 col 8]:
 1|…HA-123456789 | BETA-123456789
 2|$ typed
after a key, t+1.65 [at +1.65 s, cursor row 2 col 9]:
 1|…HA-123456789 | BETA-123456789
 2|$ typed!
next prompt after recovery [at +2.10 s, cursor row 4 col 3]:
 1|…HA-123456789 | BETA-123456789
 2|$ true
 4|$
```

The prompt log recorded `fish_prompt` with `width 30` at `+0.910` s,
and again with `width 30` at `+1.317` s after the `SIGUSR1` handler at `+1.310` s.

Outcome:
right for the prompt row and typed line;
the clipped segment text was wrong and stayed clipped.
At `30` columns fish shortened the joined prompt line to exactly `30` columns
by dropping its leading characters and prefixing `…`,
giving `…HA-123456789 | BETA-123456789` on the row over the prompt,
while `$ typed` and the later `!` stayed intact on row 2.
The bash prototype's writer wrote the raw line at the old saved cursor and wrapped `89` into the prompt row,
erasing `$ typed`;
fish kept the prompt row and cursor correct.
The leading segment text was lost from the display,
not shown on another row.

### Prompt at the bottom row

Done:
`80` by `8` pane,
single layout with one reserved row and no truncation in the prompt function.
First ran `seq 1 20` so the prompt sat on the bottom row.
Then `s1` at `0.8` s was `SHORT`,
`s2` at `1.5` s was `WIDE-` plus `90` `x` characters,
and `s3` at `2.2` s was `HUGE-` plus `200` `y` characters.
Then typed `ok`,
pressed Ctrl+C,
and ran `true` with preexec cleanup enabled just before that Enter.

```text
# screen capture: prompt-at-bottom-row, 80x8
after seq, prompt at bottom [at +0.35 s, cursor row 8 col 3]:
 1|15
 2|16
 3|17
 4|18
 5|19
 6|20
 8|$
after short s1, t+0.89 [at +0.89 s, cursor row 8 col 3]:
 1|15
 2|16
 3|17
 4|18
 5|19
 6|20
 7|SHORT
 8|$
after wide s2, t+1.60 [at +1.60 s, cursor row 8 col 3]:
 1|15
 2|16
 3|17
 4|18
 5|19
 6|20
 7|…xxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxx
 8|$
after huge s3, t+2.30 [at +2.30 s, cursor row 8 col 3]:
 1|15
 2|16
 3|17
 4|18
 5|19
 6|20
 7|…yyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyy
 8|$
after a key ok, t+2.55 [at +2.55 s, cursor row 8 col 5]:
 1|15
 2|16
 3|17
 4|18
 5|19
 6|20
 7|…yyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyy
 8|$ ok
next prompt after recovery [at +3.00 s, cursor row 8 col 3]:
 1|17
 2|18
 3|19
 4|20
 5|…yyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyy
 6|$ true
 8|$
```

Outcome:
right for the prompt row,
typing,
and existing output;
the segment row was wrong and stayed clipped with a leading `…`,
so only the tail of the widest segment was visible.
No scroll or overwrite happened when the wide or huge segment arrived:
row 8 kept `$` and the cursor at row 8 column 3,
and later typing `ok` landed after `$` on row 8.
The bash prototype's oversized first-line write wrapped into the bottom prompt row,
erased `$`,
and scrolled the screen when the huge segment arrived.
Fish's own prompt truncation kept the prompt row intact,
at the cost of losing the leading text of the wide segment.

### First line wider than the window, whole-segment wrap with two reserved rows

Done:
`60` by `12` pane,
wrap layout with two reserved rows over the prompt row,
and segment texts:
`USER masked-***` at `0.4` s (`15` characters),
`GIT branch main` at `0.8` s (`15` characters),
and `CLOCK 2026-12-20 12:34:56` at `1.4` s (`25` characters).
Their joined width with separators is `61` characters,
over the `59`-column limit.
Typed `echo ` at `+0.60` s and `ok` at `+1.00` s,
then pressed Enter at `+1.55` s.

```text
# screen capture: wide-whole-wrap-two-reserved, 60x12
after s1, t+0.49 [at +0.49 s, cursor row 3 col 3]:
 1|USER masked-***
 3|$
after s2, t+0.90 [at +0.90 s, cursor row 3 col 8]:
 1|USER masked-*** | GIT branch main
 3|$ echo
after s3, t+1.50 [at +1.50 s, cursor row 3 col 10]:
 1|USER masked-*** | GIT branch main
 2|CLOCK 2026-12-20 12:34:56
 3|$ echo ok
after command and new prompt, t+1.95 [at +1.95 s, cursor row 7 col 3]:
 1|USER masked-*** | GIT branch main
 2|CLOCK 2026-12-20 12:34:56
 3|$ echo ok
 4|ok
 7|$
```

Outcome:
right.
The prototype kept each segment whole:
row 1 held `USER` and `GIT`,
and row 2 held the entire clock segment on its own line.
Prompt row 3 and the typed text `echo ok` stayed intact.
After Enter,
the new prompt reserved blank rows 5 and 6 and placed `$` at row 7,
so the display was clean.
This matched the bash prototype's two-reserved-row result.

### First line wider than the window, whole-segment wrap with one reserved row

Done:
`60` by `12` pane,
wrap layout with one reserved row,
and the same segment texts as the two-reserved-row case,
with delays `0.5` s,
`1.0` s,
and `2.5` s for `s1`,
`s2`,
and `s3`.
Typed `cmd` at `+1.30` s,
before the clock segment arrived,
then `!` at `+2.85` s.

```text
# screen capture: wide-whole-wrap-one-reserved, 60x12
after s1 [at +0.65 s, cursor row 2 col 3]:
 1|USER masked-***
 2|$
after s2 [at +1.15 s, cursor row 2 col 3]:
 1|USER masked-*** | GIT branch main
 2|$
after typing cmd before s3 [at +1.55 s, cursor row 2 col 6]:
 1|USER masked-*** | GIT branch main
 2|$ cmd
after s3 grows the prompt [at +2.75 s, cursor row 3 col 6]:
 1|USER masked-*** | GIT branch main
 2|CLOCK 2026-12-20 12:34:56
 3|$ cmd
after a later key [at +3.00 s, cursor row 3 col 7]:
 1|USER masked-*** | GIT branch main
 2|CLOCK 2026-12-20 12:34:56
 3|$ cmd!
next prompt after recovery [at +3.45 s, cursor row 5 col 3]:
 1|USER masked-*** | GIT branch main
 2|CLOCK 2026-12-20 12:34:56
 3|$ true
 5|$
```

Outcome:
right.
When `s3` made the prompt one row taller,
fish moved the prompt row and the already typed `cmd` from row 2 to row 3,
keeping the cursor at column 6 and the whole clock segment on row 2.
The bash prototype's one-reserved-row writer painted the second layout row over readline's prompt row,
erasing `$` and later giving `CLcmd`;
fish's own reader handled the height change.
After Enter,
the new prompt had a clean blank reserved row and `$` at row 5.

### A single segment wider than the window

Done:
`40` by `12` pane,
wrap layout with two reserved rows,
and one segment at `0.4` s:
`LONG-SEGMENT-` plus `45` `z` characters,
`58` characters total.
The first run let the layout truncate each piece to `width - 1` (`39` columns),
as the bash prototype's writer did.
The second run printed the segment untruncated and let fish clip it.

```text
# screen capture: single-segment-wider-than-window with layout truncation, 40x12
after the 58-character segment, t+0.50 [at +0.50 s, cursor row 3 col 3]:
 1|LONG-SEGMENT-zzzzzzzzzzzzzzzzzzzzzzzzzz
 3|$
next prompt after recovery [at +0.85 s, cursor row 6 col 3]:
 1|LONG-SEGMENT-zzzzzzzzzzzzzzzzzzzzzzzzzz
 3|$ true
 6|$
```

```text
# screen capture: single-segment-wider-no-truncation, 40x12
after the 58-character segment, t+0.50 [at +0.50 s, cursor row 3 col 3]:
 1|…zzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzz
 3|$
next prompt after recovery [at +0.85 s, cursor row 6 col 3]:
 1|…zzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzz
 3|$ true
 6|$
```

Outcome:
wrong on segment content and staying clipped until the next prompt,
where the prompt was clean again;
the prompt row and typing were right in both runs.
With layout truncation,
row 1 held `39` characters (`LONG-SEGMENT-` plus `26` `z` characters),
so the layout lost the last `19` characters.
Without truncation,
fish clipped the `58`-character prompt line to the `40`-column screen,
prefixing `…` and keeping the last `39` `z` characters,
so it lost the whole `LONG-SEGMENT-` prefix and six `z` characters.
A whole-segment layout cannot fit one segment wider than a row;
fish's own clipping keeps the prompt row intact but cannot show the hidden leading text.
The next prompt in both runs had two reserved blank rows and `$` at row 6.

### Preexec cleanup kills the prompt's jobs

Done:
`80` by `24` pane,
single layout with one reserved row,
`cleanup_on` present from the start.
`s1` at `0.3` s was `SEG`;
`s2` at `1.2` s was `LATE`.
Pressed Enter on `true` at `+0.45` s via Ctrl+C and Enter.

```text
# screen capture: cleanup-between-prompts, 80x24
after s1, t+0.40 [at +0.40 s, cursor row 2 col 3]:
 1|SEG
 2|$
new prompt at t+0.60 [at +0.60 s, cursor row 4 col 3]:
 1|SEG
 2|$ true
 4|$
new prompt after old s2 time, t+1.50 [at +1.50 s, cursor row 4 col 3]:
 1|SEG
 2|$ true
 4|$
```

The children of fish were one `seg_job.py` process in state `S (sleeping)` at `+0.40` s,
then zero at both `+0.60` and `+1.50` s.
The prompt log recorded `preexec cleanup: killing job pids 907 908 generation 1` at `+0.466` s,
and `fish_prompt` for generation 2 with a fresh empty result directory at `+0.476` s.

Outcome:
right.
Killing the prompt's jobs in `fish_preexec` and moving the prompt function to a fresh result directory
ended the `s2` job with the prompt,
so `LATE` never arrived and the new prompt had a clean blank reserved row and `$` at row 4.
The old prompt's `SEG` line stayed in scrollback as command output does.
This shows "nothing stays running between prompts" can be met with fish's `fish_preexec` event,
combined with a fresh result directory per prompt;
fish does not do it by itself.

### Lines typed ahead with repaint at three moments

Done:
`80` by `24` pane,
a dedicated typed-ahead config,
and one literal `tmux send-keys -l` write carrying the lines:
`sleep 1.2; touch $PROTO/line1-done; sleep 0.05`,
`ran one; touch $PROTO/line2-done; sleep 0.05`,
`ran two`,
and `ran three`,
each ended by Enter.
The function `ran` printed `RAN:<word>` and appended `<word>` to `ran.log`,
so `ran.log` holding `one`,
`two`,
and `three` proved each `ran` line ran as its own command.
Each timing block also holds the earlier command's own `fish_preexec` and `fish_postexec` entries.
The prompt job `p1` wrote `PROMPT-JOB` at `0.6` s after the go marker when cleanup was off,
and `fish_preexec` cleanup killed it when `cleanup_on` existed.
A timed external segment result was written at one of three moments:
`during` at `0.35` s after `typed-go`,
`return` when the `line1-done` marker appeared,
and `between` when the `line2-done` marker appeared.
`MODE` selected a `SIGUSR1` signal to the shell or a job exit handled by `--on-job-exit`.
Each combination of the moments,
the handlers,
and cleanup present or absent ran in its own fresh case directory.
The positive control ran first in the same tmux harness.
Each screen block quotes the non-blank rows of `tmux capture-pane -p`,
with the `ran.log` line from the same run.
Each timing block quotes selected lines of `prompt.log` and `timed.log` relative to `typed-go`.

#### Positive control: a repaint in the Enter binding before execute

Done:
the same `80` by `24` tmux harness,
a fish config with no prototype handler,
and the literal paste `sleep 1` then `ran one`,
`ran two`,
and `ran three`,
each ended by Enter.
The plain config left fish's default Enter binding;
the repaint config bound Enter to `commandline -f repaint; commandline -f execute`,
as the troubleshooting record describes.

```text
# screen capture: positive control, plain Enter, 80x24
P> sleep 1
P> ran one
RAN:one
P> ran two
RAN:two
P> ran three
RAN:three
P>
ran.log:
one
two
three
```

```text
# screen capture: positive control, Enter binding repaint before execute, 80x24
P> sleep 1
P> ran oneran tworan three
RAN:oneran tworan three
P>
P>
P>
ran.log:
oneran tworan three
```

Outcome:
the positive control reproduced the recorded fault on fish 4.9.3.
The plain Enter binding gave `ran.log` lines `one`,
`two`,
and `three`;
the Enter binding that repainted before `execute` merged them into `oneran tworan three`,
which the screen printed as `RAN:oneran tworan three`.
The harness therefore sees the recorded merge when it happens.

#### Signal handler, during the earlier command's run, without cleanup

Done:
`MODE=signal`,
`MOMENT=during`,
cleanup off.
The timed result was written at `0.35` s after `typed-go`,
during the `sleep 1.2` part of the earlier command.
The job sent `SIGUSR1` to fish.
`cleanup_on` was absent,
so the prompt job `p1` wrote `PROMPT-JOB`.

```text
# screen capture: signal-during-nocleanup, 80x24
[ran.log: ['one', 'two', 'three']]
 2|$ sleep 1.2; touch $PROTO/line1-done; sleep 0.05
 3|DURING-COMMAND | PROMPT-JOB
 4|$ ran one; touch $PROTO/line2-done; sleep 0.05
 5|RAN:one
 6|DURING-COMMAND | PROMPT-JOB
 7|$ ran two
 8|RAN:two
 9|DURING-COMMAND | PROMPT-JOB
10|$ ran three
11|RAN:three
12|DURING-COMMAND | PROMPT-JOB
13|$
```

```text
# timing capture: signal-during-nocleanup
+0.351 during written
+0.006 fish_preexec event: sleep 1.2; touch $PROTO/line1-done; sleep 0.05
+1.212 SIGUSR1 handler: commandline --function repaint
+1.271 fish_postexec event: sleep 1.2; touch $PROTO/line1-done; sleep 0.05
+1.278 fish_prompt gen 1 joined DURING-COMMAND | PROMPT-JOB
+1.289 fish_preexec event: ran one; touch $PROTO/line2-done; sleep 0.05
+1.348 fish_postexec event: ran one; touch $PROTO/line2-done; sleep 0.05
+1.354 fish_prompt gen 1 joined DURING-COMMAND | PROMPT-JOB
+1.358 fish_preexec event: ran two
+1.377 fish_prompt gen 1 joined DURING-COMMAND | PROMPT-JOB
```

Outcome:
right.
Every typed-ahead line ran as its own command;
the captured `ran.log` line held `one`,
`two`,
and `three`,
and the screen held separate `RAN:one`,
`RAN:two`,
and `RAN:three` output.
`PROMPT-JOB` joined the timed result in the prompt lines,
and no cleanup ran.

#### Signal handler, during the earlier command's run, with cleanup

Done:
`MODE=signal`,
`MOMENT=during`,
cleanup on.
The timed result was written at `0.35` s after `typed-go`,
during the `sleep 1.2` part of the earlier command.
The job sent `SIGUSR1` to fish.
`cleanup_on` existed,
so `fish_preexec` killed the prompt job `p1` and rotated the result directory.

```text
# screen capture: signal-during-cleanup, 80x24
[ran.log: ['one', 'two', 'three']]
 2|$ sleep 1.2; touch $PROTO/line1-done; sleep 0.05
 3|DURING-COMMAND
 4|$ ran one; touch $PROTO/line2-done; sleep 0.05
 5|RAN:one
 6|DURING-COMMAND
 7|$ ran two
 8|RAN:two
 9|DURING-COMMAND
10|$ ran three
11|RAN:three
12|DURING-COMMAND
13|$
```

```text
# timing capture: signal-during-cleanup
+0.353 during written
+0.007 fish_preexec event: sleep 1.2; touch $PROTO/line1-done; sleep 0.05
+0.010 preexec cleanup: killing job pids 179 generation 1
+1.226 SIGUSR1 handler: commandline --function repaint
+1.286 fish_postexec event: sleep 1.2; touch $PROTO/line1-done; sleep 0.05
+1.292 fish_prompt gen 2 joined DURING-COMMAND
+1.302 fish_preexec event: ran one; touch $PROTO/line2-done; sleep 0.05
+1.366 fish_postexec event: ran one; touch $PROTO/line2-done; sleep 0.05
+1.371 fish_prompt gen 3 joined DURING-COMMAND
+1.374 fish_preexec event: ran two
+1.401 fish_prompt gen 5 joined DURING-COMMAND
```

Outcome:
right.
Every typed-ahead line ran as its own command;
the captured `ran.log` line held `one`,
`two`,
and `three`,
and the screen held separate `RAN:one`,
`RAN:two`,
and `RAN:three` output.
Cleanup killed `p1` at the first `fish_preexec`,
rotated result directories through generation 5,
and `PROMPT-JOB` did not appear.

#### Job-exit handler, during the earlier command's run, without cleanup

Done:
`MODE=exit`,
`MOMENT=during`,
cleanup off.
The timed result was written at `0.35` s after `typed-go`,
during the `sleep 1.2` part of the earlier command.
The job exited and the `--on-job-exit` handler asked for the repaint.
`cleanup_on` was absent,
so the prompt job `p1` wrote `PROMPT-JOB`.

```text
# screen capture: exit-during-nocleanup, 80x24
[ran.log: ['one', 'two', 'three']]
 2|$ sleep 1.2; touch $PROTO/line1-done; sleep 0.05
 3|DURING-COMMAND | PROMPT-JOB
 4|$ ran one; touch $PROTO/line2-done; sleep 0.05
 5|RAN:one
 6|DURING-COMMAND | PROMPT-JOB
 7|$ ran two
 8|RAN:two
 9|DURING-COMMAND | PROMPT-JOB
10|$ ran three
11|RAN:three
12|DURING-COMMAND | PROMPT-JOB
13|$
```

```text
# timing capture: exit-during-nocleanup
+0.350 during written
+0.006 fish_preexec event: sleep 1.2; touch $PROTO/line1-done; sleep 0.05
+1.212 SIGUSR1 handler: commandline --function repaint
+1.215 job-exit handler during: commandline --function repaint
+1.274 fish_postexec event: sleep 1.2; touch $PROTO/line1-done; sleep 0.05
+1.281 fish_prompt gen 1 joined DURING-COMMAND | PROMPT-JOB
+1.303 fish_preexec event: ran one; touch $PROTO/line2-done; sleep 0.05
+1.362 fish_postexec event: ran one; touch $PROTO/line2-done; sleep 0.05
+1.371 fish_prompt gen 1 joined DURING-COMMAND | PROMPT-JOB
+1.374 fish_preexec event: ran two
+1.397 fish_prompt gen 1 joined DURING-COMMAND | PROMPT-JOB
```

Outcome:
right.
Every typed-ahead line ran as its own command;
the captured `ran.log` line held `one`,
`two`,
and `three`,
and the screen held separate `RAN:one`,
`RAN:two`,
and `RAN:three` output.
`PROMPT-JOB` joined the timed result in the prompt lines,
and no cleanup ran.

#### Job-exit handler, during the earlier command's run, with cleanup

Done:
`MODE=exit`,
`MOMENT=during`,
cleanup on.
The timed result was written at `0.35` s after `typed-go`,
during the `sleep 1.2` part of the earlier command.
The job exited and the `--on-job-exit` handler asked for the repaint.
`cleanup_on` existed,
so `fish_preexec` killed the prompt job `p1` and rotated the result directory.

```text
# screen capture: exit-during-cleanup, 80x24
[ran.log: ['one', 'two', 'three']]
 2|$ sleep 1.2; touch $PROTO/line1-done; sleep 0.05
 3|DURING-COMMAND
 4|$ ran one; touch $PROTO/line2-done; sleep 0.05
 5|RAN:one
 6|DURING-COMMAND
 7|$ ran two
 8|RAN:two
 9|DURING-COMMAND
10|$ ran three
11|RAN:three
12|DURING-COMMAND
13|$
```

```text
# timing capture: exit-during-cleanup
+0.354 during written
+0.007 fish_preexec event: sleep 1.2; touch $PROTO/line1-done; sleep 0.05
+0.010 preexec cleanup: killing job pids 321 generation 1
+1.222 job-exit handler during: commandline --function repaint
+1.280 fish_postexec event: sleep 1.2; touch $PROTO/line1-done; sleep 0.05
+1.285 fish_prompt gen 2 joined DURING-COMMAND
+1.298 fish_preexec event: ran one; touch $PROTO/line2-done; sleep 0.05
+1.362 fish_postexec event: ran one; touch $PROTO/line2-done; sleep 0.05
+1.368 fish_prompt gen 3 joined DURING-COMMAND
+1.372 fish_preexec event: ran two
+1.399 fish_prompt gen 5 joined DURING-COMMAND
```

Outcome:
right.
Every typed-ahead line ran as its own command;
the captured `ran.log` line held `one`,
`two`,
and `three`,
and the screen held separate `RAN:one`,
`RAN:two`,
and `RAN:three` output.
Cleanup killed `p1` at the first `fish_preexec`,
rotated result directories through generation 5,
and `PROMPT-JOB` did not appear.

#### Signal handler, at the moment the prompt returns, without cleanup

Done:
`MODE=signal`,
`MOMENT=return`,
cleanup off.
The timed result was written when the `line1-done` marker at the end of the earlier command appeared.
The job sent `SIGUSR1` to fish.
`cleanup_on` was absent,
so the prompt job `p1` wrote `PROMPT-JOB`.

```text
# screen capture: signal-return-nocleanup, 80x24
[ran.log: ['one', 'two', 'three']]
 2|$ sleep 1.2; touch $PROTO/line1-done; sleep 0.05
 3|AT-PROMPT-RETURN | PROMPT-JOB
 4|$ ran one; touch $PROTO/line2-done; sleep 0.05
 5|RAN:one
 6|AT-PROMPT-RETURN | PROMPT-JOB
 7|$ ran two
 8|RAN:two
 9|AT-PROMPT-RETURN | PROMPT-JOB
10|$ ran three
11|RAN:three
12|AT-PROMPT-RETURN | PROMPT-JOB
13|$
```

```text
# timing capture: signal-return-nocleanup
+1.217 return written
+0.005 fish_preexec event: sleep 1.2; touch $PROTO/line1-done; sleep 0.05
+1.211 SIGUSR1 handler: commandline --function repaint
+1.268 SIGUSR1 handler: commandline --function repaint
+1.270 fish_postexec event: sleep 1.2; touch $PROTO/line1-done; sleep 0.05
+1.276 fish_prompt gen 1 joined AT-PROMPT-RETURN | PROMPT-JOB
+1.293 fish_preexec event: ran one; touch $PROTO/line2-done; sleep 0.05
+1.353 fish_postexec event: ran one; touch $PROTO/line2-done; sleep 0.05
+1.360 fish_prompt gen 1 joined AT-PROMPT-RETURN | PROMPT-JOB
+1.363 fish_preexec event: ran two
+1.381 fish_prompt gen 1 joined AT-PROMPT-RETURN | PROMPT-JOB
```

Outcome:
right.
Every typed-ahead line ran as its own command;
the captured `ran.log` line held `one`,
`two`,
and `three`,
and the screen held separate `RAN:one`,
`RAN:two`,
and `RAN:three` output.
`PROMPT-JOB` joined the timed result in the prompt lines,
and no cleanup ran.

#### Signal handler, at the moment the prompt returns, with cleanup

Done:
`MODE=signal`,
`MOMENT=return`,
cleanup on.
The timed result was written when the `line1-done` marker at the end of the earlier command appeared.
The job sent `SIGUSR1` to fish.
`cleanup_on` existed,
so `fish_preexec` killed the prompt job `p1` and rotated the result directory.

```text
# screen capture: signal-return-cleanup, 80x24
[ran.log: ['one', 'two', 'three']]
 2|$ sleep 1.2; touch $PROTO/line1-done; sleep 0.05
 3|AT-PROMPT-RETURN
 4|$ ran one; touch $PROTO/line2-done; sleep 0.05
 5|RAN:one
 6|AT-PROMPT-RETURN
 7|$ ran two
 8|RAN:two
 9|AT-PROMPT-RETURN
10|$ ran three
11|RAN:three
12|AT-PROMPT-RETURN
13|$
```

```text
# timing capture: signal-return-cleanup
+1.226 return written
+0.006 fish_preexec event: sleep 1.2; touch $PROTO/line1-done; sleep 0.05
+0.009 preexec cleanup: killing job pids 463 generation 1
+1.278 SIGUSR1 handler: commandline --function repaint
+1.281 fish_postexec event: sleep 1.2; touch $PROTO/line1-done; sleep 0.05
+1.287 fish_prompt gen 2 joined AT-PROMPT-RETURN
+1.297 fish_preexec event: ran one; touch $PROTO/line2-done; sleep 0.05
+1.359 fish_postexec event: ran one; touch $PROTO/line2-done; sleep 0.05
+1.365 fish_prompt gen 3 joined AT-PROMPT-RETURN
+1.368 fish_preexec event: ran two
+1.394 fish_prompt gen 5 joined AT-PROMPT-RETURN
```

Outcome:
right.
Every typed-ahead line ran as its own command;
the captured `ran.log` line held `one`,
`two`,
and `three`,
and the screen held separate `RAN:one`,
`RAN:two`,
and `RAN:three` output.
Cleanup killed `p1` at the first `fish_preexec`,
rotated result directories through generation 5,
and `PROMPT-JOB` did not appear.

#### Job-exit handler, at the moment the prompt returns, without cleanup

Done:
`MODE=exit`,
`MOMENT=return`,
cleanup off.
The timed result was written when the `line1-done` marker at the end of the earlier command appeared.
The job exited and the `--on-job-exit` handler asked for the repaint.
`cleanup_on` was absent,
so the prompt job `p1` wrote `PROMPT-JOB`.

```text
# screen capture: exit-return-nocleanup, 80x24
[ran.log: ['one', 'two', 'three']]
 2|$ sleep 1.2; touch $PROTO/line1-done; sleep 0.05
 3|AT-PROMPT-RETURN | PROMPT-JOB
 4|$ ran one; touch $PROTO/line2-done; sleep 0.05
 5|RAN:one
 6|AT-PROMPT-RETURN | PROMPT-JOB
 7|$ ran two
 8|RAN:two
 9|AT-PROMPT-RETURN | PROMPT-JOB
10|$ ran three
11|RAN:three
12|AT-PROMPT-RETURN | PROMPT-JOB
13|$
```

```text
# timing capture: exit-return-nocleanup
+1.222 return written
+0.007 fish_preexec event: sleep 1.2; touch $PROTO/line1-done; sleep 0.05
+1.215 SIGUSR1 handler: commandline --function repaint
+1.274 job-exit handler return: commandline --function repaint
+1.277 fish_postexec event: sleep 1.2; touch $PROTO/line1-done; sleep 0.05
+1.284 fish_prompt gen 1 joined AT-PROMPT-RETURN | PROMPT-JOB
+1.308 fish_preexec event: ran one; touch $PROTO/line2-done; sleep 0.05
+1.368 fish_postexec event: ran one; touch $PROTO/line2-done; sleep 0.05
+1.374 fish_prompt gen 1 joined AT-PROMPT-RETURN | PROMPT-JOB
+1.378 fish_preexec event: ran two
+1.405 fish_prompt gen 1 joined AT-PROMPT-RETURN | PROMPT-JOB
```

Outcome:
right.
Every typed-ahead line ran as its own command;
the captured `ran.log` line held `one`,
`two`,
and `three`,
and the screen held separate `RAN:one`,
`RAN:two`,
and `RAN:three` output.
`PROMPT-JOB` joined the timed result in the prompt lines,
and no cleanup ran.

#### Job-exit handler, at the moment the prompt returns, with cleanup

Done:
`MODE=exit`,
`MOMENT=return`,
cleanup on.
The timed result was written when the `line1-done` marker at the end of the earlier command appeared.
The job exited and the `--on-job-exit` handler asked for the repaint.
`cleanup_on` existed,
so `fish_preexec` killed the prompt job `p1` and rotated the result directory.

```text
# screen capture: exit-return-cleanup, 80x24
[ran.log: ['one', 'two', 'three']]
 2|$ sleep 1.2; touch $PROTO/line1-done; sleep 0.05
 3|AT-PROMPT-RETURN
 4|$ ran one; touch $PROTO/line2-done; sleep 0.05
 5|RAN:one
 6|AT-PROMPT-RETURN
 7|$ ran two
 8|RAN:two
 9|AT-PROMPT-RETURN
10|$ ran three
11|RAN:three
12|AT-PROMPT-RETURN
13|$
```

```text
# timing capture: exit-return-cleanup
+1.227 return written
+0.007 fish_preexec event: sleep 1.2; touch $PROTO/line1-done; sleep 0.05
+0.010 preexec cleanup: killing job pids 606 generation 1
+1.286 job-exit handler return: commandline --function repaint
+1.290 fish_postexec event: sleep 1.2; touch $PROTO/line1-done; sleep 0.05
+1.297 fish_prompt gen 2 joined AT-PROMPT-RETURN
+1.310 fish_preexec event: ran one; touch $PROTO/line2-done; sleep 0.05
+1.381 fish_postexec event: ran one; touch $PROTO/line2-done; sleep 0.05
+1.389 fish_prompt gen 3 joined AT-PROMPT-RETURN
+1.393 fish_preexec event: ran two
+1.434 fish_prompt gen 5 joined AT-PROMPT-RETURN
```

Outcome:
right.
Every typed-ahead line ran as its own command;
the captured `ran.log` line held `one`,
`two`,
and `three`,
and the screen held separate `RAN:one`,
`RAN:two`,
and `RAN:three` output.
Cleanup killed `p1` at the first `fish_preexec`,
rotated result directories through generation 5,
and `PROMPT-JOB` did not appear.

#### Signal handler, between typed-ahead lines, without cleanup

Done:
`MODE=signal`,
`MOMENT=between`,
cleanup off.
The timed result was written when the `line2-done` marker at the end of the `ran one` typed-ahead line appeared.
The job sent `SIGUSR1` to fish.
`cleanup_on` was absent,
so the prompt job `p1` wrote `PROMPT-JOB`.

```text
# screen capture: signal-between-nocleanup, 80x24
[ran.log: ['one', 'two', 'three']]
 2|$ sleep 1.2; touch $PROTO/line1-done; sleep 0.05
 3|PROMPT-JOB
 4|$ ran one; touch $PROTO/line2-done; sleep 0.05
 5|RAN:one
 6|BETWEEN-LINES | PROMPT-JOB
 7|$ ran two
 8|RAN:two
 9|BETWEEN-LINES | PROMPT-JOB
10|$ ran three
11|RAN:three
12|BETWEEN-LINES | PROMPT-JOB
13|$
```

```text
# timing capture: signal-between-nocleanup
+1.318 between written
+0.008 fish_preexec event: sleep 1.2; touch $PROTO/line1-done; sleep 0.05
+1.228 SIGUSR1 handler: commandline --function repaint
+1.287 fish_postexec event: sleep 1.2; touch $PROTO/line1-done; sleep 0.05
+1.292 fish_prompt gen 1 joined PROMPT-JOB
+1.308 fish_preexec event: ran one; touch $PROTO/line2-done; sleep 0.05
+1.368 SIGUSR1 handler: commandline --function repaint
+1.373 fish_postexec event: ran one; touch $PROTO/line2-done; sleep 0.05
+1.382 fish_prompt gen 1 joined BETWEEN-LINES | PROMPT-JOB
+1.387 fish_preexec event: ran two
+1.417 fish_prompt gen 1 joined BETWEEN-LINES | PROMPT-JOB
```

Outcome:
right.
Every typed-ahead line ran as its own command;
the captured `ran.log` line held `one`,
`two`,
and `three`,
and the screen held separate `RAN:one`,
`RAN:two`,
and `RAN:three` output.
`PROMPT-JOB` joined the timed result in the prompt lines,
and no cleanup ran.

#### Signal handler, between typed-ahead lines, with cleanup

Done:
`MODE=signal`,
`MOMENT=between`,
cleanup on.
The timed result was written when the `line2-done` marker at the end of the `ran one` typed-ahead line appeared.
The job sent `SIGUSR1` to fish.
`cleanup_on` existed,
so `fish_preexec` killed the prompt job `p1` and rotated the result directory.

```text
# screen capture: signal-between-cleanup, 80x24
[ran.log: ['one', 'two', 'three']]
 2|$ sleep 1.2; touch $PROTO/line1-done; sleep 0.05
 4|$ ran one; touch $PROTO/line2-done; sleep 0.05
 5|RAN:one
 6|BETWEEN-LINES
 7|$ ran two
 8|RAN:two
 9|BETWEEN-LINES
10|$ ran three
11|RAN:three
12|BETWEEN-LINES
13|$
```

```text
# timing capture: signal-between-cleanup
+1.298 between written
+0.006 fish_preexec event: sleep 1.2; touch $PROTO/line1-done; sleep 0.05
+0.010 preexec cleanup: killing job pids 748 generation 1
+1.280 fish_postexec event: sleep 1.2; touch $PROTO/line1-done; sleep 0.05
+1.283 fish_prompt gen 2 joined 
+1.287 fish_preexec event: ran one; touch $PROTO/line2-done; sleep 0.05
+1.351 SIGUSR1 handler: commandline --function repaint
+1.354 fish_postexec event: ran one; touch $PROTO/line2-done; sleep 0.05
+1.360 fish_prompt gen 3 joined BETWEEN-LINES
+1.363 fish_preexec event: ran two
+1.392 fish_prompt gen 5 joined BETWEEN-LINES
```

Outcome:
right.
Every typed-ahead line ran as its own command;
the captured `ran.log` line held `one`,
`two`,
and `three`,
and the screen held separate `RAN:one`,
`RAN:two`,
and `RAN:three` output.
Cleanup killed `p1` at the first `fish_preexec`,
rotated result directories through generation 5,
and `PROMPT-JOB` did not appear.

#### Job-exit handler, between typed-ahead lines, without cleanup

Done:
`MODE=exit`,
`MOMENT=between`,
cleanup off.
The timed result was written when the `line2-done` marker at the end of the `ran one` typed-ahead line appeared.
The job exited and the `--on-job-exit` handler asked for the repaint.
`cleanup_on` was absent,
so the prompt job `p1` wrote `PROMPT-JOB`.

```text
# screen capture: exit-between-nocleanup, 80x24
[ran.log: ['one', 'two', 'three']]
 2|$ sleep 1.2; touch $PROTO/line1-done; sleep 0.05
 3|PROMPT-JOB
 4|$ ran one; touch $PROTO/line2-done; sleep 0.05
 5|RAN:one
 6|BETWEEN-LINES | PROMPT-JOB
 7|$ ran two
 8|RAN:two
 9|BETWEEN-LINES | PROMPT-JOB
10|$ ran three
11|RAN:three
12|BETWEEN-LINES | PROMPT-JOB
13|$
```

```text
# timing capture: exit-between-nocleanup
+1.298 between written
+0.011 fish_preexec event: sleep 1.2; touch $PROTO/line1-done; sleep 0.05
+1.218 SIGUSR1 handler: commandline --function repaint
+1.277 fish_postexec event: sleep 1.2; touch $PROTO/line1-done; sleep 0.05
+1.283 fish_prompt gen 1 joined PROMPT-JOB
+1.290 fish_preexec event: ran one; touch $PROTO/line2-done; sleep 0.05
+1.349 job-exit handler between: commandline --function repaint
+1.352 fish_postexec event: ran one; touch $PROTO/line2-done; sleep 0.05
+1.359 fish_prompt gen 1 joined BETWEEN-LINES | PROMPT-JOB
+1.362 fish_preexec event: ran two
+1.386 fish_prompt gen 1 joined BETWEEN-LINES | PROMPT-JOB
```

Outcome:
right.
Every typed-ahead line ran as its own command;
the captured `ran.log` line held `one`,
`two`,
and `three`,
and the screen held separate `RAN:one`,
`RAN:two`,
and `RAN:three` output.
`PROMPT-JOB` joined the timed result in the prompt lines,
and no cleanup ran.

#### Job-exit handler, between typed-ahead lines, with cleanup

Done:
`MODE=exit`,
`MOMENT=between`,
cleanup on.
The timed result was written when the `line2-done` marker at the end of the `ran one` typed-ahead line appeared.
The job exited and the `--on-job-exit` handler asked for the repaint.
`cleanup_on` existed,
so `fish_preexec` killed the prompt job `p1` and rotated the result directory.

```text
# screen capture: exit-between-cleanup, 80x24
[ran.log: ['one', 'two', 'three']]
 2|$ sleep 1.2; touch $PROTO/line1-done; sleep 0.05
 4|$ ran one; touch $PROTO/line2-done; sleep 0.05
 5|RAN:one
 6|BETWEEN-LINES
 7|$ ran two
 8|RAN:two
 9|BETWEEN-LINES
10|$ ran three
11|RAN:three
12|BETWEEN-LINES
13|$
```

```text
# timing capture: exit-between-cleanup
+1.312 between written
+0.010 fish_preexec event: sleep 1.2; touch $PROTO/line1-done; sleep 0.05
+0.013 preexec cleanup: killing job pids 887 generation 1
+1.280 fish_postexec event: sleep 1.2; touch $PROTO/line1-done; sleep 0.05
+1.283 fish_prompt gen 2 joined 
+1.287 fish_preexec event: ran one; touch $PROTO/line2-done; sleep 0.05
+1.364 job-exit handler between: commandline --function repaint
+1.366 fish_postexec event: ran one; touch $PROTO/line2-done; sleep 0.05
+1.370 fish_prompt gen 3 joined BETWEEN-LINES
+1.374 fish_preexec event: ran two
+1.406 fish_prompt gen 5 joined BETWEEN-LINES
```

Outcome:
right.
Every typed-ahead line ran as its own command;
the captured `ran.log` line held `one`,
`two`,
and `three`,
and the screen held separate `RAN:one`,
`RAN:two`,
and `RAN:three` output.
Cleanup killed `p1` at the first `fish_preexec`,
rotated result directories through generation 5,
and `PROMPT-JOB` did not appear.

Across these typed-ahead runs,
the handlers' repaint requests did not merge any typed-ahead line into another command,
with or without cleanup,
and the positive control in the same harness did merge them.


## Answer

Yes:
fish can show its prompt at once and paint each segment when its own result arrives while the user types.
Fish's own prompt-drawing facility is the `fish_prompt` function plus `commandline --function repaint`,
which reexecutes the prompt functions and redraws the prompt and commandline from fish's reader state.
An external segment job reached it through `kill -USR1 $fish_pid` and a function registered with `--on-signal SIGUSR1`,
and fish's `--on-job-exit <pid>` event repainted in the same way for jobs that write and exit.
Fish reexecuted `fish_prompt` and redrew the prompt row while the typed commandline,
cursor,
wrapped rows,
multiline continuation,
completion pager,
history search pager,
clear-screen state,
and bottom-row prompt all stayed consistent.
A prompt that grew a row when a segment wrapped to a line of its own moved the typed line with it.
Typed-ahead lines stayed separate commands when a segment result arrived and either handler asked for a repaint:
the signal handler or job-exit handler fired during the earlier command's run,
at the moment the prompt returned,
and between two typed-ahead lines,
both with and without the `fish_preexec` cleanup.
The positive control in the same tmux harness reproduced the recorded fish 4.9.3 fault,
when the Enter binding repainted before `execute`,
merging three lines into `oneran tworan three`.
The prototype's handlers did not hit that recorded key-binding reordering,
while the fault is real in the same fish release when the repaint is requested from the Enter binding.

What breaks it:
- In fish 4.9.3 a repaint requested in a key binding before `execute` merges typed-ahead lines,
as the positive control reproduced;
the signal handler and job-exit handler did not show this merge in the recorded runs.
- Fish reexecutes `fish_prompt` at every new prompt and every repaint.
  A prompt function that reads one shared result directory therefore repeats old segment values on every new prompt,
  and a late job from the previous prompt paints its result into the new prompt.
  Per-prompt result isolation is needed,
  not supplied by fish.
- Fish does not end prompt-started background jobs when Enter accepts the prompt.
  A late job stayed a child of fish during the new prompt and kept running until its delay.
  Killing tracked job processes in a `fish_preexec` handler,
  and rotating to a fresh result directory,
  ended them with the prompt and prevented the late write.
- A repaint requested while a foreground command runs is deferred until fish's reader resumes.
  The command's output is not overwritten,
  but the prompt after the command shows the previous prompt's stored segment values unless they are cleared.
- Fish clips any prompt line wider than the terminal from the left with a leading `…`,
  losing the beginning of the line,
  and a single segment wider than a row cannot be shown whole.
  Our own whole-segment truncation lost the trailing characters instead;
  neither showed all characters,
  but fish's clipping kept the prompt row and typed line intact.
- `--on-variable` is not an arrival channel for an external segment process,
  because that process cannot set a fish variable.
  A background fish function could set a variable and fire the handler,
  and fish's own variable changes such as `COLUMNS` can do so too.
- No job-end notice appeared in any capture from fish 4.9.3 when a prompt job ended,
  so background completion did not print over the prompt in this run.
  Fish reaped each child itself;
  the children list went from the sleeping jobs to empty with no zombie seen.
- Fish lacks bash readline's separate cursor-anchored prompt text,
  so the bash prototype's break from an arbitrary cursor row did not occur:
  fish redrew from its own commandline and pager state instead.
  That is why the completion listing,
  history search,
  wrapped line,
  multiline command,
  Ctrl+L,
  resize,
  and bottom-row cases stayed intact in fish.

## What differs from bash

- In [the bash prototype][bash-evidence],
  bash had no way to redraw its own prompt on request;
  a Python writer saved the cursor and painted reserved rows over readline's prompt row.
  Any cursor away from the prompt row or any extra line pushed by readline detached or corrupted the first line.
  In fish,
  `fish_prompt` plus `commandline --function repaint` makes fish redraw the whole prompt and commandline itself,
  and fish's reader accounts for wrapped lines,
  multiline input,
  pagers,
  and prompt height changes.
- Bash's Ctrl+L left the first line blank until another segment repainted it.
  Fish's Ctrl+L reexecuted `fish_prompt` immediately and redrew `LEFT` and the later `LEFT | RIGHT`.
- Bash's writer replaced `out-2` while a command printed output.
  Fish deferred the requested repaint until the command returned,
  so output rows stayed intact;
  the old prompt's segment line then appeared on the new prompt because the shared result directory was not cleared.
- Bash's bottom-row case let a wide segment wrap over the prompt row and scroll the screen.
  Fish clipped the prompt line to the terminal width with a leading `…`,
  and kept the prompt and typed `ok` on the bottom row,
  losing leading segment text instead of the prompt.
- Bash's completion listing and forced redisplay shifted or detached the first line.
  Fish's completion pager and history search pager survived the repaint,
  and fish's history search took one Enter to accept the match into the commandline and a second Enter to run it.
- In bash,
  a first line wider than the window needed reserved rows and a whole-segment layout in the writer,
  and a one-row reservation still let the second layout row land on readline's prompt row.
  In fish,
  `fish_prompt` can emit the extra line,
  and fish's reader moves the already typed line to the new prompt row when the prompt grows;
  when the joined line was wider than the window,
  fish's own truncation clipped the display even without a wrap layout.
- Bash's `bind -x` forced-redisplay path shifted the prompt row when the binding returned `124`.
  Fish has no equivalent cached-prefix reprint in this prototype's path,
  and no forced-redisplay test was run for fish.
- Both shells showed the late-after-Enter and during-command-output weak point with a shared result directory:
  an old prompt's job can outlive the prompt and its late repaint adds old segment text to the current prompt.
  Fish additionally repeats old segment values on every new prompt because it reexecutes `fish_prompt` each time;
  bash's separate writer only repainted when another segment arrived.
  Fish's `fish_preexec` event plus a fresh result directory per prompt removed the late job and the stale line,
  which is the shape a prompt program needs for the "nothing stays running between prompts" requirement.
- Fish started a new external child process per background segment job and reaped it,
  and fish exposes `--on-job-exit` for such a child.
  The bash prototype used one persistent Python writer process,
  and job-completion notices were suppressed with `disown -a`.
- The bash prototype did not test lines typed ahead.
  In fish 4.9.3 a repaint requested from the Enter binding before `execute` merged typed-ahead lines,
  reproducing the recorded fault in the positive control;
  repaint requests from the `SIGUSR1` and `--on-job-exit` handlers did not merge them,
  at any of the three tested moments,
  with or without `fish_preexec` cleanup.

[planning]: ../bash-prompt-to-replace-starship.md
[bash-evidence]: repaint-of-a-prompts-first-line-under-plain-readline-2026-12-20.md
