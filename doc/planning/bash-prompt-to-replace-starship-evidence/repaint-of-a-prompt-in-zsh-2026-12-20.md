# Repaint of a prompt in zsh when segments arrive (2026-12-20)

State on 2026-12-20T11:45:00-05:00:
unapproved and non-final.
This file records one throwaway prototype's answer to one design question;
it makes no recommendation and changes no configuration.
Only the project declares work complete (rule `SGO`).
This Pi run wrote,
ran and checked this file;
no second reviewer or independent check ran.

## Question

In zsh,
can a prompt be shown at once and each of its segments be painted when its own result arrives,
while the user types,
using what zsh itself offers to draw its prompt again,
and what breaks it?

The owner's requirements in [the prompt planning record][planning],
section `What the owner requires`,
are:

- "A prompt should be (almost) completely async,
  even if displayed weirdly."
- "It's fine if the display is very broken - I know there has to be some sacrifices
  and I'm willing to sacrifice that for async."
- "each segment needs to be async vs each other and displayed async vs each other too."
- "I would expect a better prompt to be able to intelligently wrap the entire clock."
- "Also support fish,
  zsh,
  pwsh."
- Nothing stays running between prompts:
  what a prompt starts ends with that prompt (adopted from `before-enter`,
  and the owner may veto).

This answer is meant to be laid beside [the bash repaint evidence][bash-repaint],
which used a process other than bash painting rows reserved in `PS1`.

## What was done and checked

- Ran the prototype in a container with `podman run` limits of one CPU,
  one GiB of memory,
  a process limit of 256,
  and `--rm`,
  on image `docker.io/cachyos/cachyos-v4:latest`
  with image ID `0ea3e31874ba3bbdb924f792f5bbd4499b315e454b1d05984966fe8b49021c8d`
  and digest `sha256:ccfae861f82927ce23c8892dc3f5708b43643437be580b2260236c890e0b47dd`.
- Installed inside the container only:
  `zsh 5.9.3-1.1` (`zsh 5.9.3 (x86_64-pc-linux-gnu)`),
  `tmux 3.8_a-1.1` (`tmux 3.8a`),
  and `zsh-doc 5.9.3-1.1`,
  with `pacman -Sy --noconfirm zsh tmux zsh-doc`.
  Pacman's post-install hooks printed `could not isolate the network (Operation not permitted)` and the command exited 0;
  zsh and tmux ran normally afterward.
- Built no image.
  The container was created by this run and removed when this run stopped it.
- Started each case in its own tmux server and pane,
  with a throwaway `HOME` under a mounted folder,
  a `PROMPT` built by the prototype,
  and `TERM=screen-256color`.
- Sent keys with `tmux send-keys` and read the screen with `tmux capture-pane -p`,
  plus the pane cursor from `tmux display-message`.
- Quoted every screen excerpt in this file from those captures,
  not from an expectation.
  Blank rows are omitted from excerpt blocks and their row numbers still show.
  `tmux capture-pane` trims trailing spaces,
  so a row ending in spaces appears shorter.
- Took every segment text as a made-up input fixture,
  not as another program's output.
  Command output in the captures (`seq 1 20`,
  `echo done`,
  `out-$i`,
  `one` and `two`) came from real commands run in that shell.
- Read the redraw behaviour from the installed manual of zsh 5.9.3
  (`/usr/share/info/zsh.info-2.gz`,
  node `Zle Builtins`):
  `reset-prompt` says:
  "Force the prompts on both the left and the right of the screen to be re-expanded,
  then redisplay the edit buffer."
  `zle -F` installs a shell function that handles input from a file descriptor,
  and the manual says the caller must make its own arrangements when zle is not active.
- Touched no host shell file,
  installed nothing on the host,
  and ran no interactive shell in the owner's session.
- Left no live prototype process or tmux server after a case;
  the container was stopped and removed by this run.

## Limits

- `tmux` capture shows what tmux 3.8a held in its screen buffer,
  not what OdyTTY draws.
  OdyTTY was not probed.
  tmux also reflows rows on a window resize,
  so a wrapped row after a resize may be tmux's reflow and not zsh's own redisplay.
- Only zsh 5.9.3 was run.
  Other zsh releases and other line editors were not run.
- Each case was run once;
  no stress or timing measurement was made,
  and two simultaneous FIFO writes were the only concurrency tried.
- The prototype segments are single-line texts.
  `%` is escaped as `%%`;
  newlines,
  control characters and terminal escapes in segment text were not tested.
- The prototype has no per-prompt cancellation or cleanup.
  It starts one set of jobs and leaves them running across prompts in the `start once` cases,
  so a late result belongs to the prompt before the displayed one.
  A real per-prompt design would have to kill the prompt's jobs and close its descriptors;
  that was not built or tested.
- The `zle -F` route was driven by FIFOs and a `zle -F` handler calling `zle reset-prompt`.
  It was not built as a `zle -N` widget with `zle -F -w`.
- The `TRAPUSR1` route read result files and signalled the shell.
  File writes were small single-line prints;
  atomic rename was not used.
- The `before-enter` hook was not run.
  No actual asynchronous segment program was started;
  background subshells wrote fixtures after a delay.
- Only a two-Tab completion listing and a simple `Ctrl+R` search were tried.
  Menu selection,
  `vared`,
  vi mode and bracketed paste were not tried.

## How zsh can be asked to draw the prompt again

Two routes were built and compared.

- `zle -F FD handler`:
  zsh watches the file descriptor while zle is reading input;
  when a segment's FIFO becomes readable,
  the handler reads one line,
  rebuilds `PROMPT`,
  and calls `zle reset-prompt`.
  The handler runs as part of zle's own input poll.
- `TRAPUSR1`:
  a background job writes a result and sends `USR1` to the shell;
  the trap reads results,
  rebuilds `PROMPT`,
  and calls `zle reset-prompt`.
  This also runs when zle is not active,
  which the capture under `A segment finishing while a command prints output` shows is a break
  unless the trap checks `zle` first.

In both routes,
`PROMPT` itself carries the first line or lines and the prompt character line.
`reset-prompt` re-expands that string and redraws the edit buffer.
The prototype's layout chooses either one row of segments joined with ` | `,
or whole segments packed into rows by the terminal width
(`wrap` layout),
with every whole segment that does not fit moved to the next `PROMPT` row.
Unlike the bash prototype,
no row has to be reserved in `PS1` for the first line:
a newline inside `PROMPT` makes a real prompt row,
and `reset-prompt` redraws the whole prompt.

The manual's remark that a handler should call `zle -I` before printing applies to handlers that print;
our handler prints nothing to the terminal and only calls `zle reset-prompt`.

## Prototype code

The shell startup file.
It reads a small `config` file that names the layout,
the route,
the timing and the segment texts.

```zsh
# /work/home/.zshrc: throwaway zsh prototype, repaint by zle reset-prompt
# Throwaway zsh prototype: async prompt segments redrawn by zle reset-prompt.
setopt no_monitor no_notify no_beep
zmodload zsh/datetime
HISTFILE=/work/home/.zsh_history
HISTSIZE=100
SAVEHIST=0
PROMPT=$'$ '
PROMPT2=$'> '
RPROMPT=''

PROTO_DIR=${PROTO_DIR:-/work/run/default}
mkdir -p -- "$PROTO_DIR"

autoload -Uz compinit
compinit -u -d "$PROTO_DIR/zcompdump"

typeset -g LAYOUT=single
typeset -g TRUNCATE=yes
typeset -g ROUTE=zle_f
typeset -g START=each
typeset -g TRAP_GUARD=no
typeset -g WINCH_HANDLER=no
typeset -g CD_DIR=""
typeset -ga ORDER=()
typeset -gA DELAY=()
typeset -gA TEXT=()
typeset -ga HIST_SEED=()
typeset -ga UP_ID=()
typeset -ga UP_DELAY=()
typeset -ga UP_TEXT=()
typeset -gA SEG=()
typeset -gA FD_FOR_SEG=()
typeset -gA SEG_FOR_FD=()
typeset -gA RESULT_FILE=()
typeset -gA JOB_PID=()
typeset -ga FD_LIST=()
typeset -g RUN_GEN=0
typeset -g shell_pid=$$

load_config() {
  local line rest id delay text hist
  if [[ -r $PROTO_DIR/config ]]; then
    while IFS= read -r line || [[ -n $line ]]; do
      [[ -z $line ]] && continue
      case $line in
        layout\ *) LAYOUT=${line#layout } ;;
        truncate\ *) TRUNCATE=${line#truncate } ;;
        route\ *) ROUTE=${line#route } ;;
        start\ *) START=${line#start } ;;
        trap_guard\ *) TRAP_GUARD=${line#trap_guard } ;;
        winch\ *) WINCH_HANDLER=${line#winch } ;;
        cd\ *) CD_DIR=${line#cd } ;;
        history\ *) HIST_SEED+=("${line#history }") ;;
        update\ *)
          rest=${line#update }
          id=${rest%% *}
          rest=${rest#* }
          delay=${rest%% *}
          text=${rest#* }
          UP_ID+=("$id")
          UP_DELAY+=("$delay")
          UP_TEXT+=("$text")
          ;;
        seg\ *)
          rest=${line#seg }
          id=${rest%% *}
          rest=${rest#* }
          delay=${rest%% *}
          text=${rest#* }
          ORDER+=("$id")
          DELAY[$id]=$delay
          TEXT[$id]=$text
          ;;
      esac
    done < "$PROTO_DIR/config"
  fi
  for hist in "${HIST_SEED[@]}"; do
    print -r -s -- "$hist"
  done
}
load_config

build_prompt() {
  local id val row limit width out
  local -a parts rows
  width=${COLUMNS:-80}
  limit=$(( width - 1 ))
  (( limit < 1 )) && limit=1
  parts=()
  for id in "${ORDER[@]}"; do
    val=${SEG[$id]:-...}
    val=${val//\%/%%}
    parts+=("$val")
  done
  if [[ $LAYOUT == wrap ]]; then
    rows=()
    row=""
    for val in "${parts[@]}"; do
      if (( ${#val} > limit )) && [[ $TRUNCATE == yes ]]; then
        val=${val[1,$limit]}
      fi
      if [[ -z $row ]]; then
        row=$val
      elif (( ${#row} + 3 + ${#val} <= limit )); then
        row="$row | $val"
      else
        rows+=("$row")
        row=$val
      fi
    done
    rows+=("$row")
    out=""
    for row in "${rows[@]}"; do
      if [[ -z $out ]]; then
        out=$row
      else
        out+=$'\n'$row
      fi
    done
    PROMPT=$out$'\n$ '
  else
    out=""
    for val in "${parts[@]}"; do
      if [[ -z $out ]]; then
        out=$val
      else
        out="$out | $val"
      fi
    done
    PROMPT=$out$'\n$ '
  fi
}

handle_segment_fd() {
  local fd=$1 id line
  id=${SEG_FOR_FD[$fd]}
  if [[ -z $id ]]; then
    zle -F $fd
    return
  fi
  if IFS= read -r -u $fd line; then
    SEG[$id]=$line
    build_prompt
    print -r -- "fd $fd id $id line $line at $EPOCHREALTIME" >> "$PROTO_DIR/events.log"
    zle reset-prompt
  else
    zle -F $fd
  fi
}

TRAPWINCH() {
  if [[ $WINCH_HANDLER == yes ]] && zle; then
    build_prompt
    zle reset-prompt
  fi
}

TRAPUSR1() {
  local id file line
  for id in "${ORDER[@]}"; do
    file=${RESULT_FILE[$id]}
    if [[ -n $file && -r $file ]]; then
      IFS= read -r line < "$file" || line=""
      SEG[$id]=$line
    fi
  done
  build_prompt
  print -r -- "trap at $EPOCHREALTIME" >> "$PROTO_DIR/events.log"
  if [[ $TRAP_GUARD == yes ]]; then
    if zle; then
      zle reset-prompt
    fi
  else
    zle reset-prompt
  fi
}

start_segments() {
  local id fifo file fd gen i delay text
  gen=$RUN_GEN
  for id in "${ORDER[@]}"; do
    if [[ $ROUTE == zle_f ]]; then
      fifo=$PROTO_DIR/$id.$gen.fifo
      [[ -p $fifo ]] || mkfifo "$fifo"
      exec {fd}<>"$fifo"
      FD_FOR_SEG[$id]=$fd
      SEG_FOR_FD[$fd]=$id
      FD_LIST+=("$fd")
      zle -F $fd handle_segment_fd
      (
        while [[ ! -e $PROTO_DIR/go ]]; do sleep 0.01; done
        sleep ${DELAY[$id]}
        print -r -- "${TEXT[$id]}" > "$fifo"
      ) &!
      JOB_PID[$id]=$!
    else
      file=$PROTO_DIR/$id.$gen.result
      RESULT_FILE[$id]=$file
      (
        while [[ ! -e $PROTO_DIR/go ]]; do sleep 0.01; done
        sleep ${DELAY[$id]}
        print -r -- "${TEXT[$id]}" > "$file"
        kill -USR1 $shell_pid
      ) &!
      JOB_PID[$id]=$!
    fi
  done
  for (( i = 1; i <= ${#UP_ID}; i++ )); do
    id=${UP_ID[$i]}
    delay=${UP_DELAY[$i]}
    text=${UP_TEXT[$i]}
    if [[ $ROUTE == zle_f ]]; then
      fifo=$PROTO_DIR/$id.$gen.fifo
      (
        while [[ ! -e $PROTO_DIR/go ]]; do sleep 0.01; done
        sleep $delay
        print -r -- "$text" > "$fifo"
      ) &!
    else
      file=$PROTO_DIR/$id.$gen.result
      (
        while [[ ! -e $PROTO_DIR/go ]]; do sleep 0.01; done
        sleep $delay
        print -r -- "$text" > "$file"
        kill -USR1 $shell_pid
      ) &!
    fi
  done
}

precmd() {
  if [[ -n $CD_DIR && $PWD != $CD_DIR ]]; then
    builtin cd -q -- "$CD_DIR"
  fi
  RUN_GEN=$(( RUN_GEN + 1 ))
  SEG=()
  FD_LIST=()
  RESULT_FILE=()
  build_prompt
  if [[ $START == once && $RUN_GEN -gt 1 ]]; then
    return
  fi
  start_segments
}
```

The Python harness.
It writes the case's `config`,
starts one tmux server per case with `zsh -d -i`,
creates the `go` file that releases the segment jobs,
and captures the pane at the scheduled times.

```python
# /work/scripts/harness.py: throwaway case runner and screen capture
#!/usr/bin/env python3
"""Throwaway harness: run one zsh repaint scenario in tmux and capture its screen."""
import json
import os
import shutil
import subprocess
import sys
import time


def tmux(socket, *args, check=True):
    env = {"PATH": "/usr/bin:/bin", "HOME": "/work/home", "TMUX_TMPDIR": "/work/tmux"}
    return subprocess.run(
        ["tmux", "-L", socket, "-f", "/dev/null", *args],
        env=env,
        text=True,
        stdout=subprocess.PIPE,
        stderr=subprocess.PIPE,
        check=check,
    )


def capture(socket, label, elapsed, log):
    pane = tmux(socket, "capture-pane", "-p", "-t", "main").stdout.rstrip("\n")
    cursor = tmux(socket, "display-message", "-p", "-t", "main", "#{cursor_x} #{cursor_y}").stdout.strip()
    log.write("\n=== %s at t+%.2f ===\n" % (label, elapsed))
    log.write("cursor: %s\n" % cursor)
    for index, line in enumerate(pane.split("\n"), 1):
        if line.strip():
            log.write("%3d|%s\n" % (index, line))
    log.flush()


def main():
    scenario_path = sys.argv[1]
    with open(scenario_path, encoding="utf-8") as handle:
        scenario = json.load(handle)
    name = scenario["name"]
    run_dir = "/work/run/" + name
    if os.path.exists(run_dir):
        shutil.rmtree(run_dir)
    os.makedirs(run_dir)
    cwd = os.path.join(run_dir, "cwd")
    os.makedirs(cwd)
    for filename in scenario.get("files", []):
        with open(os.path.join(cwd, filename), "w", encoding="utf-8") as handle:
            handle.write("")
    config_lines = list(scenario.get("config", []))
    if scenario.get("files"):
        config_lines.insert(0, "cd " + cwd)
    with open(os.path.join(run_dir, "config"), "w", encoding="utf-8") as handle:
        handle.write("\n".join(config_lines) + "\n")
    os.makedirs("/work/tmux", exist_ok=True)
    socket = name
    cols, rows = scenario.get("size", [80, 24])
    tmux(
        socket,
        "new-session",
        "-d",
        "-s",
        "main",
        "-x",
        str(cols),
        "-y",
        str(rows),
        "-c",
        cwd,
        "env",
        "-i",
        "HOME=/work/home",
        "ZDOTDIR=/work/home",
        "TERM=screen-256color",
        "PATH=/usr/bin:/bin",
        "PROTO_DIR=" + run_dir,
        "/usr/bin/zsh",
        "-d",
        "-i",
    )
    log_path = os.path.join(run_dir, "capture.txt")
    log = open(log_path, "w", encoding="utf-8")
    try:
        deadline = time.time() + 5.0
        while time.time() < deadline:
            pane = tmux(socket, "capture-pane", "-p", "-t", "main").stdout
            if "$" in pane:
                break
            time.sleep(0.02)
        capture(socket, "initial", 0.0, log)
        go_path = os.path.join(run_dir, "go")
        with open(go_path, "w", encoding="utf-8") as handle:
            handle.write("")
        start = time.time()
        actions = sorted(scenario.get("actions", []), key=lambda action: action["time"])
        for action in actions:
            target = start + action["time"]
            delay = target - time.time()
            if delay > 0:
                time.sleep(delay)
            elapsed = time.time() - start
            if "literal" in action:
                tmux(socket, "send-keys", "-t", "main", "-l", "--", action["literal"])
            if "literal_repeat" in action:
                spec = action["literal_repeat"]
                tmux(socket, "send-keys", "-t", "main", "-l", "--", spec["text"] * spec["count"])
            if "key" in action:
                tmux(socket, "send-keys", "-t", "main", action["key"])
            if "resize" in action:
                width, height = action["resize"]
                tmux(socket, "resize-window", "-t", "main", "-x", str(width), "-y", str(height))
            if "capture" in action:
                capture(socket, action["capture"], elapsed, log)
        if scenario.get("end_capture", True):
            capture(socket, "end", time.time() - start, log)
    finally:
        tmux(socket, "kill-server", check=False)
        log.close()
    print(log_path)


if __name__ == "__main__":
    main()
```

One scenario file,
as the harness reads it.
The `config` strings are written to `/work/run/<case>/config`,
which the startup file reads.

```jsonc
// /work/scenarios/segments-typing.json: one case for the harness
{
  "name": "segments-typing",
  "size": [80, 24],
  "config": [
    "layout single",
    "start once",
    "seg s1 0.6 CLOCK 12:00",
    "seg s2 1.1 GIT main",
    "seg s3 1.6 USER me"
  ],
  "actions": [
    {"time": 0.10, "literal": "echo "},
    {"time": 0.35, "literal": "hel"},
    {"time": 0.70, "literal": "lo"},
    {"time": 0.70, "capture": "after s1 and echo hello"},
    {"time": 1.20, "literal": " world"},
    {"time": 1.22, "capture": "after s2 and echo hello world"},
    {"time": 1.70, "capture": "after s3"},
    {"time": 1.80, "literal": "!"},
    {"time": 1.90, "capture": "after a later key"}
  ]
}
```

The container and one case:

```bash
# commands run on the host and inside the container
podman run --detach --rm --name pi-zsh-repaint-proto \
  --cpus 1 --memory 1g --pids-limit 256 \
  -v <scratch>/work:/work:rw -e HOME=/work/home \
  docker.io/cachyos/cachyos-v4:latest sleep infinity
podman exec pi-zsh-repaint-proto pacman -Sy --noconfirm zsh tmux zsh-doc
podman exec pi-zsh-repaint-proto python3 /work/scripts/harness.py \
  /work/scenarios/segments-typing.json
podman stop pi-zsh-repaint-proto
```

`start once` starts segment jobs only at the first prompt,
as the bash prototype did;
that is why a result can arrive during a later prompt or command.
Each case ran with its own copy of the files and no host shell change.

## Case results

### Segments finishing at different times while typing

Done:
80 by 24 pane,
single layout,
`start once`,
and segments at 0.6,
1.1 and 1.6 s after `go`.
Typed `echo `,
`hel`,
`lo`,
and ` world` at 0.10,
0.35,
0.70 and 1.20 s,
and `!` at 1.80 s.
The `zle -F` route ran each segment's handler when its FIFO had a line.

```text
# screen capture: segments-typing, 80x24
initial:
 1|... | ... | ...
 2|$
after s1 and echo hello, t+0.71:
 1|CLOCK 12:00 | ... | ...
 2|$ echo hello
after s2 and echo hello world, t+1.22:
 1|CLOCK 12:00 | GIT main | ...
 2|$ echo hello world
after s3, t+1.70:
 1|CLOCK 12:00 | GIT main | USER me
 2|$ echo hello world
after a later key, t+1.90:
 1|CLOCK 12:00 | GIT main | USER me
 2|$ echo hello world!
```

Outcome:
right.
Each segment appeared in its own arrival order,
and `reset-prompt` left the typed line and its cursor undisturbed.
In a second run,
two FIFOs written at the same 0.6 s time showed `CLOCK 12:00 | GIT main | ...` on the first capture,
then `USER me` at 1.2 s,
also right;
the same run typed `echo ok` and `!` without a break.

The `TRAPUSR1` route was run with the same timings and typing:

```text
# screen capture: trap-typing, 80x24
initial:
 1|... | ... | ...
 2|$
after s1 and echo hello, t+0.72:
 1|CLOCK 12:00 | ... | ...
 2|$ echo hello
after s2 and echo hello world, t+1.24:
 1|CLOCK 12:00 | GIT main | ...
 2|$ echo hello world
after a later key, t+1.90:
 1|CLOCK 12:00 | GIT main | USER me
 2|$ echo hello world!
```

Outcome:
right.
While zle was active,
the trap's `zle reset-prompt` repainted the first line from the result file.
As the next case shows,
the trap also runs when zle is not active,
so the route needs a `zle` guard there.

### A segment finishing after Enter

Done:
80 by 24 pane,
single layout,
`start once`,
s1 at 0.5 s with `OLD-SEGMENT`,
and s2 at 1.6 s with `LATE-OLD`.
Typed `echo done`,
pressed Enter at 0.65 s,
waited for the new prompt,
then typed `x`.
Then Ctrl+U,
`true`,
and Enter for the next prompt.

```text
# screen capture: after-enter, 80x24
after s1, t+0.59:
 1|OLD-SEGMENT | ...
 2|$ echo done
after Enter and new prompt, t+0.85:
 1|OLD-SEGMENT | ...
 2|$ echo done
 3|done
 4|... | ...
 5|$
late old segment, t+1.68:
 1|OLD-SEGMENT | ...
 2|$ echo done
 3|done
 4|... | LATE-OLD
 5|$
after typing x, t+1.82:
 1|OLD-SEGMENT | ...
 2|$ echo done
 3|done
 4|... | LATE-OLD
 5|$ x
next prompt after recovery, t+2.25:
 1|OLD-SEGMENT | ...
 2|$ echo done
 3|done
 4|... | LATE-OLD
 5|$ true
 6|... | ...
 7|$
```

Outcome:
wrong,
and mending at the next prompt.
The `zle -F` handler for the old prompt's segment fired on the new prompt,
stored `LATE-OLD`,
and `reset-prompt` painted it on the new prompt's first line at row 4.
The command output and the typed `x` were not damaged,
and the cursor stayed on the prompt row.
At the next prompt,
rows 6 and 7 held a clean placeholder line and `$`;
row 4 with the stale value stayed in scrollback.
Without canceling the old prompt's jobs and descriptors,
the stale value paints into whatever prompt is active when it arrives.

### A segment finishing while a command prints output

Done,
`zle -F` route:
80 by 24 pane,
single layout,
`start once`,
s1 at 0.5 s with `BEFORE`,
s2 at 1.0 s with `DURING-OUTPUT`.
Typed `for i in 1 2 3 4 5 6; do echo out-$i; sleep 0.2; done`,
then Enter at 0.66 s.

```text
# screen capture: during-output, 80x24
after s1, t+0.59:
 1|BEFORE | ...
 2|$ for i in 1 2 3 4 5 6; do echo out-$i; sleep 0.2; done
s2 arrived while command prints, t+1.10:
 1|BEFORE | ...
 2|$ for i in 1 2 3 4 5 6; do echo out-$i; sleep 0.2; done
 3|out-1
 4|out-2
 5|out-3
while command still prints, t+1.35:
 1|BEFORE | ...
 2|$ for i in 1 2 3 4 5 6; do echo out-$i; sleep 0.2; done
 3|out-1
 4|out-2
 5|out-3
 6|out-4
after command returned to prompt, t+2.11:
 1|BEFORE | ...
 2|$ for i in 1 2 3 4 5 6; do echo out-$i; sleep 0.2; done
 3|out-1
 4|out-2
 5|out-3
 6|out-4
 7|out-5
 8|out-6
 9|... | DURING-OUTPUT
10|$
next prompt after recovery, t+2.55:
 1|BEFORE | ...
 2|$ for i in 1 2 3 4 5 6; do echo out-$i; sleep 0.2; done
 3|out-1
 4|out-2
 5|out-3
 6|out-4
 7|out-5
 8|out-6
 9|... | DURING-OUTPUT
10|$ true
11|... | ...
12|$
```

Outcome:
right for command output,
with the same stale-prompt caveat as the case under `A segment finishing after Enter`.
No segment text appeared during the command's output;
all six `out-$i` lines printed intact.
When the prompt returned,
the first line at row 9 showed `... | DURING-OUTPUT`,
meaning the handler read the waiting FIFO around the new prompt
and repainted the new prompt with the old segment value.
A per-prompt design would drop that old value,
but the output was not corrupted.

Done,
`TRAPUSR1` route without a guard:
same pane and timings,
with `route trap`.

```text
# screen capture: trap-during-output, 80x24
after s1, t+0.59:
 1|BEFORE | ...
 2|$ for i in 1 2 3 4 5 6; do echo out-$i; sleep 0.2; done
s2 trap during command output, t+1.10:
 1|BEFORE | ...
 2|$ for i in 1 2 3 4 5 6; do echo out-$i; sleep 0.2; done
 3|out-1
 4|out-2
 5|TRAPUSR1:zle:16: widgets can only be called when ZLE is active
 6|out-3
after command returned to prompt, t+2.11:
 1|BEFORE | ...
 2|$ for i in 1 2 3 4 5 6; do echo out-$i; sleep 0.2; done
 3|out-1
 4|out-2
 5|TRAPUSR1:zle:16: widgets can only be called when ZLE is active
 6|out-3
 7|out-4
 8|out-5
 9|out-6
10|... | ...
11|$
```

Outcome:
wrong,
and staying in scrollback.
Calling `zle reset-prompt` from the trap while zle was not active printed `TRAPUSR1:zle:16: widgets can only be called when ZLE is active` onto the command's output stream,
between `out-2` and `out-3`.
The command's output rows after it were shifted but not lost,
and the new prompt at rows 10 and 11 had placeholders and `$`.
The error row stays in scrollback;
the break is the trap not testing whether zle is active.

Done,
`TRAPUSR1` route with `if zle; then` guard:
same pane and timings,
with `trap_guard yes`.

```text
# screen capture: trap-guard-during-output, 80x24
s2 trap during command output with zle guard, t+1.10:
 1|BEFORE | ...
 2|$ for i in 1 2 3 4 5 6; do echo out-$i; sleep 0.2; done
 3|out-1
 4|out-2
 5|out-3
after command returned to prompt, t+2.11:
 1|BEFORE | ...
 2|$ for i in 1 2 3 4 5 6; do echo out-$i; sleep 0.2; done
 3|out-1
 4|out-2
 5|out-3
 6|out-4
 7|out-5
 8|out-6
 9|... | ...
10|$
```

Outcome:
right for command output,
and the late value is absent from the new prompt.
No error line appeared;
all six output rows printed intact.
The trap read the result file while zle was inactive and skipped the redraw,
and the new prompt's `precmd` then reset the segment table,
so the value did not show at all.
Keeping or dropping an old prompt's late value is a design choice;
no terminal corruption appeared.

### Clear screen (Ctrl+L)

Done:
80 by 24 pane,
single layout,
`start once`,
s1 at 0.5 s with `LEFT`,
s2 at 1.2 s with `RIGHT`,
and Ctrl+L at 0.70 s.

```text
# screen capture: clear-screen, 80x24
after s1, t+0.59:
 1|LEFT | ...
 2|$
after Ctrl+L, t+0.82:
 1|LEFT | ...
 2|$
after s2, t+1.29:
 1|LEFT | RIGHT
 2|$
next prompt after recovery, t+1.70:
 1|LEFT | RIGHT
 2|$ true
 3|... | ...
 4|$
```

Outcome:
right.
zsh's own clear-screen widget cleared the screen and redrew the whole prompt,
including the first-line text `LEFT | ...`,
then `reset-prompt` updated it to `LEFT | RIGHT`.
Nothing was lost and typing continued on the prompt row.

### Completion listing (Tab twice)

Done:
80 by 24 pane,
single layout,
`start once`,
working directory holding `alpha-1` through `alpha-8`,
s1 at 0.4 s with `LEFT`,
s2 at 1.4 s with `RIGHT`.
Typed `ls alpha-` at 0.70 s and pressed Tab at 0.80 s and 0.95 s.

```text
# screen capture: completion-listing, 80x24
after Tab twice, t+1.07:
 1|LEFT | ...
 2|$ ls alpha-1
 3|alpha-1  alpha-2  alpha-3  alpha-4  alpha-5  alpha-6  alpha-7  alpha-8
after s2 while listing shown, t+1.50:
 1|LEFT | RIGHT
 2|$ ls alpha-1
 3|alpha-1  alpha-2  alpha-3  alpha-4  alpha-5  alpha-6  alpha-7  alpha-8
next prompt after recovery, t+1.95:
 1|LEFT | RIGHT
 2|$ true
 3|... | ...
 4|$
```

Outcome:
right.
`reset-prompt` painted the new first line on row 1 while the completion listing stayed on row 3
and the completed line stayed on row 2.
No second copy of the prompt appeared and the listing was not detached or erased.
After Ctrl+U,
`true` and Enter,
the new prompt was clean.

### History search (Ctrl+R)

Done:
80 by 24 pane,
single layout,
`start once`,
two history entries `echo history-target-one` and `echo another-entry`,
s1 at 0.4 s with `LEFT`,
and s2 at 1.4 s with `RIGHT`.
Pressed Ctrl+R at 0.60 s and typed `target`.

```text
# screen capture: history-search, 80x24
during reverse search, t+0.78:
 1|LEFT | ...
 2|$ echo history-target-one
 3|bck-i-search: target_
after s2 during reverse search, t+1.50:
 1|LEFT | RIGHT
 2|$ echo history-target-one
 3|bck-i-search: target_
after accepting search, t+1.72:
 1|LEFT | RIGHT
 2|$ echo history-target-one
 3|history-target-one
 4|... | ...
 5|$
next prompt after recovery, t+2.40:
 1|LEFT | RIGHT
 2|$ echo history-target-one
 3|history-target-one
 4|... | ...
 5|$ true
 6|... | ...
 7|$
```

Outcome:
right.
The reverse-search state on row 3 and the matched command on row 2 were untouched when s2 repainted row 1.
Pressing Enter accepted the search and ran the command;
the new prompt was clean.

### A typed line long enough to wrap

Done:
80 by 24 pane,
single layout,
`start once`,
s1 at 0.4 s with `LEFT`,
s2 at 1.5 s with `LATE-SEGMENT`.
Typed `echo ` plus 90 `x` characters,
so the cursor moved to the continuation row 3.
Pressed Ctrl+U at 1.70 s.

```text
# screen capture: typed-line-wrap, 80x24
after typing a wrapped line, t+0.65:
 1|LEFT | ...
 2|$ echo xxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxx
 3|xxxxxxxxxxxxxxxxx
after s2 with cursor on wrapped row, t+1.59:
 1|LEFT | LATE-SEGMENT
 2|$ echo xxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxx
 3|xxxxxxxxxxxxxxxxx
after Ctrl+U clears line, t+1.82:
 1|LEFT | LATE-SEGMENT
 2|$
next prompt after recovery, t+2.25:
 1|LEFT | LATE-SEGMENT
 2|$ true
 3|... | ...
 4|$
```

Outcome:
right.
Even with the cursor on the wrapped continuation row,
`reset-prompt` repainted only row 1 to `LEFT | LATE-SEGMENT`
and left row 2 and row 3 as they were.
The cursor stayed on row 3 (`cursor_y` 2) at `cursor_x` 17.
After Ctrl+U the line cleared and the prompt moved back to row 2 with the first line still `LEFT | LATE-SEGMENT`.

### A typed line with the cursor in the middle

Done:
80 by 24 pane,
single layout,
`start once`,
s1 at 0.8 s with `CLOCK-1234`,
s2 at 1.4 s with `GIT-main`.
Typed `echo hello`,
pressed Left twice,
typed `X`,
and waited for s2.

```text
# screen capture: cursor-middle, 80x24
after s1 with cursor in middle, t+1.00:
 1|CLOCK-1234 | ...
 2|$ echo hello
after typing X in middle, t+1.20:
 1|CLOCK-1234 | ...
 2|$ echo helXlo
after s2 with cursor in middle, t+1.55:
 1|CLOCK-1234 | GIT-main
 2|$ echo helXlo
```

Outcome:
right.
`reset-prompt` preserved the middle insertion point and cursor position on the typed line.

### A command of several lines (PS2 continuation)

Done:
80 by 24 pane,
single layout,
`start once`,
s1 at 0.4 s with `LEFT`,
and s2 at 1.0 s with `LATE-SEGMENT`.
Typed `echo "one`,
pressed Enter at 0.60 s for the PS2 continuation prompt at row 3,
and captured while still at PS2 after s2 arrived.
Then typed `two"` and pressed Enter.

```text
# screen capture: ps2-late, 80x24
at PS2 after s2 arrived, t+1.30:
 1|LEFT | ...
 2|$ echo "one
 3|>
still at PS2, later, t+1.60:
 1|LEFT | ...
 2|$ echo "one
 3|>
after command and new prompt, t+2.10:
 1|LEFT | ...
 2|$ echo "one
 3|> two"
 4|one
 5|two
 6|... | ...
 7|$
```

Outcome:
wrong and staying until the next prompt.
The prototype's event log recorded `fd 12 id s2 line LATE-SEGMENT at 1797784893.5156760216`,
before the t+1.30 capture,
so the handler for s2 ran during PS2 and called `zle reset-prompt`;
but the displayed first line remained `LEFT | ...` at both 1.30 and 1.60 s;
`LATE-SEGMENT` never appeared during the continuation prompt.
The command itself was unaffected:
it completed and printed `one` and `two`,
and the next prompt at rows 6 and 7 was clean.
Unlike the bash prototype's relative cursor move,
no command row was overwritten.

### A change of window size

Done,
unchanged prompt with no layout rebuild:
80 by 24 pane,
single layout,
`start once`,
s1 at 0.4 s with a 40-character `ALPHA-` segment.
Typed `typed`,
then resized the tmux window to 30 by 24 at 0.90 s,
with no further segment arrival,
and typed `!` afterward.

```text
# screen capture: resize-narrow, 80x24 then 30x24
after s1 at 80 columns, t+0.59:
 1|ALPHA-1234567890123456789012345678901234
 2|$ typed
after resize to 30 columns no segment, t+1.20:
 1|ALPHA-123456789012345678901234
 2|5678901234
 3|$ typed
after typing after resize, t+1.45:
 1|ALPHA-123456789012345678901234
 2|5678901234
 3|$ typed!
```

Outcome:
right for the typed line,
with the wrapped first-line row shown at the new width.
The screen shows the same 40-character string wrapped at 30 columns with the prompt row moved to row 3.
From a tmux capture alone this cannot be attributed between tmux reflow and zsh redisplay;
the layout itself did not change because the prototype's `build_prompt` had not run.

Done,
segment arriving after the resize with no window handler:
80 by 24 pane,
single layout,
`start once`,
s1 at 0.5 s with `ALPHA-123456789`,
s2 at 1.3 s with `BETA-123456789`.
Typed `typed`,
then resized to 30 by 24 at 0.90 s;
s2 arrived after the resize,
then typed `!`.

```text
# screen capture: window-resize, 80x24 then 30x24
after resize to 30 columns before s2, t+1.01:
 1|ALPHA-123456789 | ...
 2|$ typed
after s2 at 30 columns, t+1.43:
 1|ALPHA-123456789 | BETA-1234567
 2|89
 3|$ typed
after a key, t+1.65:
 1|ALPHA-123456789 | BETA-1234567
 2|89
 3|$ typed!
next prompt after recovery, t+2.10:
 1|ALPHA-123456789 | BETA-1234567
 2|89
 3|$ true
 4|... | ...
 5|$
```

Outcome:
wrong display,
mending at the next prompt,
with the editor intact.
The handler rebuilt `PROMPT` at the new width,
so its single row wrapped mid-segment onto row 2,
and zsh placed the prompt row on row 3 and kept the typed text and cursor correct.
A key inserted at the right place (`$ typed!`),
unlike the bash case where the wrapped text landed on the prompt row.
The wrapped row stayed in scrollback after the next prompt.

Done,
whole-segment wrap layout with a window handler:
80 by 24 pane,
wrap layout,
`truncate yes`,
`winch yes`,
`start once`,
s1 at 0.4 s with `ALPHA-12345678901234567890`,
s2 at 2.5 s with `BETA-12345678901234567890`.
Typed `typed`,
resized to 30 by 24 at 0.90 s,
typed `!` at 2.30 s.

```text
# screen capture: resize-winch, 80x24 then 30x24
after s1 at 80 columns, t+0.59:
 1|ALPHA-12345678901234567890 | ...
 2|$ typed
after resize with TRAPWINCH no segment, t+1.20:
 1|ALPHA-12345678901234567890
 2|...
 3|$ typed
after s2 at 30 columns, t+2.70:
 1|ALPHA-12345678901234567890
 2|BETA-12345678901234567890
 3|$ typed!
```

Outcome:
right.
`TRAPWINCH` called `build_prompt` and `zle reset-prompt`,
which re-laid the prompt at 30 columns with whole segments on their own rows,
moved the prompt row to row 3,
and kept the typed line and cursor correct.
A single-layout prompt with no handler,
by contrast,
cannot re-run a layout on resize.

### Prompt at the bottom row

Done:
80 by 8 pane,
single layout,
`start once`.
Before segment results,
typed `seq 1 20` and pressed Enter so the prompt sat at the bottom two rows.
s1 at 0.8 s was `SHORT`,
s2 at 1.5 s was `WIDE-` plus 90 `x` characters,
and s3 at 2.2 s was `HUGE-` plus 201 `y` characters.
Then typed `ok`.
Then Ctrl+U,
`true`,
and Enter for the next prompt.

```text
# screen capture: bottom-row, 80x8
after seq, prompt at bottom, t+0.45:
 1|15
 2|16
 3|17
 4|18
 5|19
 6|20
 7|... | ... | ...
 8|$
after short s1 at bottom, t+0.89:
 1|15
 2|16
 3|17
 4|18
 5|19
 6|20
 7|SHORT | ... | ...
 8|$
after wide s2 at bottom, t+1.60:
 1|16
 2|17
 3|18
 4|19
 5|20
 6|SHORT | WIDE-xxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxx
 7|xxxxxxxxxxxxxxxxxxxxxxx | ...
 8|$
after huge s3 at bottom, t+2.30:
 1|18
 2|19
 3|20
 4|SHORT | WIDE-xxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxx
 5|xxxxxxxxxxxxxxxxxxxxxxx | HUGE-yyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyy
 6|yyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyy
 7|yyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyy
 8|$
after a key ok, t+2.55:
 1|18
 2|19
 3|20
 4|SHORT | WIDE-xxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxx
 5|xxxxxxxxxxxxxxxxxxxxxxx | HUGE-yyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyy
 6|yyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyy
 7|yyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyy
 8|$ ok
next prompt after recovery, t+3.00:
 1|20
 2|SHORT | WIDE-xxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxx
 3|xxxxxxxxxxxxxxxxxxxxxxx | HUGE-yyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyy
 4|yyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyy
 5|yyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyyy
 6|$ true
 7|... | ... | ...
 8|$
```

Outcome:
wrong display,
mending at the next prompt,
with the prompt row and typing intact.
The single-layout rows wrapped mid-segment and pushed content up the screen,
but zsh kept the prompt on row 8 and the cursor on it.
Typing `ok` gave `$ ok` on row 8 instead of inserting into the wrapped `y` text.
After the next prompt,
rows 6,
7 and 8 held `$ true`,
placeholders and `$`;
the wrapped rows stayed in scrollback.

### First line wider than the window, whole segment moved to its own line

Done:
60 by 12 pane,
wrap layout,
`truncate yes`,
`start once`,
s1 at 0.4 s with `USER masked-***` (15 characters),
s2 at 0.8 s with `GIT branch main` (15 characters),
and s3 at 1.4 s with `CLOCK 2026-12-20 12:34:56` (25 characters).
Their joined width with separators is 61 characters,
over the 59-column limit.
Typed `echo ` at 0.60 s and `ok` at 1.00 s,
then pressed Enter after s3.

```text
# screen capture: wide-whole-wrap, 60x12
after s1, t+0.49:
 1|USER masked-*** | ... | ...
 2|$
after s2, t+0.90:
 1|USER masked-*** | GIT branch main | ...
 2|$ echo
after s3, t+1.50:
 1|USER masked-*** | GIT branch main
 2|CLOCK 2026-12-20 12:34:56
 3|$ echo ok
after command and new prompt, t+1.95:
 1|USER masked-*** | GIT branch main
 2|CLOCK 2026-12-20 12:34:56
 3|$ echo ok
 4|ok
 5|... | ... | ...
 6|$
```

Outcome:
right.
When the clock made the row too wide,
the whole clock segment moved to a second `PROMPT` row,
and `zle reset-prompt` redrew the prompt over rows 1,
2 and 3 with the typed `echo ok` intact.
The next prompt had a clean placeholder row and `$`.
No row was reserved in advance in `PS1`;
the newline inside `PROMPT` made the second row,
and zsh tracked the prompt's height.

### Prompt height shrinking from two rows to one

Done:
60 by 12 pane,
wrap layout,
`truncate yes`,
`start once`,
s1 at 0.4 s (`USER-aaaaaaaaaaaaaaaaaaa`),
s2 at 0.8 s (`GIT-bbbbbbbbbbbbbbbbbbb`),
and s3 at 1.2 s (`LONG-` plus 40 `c` characters),
followed by an update replacing s3 with `SHORT` at 2.0 s.
Typed `cmd` after the update.

```text
# screen capture: prompt-shrinks, 60x12
after s3 made the prompt two rows, t+1.30:
 1|USER-aaaaaaaaaaaaaaaaaaa | GIT-bbbbbbbbbbbbbbbbbbb
 2|LONG-cccccccccccccccccccccccccccccccccccccccc
 3|$
after s3 became shorter, t+2.10:
 1|USER-aaaaaaaaaaaaaaaaaaa | GIT-bbbbbbbbbbbbbbbbbbb | SHORT
 2|$
after typing cmd, t=2.30:
 1|USER-aaaaaaaaaaaaaaaaaaa | GIT-bbbbbbbbbbbbbbbbbbb | SHORT
 2|$ cmd
```

Outcome:
right.
When the prompt lost its second row,
`reset-prompt` moved the prompt row from row 3 to row 2,
and typing continued on row 2.
A prompt height change in `PROMPT` was handled by zsh itself.

### A single segment wider than the window

Done,
with truncation:
40 by 12 pane,
wrap layout,
`truncate yes`,
`start once`,
and one segment at 0.4 s of `LONG-SEGMENT-` plus 45 `z` characters (58 characters).

```text
# screen capture: segment-wider-than-window, 40x12
after the 58-character segment, t+0.50:
 1|LONG-SEGMENT-zzzzzzzzzzzzzzzzzzzzzzzzzz
 2|$
next prompt after recovery, t+1.00:
 1|LONG-SEGMENT-zzzzzzzzzzzzzzzzzzzzzzzzzz
 2|$ true
 3|...
 4|$
```

Outcome:
wrong and mending at the next prompt.
The prototype's wrap layout truncated the row to width minus one,
39 characters,
so the last 19 characters were lost from the screen.
The next prompt was clean,
with a placeholder row and `$`;
the truncated row stayed in scrollback.

Done,
without truncation:
40 by 12 pane,
wrap layout,
`truncate no`,
`start once`,
same 58-character segment at 0.4 s.
Typed `cmd` after it.

```text
# screen capture: segment-wider-no-truncate, 40x12
after the 58-character segment, t+0.50:
 1|LONG-SEGMENT-zzzzzzzzzzzzzzzzzzzzzzzzzzz
 2|zzzzzzzzzzzzzzzzzz
 3|$
after typing cmd, t+0.70:
 1|LONG-SEGMENT-zzzzzzzzzzzzzzzzzzzzzzzzzzz
 2|zzzzzzzzzzzzzzzzzz
 3|$ cmd
next prompt after recovery, t+1.20:
 1|LONG-SEGMENT-zzzzzzzzzzzzzzzzzzzzzzzzzzz
 2|zzzzzzzzzzzzzzzzzz
 3|$ true
 4|...
 5|$
```

Outcome:
wrong display,
mending at the next prompt,
with the editor intact.
A single segment cannot be moved whole to a row when it is wider than the row;
zsh wrapped it mid-segment over rows 1 and 2,
yet placed the prompt row at row 3 and kept `cmd` on that row.
No text was lost and the cursor stayed right.

## Answer

Yes:
with zsh's own `zle reset-prompt`,
a prompt can be shown at once and repainted as each segment's result arrives,
while the user types.
In the recorded run,
the `zle -F` FIFO handler and the `TRAPUSR1` trap both repainted the whole `PROMPT` from the segment results,
segments appeared at their own arrival times,
typing kept its cursor,
insertion point and wrapped lines,
a whole segment moved to its own prompt row,
a prompt could grow and shrink in row count,
clear screen kept the first line,
a completion listing and reverse search survived a repaint,
and zsh placed the prompt row correctly after overflow or a resize.

What breaks it:
- A segment result that arrives after Enter paints on the new prompt's first line,
  unless the old prompt's jobs and descriptors are cancelled or the result is dropped per prompt.
- A trap calling `zle reset-prompt` while zle is inactive prints `TRAPUSR1:zle:16: widgets can only be called when ZLE is active` into the terminal output;
  the trap needs a `zle` guard,
  and then a result that arrives during command output is not shown at all.
- A segment result arriving during a PS2 continuation prompt does not repaint the `PS1` first line;
  it waits for the next prompt.
- A prompt laid out from the terminal width does not re-run its layout on a resize
  unless a `TRAPWINCH` handler calls `build_prompt` and `zle reset-prompt`.
- A single-layout row wider than the window wraps mid-segment over rows,
  scrolling at the bottom,
  even though zsh keeps the prompt row and typed line correct.
- A single segment wider than the window cannot move whole to any row;
  the prototype either truncated it or let the terminal wrap it mid-segment.
- The prototype had no per-prompt teardown and no `before-enter` hook;
  those were not tested.

## What differs from bash

Compared with [the bash repaint evidence][bash-repaint]:

- zsh can redraw its own prompt on request with `zle reset-prompt`;
  bash has no equivalent,
  so the bash prototype had an outside process save the cursor,
  move up reserved rows and restore.
- zsh redraws the whole prompt and its edit buffer,
  including a multi-row prompt whose row count changes;
  the bash prototype depended on a fixed number of blank rows in `PS1`.
- zsh kept the prompt row and the typed line correct in the cases that broke bash's relative painting:
  a wrapped typed line,
  a PS2 continuation,
  a prompt at the bottom row,
  an overflowing segment row,
  and a resize that made the first line wider.
- Ctrl+L in zsh redrew the first line from `PROMPT`;
  in bash Ctrl+L cleared the first line and redrew only its last line.
- zsh kept a completion listing attached and unduplicated when a segment repainted;
  bash's listing caused moved prompt rows.
- During command output,
  the zsh `zle -F` handler did not paint into the output and preserved all output rows;
  the bash writer overwrote `out-2`.
  The zsh `TRAPUSR1` route needed a `zle` guard to avoid printing an error into output.
- zsh's `bck-i-search` search state stayed on its own row while the first line repainted,
  as bash's search prompt stayed on its prompt row.
- A late result after Enter still appeared on the new prompt's first line in both,
  because neither cancelled the old prompt's work;
  in zsh it did not corrupt the command output or the prompt row.
- In both,
  a single segment wider than the window cannot be moved whole to a row;
  bash truncated or broke the prompt row,
  while zsh wrapped it mid-segment and kept the prompt row usable.

[planning]: ../bash-prompt-to-replace-starship.md
[bash-repaint]: repaint-of-a-prompts-first-line-under-plain-readline-2026-12-20.md
