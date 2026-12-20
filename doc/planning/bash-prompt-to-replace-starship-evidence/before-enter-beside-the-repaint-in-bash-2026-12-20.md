# before-enter beside the repaint in bash: prototype evidence (2026-12-20)

Status on 2026-12-20T16:30:51-05:00:
unapproved and non-final.
This file records one throwaway prototype's answer to one design question;
it makes no recommendation and changes no configuration.
Done and checked by one Pi prototype run on 2026-12-20;
no second reviewer checked it.
Only the project declares work complete (rule `SGO`).
What is open:
the writer's anchor on a multi-line command,
the per-command cost of ending the writer through `PS0`,
and an OdyTTY check,
which was not run.

## Question

In bash,
with this repository's real `before-enter` hook loaded and a process of our own
painting the prompt's reserved rows as segment results arrive,
does each keep working in full,
can that process be ended when Enter runs a command,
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
The line editor is readline as bash ships it,
with a repaint of our own.

## What was done and checked

- Ran every case in a `podman run` container with one CPU,
  one GiB memory,
  process limit 128,
  `--blkio-weight=10`,
  `--rm`,
  a read-only root filesystem,
  a writable `/work` only,
  and `--network=none`.
- Base image:
  `docker.io/cachyos/cachyos-v4@sha256:101361e58cfcaf120f4901af3da4f60a6fabafe80833c642919909a86c286c69`.
- Built image:
  `localhost/before-enter-repaint-prototype:2026-12-20`,
  image ID `5c24716fb5f8c168f2da5c70d49a37b63b8ca81a2a4f1e1f8b06f755755c4484`,
  digest `sha256:fdc05f5464f9905d3974fbb5fc642a5dca085e1c15673175c858e19e37698f4a`.
  Its `Containerfile` is that base image plus `RUN pacman -Sy --noconfirm tmux`.
  The built image and its containers were removed after the cases.
- Inside the container:
  `bash 5.3.20-3`
  (`GNU bash, version 5.3.20(1)-release (x86_64-pc-linux-gnu)`),
  `readline 8.3.6-1.1`,
  `/usr/bin/bash` linked to `libreadline.so.8`,
  `tmux 3.8a`,
  `TERM=screen-256color`,
  and `python3` as the writer's runtime.
- `before-enter` version `0.1.0-alpha.10`,
  copied from the installed real program at
  `~/.local/share/monochromatic-dev/toolchain-global/cargo-monochromatic-before-enter/current/before-enter`,
  SHA-256 `17c4ec63b01b74df910f535049d81a3c2fd08a2c4392bc416cc9d06293dc0aee`.
  The hook was loaded with `eval "$(before-enter init bash)"`;
  its hook mark was `a567a6ae10307940`.
- Each case ran in its own container and its own detached 80 by 24 `tmux` session,
  with a throwaway `HOME`,
  `PS1='\n$ '` (one reserved row over the prompt row),
  and a fresh `tmux -L case` server.
  Keys went through `tmux send-keys`;
  screens were read with `tmux capture-pane -p`.
  Captures quote tmux screen cells,
  not OdyTTY rendering.
  Blank rows are omitted in excerpt blocks and their row numbers still show;
  `tmux capture-pane` trims trailing spaces.
- The writer is a Python process started from `.bashrc` in the background,
  with stdin from `/dev/null`,
  writing to the terminal on file descriptor 1.
  It polls the result folder every 10 ms and,
  when a result changes,
  writes one `os.write` sequence:
  save cursor,
  move up one reserved row,
  carriage return,
  the joined segment text,
  erase to end of line,
  restore cursor.
  Segment texts (`SEG1-ALPHA`,
  `SEG2-BETA`,
  `SEG3-GAMMA`,
  `SEG4-DELTA`) are made-up input fixtures,
  not another program's output.
  Command output in the captures (`out-first`,
  `rewritten-first`,
  `warned-first`,
  `held-first`,
  `multi-first`) came from the commands run in that shell.
- For the check window,
  a wrapper on `PATH` slept 0.5 s before executing the real `before-enter`;
  cases marked "planted delay" used it.
  Cases without it used the real program directly and spent their waiting time at the question.
- Every wrong-displaying case was left unrecovered until its capture to show whether the
  display mends itself or stays wrong;
  at the end `history -w` was typed and Enter pressed to read the history file.
  The history file lists the command bash stored (the rewritten line where a rewrite applied) plus `history -w`.

To end the writer at Enter,
`.bashrc` added this function and `PS0` append:

```bash
# prototype .bashrc: end the writer when a command starts
__prototype_end_writer() {
  local pid
  [[ -r "$RESULT_DIR/writer.pid" ]] || return 0
  IFS= read -r pid < "$RESULT_DIR/writer.pid" || [[ -n $pid ]] || return 0
  kill "$pid" 2>/dev/null || true
}
PS0+='$(__prototype_end_writer)'
```

The writer wrote its process number and a line end to `writer.pid` when it started.
`before-enter` loaded before or after that block in the two loading orders;
the results are in section `Both orders of loading the two hooks`.

## Prototype code

### The writer

```python
# prototype writer.py
#!/usr/bin/env python3
"""Prototype writer: paints prompt reserved rows as result files appear."""
import argparse
import os
import time


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument('--dir', required=True)
    parser.add_argument('--order', required=True)
    parser.add_argument('--rows', type=int, default=1)
    parser.add_argument('--sep', default=' | ')
    parser.add_argument('--pidfile', required=True)
    args = parser.parse_args()
    order = [p for p in args.order.split(',') if p]
    with open(args.pidfile, 'w', encoding='utf-8') as handle:
        handle.write(str(os.getpid()) + '\n')
    values = {}
    last = None
    while True:
        changed = False
        for segment_id in order:
            path = os.path.join(args.dir, segment_id)
            try:
                with open(path, encoding='utf-8') as handle:
                    value = handle.read().rstrip('\n')
            except FileNotFoundError:
                continue
            if values.get(segment_id) != value:
                values[segment_id] = value
                changed = True
        if changed:
            row = args.sep.join(values[i] for i in order if i in values)
            if row != last:
                sequence = '\x1b7'
                if args.rows:
                    sequence += '\x1b[%dA' % args.rows
                for index in range(args.rows):
                    line = row if index == 0 else ''
                    sequence += '\r' + line + '\x1b[K'
                    if index < args.rows - 1:
                        sequence += '\x1b[1B\r'
                sequence += '\x1b8'
                os.write(1, sequence.encode())
                last = row
        time.sleep(0.01)


if __name__ == '__main__':
    main()
```

### The planted-delay wrapper

```sh
# prototype slow-bin/before-enter: delay the real check by half a second
#!/bin/sh
sleep 0.5
exec /work/bin/before-enter "$@"
```

### The writer start in `.bashrc`

```bash
# prototype .bashrc: writer start
RESULT_DIR=/work/case/home/results
mkdir --parents "$RESULT_DIR"
set +m
python3 -B /work/keep/writer.py --dir "$RESULT_DIR" --order s1,s2,s3,s4 \
  --rows 1 --sep ' | ' --pidfile "$RESULT_DIR/writer.pid" </dev/null &
disown
set -m
```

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

```jsonc
// prototype rules/readheld.jsonc
{"rules":[{"name":"hold-readheld","when":"^readheld$","hold":true}]}
```

### Case start and screen read

```bash
# prototype case start inside the container
tmux -L case new-session -d -s main -x 80 -y 24 -c /work/case/work \
  'exec env -i HOME=/work/case/home TERM=screen-256color \
   PATH=/work/slow-bin:/usr/bin:/bin TMPDIR=/work/case/tmp \
   /usr/bin/bash --noprofile --rcfile /work/case/home/.bashrc -i'
tmux -L case send-keys -t main -l -- 'echo typed'
tmux -L case send-keys -t main Enter
tmux -L case capture-pane -p -t main
tmux -L case kill-server
```

Cases without the planted delay put `/work/bin` first on `PATH`.

### Result timing

- In run cases (no-rule,
  rewrite,
  warn,
  multiline),
  `s1` was written before Enter,
  `s2` 0.15 s after Enter,
  `s3` 0.40 s after the `during-check` capture,
  `s4` after the `after-command` capture,
  and a second 0.18 s wait followed before the late-result capture.
- In question cases,
  `s1` was written before Enter,
  `s2` after the question appeared,
  and later results were written after the answer,
  during the command,
  or after the next prompt,
  as the capture labels in each case state.

## Case results

### A line no rule touches

Done:
typed `printf 'out-first\n'; sleep 1.0; printf 'out-second\n'`,
with the planted delay on the check;

```text
# screen capture: no-rule before Enter, 80x24
 1|SEG1-ALPHA
 2|$ printf 'out-first\n'; sleep 1.0; printf 'out-second\n'
```

```text
# screen capture: no-rule while check ran, 80x24
 1|SEG1-ALPHA | SEG2-BETA
```

```text
# screen capture: no-rule during command, writer not ended, 80x24
 1|SEG1-ALPHA | SEG2-BETA
 2|$ printf 'out-first\n'; sleep 1.0; printf 'out-second\n'
 3|SEG1-ALPHA | SEG2-BETA | SEG3-GAMMA
```

```text
# screen capture: no-rule during command, writer ended at PS0, 80x24
 1|SEG1-ALPHA | SEG2-BETA
 2|$ printf 'out-first\n'; sleep 1.0; printf 'out-second\n'
 3|out-first
```

```text
# screen capture: no-rule after command, writer not ended, 80x24
 1|SEG1-ALPHA | SEG2-BETA
 2|$ printf 'out-first\n'; sleep 1.0; printf 'out-second\n'
 3|SEG1-ALPHA | SEG2-BETA | SEG3-GAMMA
 4|out-second
 6|$
```

```text
# screen capture: no-rule after command, writer ended at PS0, 80x24
 1|SEG1-ALPHA | SEG2-BETA
 2|$ printf 'out-first\n'; sleep 1.0; printf 'out-second\n'
 3|out-first
 4|out-second
 6|$
```

```text
# screen capture: no-rule new prompt with SEG4-DELTA, writer not ended, 80x24
 1|SEG1-ALPHA | SEG2-BETA
 2|$ printf 'out-first\n'; sleep 1.0; printf 'out-second\n'
 3|SEG1-ALPHA | SEG2-BETA | SEG3-GAMMA
 4|out-second
 5|SEG1-ALPHA | SEG2-BETA | SEG3-GAMMA | SEG4-DELTA
 6|$
```

```text
# screen capture: no-rule new prompt with SEG4-DELTA, writer ended at PS0, 80x24
 1|SEG1-ALPHA | SEG2-BETA
 2|$ printf 'out-first\n'; sleep 1.0; printf 'out-second\n'
 3|out-first
 4|out-second
 6|$
```

The command ran and history held `printf 'out-first\n'; sleep 1.0; printf 'out-second\n'` and `history -w`.
Outcome:
right with the writer ended,
wrong and staying without it.
Without the end,
`out-first` was overwritten by the `SEG1-ALPHA | SEG2-BETA | SEG3-GAMMA` row,
and a later `SEG4-DELTA` painted old segments on the new prompt's reserved row 5.
The new prompt itself was clean in both arms before `SEG4-DELTA` painted.

### A line a rule rewrites

Done:
typed `echo typed`,
rule `rewrite-echo`,
with the planted delay on the check;

```text
# screen capture: rewrite before Enter, 80x24
 1|SEG1-ALPHA
 2|$ echo typed
```

```text
# screen capture: rewrite while check ran, 80x24
 1|SEG1-ALPHA | SEG2-BETA
```

```text
# screen capture: rewrite during command, writer not ended, 80x24
 1|SEG1-ALPHA | SEG2-BETA
 2|before-enter: you typed: echo typed
 3|$ printf 'rewritten-first\n'; sleep 1.0; printf 'rewritten-second\n'
 4|SEG1-ALPHA | SEG2-BETA | SEG3-GAMMA
```

```text
# screen capture: rewrite during command, writer ended at PS0, 80x24
 1|SEG1-ALPHA | SEG2-BETA
 2|before-enter: you typed: echo typed
 3|$ printf 'rewritten-first\n'; sleep 1.0; printf 'rewritten-second\n'
 4|rewritten-first
```

```text
# screen capture: rewrite after command, writer not ended, 80x24
 1|SEG1-ALPHA | SEG2-BETA
 2|before-enter: you typed: echo typed
 3|$ printf 'rewritten-first\n'; sleep 1.0; printf 'rewritten-second\n'
 4|SEG1-ALPHA | SEG2-BETA | SEG3-GAMMA
 5|rewritten-second
 7|$
```

```text
# screen capture: rewrite after command, writer ended at PS0, 80x24
 1|SEG1-ALPHA | SEG2-BETA
 2|before-enter: you typed: echo typed
 3|$ printf 'rewritten-first\n'; sleep 1.0; printf 'rewritten-second\n'
 4|rewritten-first
 5|rewritten-second
 7|$
```

`printf 'rewritten-first\n'; sleep 1.0; printf 'rewritten-second\n'` ran,
`echo typed` did not;
history held that rewritten command and `history -w`.
Outcome:
right with the writer ended,
wrong and staying without it.
The rewritten row and its warning row survived;
the command's first output row 4 was replaced by segments without the end.

### A line a rule warns about

Done:
typed `touch warned; printf 'warned-first\n'; sleep 1.0; printf 'warned-second\n'`,
rule `warn-touch`,
with the planted delay on the check;

```text
# screen capture: warn before Enter, 80x24
 1|SEG1-ALPHA
 2|$ touch warned; printf 'warned-first\n'; sleep 1.0; printf 'warned-second\n'
```

```text
# screen capture: warn while check ran, 80x24
 1|SEG1-ALPHA | SEG2-BETA
```

```text
# screen capture: warn during command, writer not ended, 80x24
 1|SEG1-ALPHA | SEG2-BETA
 2|before-enter: rule "warn-touch": this command is warned about
 3|$ touch warned; printf 'warned-first\n'; sleep 1.0; printf 'warned-second\n'
 4|SEG1-ALPHA | SEG2-BETA | SEG3-GAMMA
```

```text
# screen capture: warn during command, writer ended at PS0, 80x24
 1|SEG1-ALPHA | SEG2-BETA
 2|before-enter: rule "warn-touch": this command is warned about
 3|$ touch warned; printf 'warned-first\n'; sleep 1.0; printf 'warned-second\n'
 4|warned-first
```

```text
# screen capture: warn after command, writer not ended, 80x24
 1|SEG1-ALPHA | SEG2-BETA
 2|before-enter: rule "warn-touch": this command is warned about
 3|$ touch warned; printf 'warned-first\n'; sleep 1.0; printf 'warned-second\n'
 4|SEG1-ALPHA | SEG2-BETA | SEG3-GAMMA
 5|warned-second
 7|$
```

```text
# screen capture: warn after command, writer ended at PS0, 80x24
 1|SEG1-ALPHA | SEG2-BETA
 2|before-enter: rule "warn-touch": this command is warned about
 3|$ touch warned; printf 'warned-first\n'; sleep 1.0; printf 'warned-second\n'
 4|warned-first
 5|warned-second
 7|$
```

The warning printed,
`touch warned` created the file `warned`,
and history held the typed command and `history -w`.
Outcome:
right with the writer ended,
wrong and staying without it.
The warning row and typed row survived;
the command's first output row 4 was replaced by segments without the end.

### A held line answered with run

Done:
typed `touch held; printf 'held-first\n'; sleep 1.0; printf 'held-second\n'`,
rule `ask` held it and offered `touch changed`;

```text
# screen capture: held line before Enter, 80x24
 1|SEG1-ALPHA
 2|$ touch held; printf 'held-first\n'; sleep 1.0; printf 'held-second\n'
```

```text
# screen capture: question up, with SEG2-BETA arriving, 80x24
 1|SEG1-ALPHA | SEG2-BETA
 3|  before-enter: rule "ask" held the line
 4|> 1  touch changed; printf 'held-first\n'; sleep 1.0; printf 'held-second\n'
 5|        ask
 6|  0  touch held; printf 'held-first\n'; sleep 1.0; printf 'held-second\n'
 7|        as you typed it
 8|  Enter or number run   Up/Down choose   Tab edit   Esc/Ctrl+C drop
```

The question rows 3 through 8 stayed intact while `SEG2-BETA` painted row 1.
The cursor stayed at row 2 column 0.
Pressed Enter to run the marked option.

```text
# screen capture: held line run during command, writer not ended, 80x24
 1|SEG1-ALPHA | SEG2-BETA
 2|$ touch changed; printf 'held-first\n'; sleep 1.0; printf 'held-second\n'
 3|SEG1-ALPHA | SEG2-BETA | SEG3-GAMMA
```

```text
# screen capture: held line run during command, writer ended at PS0, 80x24
 1|SEG1-ALPHA | SEG2-BETA
 2|$ touch changed; printf 'held-first\n'; sleep 1.0; printf 'held-second\n'
 3|held-first
```

```text
# screen capture: held line run after command, writer not ended, 80x24
 1|SEG1-ALPHA | SEG2-BETA
 2|$ touch changed; printf 'held-first\n'; sleep 1.0; printf 'held-second\n'
 3|SEG1-ALPHA | SEG2-BETA | SEG3-GAMMA
 4|held-second
 6|$
```

```text
# screen capture: held line run after command, writer ended at PS0, 80x24
 1|SEG1-ALPHA | SEG2-BETA
 2|$ touch changed; printf 'held-first\n'; sleep 1.0; printf 'held-second\n'
 3|held-first
 4|held-second
 6|$
```

`touch changed` ran and created the file `changed`,
not `held`;
history held the rewritten command and `history -w`.
Outcome:
the question and rewrite worked in both arms;
the screen was right with the writer ended and wrong and staying without it,
where row 3 replaced `held-first`.

### A held line handed back for edit

Done:
same typed line and rule;

```text
# screen capture: held line edit, question up, 80x24
 1|SEG1-ALPHA | SEG2-BETA
 3|  before-enter: rule "ask" held the line
 4|> 1  touch changed; printf 'held-first\n'; sleep 1.0; printf 'held-second\n'
 5|        ask
 6|  0  touch held; printf 'held-first\n'; sleep 1.0; printf 'held-second\n'
 7|        as you typed it
 8|  Enter or number run   Up/Down choose   Tab edit   Esc/Ctrl+C drop
```

Pressed Tab at the question.

```text
# screen capture: held line edit, after Tab, 80x24
 1|SEG1-ALPHA | SEG2-BETA
 2|$ touch changed; printf 'held-first\n'; sleep 1.0; printf 'held-second\n'
```

```text
# screen capture: held line edit, SEG3-GAMMA arrives before the next Enter, 80x24
 1|SEG1-ALPHA | SEG2-BETA | SEG3-GAMMA
 2|$ touch changed; printf 'held-first\n'; sleep 1.0; printf 'held-second\n'
```

No command ran at Tab;
the writer painted `SEG3-GAMMA` on the same prompt in both arms.
Pressed Enter to run the edited line,
then `SEG4-DELTA` arrived while the command ran.

```text
# screen capture: held line edit during command, writer not ended, 80x24
 1|SEG1-ALPHA | SEG2-BETA | SEG3-GAMMA
 2|$ touch changed; printf 'held-first\n'; sleep 1.0; printf 'held-second\n'
 3|SEG1-ALPHA | SEG2-BETA | SEG3-GAMMA | SEG4-DELTA
```

```text
# screen capture: held line edit during command, writer ended at PS0, 80x24
 1|SEG1-ALPHA | SEG2-BETA | SEG3-GAMMA
 2|$ touch changed; printf 'held-first\n'; sleep 1.0; printf 'held-second\n'
 3|held-first
```

```text
# screen capture: held line edit after command, writer not ended, 80x24
 1|SEG1-ALPHA | SEG2-BETA | SEG3-GAMMA
 2|$ touch changed; printf 'held-first\n'; sleep 1.0; printf 'held-second\n'
 3|SEG1-ALPHA | SEG2-BETA | SEG3-GAMMA | SEG4-DELTA
 4|held-second
 6|$
```

```text
# screen capture: held line edit after command, writer ended at PS0, 80x24
 1|SEG1-ALPHA | SEG2-BETA | SEG3-GAMMA
 2|$ touch changed; printf 'held-first\n'; sleep 1.0; printf 'held-second\n'
 3|held-first
 4|held-second
 6|$
```

The edited command ran and created `changed`;
history held the rewritten command and `history -w`.
Outcome:
edit kept the line at the prompt and the writer went on for that prompt in both arms;
the screen was right with the writer ended and wrong and staying without it,
where row 3 replaced `held-first`.

### A held line answered with drop

Done:
same typed line and rule;
pressed Escape at the question;

```text
# screen capture: held line drop, question up, 80x24
 1|SEG1-ALPHA | SEG2-BETA
 3|  before-enter: rule "ask" held the line
 4|> 1  touch changed; printf 'held-first\n'; sleep 1.0; printf 'held-second\n'
 5|        ask
 6|  0  touch held; printf 'held-first\n'; sleep 1.0; printf 'held-second\n'
 7|        as you typed it
 8|  Enter or number run   Up/Down choose   Tab edit   Esc/Ctrl+C drop
```

```text
# screen capture: held line drop, after Escape, 80x24
 1|SEG1-ALPHA | SEG2-BETA
 2|$
```

```text
# screen capture: held line drop, SEG3-GAMMA arrives before the next command, 80x24
 1|SEG1-ALPHA | SEG2-BETA | SEG3-GAMMA
 2|$
```

No command ran at Escape,
and `SEG3-GAMMA` painted row 1 in both arms.
Typed `history -w` at the empty prompt,
then `SEG4-DELTA` arrived while it ran.

```text
# screen capture: held line drop, history -w running, writer not ended, 80x24
 1|SEG1-ALPHA | SEG2-BETA | SEG3-GAMMA
 2|$ history -w
 3|SEG1-ALPHA | SEG2-BETA | SEG3-GAMMA | SEG4-DELTA
 4|$
```

```text
# screen capture: held line drop, history -w running, writer ended at PS0, 80x24
 1|SEG1-ALPHA | SEG2-BETA | SEG3-GAMMA
 2|$ history -w
 4|$
```

No `held` or `changed` file existed;
history held only `history -w`.
Outcome:
drop worked and the writer went on for the same prompt in both arms;
the next prompt was clean with the writer ended,
while without it `SEG4-DELTA` painted stale segments on the new prompt's reserved row 3.

### Ctrl+C at the question

Done:
same typed line and rule;
pressed Ctrl+C at the question;

```text
# screen capture: Ctrl+C at question, before the key, 80x24
 1|SEG1-ALPHA | SEG2-BETA
 3|  before-enter: rule "ask" held the line
 4|> 1  touch changed; printf 'held-first\n'; sleep 1.0; printf 'held-second\n'
 5|        ask
 6|  0  touch held; printf 'held-first\n'; sleep 1.0; printf 'held-second\n'
 7|        as you typed it
 8|  Enter or number run   Up/Down choose   Tab edit   Esc/Ctrl+C drop
```

```text
# screen capture: Ctrl+C at question, after Ctrl+C, 80x24
 1|SEG1-ALPHA | SEG2-BETA
 2|$
```

```text
# screen capture: Ctrl+C at question, SEG3-GAMMA arrives before the next command, 80x24
 1|SEG1-ALPHA | SEG2-BETA | SEG3-GAMMA
 2|$
```

No command ran at Ctrl+C,
and `SEG3-GAMMA` painted row 1 in both arms.
Typed `history -w`,
then `SEG4-DELTA` arrived while it ran.

```text
# screen capture: Ctrl+C at question, history -w running, writer not ended, 80x24
 1|SEG1-ALPHA | SEG2-BETA | SEG3-GAMMA
 2|$ history -w
 3|SEG1-ALPHA | SEG2-BETA | SEG3-GAMMA | SEG4-DELTA
 4|$
```

```text
# screen capture: Ctrl+C at question, history -w running, writer ended at PS0, 80x24
 1|SEG1-ALPHA | SEG2-BETA | SEG3-GAMMA
 2|$ history -w
 4|$
```

No `held` or `changed` file existed;
history held only `history -w`.
Outcome:
Ctrl+C dropped the line and restored the prompt in both arms;
the next prompt was clean with the writer ended,
while without it `SEG4-DELTA` painted stale segments on the new prompt's reserved row 3.

### A line of several lines

Done:
typed `if true; then`,
pressed Enter,
then `touch typed; printf 'multi-first\n'; sleep 1.0; printf 'multi-second\n'`,
pressed Enter,
then `fi`,
with the planted delay on the check and rule `touch-typed-to-changed`;

```text
# screen capture: multiline before the first Enter, 80x24
 1|SEG1-ALPHA
 2|$ if true; then
```

```text
# screen capture: multiline after the first Enter, at PS2, 80x24
 1|SEG1-ALPHA
 2|$ if true; then
 3|>
```

`SEG2-BETA` arrived while the PS2 prompt `>` was on row 3.

```text
# screen capture: multiline while PS2 was up, with SEG2-BETA, 80x24
 1|SEG1-ALPHA
 2|SEG1-ALPHA | SEG2-BETA
 3|>
```

The writer saved the cursor on row 3 and moved up one row to row 2,
replacing the displayed typed line `$ if true; then` with segments.

```text
# screen capture: multiline after the second Enter, check output, 80x24
 1|SEG1-ALPHA
 2|SEG1-ALPHA | SEG2-BETA
 3|before-enter: you typed: touch typed; printf 'multi-first\n'; sleep 1.0; printf
 4|'multi-second\n'
 5|> touch changed; printf 'multi-first\n'; sleep 1.0; printf 'multi-second\n'
 6|>
```

```text
# screen capture: multiline while the final check ran, with SEG3-GAMMA, 80x24
 1|SEG1-ALPHA
 2|SEG1-ALPHA | SEG2-BETA
 3|before-enter: you typed: touch typed; printf 'multi-first\n'; sleep 1.0; printf
 4|'multi-second\n'
 5|SEG1-ALPHA | SEG2-BETA | SEG3-GAMMA
```

The writer saved the cursor on row 6 and moved up to row 5,
replacing the displayed rewritten line `> touch changed; ...`.

```text
# screen capture: multiline during command, writer not ended, 80x24
 1|SEG1-ALPHA
 2|SEG1-ALPHA | SEG2-BETA
 3|before-enter: you typed: touch typed; printf 'multi-first\n'; sleep 1.0; printf
 4|'multi-second\n'
 5|SEG1-ALPHA | SEG2-BETA | SEG3-GAMMA
 6|> fi
 7|SEG1-ALPHA | SEG2-BETA | SEG3-GAMMA | SEG4-DELTA
```

```text
# screen capture: multiline during command, writer ended at PS0, 80x24
 1|SEG1-ALPHA
 2|SEG1-ALPHA | SEG2-BETA
 3|before-enter: you typed: touch typed; printf 'multi-first\n'; sleep 1.0; printf
 4|'multi-second\n'
 5|SEG1-ALPHA | SEG2-BETA | SEG3-GAMMA
 6|> fi
 7|multi-first
```

```text
# screen capture: multiline after command, writer not ended, 80x24
 1|SEG1-ALPHA
 2|SEG1-ALPHA | SEG2-BETA
 3|before-enter: you typed: touch typed; printf 'multi-first\n'; sleep 1.0; printf
 4|'multi-second\n'
 5|SEG1-ALPHA | SEG2-BETA | SEG3-GAMMA
 6|> fi
 7|SEG1-ALPHA | SEG2-BETA | SEG3-GAMMA | SEG4-DELTA
 8|multi-second
10|$
```

```text
# screen capture: multiline after command, writer ended at PS0, 80x24
 1|SEG1-ALPHA
 2|SEG1-ALPHA | SEG2-BETA
 3|before-enter: you typed: touch typed; printf 'multi-first\n'; sleep 1.0; printf
 4|'multi-second\n'
 5|SEG1-ALPHA | SEG2-BETA | SEG3-GAMMA
 6|> fi
 7|multi-first
 8|multi-second
10|$
```

The whole command ran:
`touch changed` created `changed`,
not `typed`,
and `printf` printed `multi-first` and `multi-second` in the ended arm.
History held one line,
`if true; then touch changed; printf 'multi-first\n'; sleep 1.0; printf 'multi-second\n'; fi`,
and `history -w`.
Outcome:
the command and history were right in both arms;
the screen was wrong and staying in both arms.
The two rows the writer painted during PS2 and during the final check stayed overwritten in
scrollback even with `PS0` ending the writer,
because no command had started yet when each Enter was pressed.
In the ended arm the writer did not run during the command,
so rows 7 and 8 held `multi-first` and `multi-second`;
without the end,
row 7 held stale segments and `multi-first` was lost.

## Ending the writer at Enter through PS0 beside the hook mark

Done:
ran the `ps0-flag` case with the planted delay,
the hook and the writer loaded,
and the `PS0` append shown in section `What was done and checked`,
in both loading orders.

Inside the command,
`__before_enter_at_prompt` was `0`;
at the next prompt a `bind -x` function recorded it as `1`.
With rule `hold-readheld` holding the line `readheld`,
`read -e -p 'read> ' reply` accepted `readheld` without a question,
so the same flag still skipped Enter at the read prompt.

```text
# screen capture: ps0 flag before command, 80x24
 1|SEG1-ALPHA
 2|$ echo flag=$__before_enter_at_prompt; sleep 0.8; echo end
```

```text
# screen capture: ps0 flag during command, 80x24
 1|SEG1-ALPHA | SEG2-BETA
 2|$ echo flag=$__before_enter_at_prompt; sleep 0.8; echo end
 3|flag=0
```

```text
# screen capture: ps0 flag after command, 80x24
 1|SEG1-ALPHA | SEG2-BETA
 2|$ echo flag=$__before_enter_at_prompt; sleep 0.8; echo end
 3|flag=0
 4|end
 6|$
```

```text
# screen capture: ps0 flag new prompt with SEG4-DELTA, 80x24
 1|SEG1-ALPHA | SEG2-BETA
 2|$ echo flag=$__before_enter_at_prompt; sleep 0.8; echo end
 3|flag=0
 4|end
 6|$
```

```text
# screen capture: ps0 flag at read -e prompt, 80x24
 1|SEG1-ALPHA | SEG2-BETA
 2|$ echo flag=$__before_enter_at_prompt; sleep 0.8; echo end
 3|flag=0
 4|end
 6|$ read -e -p 'read> ' reply
 7|read>
```

```text
# screen capture: ps0 flag after readheld at read -e, 80x24
 1|SEG1-ALPHA | SEG2-BETA
 2|$ echo flag=$__before_enter_at_prompt; sleep 0.8; echo end
 3|flag=0
 4|end
 6|$ read -e -p 'read> ' reply
 7|read> readheld
 9|$
```

```text
# screen capture: ps0 flag after reply was printed, 80x24
 1|SEG1-ALPHA | SEG2-BETA
 2|$ echo flag=$__before_enter_at_prompt; sleep 0.8; echo end
 3|flag=0
 4|end
 6|$ read -e -p 'read> ' reply
 7|read> readheld
 9|$ printf 'reply=%s\n' "$reply"
10|reply=readheld
12|$
```

The history file held the `echo`,
`read -e` and `printf` lines and `history -w`;
the `readheld` input was not in history.
Outcome:
right.
`SEG4-DELTA` written after the command returned to a new prompt painted nothing,
so the writer was over for that prompt;
the hook's own flag read `0` inside the command and `1` at the next prompt,
and a held-line rule did not fire at `read -e`.

The `$?` check,
with `PS0` ending the writer,
typed `false`,
then `echo status=$?`,
then `echo literal-dollar=$?`:

```text
# screen capture: exit status with PS0 writer end, 80x24
 2|$ false
 4|$ echo status=$?
 5|status=1
 7|$ echo literal-dollar=$?
 8|literal-dollar=0
10|$
```

The same captures came without `PS0` ending the writer,
so the `PS0` command substitution did not replace `$?` from the previous command.

Cost per command,
measured inside the container with the hook loaded and `PS0` ending the writer beside the hook's own arithmetic mark,
alternating two arms in six rounds,
200 `:` commands per arm:

```text
# measurement: PS0 writer end against hook mark alone, 1 CPU container
round 1  order A B  A 0.440 s  B 0.542 s  ratio 1.23
round 2  order B A  B 0.544 s  A 0.424 s  ratio 1.28
round 3  order A B  A 0.451 s  B 0.544 s  ratio 1.21
round 4  order B A  B 0.535 s  A 0.440 s  ratio 1.22
round 5  order A B  A 0.469 s  B 0.536 s  ratio 1.14
round 6  order B A  B 0.551 s  A 0.452 s  ratio 1.22
range of B over A: 1.14 to 1.28; middle 1.22
per command: A 2.12 to 2.34 ms, B 2.68 to 2.75 ms
```

Arm A had the hook's own `PS0` arithmetic mark alone;
arm B added `PS0+='$(__prototype_end_writer)'`.
The command substitution forks a subshell and runs the function for every command.
The difference was about 0.34 to 0.60 ms per command in this container,
with the range from the six alternating rounds in the measurement block of this section.
A Python script opened a pseudo-terminal for each arm,
typed 200 `:` lines and a final marker,
and timed from the first write until the marker appeared.

## Both orders of loading the two hooks

Done:
every case in section `Case results` was run twice:
once with the writer start and `PS0` append before `eval "$(before-enter init bash)"`,
and once with `eval "$(before-enter init bash)"` before the writer start and `PS0` append.
Every capture and history file was byte-identical between the two orders.
Outcome:
right in both orders.
The hook's own `PS0` mark was present in the final `PS0` string either way.
The hook's Enter bindings did not depend on our block,
which changed no Enter binding.
So the README's order (its `eval` line last) was not needed for this pair,
and did not break the other order.

## What breaks, and what mends

- Without the writer ended at Enter,
  a result that arrives during a command's output overwrites the row where the cursor was
  and loses that output row for good.
  The lost row stays in scrollback;
  the next prompt is clean but the damage is permanent.
  This happened in every command case as the control.
- Without the writer ended at Enter,
  a result that arrives on the new prompt paints old segment values on its reserved row;
  the next prompt is clean again,
  and the stale row stays in scrollback.
- With the writer ended through `PS0`,
  late results during the command do not paint,
  and the new prompt stays clean.
  The command output and the new prompt were right in every single-line command case.
- On a multi-line command,
  the writer is still alive during the PS2 continuation prompt and during the final check,
  because `PS0` only expands after the complete command is accepted.
  The cursor is then on a PS2 row,
  so the writer's move up one row overwrites the row over the PS2 row,
  which is a typed or rewritten line rather than the reserved first row.
  This was wrong and staying in both arms,
  even with the writer ended at the command through `PS0`.
- During the `bind -x` check,
  bash cleared the typed row on the screen and left the cursor on the prompt row;
  the writer's move up stayed on the reserved row and did not detach the first line.
  During a held question,
  `before-enter` drew its question on the rows under the cursor and restored the cursor to the prompt row;
  a segment result painted row 1 while the question was up and the question rows stayed intact.
  A forced redisplay through `bind -x` returning 124 detached the painted line in [the repaint record][repaint],
  but the check here returned 0 and neither the check nor `redraw-current-line` detached it.
- A result that arrives after a held line was handed back for editing or dropped,
  or after Ctrl+C at the question,
  painted on the same prompt in both arms because no command ran and `PS0` did not expand.
  The writer must go on in those cases,
  and it did.
- The check through `PS0` costs a command substitution per command,
  about 0.34 to 0.60 ms extra in this container,
  and did not change `$?`.

## Limits

- `tmux` capture shows what tmux 3.8a held in its screen buffer,
  not what OdyTTY draws.
  OdyTTY was not probed.
- Only bash 5.3.20-3 linked to system readline 8.3.6-1.1 was run.
  Other bash or readline releases and the bundled readline were not run.
- The writer polls result files every 10 ms and writes one `os.write` call per paint.
  It does not handle `SIGWINCH` itself,
  and its relative move up assumes one reserved row and the cursor on the prompt row.
- The writer wrote its process number to `writer.pid` at startup;
  the `PS0` function returns without killing if the file is missing.
  A command pressed before the writer wrote that file was not tested.
- Segment results arrived in the order of the result files.
  A result arriving before an earlier segment was not tested.
- The prototype did not rerun clear screen,
  completion listing,
  history search,
  a wrapped typed line,
  or a changed window size;
  those cases are in [the repaint record][repaint].
- The prototype did not test vi mode,
  `BEFORE_ENTER=off`,
  or a question that does not fit the screen.
- No independent reviewer checked this record,
  and no OdyTTY run was made.

## Answer

Yes,
with one reserved row and a writer that anchors to a cursor on the prompt row:
with the real `before-enter` hook and the writer both loaded,
each works in full for single-line commands.
The hook rewrote,
warned,
asked and dropped as before,
and the writer painted the reserved first row while the user typed,
while the check ran,
while a question was up,
and while a command's output was not yet printing.
The question survived segment paints because the question is drawn under the cursor and the
writer saves and restores the cursor above it.

The writer can be ended when Enter runs a command through a `PS0` command substitution beside
the hook's own `PS0` mark,
in either loading order:
inside the command it is dead,
so a late result does not land on output;
it stays alive for a line handed back for editing,
a dropped line,
and Ctrl+C at the question,
because no command runs and `PS0` is not expanded.
The command substitution costs about 0.34 to 0.60 ms per command in this container and did not change `$?`.

What breaks:
without that end,
every late result paints on the command's output row or on the next prompt and stays in scrollback;
and on a multi-line command the writer is still alive during PS2 and the final check,
where the cursor is on a PS2 row,
so its relative move up overwrites a typed or rewritten line instead of the reserved first row.
That multi-line damage happens with and without the `PS0` end,
because no command has started yet.

[planning]: ../bash-prompt-to-replace-starship.md
[repaint]: repaint-of-a-prompts-first-line-under-plain-readline-2026-12-20.md
