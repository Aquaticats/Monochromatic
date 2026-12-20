# Repaint of a prompt's first line under plain readline (2026-12-20)

State on 2026-12-20T10:12:00-05:00:
unapproved and non-final.
This file records one throwaway prototype's answer to one design question;
it makes no recommendation and changes no configuration.
Only the project declares work complete (rule `SGO`).

## Question

In bash with readline kept,
can a process other than bash repaint the first line of a two-line prompt,
one segment at a time and each segment whenever its own result arrives,
while readline waits on the second line and while the user types,
and what breaks it?

The owner's requirements in [the prompt planning record][planning],
section `What the owner requires`,
accept a broken display for asynchronous rendering,
require independent asynchronous segments,
keep bash,
and expect a segment that does not fit to move as a whole.

## What was done and checked

- Ran a prototype in a container with `podman run` limits of one CPU,
  one GiB of memory,
  a process limit,
  and `--rm`,
  on image `docker.io/cachyos/cachyos-v4:latest`
  with image ID `0ea3e31874ba3bbdb924f792f5bbd4499b315e454b1d05984966fe8b49021c8d`.
- Recorded inside the container:
  `bash 5.3.20-3` with `GNU bash, version 5.3.20(1)-release (x86_64-pc-linux-gnu)`,
  `readline 8.3.6-1.1`,
  `/usr/bin/bash` linked to `libreadline.so.8`,
  `tmux 3.8_a-1.1` (`tmux 3.8a`),
  and `TERM=screen-256color`.
- Started each case in its own tmux server and pane,
  with a throwaway `HOME`,
  a two-line `PS1`,
  and a background Python writer or direct per-segment writers.
- Sent keys with `tmux send-keys` and read the screen with `tmux capture-pane -p`,
  plus the pane cursor from `tmux display-message`.
- Quoted every screen excerpt in this file from those captures,
  not from an expectation.
  Blank rows are omitted from excerpt blocks and their row numbers still show.
  `tmux capture-pane` trims trailing spaces,
  so the prompt `PS1='\n$ '` appears as `$` in captures.
- Took every sample segment text as a made-up input fixture,
  not as another program's output.
  Command output in the captures (`seq 1 20`,
  `echo done`,
  the `out-$i` loop) came from real commands run in that shell.
- Touched no host shell file,
  installed nothing on the host,
  and ran no interactive shell in the owner's session.
- Left no live prototype process or tmux session after each case;
  the container was created and removed by this run.
- Checked the source reading in [the readline evidence file][readline-evidence] against the captures:
  normal redisplay did not touch the first line,
  a resize redrew the last prompt line,
  a forced redisplay reprinted the cached prompt prefix,
  and Ctrl+L cleared the screen and redrew the last prompt line.
  Our blank newline prefix made a forced redisplay shift the prompt row down
  instead of restoring stale first-line text;
  a prefix holding placeholder text would reprint that placeholder.
- Who wrote and checked:
  this Pi run wrote and checked this file;
  no second reviewer or independent check ran.

## Limits

- `tmux` capture shows what tmux 3.8a held in its screen buffer,
  not what OdyTTY 0.17.5 draws.
  OdyTTY was not probed.
  tmux supports the DEC save and restore (`\x1b7` and `\x1b8`) and CSI cursor moves used here;
  another terminal may differ on those,
  on autowrap,
  on reflow,
  or on resize.
- Only bash 5.3.20-3 linked to system readline 8.3.6-1.1 was run.
  Other bash or readline releases and the bundled readline were not run.
- The writer polls result files every 10 ms and recomputes width on each paint.
  It does not handle `SIGWINCH` itself,
  so a resize without a new segment result left the old first line in place.
- Each writer wrote its repaint in one `os.write` call.
  Concurrent keystroke echoes during that write were not stress-tested;
  no interleaving was seen in the runs recorded here.
- Segment results arrived in configured order.
  A result arriving before an earlier segment was not tested;
  the single writer renders known values in configured order.
- The before-enter hook was not run.
  The `bind -x` test used a synthetic function returning 124 as a stand-in.
- The question "whether a process other than bash can repaint" was tested with a Python process on the same pty,
  not with a shell function or a replacement line editor.

## Prototype code

The single-writer shape:
a Python process polls result files,
computes the first-line layout,
saves the cursor,
moves up reserved rows,
paints each row with erase-to-end-of-line,
and restores the cursor.

```python
# prototype writer.py
#!/usr/bin/env python3
"""Prototype: a non-bash process repaints reserved rows above readline's prompt."""
import argparse
import os
import time


def terminal_width():
    try:
        return os.get_terminal_size(1).columns
    except OSError:
        return 80


def layout_single(texts, sep, width):
    return [sep.join(texts)]


def layout_wrap(texts, sep, width):
    limit = max(1, width - 1)
    rows = []
    current = ''
    for text in texts:
        text = text.replace('\n', ' ')
        if not current:
            current = text
        elif len(current) + len(sep) + len(text) <= limit:
            current = current + sep + text
        else:
            rows.append(current)
            current = text
    if current or not rows:
        rows.append(current)
    return rows


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument('--dir', required=True)
    parser.add_argument('--order', required=True)
    parser.add_argument('--rows', type=int, default=1)
    parser.add_argument('--layout', choices=['single', 'wrap'], default='single')
    parser.add_argument('--sep', default=' | ')
    parser.add_argument('--paint-extra', action='store_true')
    args = parser.parse_args()

    order = [part for part in args.order.split(',') if part]
    values = {}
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
            texts = [values[segment_id] for segment_id in order if segment_id in values]
            width = terminal_width()
            if args.layout == 'single':
                rows = layout_single(texts, args.sep, width)
            else:
                rows = layout_wrap(texts, args.sep, width)
            count = max(args.rows, len(rows)) if args.paint_extra else args.rows
            if not args.paint_extra and len(rows) > count:
                rows = rows[:count]
            sequence = '\x1b7'
            if count:
                sequence += '\x1b[%dA' % count
            for index in range(count):
                row = rows[index] if index < len(rows) else ''
                if args.layout == 'wrap':
                    row = row[:max(0, width - 1)]
                sequence += '\r' + row + '\x1b[K'
                if index < count - 1:
                    sequence += '\x1b[1B\r'
            sequence += '\x1b8'
            os.write(1, sequence.encode())
        if os.path.exists(os.path.join(args.dir, 'quit')):
            break
        time.sleep(0.01)


if __name__ == '__main__':
    main()
```

The direct per-segment shape:
each segment process writes its own fixed column with the same save and restore.

```python
# prototype direct_writer.py
#!/usr/bin/env python3
"""Prototype: one process per segment writes its own fixed column on row 1."""
import argparse
import os
import time


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument('--dir', required=True)
    parser.add_argument('--delay', type=float, required=True)
    parser.add_argument('--col', type=int, required=True)
    parser.add_argument('--text', required=True)
    args = parser.parse_args()
    while not os.path.exists(os.path.join(args.dir, 'go')):
        time.sleep(0.01)
    time.sleep(args.delay)
    move = '' if args.col == 0 else '\x1b[%dC' % args.col
    sequence = '\x1b7\x1b[1A\r' + move + args.text + '\x1b8'
    os.write(1, sequence.encode())


if __name__ == '__main__':
    main()
```

A minimal throwaway `HOME/.bashrc` for the single-writer shape,
showing the two-line `PS1`,
background segment jobs,
and `disown -a` so job-completion notices did not print on the pane:

```bash
# /work/home/.bashrc: two-line prompt and background segment results
PS1='\n$ '
RESULT_DIR=/work/results
mkdir --parents "$RESULT_DIR"
set +m
python3 /work/writer.py \
  --dir "$RESULT_DIR" --order s1,s2,s3 --rows 1 --layout single --sep ' | ' &
seg() {
  local id=$1 delay=$2 text=$3
  ( while [ ! -e "$RESULT_DIR/go" ]; do sleep 0.01; done
    sleep "$delay"
    printf '%s' "$text" > "$RESULT_DIR/$id.tmp"
    mv "$RESULT_DIR/$id.tmp" "$RESULT_DIR/$id"
  ) &
}
seg s1 0.6 'CLOCK 12:00'
seg s2 1.1 'GIT main'
seg s3 1.6 'USER me'
disown -a
set -m
```

The commands that started one pane and read its screen:

```bash
# commands run inside the container with /work holding the scripts and HOME
tmux -L case new-session -d -s main -x 80 -y 24 \
  -c /work/work \
  'exec env -i HOME=/work/home TERM=screen-256color PATH=/usr/bin:/bin \
   bash --noprofile --rcfile /work/home/.bashrc -i'
touch "$RESULT_DIR/go"
tmux -L case capture-pane -p -t main
tmux -L case send-keys -t main -l 'echo hello'
tmux -L case capture-pane -p -t main
tmux -L case kill-server
```

For each case in section `Case results`,
`PS1` starts with one `\n` per reserved row,
so `PS1='\n$ '` reserves one first-line row above the `$ ` prompt row,
and `PS1='\n\n$ '` reserves two.
`tmux capture-pane` row numbers in the captures are one-based screen rows.
Every wrong case was followed by Ctrl+U,
typing `true`,
and Enter to read the next prompt,
except where a case states its own recovery.

## Case results

### Segments finishing at different times while typing

Done:
80 by 24 pane,
`PS1='\n$ '`,
one reserved row,
single layout with separator ` | `,
and segments at 0.6,
1.1 and 1.6 s after `go`.
Typed `echo `,
`hel`,
`lo`,
and ` world` at 0.10,
0.35,
0.70 and 1.20 s.
Each segment painted when its result file appeared.

```text
# screen capture: segments-typing, 80x24
initial:
 2|$
after s1, t+0.70:
 1|CLOCK 12:00
 2|$ echo hel
after s2, t+1.20:
 1|CLOCK 12:00 | GIT main
 2|$ echo hello
after s3, t+1.69:
 1|CLOCK 12:00 | GIT main | USER me
 2|$ echo hello world
after a later key:
 1|CLOCK 12:00 | GIT main | USER me
 2|$ echo hello world!
```

Outcome:
right.
Each segment appeared on its own arrival,
without disturbing the typed line or its cursor,
and typing continued afterward.
No mending was needed.

### Direct per-segment writers at fixed columns

Done:
80 by 24 pane,
`PS1='\n$ '`,
one Python process per segment with no shared writer.
Two writers fired at 0.6 s at columns 0 and 14;
the third fired at 1.2 s at column 26.
Typed `echo typed` at 0.20 s and `!` at 1.45 s.

```text
# screen capture: direct-segment-writers, 80x24
after two simultaneous writers, t+0.70:
 1|CLOCK 12:00   GIT main
 2|$ echo typed
after the third writer, t+1.30:
 1|CLOCK 12:00   GIT main    USER me
 2|$ echo typed
after a later key:
 1|CLOCK 12:00   GIT main    USER me
 2|$ echo typed!
```

Outcome:
right for fixed precomputed columns.
The two simultaneous writers did not garble each other in this run,
because each wrote one escape sequence in one `os.write` call.
This shape has no layout owner:
columns must be chosen in advance,
and a segment cannot move to another row or respond to width changes without one process recomputing columns.

### A segment finishing after Enter and after the next prompt

Done:
80 by 24 pane,
`PS1='\n$ '`,
one reserved row.
s1 finished at 0.5 s with `OLD-SEGMENT`;
s2 finished at 1.6 s with `LATE-OLD`.
Typed `echo done`,
pressed Enter at 0.65 s,
waited for the new prompt,
then typed `x`.
Then Ctrl+U,
`true`,
and Enter for the next prompt.

```text
# screen capture: segment-after-enter-new-prompt, 80x24
after s1, t+0.59:
 1|OLD-SEGMENT
 2|$ echo done
after Enter, new prompt, t+0.85:
 1|OLD-SEGMENT
 2|$ echo done
 3|done
 5|$
late old segment, t+1.68:
 1|OLD-SEGMENT
 2|$ echo done
 3|done
 4|OLD-SEGMENT | LATE-OLD
 5|$
after typing x:
 1|OLD-SEGMENT
 2|$ echo done
 3|done
 4|OLD-SEGMENT | LATE-OLD
 5|$ x
next prompt after recovery:
 1|OLD-SEGMENT
 2|$ echo done
 3|done
 4|OLD-SEGMENT | LATE-OLD
 5|$ true
 7|$
```

Outcome:
wrong,
and mending at the next prompt.
The old writer kept its values and painted both old segments on the new prompt's first line at row 4,
above its prompt row 5.
Typing still worked on row 5.
At the next prompt,
rows 6 and 7 held a clean blank first line and `$`;
the stale row 4 stayed in scrollback.
A per-prompt design would have to cancel or clear the old writer
and anchor it to the new prompt.

### A segment finishing while a command prints output

Done:
80 by 24 pane,
`PS1='\n$ '`,
s1 at 0.5 s (`BEFORE`) and s2 at 1.0 s (`DURING-OUTPUT`).
Typed `for i in 1 2 3 4 5 6; do echo out-$i; sleep 0.2; done`,
then Enter at 0.66 s.

```text
# screen capture: segment-during-command-output, 80x24
after s1:
 1|BEFORE
 2|$
after s2 arrived while command prints, t+1.10:
 1|BEFORE
 2|$ for i in 1 2 3 4 5 6; do echo out-$i; sleep 0.2; done
 3|out-1
 4|BEFORE | DURING-OUTPUT
 5|out-3
while command still prints, t+1.35:
 1|BEFORE
 2|$ for i in 1 2 3 4 5 6; do echo out-$i; sleep 0.2; done
 3|out-1
 4|BEFORE | DURING-OUTPUT
 5|out-3
 6|out-4
after command returned to prompt, t+2.11:
 1|BEFORE
 2|$ for i in 1 2 3 4 5 6; do echo out-$i; sleep 0.2; done
 3|out-1
 4|BEFORE | DURING-OUTPUT
 5|out-3
 6|out-4
 7|out-5
 8|out-6
10|$
next prompt after recovery:
 1|BEFORE
 2|$ for i in 1 2 3 4 5 6; do echo out-$i; sleep 0.2; done
 3|out-1
 4|BEFORE | DURING-OUTPUT
 5|out-3
 6|out-4
 7|out-5
 8|out-6
10|$ true
12|$
```

Outcome:
wrong,
and mending at the next prompt.
The writer anchored to the cursor on the output stream,
moved up one row,
and replaced `out-2` with the old first line plus the late segment.
Output continued below it,
so `out-2` was lost permanently.
At the next prompt,
rows 11 and 12 held a clean blank first line and `$`;
the changed output row stayed in scrollback.

### Clear screen (Ctrl+L)

Done:
80 by 24 pane,
`PS1='\n$ '`,
s1 at 0.5 s (`LEFT`) and s2 at 1.2 s (`RIGHT`).
Pressed Ctrl+L at 0.70 s.

```text
# screen capture: clear-screen, 80x24
after s1, t+0.59:
 1|LEFT
 2|$
after Ctrl+L, t+0.82:
 2|$
after s2 arrived, t+1.29:
 1|LEFT | RIGHT
 2|$
next prompt after recovery:
 1|LEFT | RIGHT
 2|$ true
 4|$
```

Outcome:
wrong and mending itself.
Ctrl+L cleared the screen and readline redrew only its last prompt line at row 2,
so the first line vanished while row 2 kept `$`.
When s2 arrived,
the writer repainted row 1 with all known segments,
restoring `LEFT | RIGHT`.
Without another segment result,
row 1 would stay blank until the next prompt.
The next prompt also had a clean blank first line at row 3 and `$` at row 4,
with the old first line left in scrollback.

### Completion listing (Tab twice)

Done:
80 by 24 pane,
`PS1='\n$ '`,
working directory holding `alpha-1` through `alpha-8`,
s1 at 0.4 s (`LEFT`) and s2 at 1.4 s (`RIGHT`).
Typed `ls alpha-` at 0.70 s and pressed Tab at 0.80 s and 0.95 s.
With this bash and readline,
a prefix that still extended needed a further Tab before the list appeared;
typing the full common prefix `ls alpha-` and two Tabs listed the matches.

```text
# screen capture: completion-listing, 80x24
after s1:
 1|LEFT
 2|$
after Tab twice, t+1.07:
 1|LEFT
 2|$ ls alpha-
 3|alpha-1  alpha-2  alpha-3  alpha-4  alpha-5  alpha-6  alpha-7  alpha-8
 5|$ ls alpha-
after s2 while listing shown, t+1.50:
 1|LEFT
 2|$ ls alpha-
 3|alpha-1  alpha-2  alpha-3  alpha-4  alpha-5  alpha-6  alpha-7  alpha-8
 4|LEFT | RIGHT
 5|$ ls alpha-
next prompt after recovery:
 1|LEFT
 2|$ ls alpha-
 3|alpha-1  alpha-2  alpha-3  alpha-4  alpha-5  alpha-6  alpha-7  alpha-8
 4|LEFT | RIGHT
 5|$ true
 7|$
```

Outcome:
wrong and mending itself.
The listing made readline reprint its multiline prompt:
old first line `LEFT` stayed at row 1 above old prompt row 2,
the list sat at row 3,
row 4 was the blank reserved row,
and the redrawn prompt sat at row 5.
The current prompt at row 5 had no first-line text until s2 arrived,
then row 4 gained `LEFT | RIGHT` directly above it,
correctly attached again.
At the next prompt,
rows 6 and 7 held a clean blank first line and `$`;
old rows stayed in scrollback.

### History search (Ctrl+R)

Done:
80 by 24 pane,
`PS1='\n$ '`,
two history entries `echo history-target-one` and `echo another-entry`,
s1 at 0.4 s (`LEFT`) and s2 at 1.4 s (`RIGHT`).
Pressed Ctrl+R at 0.60 s and typed `target`.

```text
# screen capture: history-search, 80x24
during reverse search, t+0.78:
 1|LEFT
 2|(reverse-i-search)`target': echo history-target-one
after s2 during reverse search, t+1.50:
 1|LEFT | RIGHT
 2|(reverse-i-search)`target': echo history-target-one
after accepting search, t+1.72:
 1|LEFT | RIGHT
 2|$ echo history-target-one
 3|history-target-one
 5|$
next prompt after recovery:
 1|LEFT | RIGHT
 2|$ echo history-target-one
 3|history-target-one
 5|$ true
 7|$
```

Outcome:
right.
History search replaced only row 2 with the search prompt and match,
and the writer repainted row 1 when s2 arrived without disturbing it.
Accepting the search with Enter executed the found command,
and the new prompt at rows 4 and 5 had a blank first line and `$`.
No break appeared in this case.

### A typed line long enough to wrap

Done:
80 by 24 pane,
`PS1='\n$ '`,
s1 at 0.4 s (`LEFT`) and s2 at 1.5 s (`LATE-SEGMENT`).
Typed `echo ` plus 90 `x` characters at 0.50 s,
so the cursor moved to the continuation row 3.
Pressed Ctrl+U at 1.70 s.

```text
# screen capture: long-typed-line-wrap, 80x24
after s1:
 1|LEFT
 2|$
after typing a wrapped line, t+0.65:
 1|LEFT
 2|$ echo xxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxx
 3|xxxxxxxxxxxxxxxxx
after s2 with cursor on wrapped row, t+1.59:
 1|LEFT
 2|LEFT | LATE-SEGMENT
 3|xxxxxxxxxxxxxxxxx
after Ctrl+U clears line, t+1.82:
 1|LEFT
 2|$
next prompt after recovery:
 1|LEFT
 2|$ true
 4|$
```

Outcome:
wrong,
and mending at Ctrl+U and at the next prompt.
The writer saved the cursor on continuation row 3,
moved up one row to the prompt row 2,
and painted `LEFT | LATE-SEGMENT` over the start of the typed line instead of row 1.
The cursor stayed on row 3.
Ctrl+U cleared the line and readline redrew `$` at row 2,
erasing the misplaced segment text;
row 1 still held only `LEFT`,
so `LATE-SEGMENT` disappeared from the display.
The next prompt had a clean blank first line at row 3 and `$` at row 4.

### Multi-line command (PS2 continuation)

Done:
80 by 24 pane,
`PS1='\n$ '`,
s1 at 0.4 s (`LEFT`) and s2 at 1.2 s (`LATE-SEGMENT`).
Typed `echo "one`,
pressed Enter at 0.60 s to reach the PS2 continuation prompt at row 3,
then typed `two"` and pressed Enter after s2.

```text
# screen capture: multiline-command, 80x24
at PS2 continuation, t+0.75:
 1|LEFT
 2|$ echo "one
 3|>
after s2 during PS2, t+1.30:
 1|LEFT
 2|LEFT | LATE-SEGMENT
 3|>
after the multiline command and new prompt, t+1.67:
 1|LEFT
 2|LEFT | LATE-SEGMENT
 3|> two"
 4|one
 5|two
 7|$
next prompt after recovery:
 1|LEFT
 2|LEFT | LATE-SEGMENT
 3|> two"
 4|one
 5|two
 7|$ true
 9|$
```

Outcome:
wrong,
and mending at the next prompt.
During PS2,
the writer saved the cursor on the PS2 row 3 and moved up to row 2,
replacing the displayed command text `$ echo "one` with the segment line.
The shell's own input buffer was unaffected:
continued typing formed `echo "one` plus `two"`,
and the command printed `one` and `two`.
At the next prompt,
rows 8 and 9 held a clean blank first line and `$`;
the corrupted command row stayed in scrollback.

### Change of window size

Done:
80 by 24 pane,
`PS1='\n$ '`,
s1 at 0.5 s (`ALPHA-123456789`) and s2 at 1.3 s (`BETA-123456789`).
Typed `typed`,
then resized the tmux window to 30 by 24 at 0.90 s.
s2 arrived after the resize,
then typed `!`.

```text
# screen capture: window-resize, 80x24 then 30x24
after s1 at 80 columns, t+0.59:
 1|ALPHA-123456789
 2|$
after resize to 30 columns, before s2, t+1.01:
 1|ALPHA-123456789
 2|$ typed
after s2 at 30 columns, t+1.43:
 1|ALPHA-123456789 | BETA-1234567
 2|89
after a key, t+1.65:
 1|ALPHA-123456789 | BETA-1234567
 2|89     !
next prompt after recovery:
 1|ALPHA-123456789 | BETA-1234567
 2|$ true
 4|$
```

Outcome:
wrong after s2,
and mending at the next prompt.
The resize itself kept the first line and `$ typed` intact at 30 columns;
readline redrew its last line,
and tmux showed no reflow of row 1.
The writer used the new width but wrote the joined 32-character row raw,
so the terminal wrapped `89` into prompt row 2 and erased `$ typed`.
The next key inserted at the saved prompt cursor column on row 2,
giving `89     !`.
Ctrl+U,
`true`,
and Enter produced a clean new prompt at rows 3 and 4,
leaving the wrapped row in scrollback.
A width-aware whole-segment layout or a reserved second row was not used in this case.

### Prompt at the bottom row

Done:
80 by 8 pane,
`PS1='\n$ '`.
Before segment results,
typed `seq 1 20` and pressed Enter so the prompt sat at the bottom two rows.
s1 at 0.8 s was `SHORT`,
s2 at 1.5 s was `WIDE-` plus 90 `x` characters,
and s3 at 2.2 s was `HUGE-` plus 200 `y` characters.
Then typed `ok`.

```text
# screen capture: bottom-row-scroll, 80x8
after seq, prompt at bottom, t+0.45:
 1|15
 2|16
 3|17
 4|18
 5|19
 6|20
 8|$
after short s1 at bottom, t+0.89:
 1|15
 2|16
 3|17
 4|18
 5|19
 6|20
 7|SHORT
 8|$
after wide s2 at bottom, t+1.60:
 1|15
 2|16
 3|17
 4|18
 5|19
 6|20
 7|SHORT | WIDE-xxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxx
 8|xxxxxxxxxxxxxxxxxxxxxxx
after huge s3 at bottom, t+2.30:
 1|17
 2|18
 3|19
 4|20
 5|SHORT | WIDE-xxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxx
 6|xxxxxxxxxxxxxxxxxxxxxxx | HUGE-yyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyy
 7|yyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyy
 8|yyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyy
after a key ok, t+2.55:
 1|17
 2|18
 3|19
 4|20
 5|SHORT | WIDE-xxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxx
 6|xxxxxxxxxxxxxxxxxxxxxxx | HUGE-yyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyy
 7|yyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyy
 8|yyokyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyy
next prompt after recovery:
 1|19
 2|20
 3|SHORT | WIDE-xxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxx
 4|xxxxxxxxxxxxxxxxxxxxxxx | HUGE-yyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyy
 5|yyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyy
 6|yytrue
 8|$
```

Outcome:
wrong,
and mending at the next prompt.
The short s1 painted on row 7 above the bottom prompt at row 8 without scrolling.
The 95-character s2 wrapped from row 7 into bottom row 8,
erased the prompt row with erase-to-end-of-line,
and restored the cursor to its old column on row 8.
Typing `ok` then wrote into the wrapped `x` characters at row 8.
The 205-character s3 wrapped through both bottom rows,
scrolled the screen up two lines,
and left all four bottom rows filled with segment text,
with the prompt gone.
Ctrl+U and `true` produced a clean prompt with blank first line at row 7 and `$` at row 8;
the corrupted lines stayed in scrollback.

### First line wider than the window, raw single layout

Done:
40 by 12 pane,
`PS1='\n$ '`,
one reserved row,
single layout,
and three segments at 0.4,
0.9 and 1.4 s,
each 20 characters (`SEG1-` plus 15 `a`,
`SEG2-` plus 15 `b`,
`SEG3-` plus 15 `c`).
Typed `cmd` after s3.

```text
# screen capture: wide-raw-one-row, 40x12
after s1 fits, t+0.50:
 1|SEG1-aaaaaaaaaaaaaaa
 2|$
after s2 makes the row wider than 40, t+1.00:
 1|SEG1-aaaaaaaaaaaaaaa | SEG2-bbbbbbbbbbbb
 2|bbb
after s3 makes it wider still, t+1.50:
 1|SEG1-aaaaaaaaaaaaaaa | SEG2-bbbbbbbbbbbb
 2|bbb | SEG3-ccccccccccccccc
after typing cmd, t+1.75:
 1|SEG1-aaaaaaaaaaaaaaa | SEG2-bbbbbbbbbbbb
 2|bbcmd SEG3-ccccccccccccccc
next prompt after recovery:
 1|SEG1-aaaaaaaaaaaaaaa | SEG2-bbbbbbbbbbbb
 2|bbtrue
 4|$
```

Outcome:
wrong,
and mending at the next prompt.
The raw joined row wrapped onto prompt row 2 and erased `$`.
Later segment text filled row 2,
and typing `cmd` inserted at the saved prompt cursor column into that wrapped text,
losing the prompt line entirely.
Ctrl+U,
`true`,
and Enter produced a clean new prompt at rows 3 and 4;
the damaged rows stayed in scrollback.

### First line wider than the window, whole-segment wrap with two reserved rows

Done:
60 by 12 pane,
`PS1='\n\n$ '` for two reserved rows above prompt row 3,
wrap layout with width 60.
s1 at 0.4 s was `USER masked-***` (15 characters),
s2 at 0.8 s was `GIT branch main` (15 characters),
and s3 at 1.4 s was `CLOCK 2026-12-20 12:34:56` (25 characters).
Their joined width with separators is 61 characters,
over the 59-column limit.
Typed `echo ` at 0.60 s and `ok` at 1.00 s,
then pressed Enter after s3.

```text
# screen capture: wide-whole-wrap-two-reserved, 60x12
after s1, t+0.49:
 1|USER masked-***
 3|$
after s2, t+0.90:
 1|USER masked-*** | GIT branch main
 3|$ echo
after s3, t+1.50:
 1|USER masked-*** | GIT branch main
 2|CLOCK 2026-12-20 12:34:56
 3|$ echo ok
after command and new prompt, t+1.95:
 1|USER masked-*** | GIT branch main
 2|CLOCK 2026-12-20 12:34:56
 3|$ echo ok
 4|ok
 7|$
```

Outcome:
right.
The writer kept each segment as a whole:
row 1 held `USER` and `GIT`,
and row 2 held the entire clock segment on its own line.
Prompt row 3 and typed text `echo ok` stayed intact.
After Enter,
the new prompt reserved rows 5 and 6 blank and placed `$` at row 7,
so the display was clean.
Moving a segment to its own line worked when the prompt reserved that row.

### First line wider than the window, whole-segment wrap with one reserved row

Done:
60 by 12 pane,
same three segments and timing as the two-row case,
but `PS1='\n$ '` with one reserved row.
The writer used wrap layout with `--paint-extra`,
so a second layout row was painted below the reserved row.
Typed `cmd` after s3.

```text
# screen capture: wide-whole-wrap-one-reserved, 60x12
after s1, t+0.49:
 1|USER masked-***
 2|$
after s2, t+0.89:
 1|USER masked-*** | GIT branch main
 2|$
after s3, t+1.50:
 1|USER masked-*** | GIT branch main
 2|CLOCK 2026-12-20 12:34:56
after typing cmd, t+1.75:
 1|USER masked-*** | GIT branch main
 2|CLcmd 2026-12-20 12:34:56
next prompt after recovery:
 1|USER masked-*** | GIT branch main
 2|CLtrue
 4|$
```

Outcome:
wrong,
and mending at the next prompt.
With only one reserved row,
the second layout row landed on readline's prompt row 2 and erased `$`.
Typing `cmd` then inserted at the saved prompt cursor column into `CLOCK`,
giving `CLcmd`.
Ctrl+U,
`true`,
and Enter produced a clean prompt at rows 3 and 4,
leaving the damaged rows in scrollback.
Moving a segment to a line of its own needs that line reserved above readline's prompt row.

### A single segment wider than the window

Done:
40 by 12 pane,
`PS1='\n\n$ '` with two reserved rows,
wrap layout,
and one segment at 0.4 s:
`LONG-SEGMENT-` plus 45 `z` characters,
58 characters total.

```text
# screen capture: segment-wider-than-window, 40x12
after the 58-character segment, t+0.50:
 1|LONG-SEGMENT-zzzzzzzzzzzzzzzzzzzzzzzzzz
 3|$
next prompt after recovery:
 1|LONG-SEGMENT-zzzzzzzzzzzzzzzzzzzzzzzzzz
 3|$ true
 6|$
```

Outcome:
wrong and mending at the next prompt.
The writer truncated the row to width minus one,
39 characters,
so the last 19 characters were lost from the screen.
A whole-segment layout cannot fit a segment wider than a row;
without truncation it would overflow and break rows as in the raw single-row case.
The next prompt was clean,
with two blank reserved rows and `$` at row 6;
the truncated row stayed in scrollback.

### Forced redisplay through bind -x

Done:
80 by 24 pane,
`PS1='\n$ '`,
one segment at 0.5 s (`LEFT`).
Bound Ctrl+X to a shell function returning 0,
and Ctrl+Y to a shell function returning 124.
Pressed Ctrl+X at 0.70 s,
Ctrl+Y at 0.95 s,
then typed `ok`.

```text
# screen capture: bind-x-forced-redisplay, 80x24
after s1, t+0.58:
 1|LEFT
 2|$
after bind -x returning 0, t+0.85:
 1|LEFT
 2|$
after bind -x returning 124, t+1.10:
 1|LEFT
 3|$
after typing ok, t+1.35:
 1|LEFT
 3|$ ok
next prompt after recovery:
 1|LEFT
 3|$ true
 5|$
```

Outcome:
returning 0 was right;
returning 124 was wrong and mended at the next prompt.
A `bind -x` command returning 0 left both rows intact.
A command returning 124 made bash call the forced redisplay path,
which reprinted the cached multiline prompt prefix,
a newline,
creating blank row 2 and pushing `$` to row 3.
The first line `LEFT` stayed at row 1,
now detached above a blank row,
while typing worked on row 3.
The next prompt had a clean blank first line at row 4 and `$` at row 5,
with old rows left in scrollback.
The before-enter hook itself was not run;
its check in this repository uses `bind -x`,
and this synthetic return value shows the forced-redisplay branch can shift the prompt row.

## Answer

Yes:
a process other than bash can repaint the first line of a two-line prompt
one segment at a time while readline waits on the second line and the user types,
provided the first line occupies rows reserved above readline's prompt row
and the writer anchors its save,
move up by the reserved row count,
paint,
and restore to a cursor that stays on the prompt row.
In the recorded run:
every segment appeared when its own result arrived,
typing on the second line kept working,
history search kept both lines,
and whole-segment wrapping to a reserved second row moved the clock segment as a whole.

What breaks it:
- Any cursor away from the prompt row,
  such as a wrapped input line or a PS2 continuation prompt,
  makes the relative move up hit the wrong row.
- Any extra line inserted or removed by readline,
  such as a completion listing or a forced redisplay,
  detaches the first line from the prompt row.
- Printing a first-line row wider than the window wraps into the prompt row
  or scrolls the screen at the bottom,
  and readline does not know its rows moved.
- Ctrl+L clears the first line and readline redraws only its last line;
  the first line returns on the next segment repaint or next prompt.
- After Enter,
  the writer still anchors to the cursor during command output or on the new prompt,
  so a late old segment overwrites output or paints stale values on the new prompt.
- `bind -x` returning 124 takes the forced redisplay path,
  reprinting the cached prefix newline and shifting the prompt row.
- A single segment wider than the window cannot be moved whole to any row;
  the prototype truncated it.

All wrong displays in this run mended at the next prompt:
Ctrl+U (when needed),
typing `true`,
and Enter produced a clean two-line prompt whose first line was blank or repainted
and whose second line held `$` with a working cursor.
The corrupted rows remained above in scrollback;
nothing rewrote scrollback history.
The display also mended earlier in two cases:
Ctrl+L regained the first line when the next segment arrived,
and Ctrl+U cleared the misplaced segment from the wrapped-line case.

[planning]: ../bash-prompt-to-replace-starship.md
[readline-evidence]: ../../audit/evidence-on-readline-kept-with-a-repaint-of-our-own-for-independent-prompt-segments-2026-12-20.md
