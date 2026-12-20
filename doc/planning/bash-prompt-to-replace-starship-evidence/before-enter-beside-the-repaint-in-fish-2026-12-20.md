# `before-enter` beside the repaint in fish: prototype evidence (2026-12-20)

Status on 2026-12-20T17:20:00-05:00:
unapproved and non-final.
This file records one throwaway prototype's answer to one design question;
it makes no recommendation and changes no configuration.
Done and checked by one Pi prototype run on 2026-12-20;
no second reviewer checked it.
Only the project declares work complete (rule `SGO`).
What is open:
an OdyTTY check,
other fish releases,
and the wording of [the draft design][draft]'s section `Each shell`.

## Question

In fish,
with this repository's real `before-enter` hook loaded and a prompt that draws itself again through
`commandline --function repaint` from a signal handler when a segment result arrives,
with the `fish_preexec` cleanup the fish repaint record shows,
does each keep working in full,
can the prompt's work be ended when a command starts,
and what breaks?

The requirements behind the question are in [the planning record][planning],
sections `What the owner requires`,
`What is chosen` and `What is adopted from precedent`.
`before-enter` keeps working in full:
rewriting,
warning,
asking and refusing.
Each segment is asynchronous to the others and displayed as its own result arrives.
Nothing stays running between prompts.

## What was done and checked

- Ran every case in its own `podman run` container with `--cpus=1`,
  `--memory=1g`,
  `--pids-limit=128`,
  `--blkio-weight=10`,
  `--network=none`,
  `--read-only`,
  `--rm`,
  a writable `/work/case`,
  a read-only `/work/keep`,
  and the real `before-enter` binary read-only at `/work/bin/before-enter`.
- Base image:
  `docker.io/cachyos/cachyos-v4@sha256:11c1cfc3b11f0b9594f4931d3bde8724411e07dc53648012273e9759d36579bb`.
- Built image:
  `localhost/before-enter-fish-repaint-prototype:2026-12-20`,
  image ID `add2d46baac6872d807c078bcb8f5f9f1c6b8206af131d1b9ed5f1a1d4226948`,
  digest `sha256:45651ea9f2941668a85534a725b5688e0942b63da1af15b10587fb3688bf436f`.
  Its `Containerfile` is that base image plus `fish` and `tmux` from pacman.
  The built image and its containers were removed after the cases.
- Inside the container:
  `fish, version 4.9.3` from `fish --version` (package `fish-4.9.3-2`),
  `tmux 3.8a` from `tmux -V` (package `tmux-3.8_a-1.1`),
  and Python 3.14.10 from `/usr/bin/python3 --version` as the harness runtime.
- `before-enter` version `0.1.0-alpha.10`,
  SHA-256 `17c4ec63b01b74df910f535049d81a3c2fd08a2c4392bc416cc9d06293dc0aee`,
  copied from the installed real program at
  `~/.local/share/monochromatic-dev/toolchain-global/cargo-monochromatic-before-enter/current/before-enter`.
  The hook was loaded with `before-enter init fish | source`.
  The hook it printed matched `package/before-enter/cli/src/answering_the_shell_and_the_person/hook_for_fish.fish`
  except for `HOOK_MARK`,
  which the binary replaced with `93f503c0d1ae737f`.
- Each case ran in its own detached 80 by 24 `tmux` session,
  with a fresh `tmux -L case` server,
  a throwaway `HOME`,
  `XDG_CONFIG_HOME`,
  `XDG_DATA_HOME` and `TMPDIR`,
  `TERM=screen-256color`,
  `fish --interactive`,
  and fish autosuggestions turned off.
  Keys went through `tmux send-keys`;
  screens were read with `tmux capture-pane -p`,
  with the cursor read from `tmux display-message`.
  Captures quote tmux screen cells,
  not OdyTTY rendering.
  Blank rows are omitted in excerpt blocks and their row numbers still show;
  `tmux capture-pane` trims trailing spaces.
- The prompt is the fish repaint prototype:
  `fish_prompt` prints one reserved segment row over the prompt row,
  then `$ `;
  segment jobs are external Python processes started once by `fish_prompt`;
  each waits for a `go` file and a named trigger file,
  writes its result atomically to its prompt's results folder,
  and sends `SIGUSR1` to fish;
  `_seg_repaint` handles `SIGUSR1` and runs `commandline --function repaint`.
  With `cleanup_on` present,
  `_seg_cleanup` handles `fish_preexec`,
  kills the tracked jobs,
  and moves the prompt to a fresh results folder.
- Segment texts (`SEG1-ALPHA`,
  `SEG2-BETA`,
  `SEG3-GAMMA`,
  `SEG4-DELTA`) are made-up input fixtures,
  not another program's output.
  Command output in the captures came from the commands run in that shell.
- For the check window,
  a wrapper on `PATH` slept 0.5 seconds before executing the real `before-enter`.
  The wrapper was used for the run-like cases
  (`no-rule`,
  `rewrite`,
  `warn`,
  `multiline`);
  the held-line cases waited at the question itself.
- The driver touched trigger files at these moments:
  `s1-in` before Enter,
  `s2-in` while the check or the question was up,
  `s3-in` after a command had started,
  and `s4-in` after a command returned or at the new prompt.
  For a dropped,
  edited or Ctrl+C line,
  `s3-in` was touched after that outcome and before the next command,
  and `s4-in` after the next command had started.
  In the ended arm `cleanup_on` existed;
  in the control arm it did not.
- Every case ran in both arms and in both loading orders:
  the prototype block before `before-enter init fish | source`,
  and the hook before the prototype block.
  Every `captures/*.txt` file was byte-identical between the two loading orders.
- History was read from fish's `fish_history` file after the shell exited with Ctrl+D.
- The rules used are the bash record's rules,
  quoted in section `Rules used`.
  The work files,
  `ran.log`,
  `prompt.log`,
  `job.log` and `sent.log` were kept in the case folders.

## Prototype code

The container image:

```dockerfile
# prototype Containerfile
FROM docker.io/cachyos/cachyos-v4@sha256:11c1cfc3b11f0b9594f4931d3bde8724411e07dc53648012273e9759d36579bb
RUN pacman --sync --refresh --noconfirm fish tmux || true
RUN fish --version && tmux -V
```

The planted-delay wrapper:

```sh
# prototype slow-bin/before-enter: delay the real check by half a second
#!/bin/sh
sleep 0.5
exec /work/bin/before-enter "$@"
```

The fish base config:

```fish
# prototype config_base.fish
set -g fish_greeting ''
set -g fish_autosuggestion_enabled 0
```

The prompt block:

```fish
# prototype ours.fish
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
                    set -l fields (string split --max 3 '|' -- $line)
                    if test (count $fields) -eq 4
                        python3 /work/keep/proto/seg_job.py $_seg_dir $PROTO $fields[1] $fields[2] $fields[3] $_root_pid $fields[4] &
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
    set -l joined (string join ' | ' -- $parts)
    if test "$TRUNCATE" = 1
        set joined (string sub --length $limit -- $joined)
    end
    set -l rows $joined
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

The config file was `config_base.fish`,
then either `ours.fish` and the hook line or the hook line and `ours.fish`,
with the hook line exactly:

```fish
# prototype hook line in config.fish
before-enter init fish | source
```

The segment job:

```python
# prototype seg_job.py
#!/usr/bin/env python3
"""Prototype segment job: wait for go and a trigger, write its result, signal fish."""
import os
import signal
import sys
import time

seg_dir = sys.argv[1]
proto_dir = sys.argv[2]
seg_id = sys.argv[3]
trigger_kind = sys.argv[4]
trigger_arg = sys.argv[5]
parent_pid = int(sys.argv[6])
text = sys.argv[7]


def log(message):
    with open(os.path.join(proto_dir, 'job.log'), 'a', encoding='utf-8') as handle:
        handle.write('%s %s %s %s\n' % (time.time(), os.getpid(), seg_id, message))


log('started')
while not os.path.exists(os.path.join(proto_dir, 'go')):
    time.sleep(0.005)
if trigger_kind == 'delay':
    time.sleep(float(trigger_arg))
elif trigger_kind == 'file':
    target = os.path.join(proto_dir, trigger_arg)
    while not os.path.exists(target):
        time.sleep(0.002)
    time.sleep(0.002)
elif trigger_kind == 'afterfile':
    name, seconds = trigger_arg.split(':', 1)
    target = os.path.join(proto_dir, name)
    while not os.path.exists(target):
        time.sleep(0.002)
    time.sleep(float(seconds))
else:
    log('bad trigger')
    sys.exit(2)
tmp = os.path.join(seg_dir, seg_id + '.tmp')
with open(tmp, 'w', encoding='utf-8') as handle:
    handle.write(text)
os.replace(tmp, os.path.join(seg_dir, seg_id))
log('wrote')
os.kill(parent_pid, signal.SIGUSR1)
log('signaled')
```

The jobs file was:

```text
# prototype jobs file, one line for each segment
s1|file|s1-in|SEG1-ALPHA
s2|file|s2-in|SEG2-BETA
s3|file|s3-in|SEG3-GAMMA
s4|file|s4-in|SEG4-DELTA
```

The `fish_prompt` block in this section is the single-layout form actually run;
the wrap branch of the fish repaint record's prototype was omitted because this question used one reserved row.

### Rules used

```jsonc
// prototype rules/rewrite.jsonc
{
  "rules": [
    {
      "name": "rewrite-echo",
      "when": "^echo typed(?:\\s|$)",
      "rewrite": {
        "replace": "^echo typed",
        "with": "printf 'rewritten-first\\n'; sleep 1.0; printf 'rewritten-second\\n'"
      }
    }
  ]
}
```

```jsonc
// prototype rules/warn.jsonc
{"rules":[{"name":"warn-touch","when":"^touch warned(?:\\s|$)","warn":"this command is warned about"}]}
```

```jsonc
// prototype rules/hold.jsonc
{
  "rules": [
    {
      "name": "ask",
      "when": "^touch held(?:\\s|$)",
      "rewrite": {"replace": "^touch held", "with": "touch changed"},
      "hold": true
    }
  ]
}
```

```jsonc
// prototype rules/multiline.jsonc
{
  "rules": [
    {
      "name": "touch-typed-to-changed",
      "when": "^touch typed(?:\\s|$)",
      "rewrite": {"replace": "^touch typed", "with": "touch changed"}
    }
  ]
}
```

### Container and case start

```bash
# prototype container run inside the host runner, case directory mounted at /work/case
podman run --rm --cpus=1 --memory=1g --pids-limit=128 --blkio-weight=10 \
  --network=none --read-only \
  --volume "$CASE_DIR":/work/case:rw \
  --volume "$KEEP_DIR":/work/keep:ro \
  --volume "$BEFORE_ENTER_BIN":/work/bin/before-enter:ro \
  --workdir /work/case \
  localhost/before-enter-fish-repaint-prototype:2026-12-20 \
  /usr/bin/python3 /work/keep/proto/drive_case.py \
  --case-dir /work/case --kind "$KIND" --order "$ORDER" --cleanup "$CLEANUP"
```

Inside the container the driver started the pane with:

```bash
# prototype pane start inside the container, 80 by 24
tmux -L case new-session -d -s main -x 80 -y 24 -c /work/case/work \
  'exec env -i HOME=/work/case/home TERM=screen-256color \
   PATH=/work/keep/proto/slow-bin:/work/bin:/usr/bin:/bin \
   TMPDIR=/work/case/tmp XDG_CONFIG_HOME=/work/case/cfg \
   XDG_DATA_HOME=/work/case/home/data PROTO=/work/case \
   SEG_ORDER="s1 s2 s3 s4" LAYOUT=single RESERVED_ROWS=1 TRUNCATE=1 \
   fish --interactive'
```

Cases without the planted delay omitted the `slow-bin` entry from `PATH`.
Screens were read with `tmux -L case capture-pane -p -t main`,
cursor with `tmux -L case display-message -p -t main '#{cursor_y},#{cursor_x}'`,
keys with `tmux -L case send-keys -t main`.
The multiline case used `M-Enter` between the fish lines.

## Case results

Each case ran in the ended arm (`cleanup_on`) and the control arm (`cleanup_on` absent),
and in both loading orders.
Screens before Enter,
during the check or question,
and during the command were identical in the two arms unless a section says otherwise;
the ended and control captures in each case's section state where they differ.

### A line no rule touches

Done:
typed `printf 'out-first\n'; sleep 1.0; printf 'out-second\n'`,
with the planted delay on the check;
`s1-in` before Enter,
`s2-in` while the check ran,
`s3-in` after `out-first` appeared,
`s4-in` after the next prompt appeared.

```text
# screen capture: no-rule before Enter, 80 by 24, both arms and orders
 1|SEG1-ALPHA
 2|$ printf 'out-first\n'; sleep 1.0; printf 'out-second\n'
```

```text
# screen capture: no-rule while the check ran, 80 by 24, both arms and orders
 1|SEG1-ALPHA
 2|$ printf 'out-first\n'; sleep 1.0; printf 'out-second\n'
```

`s2` had written its result and sent `SIGUSR1` (`job.log`),
but the screen still held only `SEG1-ALPHA`;
`prompt.log` recorded the `SIGUSR1` handler after the check returned,
followed by `fish_prompt` with `parts count 2`.

```text
# screen capture: no-rule during command, 80 by 24, both arms and orders
 1|SEG1-ALPHA | SEG2-BETA
 2|$ printf 'out-first\n'; sleep 1.0; printf 'out-second\n'
 3|out-first
```

```text
# screen capture: no-rule after command, worker ended at fish_preexec, 80 by 24
 1|SEG1-ALPHA | SEG2-BETA
 2|$ printf 'out-first\n'; sleep 1.0; printf 'out-second\n'
 3|out-first
 4|out-second
 6|$
```

The late-result capture with the worker ended was identical to that after-command capture;
`job.log` held writes from `s1` and `s2` only.

```text
# screen capture: no-rule after command, worker not ended, 80 by 24
 1|SEG1-ALPHA | SEG2-BETA
 2|$ printf 'out-first\n'; sleep 1.0; printf 'out-second\n'
 3|out-first
 4|out-second
 5|SEG1-ALPHA | SEG2-BETA | SEG3-GAMMA
 6|$
```

```text
# screen capture: no-rule late result at new prompt, worker not ended, 80 by 24
 1|SEG1-ALPHA | SEG2-BETA
 2|$ printf 'out-first\n'; sleep 1.0; printf 'out-second\n'
 3|out-first
 4|out-second
 5|SEG1-ALPHA | SEG2-BETA | SEG3-GAMMA | SEG4-DELTA
 6|$
```

The command `printf 'out-first\n'; sleep 1.0; printf 'out-second\n'` ran and printed both rows;
history held that command.
Outcome:
right with the worker ended;
wrong and staying without it.
The command output rows 3 and 4 survived in both arms because fish deferred the repaint while the command ran;
without the end,
the old prompt's segment row appeared on the new prompt's reserved row 5,
and `SEG4-DELTA` updated it.

### A line a rule rewrites

Done:
typed `echo typed`,
rule `rewrite-echo`,
with the planted delay on the check;
markers as in the previous case.

```text
# screen capture: rewrite before Enter, 80 by 24, both arms and orders
 1|SEG1-ALPHA
 2|$ echo typed
```

```text
# screen capture: rewrite while the check ran, 80 by 24, both arms and orders
 1|SEG1-ALPHA
 2|$ echo typed
```

```text
# screen capture: rewrite during command, 80 by 24, both arms and orders
 1|SEG1-ALPHA | SEG2-BETA
 2|$ printf 'rewritten-first\n'; sleep 1.0; printf 'rewritten-second\n'
 3|before-enter: you typed: echo typed
 4|rewritten-first
```

```text
# screen capture: rewrite after command, worker ended at fish_preexec, 80 by 24
 1|SEG1-ALPHA | SEG2-BETA
 2|$ printf 'rewritten-first\n'; sleep 1.0; printf 'rewritten-second\n'
 3|before-enter: you typed: echo typed
 4|rewritten-first
 5|rewritten-second
 7|$
```

The late-result capture with the worker ended was identical to that after-command capture.

```text
# screen capture: rewrite after command, worker not ended, 80 by 24
 1|SEG1-ALPHA | SEG2-BETA
 2|$ printf 'rewritten-first\n'; sleep 1.0; printf 'rewritten-second\n'
 3|before-enter: you typed: echo typed
 4|rewritten-first
 5|rewritten-second
 6|SEG1-ALPHA | SEG2-BETA | SEG3-GAMMA
 7|$
```

```text
# screen capture: rewrite late result at new prompt, worker not ended, 80 by 24
 1|SEG1-ALPHA | SEG2-BETA
 2|$ printf 'rewritten-first\n'; sleep 1.0; printf 'rewritten-second\n'
 3|before-enter: you typed: echo typed
 4|rewritten-first
 5|rewritten-second
 6|SEG1-ALPHA | SEG2-BETA | SEG3-GAMMA | SEG4-DELTA
 7|$
```

The rewritten command `printf 'rewritten-first\n'; sleep 1.0; printf 'rewritten-second\n'` ran;
`echo typed` did not;
history held the rewritten command.
Outcome:
right with the worker ended;
wrong and staying without it.
The rewrite message and the rewritten and output rows survived in both arms;
without the end,
row 6 of the new prompt held old segments.

### A line a rule warns about

Done:
typed `touch warned; printf 'warned-first\n'; sleep 1.0; printf 'warned-second\n'`,
rule `warn-touch`,
with the planted delay on the check;
markers as in the first case.

```text
# screen capture: warn before Enter, 80 by 24, both arms and orders
 1|SEG1-ALPHA
 2|$ touch warned; printf 'warned-first\n'; sleep 1.0; printf 'warned-second\n'
```

```text
# screen capture: warn while the check ran, 80 by 24, both arms and orders
 1|SEG1-ALPHA
 2|$ touch warned; printf 'warned-first\n'; sleep 1.0; printf 'warned-second\n'
```

```text
# screen capture: warn during command, 80 by 24, both arms and orders
 1|SEG1-ALPHA | SEG2-BETA
 2|$ touch warned; printf 'warned-first\n'; sleep 1.0; printf 'warned-second\n'
 3|before-enter: rule "warn-touch": this command is warned about
 4|warned-first
```

```text
# screen capture: warn after command, worker ended at fish_preexec, 80 by 24
 1|SEG1-ALPHA | SEG2-BETA
 2|$ touch warned; printf 'warned-first\n'; sleep 1.0; printf 'warned-second\n'
 3|before-enter: rule "warn-touch": this command is warned about
 4|warned-first
 5|warned-second
 7|$
```

The late-result capture with the worker ended was identical to that after-command capture.

```text
# screen capture: warn after command, worker not ended, 80 by 24
 1|SEG1-ALPHA | SEG2-BETA
 2|$ touch warned; printf 'warned-first\n'; sleep 1.0; printf 'warned-second\n'
 3|before-enter: rule "warn-touch": this command is warned about
 4|warned-first
 5|warned-second
 6|SEG1-ALPHA | SEG2-BETA | SEG3-GAMMA
 7|$
```

```text
# screen capture: warn late result at new prompt, worker not ended, 80 by 24
 1|SEG1-ALPHA | SEG2-BETA
 2|$ touch warned; printf 'warned-first\n'; sleep 1.0; printf 'warned-second\n'
 3|before-enter: rule "warn-touch": this command is warned about
 4|warned-first
 5|warned-second
 6|SEG1-ALPHA | SEG2-BETA | SEG3-GAMMA | SEG4-DELTA
 7|$
```

The warning printed,
`touch warned` created `warned`,
and history held the typed command.
Outcome:
right with the worker ended;
wrong and staying without it.
The warning row and typed row survived in both arms;
without the end,
row 6 of the new prompt held old segments.

### A held line answered with run

Done:
typed `touch held; printf 'held-first\n'; sleep 1.0; printf 'held-second\n'`,
rule `ask` held it and offered `touch changed`;
`s1-in` before Enter,
Enter to ask,
`s2-in` after the question appeared,
Enter to run the marked option,
`s3-in` after `held-first` appeared,
`s4-in` after the next prompt appeared.

```text
# screen capture: held line run before Enter, 80 by 24, both arms and orders
 1|SEG1-ALPHA
 2|$ touch held; printf 'held-first\n'; sleep 1.0; printf 'held-second\n'
```

```text
# screen capture: held line run during the question, 80 by 24, both arms and orders
 1|SEG1-ALPHA
 2|$ touch held; printf 'held-first\n'; sleep 1.0; printf 'held-second\n'
 3|  before-enter: rule "ask" held the line
 4|> 1  touch changed; printf 'held-first\n'; sleep 1.0; printf 'held-second\n'
 5|        ask
 6|  0  touch held; printf 'held-first\n'; sleep 1.0; printf 'held-second\n'
 7|        as you typed it
 8|  Enter or number run   Up/Down choose   Tab edit   Esc/Ctrl+C drop
```

`s2` wrote and signaled while the question was up;
the screen still held only `SEG1-ALPHA`,
and the question rows 3 through 8 stayed intact.
`prompt.log` recorded the `SIGUSR1` handler after the answer,
then `fish_prompt` with `parts count 2`,
then the `fish_preexec` cleanup in the ended arm.

```text
# screen capture: held line run during command, 80 by 24, both arms and orders
 1|SEG1-ALPHA | SEG2-BETA
 2|$ touch changed; printf 'held-first\n'; sleep 1.0; printf 'held-second\n'
 3|held-first
```

```text
# screen capture: held line run after command, worker ended at fish_preexec, 80 by 24
 1|SEG1-ALPHA | SEG2-BETA
 2|$ touch changed; printf 'held-first\n'; sleep 1.0; printf 'held-second\n'
 3|held-first
 4|held-second
 6|$
```

The late-result capture with the worker ended was identical to that after-command capture.

```text
# screen capture: held line run after command, worker not ended, 80 by 24
 1|SEG1-ALPHA | SEG2-BETA
 2|$ touch changed; printf 'held-first\n'; sleep 1.0; printf 'held-second\n'
 3|held-first
 4|held-second
 5|SEG1-ALPHA | SEG2-BETA | SEG3-GAMMA
 6|$
```

```text
# screen capture: held line run late result at new prompt, worker not ended, 80 by 24
 1|SEG1-ALPHA | SEG2-BETA
 2|$ touch changed; printf 'held-first\n'; sleep 1.0; printf 'held-second\n'
 3|held-first
 4|held-second
 5|SEG1-ALPHA | SEG2-BETA | SEG3-GAMMA | SEG4-DELTA
 6|$
```

`touch changed` ran and created `changed`,
not `held`;
history held the rewritten command.
Outcome:
the question,
rewrite and run worked in both arms;
right with the worker ended;
wrong and staying without it,
where row 5 of the new prompt held old segments.

### A held line handed back for edit

Done:
same typed line and rule;
`s1-in` before Enter,
Enter to ask,
`s2-in` while the question was up,
Tab to hand the line back,
`s3-in` after Tab at the same prompt,
Enter to run the edited line,
`s4-in` after `held-first` appeared.

```text
# screen capture: held line edit during the question, 80 by 24, both arms and orders
 1|SEG1-ALPHA
 2|$ touch held; printf 'held-first\n'; sleep 1.0; printf 'held-second\n'
 3|  before-enter: rule "ask" held the line
 4|> 1  touch changed; printf 'held-first\n'; sleep 1.0; printf 'held-second\n'
 5|        ask
 6|  0  touch held; printf 'held-first\n'; sleep 1.0; printf 'held-second\n'
 7|        as you typed it
 8|  Enter or number run   Up/Down choose   Tab edit   Esc/Ctrl+C drop
```

```text
# screen capture: held line edit after Tab, 80 by 24, both arms and orders
 1|SEG1-ALPHA | SEG2-BETA
 2|$ touch changed; printf 'held-first\n'; sleep 1.0; printf 'held-second\n'
```

```text
# screen capture: held line edit after SEG3 arrived before Enter, 80 by 24, both arms and orders
 1|SEG1-ALPHA | SEG2-BETA | SEG3-GAMMA
 2|$ touch changed; printf 'held-first\n'; sleep 1.0; printf 'held-second\n'
```

No command ran at Tab;
the worker went on because `fish_preexec` did not fire,
and `SEG3-GAMMA` painted the same prompt.

```text
# screen capture: held line edit during command, 80 by 24, both arms and orders
 1|SEG1-ALPHA | SEG2-BETA | SEG3-GAMMA
 2|$ touch changed; printf 'held-first\n'; sleep 1.0; printf 'held-second\n'
 3|held-first
```

```text
# screen capture: held line edit after command, worker ended at fish_preexec, 80 by 24
 1|SEG1-ALPHA | SEG2-BETA | SEG3-GAMMA
 2|$ touch changed; printf 'held-first\n'; sleep 1.0; printf 'held-second\n'
 3|held-first
 4|held-second
 6|$
```

```text
# screen capture: held line edit after command, worker not ended, 80 by 24
 1|SEG1-ALPHA | SEG2-BETA | SEG3-GAMMA
 2|$ touch changed; printf 'held-first\n'; sleep 1.0; printf 'held-second\n'
 3|held-first
 4|held-second
 5|SEG1-ALPHA | SEG2-BETA | SEG3-GAMMA | SEG4-DELTA
 6|$
```

The edited command ran and created `changed`;
history held the rewritten command.
Outcome:
edit kept the line at the prompt and the worker went on for that prompt in both arms;
right with the worker ended;
wrong and staying without it,
where row 5 of the new prompt held old segments.

### A held line answered with drop

Done:
same typed line and rule;
Escape at the question,
`s3-in` after the drop at the same prompt,
then typed `printf 'drop-next-first\n'; sleep 1.0; printf 'drop-next-second\n'`,
Enter to run it,
and `s4-in` after `drop-next-first` appeared.

```text
# screen capture: held line drop during the question, 80 by 24, both arms and orders
 1|SEG1-ALPHA
 2|$ touch held; printf 'held-first\n'; sleep 1.0; printf 'held-second\n'
 3|  before-enter: rule "ask" held the line
 4|> 1  touch changed; printf 'held-first\n'; sleep 1.0; printf 'held-second\n'
 5|        ask
 6|  0  touch held; printf 'held-first\n'; sleep 1.0; printf 'held-second\n'
 7|        as you typed it
 8|  Enter or number run   Up/Down choose   Tab edit   Esc/Ctrl+C drop
```

```text
# screen capture: held line drop after Escape, 80 by 24, both arms and orders
 1|SEG1-ALPHA | SEG2-BETA
 2|$
```

```text
# screen capture: held line drop after SEG3 arrived before the next command, 80 by 24, both arms and orders
 1|SEG1-ALPHA | SEG2-BETA | SEG3-GAMMA
 2|$
```

No command ran at Escape;
the worker went on because `fish_preexec` did not fire.
Then the next command ran.

```text
# screen capture: held line drop during the next command, 80 by 24, both arms and orders
 1|SEG1-ALPHA | SEG2-BETA | SEG3-GAMMA
 2|$ printf 'drop-next-first\n'; sleep 1.0; printf 'drop-next-second\n'
 3|drop-next-first
```

```text
# screen capture: held line drop after the next command, worker ended at fish_preexec, 80 by 24
 1|SEG1-ALPHA | SEG2-BETA | SEG3-GAMMA
 2|$ printf 'drop-next-first\n'; sleep 1.0; printf 'drop-next-second\n'
 3|drop-next-first
 4|drop-next-second
 6|$
```

```text
# screen capture: held line drop after the next command, worker not ended, 80 by 24
 1|SEG1-ALPHA | SEG2-BETA | SEG3-GAMMA
 2|$ printf 'drop-next-first\n'; sleep 1.0; printf 'drop-next-second\n'
 3|drop-next-first
 4|drop-next-second
 5|SEG1-ALPHA | SEG2-BETA | SEG3-GAMMA | SEG4-DELTA
 6|$
```

No `held` or `changed` file existed;
history held only `printf 'drop-next-first\n'; sleep 1.0; printf 'drop-next-second\n'`.
Outcome:
drop worked and the worker went on for the same prompt in both arms;
the next prompt was clean with the worker ended;
without it,
row 5 of the next prompt held old segments.

### Ctrl+C at the question

Done:
same typed line and rule;
Ctrl+C at the question,
`s3-in` after Ctrl+C at the same prompt,
then typed `printf 'cc-next-first\n'; sleep 1.0; printf 'cc-next-second\n'`,
Enter,
and `s4-in` after `cc-next-first` appeared.

```text
# screen capture: Ctrl+C at question, before the key, 80 by 24, both arms and orders
 1|SEG1-ALPHA
 2|$ touch held; printf 'held-first\n'; sleep 1.0; printf 'held-second\n'
 3|  before-enter: rule "ask" held the line
 4|> 1  touch changed; printf 'held-first\n'; sleep 1.0; printf 'held-second\n'
 5|        ask
 6|  0  touch held; printf 'held-first\n'; sleep 1.0; printf 'held-second\n'
 7|        as you typed it
 8|  Enter or number run   Up/Down choose   Tab edit   Esc/Ctrl+C drop
```

```text
# screen capture: Ctrl+C at question, after Ctrl+C, 80 by 24, both arms and orders
 1|SEG1-ALPHA | SEG2-BETA
 2|$
```

```text
# screen capture: Ctrl+C at question, after SEG3 arrived before the next command, 80 by 24, both arms and orders
 1|SEG1-ALPHA | SEG2-BETA | SEG3-GAMMA
 2|$
```

No command ran at Ctrl+C;
the worker went on because `fish_preexec` did not fire.
Then the next command ran.

```text
# screen capture: Ctrl+C at question, during the next command, 80 by 24, both arms and orders
 1|SEG1-ALPHA | SEG2-BETA | SEG3-GAMMA
 2|$ printf 'cc-next-first\n'; sleep 1.0; printf 'cc-next-second\n'
 3|cc-next-first
```

```text
# screen capture: Ctrl+C at question, after the next command, worker ended at fish_preexec, 80 by 24
 1|SEG1-ALPHA | SEG2-BETA | SEG3-GAMMA
 2|$ printf 'cc-next-first\n'; sleep 1.0; printf 'cc-next-second\n'
 3|cc-next-first
 4|cc-next-second
 6|$
```

```text
# screen capture: Ctrl+C at question, after the next command, worker not ended, 80 by 24
 1|SEG1-ALPHA | SEG2-BETA | SEG3-GAMMA
 2|$ printf 'cc-next-first\n'; sleep 1.0; printf 'cc-next-second\n'
 3|cc-next-first
 4|cc-next-second
 5|SEG1-ALPHA | SEG2-BETA | SEG3-GAMMA | SEG4-DELTA
 6|$
```

No `held` or `changed` file existed;
history held only `printf 'cc-next-first\n'; sleep 1.0; printf 'cc-next-second\n'`.
Outcome:
Ctrl+C dropped the line and restored the prompt in both arms;
the worker went on for the same prompt;
right with the worker ended;
wrong and staying without it,
where row 5 of the next prompt held old segments.

### A line of several lines

Done:
typed `if true;` then `M-Enter`,
typed `touch typed; printf 'multi-first\n'; sleep 1.0; printf 'multi-second\n'` then `M-Enter`,
typed `end`,
with the planted delay on the check and rule `touch-typed-to-changed`;
`s1-in` before Enter,
`s2-in` while the final check ran,
`s3-in` after `multi-first` appeared,
`s4-in` after the next prompt appeared.

```text
# screen capture: multiline before Enter, 80 by 24, both arms and orders
 1|SEG1-ALPHA
 2|$ if true
 3|      touch typed; printf 'multi-first\n'; sleep 1.0; printf 'multi-second\n'
 4|  end
```

```text
# screen capture: multiline while the final check ran, 80 by 24, both arms and orders
 1|SEG1-ALPHA
 2|$ if true
 3|      touch typed; printf 'multi-first\n'; sleep 1.0; printf 'multi-second\n'
 4|  end
```

```text
# screen capture: multiline during command, 80 by 24, both arms and orders
 1|SEG1-ALPHA | SEG2-BETA
 2|$ if true
 3|      touch changed; printf 'multi-first\n'; sleep 1.0; printf 'multi-second\n'
 4|  end
 5|before-enter: you typed: if true
 6|touch typed; printf 'multi-first\n'; sleep 1.0; printf 'multi-second\n'
 7|end
 8|multi-first
```

```text
# screen capture: multiline after command, worker ended at fish_preexec, 80 by 24
 1|SEG1-ALPHA | SEG2-BETA
 2|$ if true
 3|      touch changed; printf 'multi-first\n'; sleep 1.0; printf 'multi-second\n'
 4|  end
 5|before-enter: you typed: if true
 6|touch typed; printf 'multi-first\n'; sleep 1.0; printf 'multi-second\n'
 7|end
 8|multi-first
 9|multi-second
11|$
```

The late-result capture with the worker ended was identical to that after-command capture.

```text
# screen capture: multiline after command, worker not ended, 80 by 24
 1|SEG1-ALPHA | SEG2-BETA
 2|$ if true
 3|      touch changed; printf 'multi-first\n'; sleep 1.0; printf 'multi-second\n'
 4|  end
 5|before-enter: you typed: if true
 6|touch typed; printf 'multi-first\n'; sleep 1.0; printf 'multi-second\n'
 7|end
 8|multi-first
 9|multi-second
10|SEG1-ALPHA | SEG2-BETA | SEG3-GAMMA
11|$
```

```text
# screen capture: multiline late result at new prompt, worker not ended, 80 by 24
 1|SEG1-ALPHA | SEG2-BETA
 2|$ if true
 3|      touch changed; printf 'multi-first\n'; sleep 1.0; printf 'multi-second\n'
 4|  end
 5|before-enter: you typed: if true
 6|touch typed; printf 'multi-first\n'; sleep 1.0; printf 'multi-second\n'
 7|end
 8|multi-first
 9|multi-second
10|SEG1-ALPHA | SEG2-BETA | SEG3-GAMMA | SEG4-DELTA
11|$
```

The whole command ran:
`touch changed` created `changed`,
not `typed`,
and `printf` printed `multi-first` and `multi-second`.
History held one entry,
whose `- cmd:` line was `if true\ntouch changed; printf 'multi-first\\n'; sleep 1.0; printf 'multi-second\\n'\nend`
with the newlines encoded in fish's history file.
Outcome:
the command and history were right in both arms;
the multiline display,
the rewritten line and the `before-enter` message stayed intact in both arms;
right with the worker ended;
wrong and staying without it,
where row 10 of the new prompt held old segments.

### Lines typed ahead: an extra check

Done:
pasted the lines `printf 'line-one\n'; sleep 1.0`,
`echo one >> $PROTO/ran.log`,
`echo two >> $PROTO/ran.log`
and `echo three >> $PROTO/ran.log`,
all in one literal `tmux send-keys -l` write with carriage returns between lines,
with the `before-enter` hook and signal repaint loaded;
`s1-in` before the paste,
`s2-in` during the first command,
`s4-in` after all lines had run.

```text
# screen capture: typed-ahead before paste, 80 by 24, both arms and orders
 1|SEG1-ALPHA
 2|$
```

```text
# screen capture: typed-ahead during first command, 80 by 24, both arms and orders
 1|SEG1-ALPHA
 2|$ printf 'line-one\n'; sleep 1.0
 3|line-one
```

```text
# screen capture: typed-ahead after the lines, worker ended at fish_preexec, 80 by 24
 1|SEG1-ALPHA
 2|$ printf 'line-one\n'; sleep 1.0
 3|line-one
 5|$ echo one >> $PROTO/ran.log
 7|$ echo two >> $PROTO/ran.log
 9|$ echo three >> $PROTO/ran.log
11|$
```

```text
# screen capture: typed-ahead after the lines, worker not ended, 80 by 24
 1|SEG1-ALPHA
 2|$ printf 'line-one\n'; sleep 1.0
 3|line-one
 4|SEG1-ALPHA | SEG2-BETA
 5|$ echo one >> $PROTO/ran.log
 6|SEG1-ALPHA | SEG2-BETA
 7|$ echo two >> $PROTO/ran.log
 8|SEG1-ALPHA | SEG2-BETA
 9|$ echo three >> $PROTO/ran.log
10|SEG1-ALPHA | SEG2-BETA
11|$
```

```text
# screen capture: typed-ahead late result at new prompt, worker not ended, 80 by 24
 1|SEG1-ALPHA
 2|$ printf 'line-one\n'; sleep 1.0
 3|line-one
 4|SEG1-ALPHA | SEG2-BETA
 5|$ echo one >> $PROTO/ran.log
 6|SEG1-ALPHA | SEG2-BETA
 7|$ echo two >> $PROTO/ran.log
 8|SEG1-ALPHA | SEG2-BETA
 9|$ echo three >> $PROTO/ran.log
10|SEG1-ALPHA | SEG2-BETA | SEG4-DELTA
11|$
```

`ran.log` held `one`,
`two` and `three` in both arms,
and history held all four pasted commands.
Outcome:
the pasted lines stayed separate commands in both arms;
right with the worker ended;
wrong and staying without it,
where every prompt after the first repeated the old prompt's segment row.
This extra check did not reproduce the recorded Enter-binding merge;
no positive control for that merge was run in this task,
and [the fish record][fish-record] holds the one that was.

## What breaks, and what mends

- A segment result that arrives while `before-enter check` runs,
  including while its question is up,
  is written and signaled but not painted yet.
  fish deferred the `SIGUSR1` handler until the check or question returned,
  then ran `commandline --function repaint` and painted the result on the prompt row
  before the command started,
  or immediately after a drop,
  edit or Ctrl+C.
  The screen during that window lacked the arrived segment,
  which is wrong for independent asynchronous display and mends itself;
  the question rows and the typed line were never overwritten or moved.
- With the worker ended by the `fish_preexec` cleanup beside `before-enter`'s own `fish_preexec` handler,
  every command ran as expected,
  history held the expected entry,
  `before-enter` rewrote,
  warned,
  asked,
  accepted edit and drop,
  and handled Ctrl+C at the question,
  and every next prompt had a clean blank reserved row.
  The late markers touched during the command and after it produced no further job writes.
- Without that end,
  the old prompt's jobs stayed alive and wrote `SEG3-GAMMA` during the command and `SEG4-DELTA` at the new prompt;
  the new prompt's reserved row showed the old prompt's whole segment row and stayed wrong
  until the next command started a new prompt,
  which showed the old results again because the results folder was shared.
  This is wrong and staying.
  In fish the late result did not land on the command's output rows in either arm,
  because fish defers the repaint while a foreground command runs;
  what ending the worker fixed was the stale new-prompt row and the jobs outliving the prompt.
- The worker went on after a dropped line,
  a line handed back for editing,
  and Ctrl+C at the question,
  because `fish_preexec` fires only when a command starts;
  `SEG3-GAMMA` appeared on the same prompt in the ended arm,
  and the first command after that killed the remaining job.
- Both loading orders wrote byte-identical screens for every case.
  The warning and rewrite messages printed at `fish_preexec`,
  the question and the cleanup all appeared in either order.
- The multiline command's display and the `before-enter` message did not collide with
  the prompt row or the command output in fish;
  this differs from the bash prototype where PS2 and the check overwrote typed rows.
- No other break of the command,
  the history,
  the question or the prompt row was found in the ended arm.

## What this says about the draft design

It confirms the draft design's fish section in [the draft design][draft]:
`fish_preexec` ends the worker and gives the next prompt its own results folder,
the signal handler's `commandline --function repaint` displays results while typing,
and the repaint from that handler does not merge lines typed ahead,
with the real `before-enter` hook loaded.
It adds one behavior for that section and for `What stays wrong`:
a result that arrives while `before-enter`'s check or question is running is not displayed
until the check or question returns,
then paints on the prompt row before the command starts.
The draft's fish section does not say that yet.

## Limits

- `tmux` capture shows what tmux 3.8a held in its screen buffer,
  not what OdyTTY draws.
  OdyTTY was not probed.
- Only fish 4.9.3,
  tmux 3.8a and `before-enter` 0.1.0-alpha.10 were run;
  other releases were not run.
- The prototype drew one fixed reserved row and a single joined segment line.
  It did not run the wrap layout,
  a change of window size,
  clear screen,
  a completion listing,
  history search,
  a wrapped typed line,
  or a bottom-row prompt;
  those are in [the fish record][fish-record] without `before-enter`.
- Segment jobs were small Python processes with made-up fixture text.
  No real prompt program,
  layout library,
  Unicode width count,
  configuration parser or rule engine was run for the prompt itself.
- The planted delay wrapper sleeps 0.5 seconds before the real `before-enter`.
  It was only a way to open a check window for `s2`.
- The driver read `fish_history` after the shell exited with Ctrl+D,
  so the history entry quoted is the file's own text.
- The typed-ahead extra had no positive control in this task;
  it checked the pair with `before-enter` loaded under the signal handler only.
- The container images and case folders were scratch;
  no file under `package/before-enter/` and no host shell configuration was changed,
  and nothing was installed on the host.
- No independent reviewer checked this record.

## Answer

Yes,
with the worker ended through `fish_preexec` beside `before-enter`'s own `fish_preexec` handler,
in either loading order,
each keeps working in full:
`before-enter` rewrote,
warned,
held and answered a line with run,
edit and drop,
handled Ctrl+C at the question,
and checked a line of several lines,
while each segment result repainted the prompt through `commandline --function repaint` from the `SIGUSR1` handler.
The prompt's work can be ended when a command starts:
the `fish_preexec` cleanup kills the prompt's jobs and rotates its results folder,
so no late result reaches the command's output or the next prompt,
and it stays alive when no command starts,
after a drop,
after an edit and after Ctrl+C at the question.
What breaks:
without that end,
the old prompt's jobs outlive the prompt and the shared results folder paints an old segment row on every new prompt,
wrong and staying;
with the end,
a result that arrives while `before-enter`'s check or question is up waits until that
check or question returns and then paints on the prompt row before the command starts,
so the check and question themselves stay intact,
which is the reading this run confirms against the brief's concern about a repaint drawing over the question in fish.

[planning]: ../bash-prompt-to-replace-starship.md
[draft]: ../async-prompt-a-shell-prompt-whose-segments-arrive-on-their-own.md
[fish-record]: repaint-of-a-prompt-in-fish-2026-12-20.md
