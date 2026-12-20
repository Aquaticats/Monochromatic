# before-enter beside the repaint in zsh: prototype evidence (2026-12-20)

Status on 2026-12-20T17:16:26-05:00:
unapproved and non-final.
This file records one throwaway prototype's answer to one design question;
it makes no recommendation and changes no configuration.
Done and checked by one Pi prototype run on 2026-12-20;
no second reviewer checked it.
Only the project declares work complete (rule `SGO`).
What is open:
an OdyTTY check,
other zsh releases,
a real asynchronous segment program,
and a wrapped multi-row prompt under `before-enter`'s question.

## Question

In zsh,
with this repository's real `before-enter` hook loaded
(`before-enter init zsh`,
whose hook text is in `package/before-enter/cli/src/answering_the_shell_and_the_person/hook_for_zsh.zsh`),
and a prompt that draws itself again through a `zle -F` descriptor handler
calling `zle reset-prompt` when a segment result arrives,
does each keep working in full,
can the prompt's work be ended when a command starts,
and what breaks?

The requirements are in [the planning record][planning],
section `What the owner requires`,
and [the draft design][design],
section `Each shell`,
whose paragraph for zsh this record confirms or corrects:

- each segment is asynchronous to the others and displayed on its own;
- `before-enter` keeps working in full:
  rewriting,
  warning,
  asking and refusing;
- nothing stays running between prompts:
  what a prompt starts ends with that prompt;
- "It's fine if the display is very broken - I know there has to be some sacrifices
  and I'm willing to sacrifice that for async."

The reading to check:
`before-enter` draws its question on `/dev/tty` under the cursor,
so a repaint the shell makes of its own prompt while the question is up
might draw over the question or move the rows under it.

The bash answer beside this one is [the bash record][bash-beside].
The zsh repaint without `before-enter` is [the zsh record][zsh-repaint].
The hooks of `before-enter` in each shell are [the precedent record][precedent].

## What was done and checked

- Built a container image from
  `docker.io/cachyos/cachyos-v4@sha256:11c1cfc3b11f0b9594f4931d3bde8724411e07dc53648012273e9759d36579bb`
  with `Containerfile` holding one `RUN` line:
  `pacman -Sy --noconfirm zsh tmux zsh-doc || true`.
  Built image:
  `localhost/zsh-before-enter-repaint-proto:2026-12-20`,
  image ID `9104d7ed4f552cb7e61e98670a09425c1cac3f3ae396217ceb7f54ff160dd137`,
  digest `sha256:47b69e2888ed227099b7cdf550bfe8352a3d071321ad61fae19018e1d757dcad`.
  Pacman's post-install hooks printed `could not isolate the network (Operation not permitted)`
  and `|| true` let the build finish;
  zsh and tmux ran normally afterward.
  The built image and its container were removed after the cases.
- Ran every case in a `podman run` container with `--cpus 1`,
  `--memory 1g`,
  `--pids-limit 256`,
  `--blkio-weight 10`,
  `--rm`,
  and a writable `/work` mount only.
- Releases inside the container:
  `zsh 5.9.3-1.1` (`zsh 5.9.3 (x86_64-pc-linux-gnu)`),
  `tmux 3.8_a-1.1` (`tmux 3.8a`),
  `zsh-doc 5.9.3-1.1`,
  `python 3.14.10-4`,
  and `before-enter 0.1.0-alpha.10`.
  The `before-enter` binary was copied from the installed real program at
  `~/.local/share/monochromatic-dev/toolchain-global/cargo-monochromatic-before-enter/current/before-enter`,
  SHA-256 `17c4ec63b01b74df910f535049d81a3c2fd08a2c4392bc416cc9d06293dc0aee`.
  Its zsh hook mark was `bc05c5c4d3e6ea95`.
- Loaded the real hook with `eval "$(/work/bin/before-enter init zsh)"`,
  and loaded the prototype block before or after that line in the two orders.
  Each case's rules were written under the throwaway home's `.config/monochromatic-dev/before-enter/rules.jsonc`.
- For the check window,
  a wrapper on `PATH` named `before-enter` slept 0.5 s before executing `/work/bin/before-enter "$@"`.
  Every case used it,
  so every Enter's check took at least 0.5 s,
  including the second Enter after a line was handed back for editing.
  The program after the sleep was the real `before-enter`.
- Started each case in its own `tmux 3.8a` server and 80 by 24 pane,
  with a throwaway `HOME`,
  `TERM=screen-256color`,
  and a fresh case folder.
  Keys went through `tmux send-keys`;
  screens were read with `tmux capture-pane -p`
  and the pane cursor from `tmux display-message`.
  Every screen excerpt in section `Case results` is quoted from those captures.
  Blank rows are omitted and their row numbers still show;
  `tmux capture-pane` trims trailing spaces.
- Took every segment text (`SEG1-ALPHA` through `SEG6-LATE`) as a made-up input fixture,
  not as another program's output.
  The worker is a Python process started per prompt that polls a result folder
  and writes each new result to the prompt's FIFO.
  Command output in the captures came from real commands run in that shell.
- Read the redraw and handler behaviour from the installed manual of zsh 5.9.3,
  `/usr/share/info/zsh.info-2.gz`,
  node `Zle Builtins`:
  `reset-prompt` re-expands both prompts and redisplays the edit buffer;
  `zle -F FD HANDLER` runs `HANDLER` while zle is attempting to read data from
  the terminal and the handled descriptors;
  `zle -F FD` with no handler removes the handler;
  the caller must make its own arrangements when zle is not active.
- Touched no host shell file,
  installed nothing on the host,
  ran no interactive shell in the owner's session,
  and posted nothing to GitHub or any other service.
  The container was stopped and removed,
  and the built image was removed,
  after the cases.

The host and container commands were:

```bash
# host and container commands for the recorded run
podman build --tag localhost/zsh-before-enter-repaint-proto:2026-12-20 \
  --file Containerfile .
podman run --detach --rm --name pi-zsh-before-enter-final \
  --cpus 1 --memory 1g --pids-limit 256 --blkio-weight 10 \
  -v <scratch>/work:/work:rw \
  localhost/zsh-before-enter-repaint-proto:2026-12-20 sleep infinity
podman exec pi-zsh-before-enter-final python3 /work/keep/run_cases.py \
  --out-root /work/cases-records-2026-12-20 \
  --scenario-dir /work/record-scenarios
podman stop pi-zsh-before-enter-final
podman image rm localhost/zsh-before-enter-repaint-proto:2026-12-20
```

One case directly:

```bash
# one harness run inside the container
python3 /work/keep/harness.py \
  --scenario /work/record-scenarios/no-rule-ended-ours-then-hook.json \
  --out-root /work/cases-records-2026-12-20
```

## Limits

- `tmux` capture shows what tmux 3.8a held in its screen buffer,
  not what OdyTTY draws.
  OdyTTY was not probed.
- Only zsh 5.9.3 was run.
  Other zsh releases were not run.
- Only the `zle -F` route was built.
  The `TRAPUSR1` route of [the zsh record][zsh-repaint] was not repeated.
- The prompt was a single layout of one segment row and the `$ ` prompt row.
  Whole-segment wrap,
  reserved rows,
  a resize,
  clear screen,
  completion,
  history search,
  vi mode and `read -e` were not rerun here;
  the last four of those are in [the zsh record][zsh-repaint].
- The worker relays made-up fixture result files every 10 ms.
  No real Git status,
  tool version or other asynchronous segment program was started.
- The planted 0.5 s wrapper made the check window long enough to write a result during it.
  It also delayed the second check after a line was handed back for editing.
- Each case ran once per arm and per loading order.
  No stress or timing measurement was made.
- The control arm deliberately left each prompt's worker and descriptor handler alive across commands and new prompts.
  The harness killed each case's recorded workers when the case ended.

## Prototype code

### The fixture worker

```python
# prototype worker.py
#!/usr/bin/env python3
"""Throwaway prompt worker: relays fixture segment results to the prompt's FIFO."""
import argparse
import os
import time


def log_event(path, text):
    with open(path, 'a', encoding='utf-8') as handle:
        handle.write(text + '\n')


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument('--fifo', required=True)
    parser.add_argument('--dir', required=True)
    parser.add_argument('--order', required=True)
    parser.add_argument('--pidfile', required=True)
    parser.add_argument('--gen', required=True)
    parser.add_argument('--events', required=True)
    args = parser.parse_args()
    order = [name for name in args.order.split(',') if name]
    with open(args.pidfile, 'w', encoding='utf-8') as handle:
        handle.write(str(os.getpid()) + '\n')
    log_event(args.events, 'worker gen %s pid %d start %.6f' % (args.gen, os.getpid(), time.time()))
    fd = os.open(args.fifo, os.O_WRONLY | os.O_APPEND)
    seen = {}
    try:
        while True:
            for segment_id in order:
                path = os.path.join(args.dir, segment_id)
                try:
                    with open(path, encoding='utf-8') as handle:
                        value = handle.read().rstrip('\n')
                except FileNotFoundError:
                    continue
                if seen.get(segment_id) != value:
                    seen[segment_id] = value
                    os.write(fd, (segment_id + '\t' + value + '\n').encode())
                    log_event(args.events, 'worker gen %s wrote %s value %s at %.6f' % (
                        args.gen, segment_id, value, time.time()))
            time.sleep(0.01)
    finally:
        os.close(fd)


if __name__ == '__main__':
    main()
```

### The zsh startup template

The harness replaces `# __HOOK_BEFORE_OURS__` and `# __HOOK_AFTER_OURS__`
with the `eval "$(/work/bin/before-enter init zsh)"` line,
in place and empty respectively for the two loading orders.

```zsh
# prototype zshrc.template
# Throwaway zsh prototype: before-enter beside a zle -F reset-prompt repaint.
# Common setup.
setopt no_monitor no_notify no_beep
zmodload zsh/datetime
PROTO_DIR=${PROTO_DIR:-/work/cases/default}
HISTFILE=$PROTO_DIR/home/.zsh_history
HISTSIZE=100
SAVEHIST=100
setopt no_append_history
PROMPT=$'$ '
PROMPT2=$'> '
RPROMPT=''
autoload -Uz compinit
compinit -u -d "$PROTO_DIR/zcompdump"

# __HOOK_BEFORE_OURS__

# The prompt's own hook: a worker per prompt relays fixture results over a FIFO
# and the zle -F handler builds the prompt again and calls zle reset-prompt.
typeset -g LAYOUT=single
typeset -g END_WORKER=yes
typeset -g CD_DIR=""
typeset -ga ORDER=()
typeset -gA SEG=()
typeset -ga FD_LIST=()
typeset -gA WORKER_PIDS=()
typeset -g WORKER_GEN=0
typeset -g RUN_GEN=0

load_config() {
  local line rest id
  if [[ -r $PROTO_DIR/config ]]; then
    while IFS= read -r line || [[ -n $line ]]; do
      case $line in
        layout\ *) LAYOUT=${line#layout } ;;
        end_worker\ *) END_WORKER=${line#end_worker } ;;
        cd\ *) CD_DIR=${line#cd } ;;
        seg\ *)
          id=${line#seg }
          ORDER+=("$id")
          ;;
      esac
    done < "$PROTO_DIR/config"
  fi
}
load_config

build_prompt() {
  local id val out
  out=""
  for id in "${ORDER[@]}"; do
    val=${SEG[$id]:-...}
    val=${val//\%/%%}
    if [[ -z $out ]]; then
      out=$val
    else
      out="$out | $val"
    fi
  done
  PROMPT=$out$'\n$ '
}

handle_segment_fd() {
  local fd=$1 id val line
  if IFS= read -r -u $fd line; then
    id=${line%%$'\t'*}
    val=${line#*$'\t'}
    [[ -n $id ]] && SEG[$id]=$val
    build_prompt
    print -r -- "handler fd $fd id $id value $val gen $RUN_GEN at $EPOCHREALTIME" >> "$PROTO_DIR/events.log"
    zle reset-prompt
  else
    zle -F $fd 2>/dev/null
  fi
}

end_prompt_work() {
  local fd pid
  pid=${WORKER_PIDS[$WORKER_GEN]:-}
  print -r -- "preexec gen $RUN_GEN worker $pid end-worker=$END_WORKER at $EPOCHREALTIME" >> "$PROTO_DIR/events.log"
  [[ $END_WORKER == yes ]] || return 0
  for fd in "${FD_LIST[@]}"; do
    zle -F $fd 2>/dev/null
    exec {fd}>&- 2>/dev/null
  done
  FD_LIST=()
  if [[ -n $pid ]]; then
    kill -TERM $pid 2>/dev/null
    print -r -- "preexec killed worker $pid at $EPOCHREALTIME" >> "$PROTO_DIR/events.log"
  fi
  WORKER_PIDS[$WORKER_GEN]=
}

precmd() {
  local id fd dir fifo pid
  if [[ -n $CD_DIR && $PWD != $CD_DIR ]]; then
    builtin cd -q -- "$CD_DIR"
  fi
  RUN_GEN=$(( RUN_GEN + 1 ))
  WORKER_GEN=$RUN_GEN
  SEG=()
  for id in "${ORDER[@]}"; do SEG[$id]=...; done
  FD_LIST=()
  build_prompt
  dir=$PROTO_DIR/results.$RUN_GEN
  mkdir -p -- "$dir"
  fifo=$PROTO_DIR/fifo.$RUN_GEN
  mkfifo -m 600 -- "$fifo"
  exec {fd}<>"$fifo"
  FD_LIST+=("$fd")
  zle -F $fd handle_segment_fd
  python3 -B /work/keep/worker.py --fifo "$fifo" --dir "$dir" \
    --order "${(j:,:)ORDER}" --pidfile "$PROTO_DIR/worker.$RUN_GEN.pid" \
    --gen "$RUN_GEN" --events "$PROTO_DIR/events.log" &!
  pid=$!
  WORKER_PIDS[$RUN_GEN]=$pid
  print -r -- "$RUN_GEN" > "$PROTO_DIR/gen.tmp"
  mv -- "$PROTO_DIR/gen.tmp" "$PROTO_DIR/gen"
  print -r -- "precmd gen $RUN_GEN worker $pid at $EPOCHREALTIME" >> "$PROTO_DIR/events.log"
}

preexec() {
  end_prompt_work
}

# __HOOK_AFTER_OURS__
```

The slow check wrapper:

```sh
# prototype slow-bin/before-enter
#!/bin/sh
sleep 0.5
exec /work/bin/before-enter "$@"
```

### The harness

```python
# prototype harness.py
#!/usr/bin/env python3
"""Throwaway harness: run one zsh before-enter repaint case in tmux and capture its screen."""
import argparse
import json
import os
import shutil
import subprocess
import sys
import time


def tmux_env(case_dir):
    return {
        'PATH': '/usr/bin:/bin',
        'HOME': os.path.join(case_dir, 'driverhome'),
        'TMUX_TMPDIR': os.path.join(case_dir, 'tmux'),
    }


def tmux(case_dir, *args, check=True):
    return subprocess.run(
        ['tmux', '-L', 'main', '-f', '/dev/null', *args],
        env=tmux_env(case_dir),
        text=True,
        stdout=subprocess.PIPE,
        stderr=subprocess.PIPE,
        check=check,
    )


class Case:
    def __init__(self, scenario, out_root):
        self.scenario = scenario
        self.name = scenario['name']
        self.case_dir = os.path.join(out_root, self.name)
        self.log_lines = []

    def log(self, text):
        self.log_lines.append(text)
        print(text, flush=True)

    def setup(self):
        if os.path.exists(self.case_dir):
            raise SystemExit('case directory already exists: ' + self.case_dir)
        for name in ['home', 'work', 'tmp', 'tmux', 'driverhome', 'captures']:
            os.makedirs(os.path.join(self.case_dir, name), exist_ok=True)
        os.chmod(os.path.join(self.case_dir, 'tmux'), 0o700)
        os.makedirs(os.path.join(
            self.case_dir, 'home', '.config', 'monochromatic-dev', 'before-enter'), exist_ok=True)
        os.makedirs(os.path.join(self.case_dir, 'home', '.local', 'state'), exist_ok=True)
        config = [
            'layout ' + self.scenario.get('layout', 'single'),
            'end_worker ' + ('yes' if self.scenario.get('end_worker', True) else 'no'),
            'cd ' + os.path.join(self.case_dir, 'work'),
        ]
        for segment_id in self.scenario['segments']:
            config.append('seg ' + segment_id)
        with open(os.path.join(self.case_dir, 'config'), 'w', encoding='utf-8') as handle:
            handle.write('\n'.join(config) + '\n')
        with open(os.path.join(
                self.case_dir, 'home', '.config', 'monochromatic-dev',
                'before-enter', 'rules.jsonc'), 'w', encoding='utf-8') as handle:
            json.dump(self.scenario['rules'], handle)
        with open('/work/keep/zshrc.template', encoding='utf-8') as handle:
            template = handle.read()
        hook_line = 'eval "$(/work/bin/before-enter init zsh)"\n'
        if self.scenario['order'] == 'ours-then-hook':
            before, after = '', hook_line
        else:
            before, after = hook_line, ''
        zshrc = template.replace('# __HOOK_BEFORE_OURS__', before)
        zshrc = zshrc.replace('# __HOOK_AFTER_OURS__', after)
        with open(os.path.join(self.case_dir, 'home', '.zshrc'), 'w', encoding='utf-8') as handle:
            handle.write(zshrc)

    def start(self):
        cols, rows = self.scenario.get('size', [80, 24])
        home = os.path.join(self.case_dir, 'home')
        work = os.path.join(self.case_dir, 'work')
        tmp = os.path.join(self.case_dir, 'tmp')
        proto = self.case_dir
        path = ('/work/slow-bin:/work/bin:/usr/bin:/bin' if self.scenario.get('slow')
                else '/work/bin:/usr/bin:/bin')
        command = (
            f'exec env -i HOME={home} ZDOTDIR={home} TERM=screen-256color '
            f'PATH={path} TMPDIR={tmp} PROTO_DIR={proto} /usr/bin/zsh -d -i'
        )
        tmux(self.case_dir, 'new-session', '-d', '-s', 'main',
             '-x', str(cols), '-y', str(rows), '-c', work, command)
        deadline = time.time() + 6.0
        while time.time() < deadline:
            if self.raw_capture().find('$') >= 0 and os.path.exists(os.path.join(self.case_dir, 'gen')):
                break
            time.sleep(0.05)
        time.sleep(0.25)

    def raw_capture(self):
        result = tmux(self.case_dir, 'capture-pane', '-p', '-t', 'main', check=False)
        return result.stdout

    def capture(self, label):
        raw = self.raw_capture()
        cursor = tmux(self.case_dir, 'display-message', '-p', '-t', 'main',
                      '#{cursor_y},#{cursor_x}').stdout.strip()
        lines = raw.splitlines()
        pretty = []
        for index, line in enumerate(lines, 1):
            if line.strip():
                pretty.append(f'{index:2d}|{line}')
        text = '\n'.join(pretty)
        path = os.path.join(self.case_dir, 'captures', label + '.txt')
        with open(path, 'w', encoding='utf-8') as handle:
            handle.write(text + f'\ncursor={cursor}\n')
        self.log(f'--- capture {label} (cursor {cursor}) ---\n{text}\n--- end {label} ---')

    def gen_number(self):
        with open(os.path.join(self.case_dir, 'gen'), encoding='utf-8') as handle:
            return handle.read().strip()

    def write_result(self, target, segment_id, value):
        if target == 'current':
            gen = self.gen_number()
        elif target == 'previous':
            gen = str(int(self.gen_number()) - 1)
        else:
            gen = str(target)
        directory = os.path.join(self.case_dir, 'results.' + gen)
        tmp_path = os.path.join(directory, '.' + segment_id + '.tmp')
        with open(tmp_path, 'w', encoding='utf-8') as handle:
            handle.write(value)
        os.replace(tmp_path, os.path.join(directory, segment_id))
        self.log(f'--- wrote result gen {gen} {segment_id}={value} ---')

    def worker_check(self, gen, label):
        pid_path = os.path.join(self.case_dir, f'worker.{gen}.pid')
        if not os.path.exists(pid_path):
            self.log(f'--- worker gen {gen} {label}: no pid file ---')
            return
        with open(pid_path, encoding='utf-8') as handle:
            pid = int(handle.read().strip())
        try:
            os.kill(pid, 0)
            alive = 'alive'
        except ProcessLookupError:
            alive = 'dead'
        except PermissionError:
            alive = 'alive (permission)'
        self.log(f'--- worker gen {gen} pid {pid} {label}: {alive} ---')

    def wait_for(self, needle, timeout):
        deadline = time.time() + timeout
        while time.time() < deadline:
            if needle in self.raw_capture():
                return
            time.sleep(0.03)
        self.log(f'--- wait_for {needle!r} timed out ---')

    def run_step(self, step):
        kind = step['type']
        if kind == 'type':
            tmux(self.case_dir, 'send-keys', '-t', 'main', '-l', '--', step['text'])
        elif kind == 'key':
            tmux(self.case_dir, 'send-keys', '-t', 'main', step['key'])
        elif kind == 'sleep':
            time.sleep(step['seconds'])
        elif kind == 'capture':
            self.capture(step['label'])
        elif kind == 'result':
            self.write_result(step['target'], step['id'], step['value'])
        elif kind == 'wait_for':
            self.wait_for(step['text'], step.get('timeout', 5.0))
        elif kind == 'worker_check':
            self.worker_check(step['gen'], step['label'])
        elif kind == 'log':
            self.log('--- ' + step['text'] + ' ---')
        else:
            raise SystemExit('unknown step type: ' + kind)

    def history(self):
        path = os.path.join(self.case_dir, 'home', '.zsh_history')
        if not os.path.exists(path):
            self.log('--- history file missing ---')
            return
        with open(path, encoding='utf-8', errors='replace') as handle:
            text = handle.read()
        self.log('--- history file ---\n' + text + '--- end history file ---')

    def files(self):
        work = os.path.join(self.case_dir, 'work')
        self.log('--- work files: ' + ' '.join(sorted(os.listdir(work))) + ' ---')

    def events(self):
        path = os.path.join(self.case_dir, 'events.log')
        if not os.path.exists(path):
            self.log('--- events log missing ---')
            return
        with open(path, encoding='utf-8', errors='replace') as handle:
            text = handle.read()
        self.log('--- events log ---\n' + text + '--- end events log ---')

    def run(self):
        self.setup()
        self.start()
        self.capture('initial')
        try:
            for step in self.scenario['steps']:
                self.run_step(step)
        finally:
            self.files()
            self.events()
            self.history()
            try:
                tmux(self.case_dir, 'kill-server', check=False)
            except Exception:
                pass
            for name in os.listdir(self.case_dir):
                if name.startswith('worker.') and name.endswith('.pid'):
                    try:
                        with open(os.path.join(self.case_dir, name), encoding='utf-8') as handle:
                            pid = int(handle.read().strip())
                        os.kill(pid, 15)
                    except Exception:
                        pass
            with open(os.path.join(self.case_dir, 'log.txt'), 'w', encoding='utf-8') as handle:
                handle.write('\n'.join(self.log_lines) + '\n')


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument('--scenario', required=True)
    parser.add_argument('--out-root', required=True)
    args = parser.parse_args()
    with open(args.scenario, encoding='utf-8') as handle:
        scenario = json.load(handle)
    Case(scenario, args.out_root).run()
    print(os.path.join(args.out_root, scenario['name'], 'log.txt'))


if __name__ == '__main__':
    main()
```

### The case runner

```python
# prototype run_cases.py
#!/usr/bin/env python3
"""Throwaway case runner: builds each scenario and runs the zsh harness."""
import argparse
import json
import os
import subprocess
import sys


RULES = {
    'no-rule': {'rules': []},
    'rewrite': {'rules': [{
        'name': 'rewrite-echo',
        'when': '^echo typed(?:\\s|$)',
        'rewrite': {
            'replace': '^echo typed',
            'with': "printf 'rewritten-first\\n'; sleep 1.0; printf 'rewritten-second\\n'",
        },
    }]},
    'warn': {'rules': [{
        'name': 'warn-touch',
        'when': '^touch warned(?:\\s|$)',
        'warn': 'this command is warned about',
    }]},
    'hold': {'rules': [{
        'name': 'ask',
        'when': '^touch held(?:\\s|$)',
        'rewrite': {'replace': '^touch held', 'with': 'touch changed'},
        'hold': True,
    }]},
    'multiline': {'rules': [{
        'name': 'touch-typed-to-changed',
        'when': '^touch typed(?:\\s|$)',
        'rewrite': {'replace': '^touch typed', 'with': 'touch changed'},
    }]},
}


def capture(label):
    return {'type': 'capture', 'label': label}


def sleep(seconds):
    return {'type': 'sleep', 'seconds': seconds}


def result(segment_id, value, target='current'):
    return {'type': 'result', 'id': segment_id, 'value': value, 'target': str(target)}


def key(name):
    return {'type': 'key', 'key': name}


def typed(text):
    return {'type': 'type', 'text': text}


def finish_history(capture_name='after-history'):
    return [
        key('C-u'), typed('fc -W'), key('Enter'),
        sleep(1.0), capture(capture_name),
    ]


def command_steps(typed_command, segments=('s1', 's2', 's3', 's4')):
    return [
        typed(typed_command),
        sleep(0.05),
        result('s1', 'SEG1-ALPHA'),
        sleep(0.15),
        capture('before-enter'),
        key('Enter'),
        sleep(0.15),
        result('s2', 'SEG2-BETA'),
        sleep(0.12),
        capture('during-check'),
        sleep(0.45),
        result('s3', 'SEG3-GAMMA'),
        sleep(0.12),
        capture('during-command'),
        {'type': 'worker_check', 'gen': 1, 'label': 'during command'},
        sleep(1.05),
        capture('after-command'),
        result('s4', 'SEG4-DELTA', 1),
        sleep(0.25),
        capture('late-result-at-new-prompt'),
    ] + finish_history()


def hold_prefix():
    return [
        typed("touch held; printf 'held-first\\n'; sleep 1.0; printf 'held-second\\n'"),
        sleep(0.05),
        result('s1', 'SEG1-ALPHA'),
        sleep(0.15),
        capture('before-enter'),
        key('Enter'),
        sleep(0.15),
        result('s2', 'SEG2-BETA'),
        sleep(0.12),
        capture('during-check'),
        {'type': 'wait_for', 'text': 'held the line', 'timeout': 5.0},
        sleep(0.12),
        capture('question-up'),
        result('s3', 'SEG3-GAMMA'),
        sleep(0.15),
        capture('during-question'),
        {'type': 'worker_check', 'gen': 1, 'label': 'at question'},
    ]


def hold_run_steps():
    return hold_prefix() + [
        key('Enter'),
        sleep(0.30),
        result('s4', 'SEG4-DELTA'),
        sleep(0.12),
        capture('during-command'),
        {'type': 'worker_check', 'gen': 1, 'label': 'during command'},
        sleep(1.15),
        capture('after-command'),
        result('s5', 'SEG5-EPSILON', 1),
        sleep(0.25),
        capture('late-result-at-new-prompt'),
    ] + finish_history()


def hold_edit_steps():
    return hold_prefix() + [
        key('Tab'),
        sleep(0.35),
        capture('after-edit'),
        result('s4', 'SEG4-DELTA', 1),
        sleep(0.15),
        capture('after-edit-segment'),
        {'type': 'worker_check', 'gen': 1, 'label': 'after edit'},
        key('Enter'),
        sleep(0.15),
        result('s5', 'SEG5-EPSILON', 1),
        sleep(0.12),
        capture('during-check-after-edit'),
        sleep(0.45),
        result('s6', 'SEG6-ZETA', 1),
        sleep(0.12),
        capture('during-command'),
        {'type': 'worker_check', 'gen': 1, 'label': 'during command'},
        sleep(1.15),
        capture('after-command'),
        result('s6', 'SEG6-LATE', 1),
        sleep(0.25),
        capture('late-result-at-new-prompt'),
    ] + finish_history()


def after_answer_steps(answer_key, next_command, segment_name):
    return hold_prefix() + [
        key(answer_key),
        sleep(0.35),
        capture('after-' + segment_name),
        result('s4', 'SEG4-DELTA', 1),
        sleep(0.15),
        capture('after-' + segment_name + '-segment'),
        {'type': 'worker_check', 'gen': 1, 'label': 'after ' + segment_name},
        key('C-u'),
        typed(next_command),
        key('Enter'),
        sleep(0.15),
        result('s5', 'SEG5-EPSILON', 1),
        sleep(0.12),
        capture('during-check-post-' + segment_name),
        sleep(0.45),
        result('s6', 'SEG6-ZETA', 1),
        sleep(0.12),
        capture('during-command'),
        {'type': 'worker_check', 'gen': 1, 'label': 'during command'},
        sleep(1.0),
        capture('after-command'),
        result('s6', 'SEG6-LATE', 1),
        sleep(0.25),
        capture('late-result-at-new-prompt'),
    ] + finish_history()


def multiline_steps():
    return [
        typed('if true; then'),
        sleep(0.05),
        result('s1', 'SEG1-ALPHA'),
        sleep(0.15),
        capture('before-enter'),
        key('Enter'),
        sleep(0.15),
        result('s2', 'SEG2-BETA'),
        sleep(0.12),
        capture('during-check-line1'),
        sleep(0.45),
        capture('at-ps2-line1'),
        result('s3', 'SEG3-GAMMA'),
        sleep(0.15),
        capture('during-ps2'),
        typed("touch typed; printf 'multi-first\\n'; sleep 1.0; printf 'multi-second\\n'"),
        sleep(0.05),
        key('Enter'),
        sleep(0.15),
        result('s4', 'SEG4-DELTA'),
        sleep(0.12),
        capture('during-check-line2'),
        sleep(0.45),
        capture('at-ps2-line2'),
        typed('fi'),
        sleep(0.05),
        key('Enter'),
        sleep(0.15),
        result('s5', 'SEG5-EPSILON'),
        sleep(0.12),
        capture('during-final-check'),
        sleep(0.45),
        result('s6', 'SEG6-ZETA'),
        sleep(0.12),
        capture('during-command'),
        {'type': 'worker_check', 'gen': 1, 'label': 'during command'},
        sleep(1.1),
        capture('after-command'),
        result('s6', 'SEG6-LATE', 1),
        sleep(0.25),
        capture('late-result-at-new-prompt'),
    ] + finish_history()


CASES = {
    'no-rule': {
        'segments': ['s1', 's2', 's3', 's4'], 'slow': True, 'rule': 'no-rule',
        'steps': command_steps("printf 'out-first\\n'; sleep 1.0; printf 'out-second\\n'"),
    },
    'rewrite': {
        'segments': ['s1', 's2', 's3', 's4'], 'slow': True, 'rule': 'rewrite',
        'steps': command_steps('echo typed'),
    },
    'warn': {
        'segments': ['s1', 's2', 's3', 's4'], 'slow': True, 'rule': 'warn',
        'steps': command_steps(
            "touch warned; printf 'warned-first\\n'; sleep 1.0; printf 'warned-second\\n'"),
    },
    'hold-run': {
        'segments': ['s1', 's2', 's3', 's4', 's5'], 'slow': True, 'rule': 'hold',
        'steps': hold_run_steps(),
    },
    'hold-edit': {
        'segments': ['s1', 's2', 's3', 's4', 's5', 's6'], 'slow': True, 'rule': 'hold',
        'steps': hold_edit_steps(),
    },
    'hold-drop': {
        'segments': ['s1', 's2', 's3', 's4', 's5', 's6'], 'slow': True, 'rule': 'hold',
        'steps': after_answer_steps(
            'Escape', "sleep 0.8; printf 'post-drop\\n'", 'drop'),
    },
    'ask-ctrl-c': {
        'segments': ['s1', 's2', 's3', 's4', 's5', 's6'], 'slow': True, 'rule': 'hold',
        'steps': after_answer_steps(
            'C-c', "sleep 0.8; printf 'post-ctrlc\\n'", 'ctrl-c'),
    },
    'multiline': {
        'segments': ['s1', 's2', 's3', 's4', 's5', 's6'], 'slow': True, 'rule': 'multiline',
        'steps': multiline_steps(),
    },
}


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument('--out-root', required=True)
    parser.add_argument('--scenario-dir', required=True)
    parser.add_argument('--filter', default='')
    parser.add_argument('--orders', default='ours-then-hook,hook-then-ours')
    parser.add_argument('--arms', default='ended,control')
    args = parser.parse_args()
    os.makedirs(args.out_root, exist_ok=True)
    os.makedirs(args.scenario_dir, exist_ok=True)
    orders = [x for x in args.orders.split(',') if x]
    arms = [x for x in args.arms.split(',') if x]
    for case_name, spec in CASES.items():
        if args.filter and args.filter not in case_name:
            continue
        for order in orders:
            for arm in arms:
                name = f'{case_name}-{arm}-{order}'
                scenario = {
                    'name': name,
                    'order': order,
                    'end_worker': arm == 'ended',
                    'size': [80, 24],
                    'layout': 'single',
                    'slow': spec['slow'],
                    'segments': spec['segments'],
                    'rules': RULES[spec['rule']],
                    'steps': spec['steps'],
                }
                path = os.path.join(args.scenario_dir, name + '.json')
                with open(path, 'w', encoding='utf-8') as handle:
                    json.dump(scenario, handle, indent=2)
                    handle.write('\n')
                print('=== running', name, '===', flush=True)
                subprocess.run(
                    [sys.executable, '/work/keep/harness.py',
                     '--scenario', path, '--out-root', args.out_root],
                    check=True,
                )


if __name__ == '__main__':
    main()
```

## Case results

Every case ran in both arms and both loading orders.
In every case the two loading orders gave byte-identical captures and history;
the screen blocks in this section quote one order.
In each case,
a result was written before Enter,
a result while the check or the question was up,
and a result after the command started.
For the control arm,
only the screens that differed from the worker-ended arm are quoted;
all other captures were identical byte for byte.
The history blocks quote `.zsh_history`;
`fc -W` is the command that wrote the file.
Every screen block is 80 by 24 unless stated.

### A line no rule touches

Done:
typed `printf 'out-first\n'; sleep 1.0; printf 'out-second\n'`,
rule set empty,
a result `s1` before Enter with `SEG1-ALPHA`,
a result `s2` during the check with `SEG2-BETA`,
a result `s3` during the command with `SEG3-GAMMA`,
and a result `s4` after the new prompt with `SEG4-DELTA` in the old prompt's result folder.
The worker-ended history entry:

```text
# history file: no-rule-ended-ours-then-hook
printf 'out-first\n'; sleep 1.0; printf 'out-second\n'
fc -W
```

The worker-ended screens:

```text
# screen capture: no-rule-ended-ours-then-hook, 80x24
--- before-enter ---
 1|SEG1-ALPHA | ... | ... | ...
 2|$ printf 'out-first\n'; sleep 1.0; printf 'out-second\n'
cursor=1,56
--- during-check ---
 1|SEG1-ALPHA | ... | ... | ...
 2|$ printf 'out-first\n'; sleep 1.0; printf 'out-second\n'
cursor=1,56
--- during-command ---
 1|SEG1-ALPHA | ... | ... | ...
 2|$ printf 'out-first\n'; sleep 1.0; printf 'out-second\n'
 3|out-first
cursor=3,0
--- after-command ---
 1|SEG1-ALPHA | ... | ... | ...
 2|$ printf 'out-first\n'; sleep 1.0; printf 'out-second\n'
 3|out-first
 4|out-second
 5|... | ... | ... | ...
 6|$
cursor=5,2
--- late-result-at-new-prompt ---
 1|SEG1-ALPHA | ... | ... | ...
 2|$ printf 'out-first\n'; sleep 1.0; printf 'out-second\n'
 3|out-first
 4|out-second
 5|... | ... | ... | ...
 6|$
cursor=5,2
```

The command ran and printed `out-first` and `out-second`;
the work folder held nothing.
The worker check during the command reported `worker gen 1 pid 69 during command: dead`.
Outcome:
right for the command,
history,
output and new prompt.
The result written during the check was not painted there or on the next prompt;
the preexec cleanup discarded it with the prompt's descriptor.

Control arm,
worker not ended:

```text
# screen capture: no-rule-control-ours-then-hook, 80x24
--- after-command ---
 1|SEG1-ALPHA | ... | ... | ...
 2|$ printf 'out-first\n'; sleep 1.0; printf 'out-second\n'
 3|out-first
 4|out-second
 5|... | SEG2-BETA | SEG3-GAMMA | ...
 6|$
cursor=5,2
--- late-result-at-new-prompt ---
 1|SEG1-ALPHA | ... | ... | ...
 2|$ printf 'out-first\n'; sleep 1.0; printf 'out-second\n'
 3|out-first
 4|out-second
 5|... | SEG2-BETA | SEG3-GAMMA | SEG4-DELTA
 6|$
cursor=5,2
```

The command,
history and output were right,
and the worker check reported `alive` during the command.
Outcome:
wrong on the new prompt,
mending at the next prompt;
the stale row stayed in scrollback.
The queued `SEG2-BETA` and `SEG3-GAMMA` painted on the new prompt's first line,
then the late `SEG4-DELTA` painted too.

### A line a rule rewrites

Done:
typed `echo typed`,
rule `rewrite-echo` rewrote it to `printf 'rewritten-first\n'; sleep 1.0; printf 'rewritten-second\n'`,
with the same result schedule as the no-rule case.
The worker-ended history entry:

```text
# history file: rewrite-ended-ours-then-hook
printf 'rewritten-first\n'; sleep 1.0; printf 'rewritten-second\n'
fc -W
```

The worker-ended screens:

```text
# screen capture: rewrite-ended-ours-then-hook, 80x24
--- before-enter ---
 1|SEG1-ALPHA | ... | ... | ...
 2|$ echo typed
cursor=1,12
--- during-check ---
 1|SEG1-ALPHA | ... | ... | ...
 2|$ echo typed
cursor=1,12
--- during-command ---
 1|SEG1-ALPHA | ... | ... | ...
 2|$ echo typed
 3|before-enter: you typed: echo typed
 4|SEG1-ALPHA | ... | ... | ...
 5|$ printf 'rewritten-first\n'; sleep 1.0; printf 'rewritten-second\n'
 6|rewritten-first
cursor=6,0
--- after-command ---
 1|SEG1-ALPHA | ... | ... | ...
 2|$ echo typed
 3|before-enter: you typed: echo typed
 4|SEG1-ALPHA | ... | ... | ...
 5|$ printf 'rewritten-first\n'; sleep 1.0; printf 'rewritten-second\n'
 6|rewritten-first
 7|rewritten-second
 8|... | ... | ... | ...
 9|$
cursor=8,2
--- late-result-at-new-prompt ---
 1|SEG1-ALPHA | ... | ... | ...
 2|$ echo typed
 3|before-enter: you typed: echo typed
 4|SEG1-ALPHA | ... | ... | ...
 5|$ printf 'rewritten-first\n'; sleep 1.0; printf 'rewritten-second\n'
 6|rewritten-first
 7|rewritten-second
 8|... | ... | ... | ...
 9|$
cursor=8,2
```

The rewritten command ran and printed `rewritten-first` and `rewritten-second`;
`echo typed` did not run.
The worker check during the command reported `dead`.
The prompt row zsh redrew over the rewritten command kept `SEG1-ALPHA`,
because no repaint ran while the check was up.
Outcome:
right for the rewrite,
command,
history and new prompt;
the result that arrived during the check was discarded at command start.

Control arm,
worker not ended:

```text
# screen capture: rewrite-control-ours-then-hook, 80x24
--- after-command ---
 1|SEG1-ALPHA | ... | ... | ...
 2|$ echo typed
 3|before-enter: you typed: echo typed
 4|SEG1-ALPHA | ... | ... | ...
 5|$ printf 'rewritten-first\n'; sleep 1.0; printf 'rewritten-second\n'
 6|rewritten-first
 7|rewritten-second
 8|... | SEG2-BETA | SEG3-GAMMA | ...
 9|$
cursor=8,2
--- late-result-at-new-prompt ---
 1|SEG1-ALPHA | ... | ... | ...
 2|$ echo typed
 3|before-enter: you typed: echo typed
 4|SEG1-ALPHA | ... | ... | ...
 5|$ printf 'rewritten-first\n'; sleep 1.0; printf 'rewritten-second\n'
 6|rewritten-first
 7|rewritten-second
 8|... | SEG2-BETA | SEG3-GAMMA | SEG4-DELTA
 9|$
cursor=8,2
```

Outcome:
wrong on the new prompt,
mending at the next prompt;
command,
history and output were right in both arms.
The worker check reported `alive`.

### A line a rule warns about

Done:
typed `touch warned; printf 'warned-first\n'; sleep 1.0; printf 'warned-second\n'`,
rule `warn-touch` warned about it,
with the same result schedule as the no-rule case.
The worker-ended history entry:

```text
# history file: warn-ended-ours-then-hook
touch warned; printf 'warned-first\n'; sleep 1.0; printf 'warned-second\n'
fc -W
```

The worker-ended screens:

```text
# screen capture: warn-ended-ours-then-hook, 80x24
--- before-enter ---
 1|SEG1-ALPHA | ... | ... | ...
 2|$ touch warned; printf 'warned-first\n'; sleep 1.0; printf 'warned-second\n'
cursor=1,76
--- during-check ---
 1|SEG1-ALPHA | ... | ... | ...
 2|$ touch warned; printf 'warned-first\n'; sleep 1.0; printf 'warned-second\n'
cursor=1,76
--- during-command ---
 1|SEG1-ALPHA | ... | ... | ...
 2|$ touch warned; printf 'warned-first\n'; sleep 1.0; printf 'warned-second\n'
 3|before-enter: rule "warn-touch": this command is warned about
 4|SEG1-ALPHA | ... | ... | ...
 5|$ touch warned; printf 'warned-first\n'; sleep 1.0; printf 'warned-second\n'
 6|warned-first
cursor=6,0
--- after-command ---
 1|SEG1-ALPHA | ... | ... | ...
 2|$ touch warned; printf 'warned-first\n'; sleep 1.0; printf 'warned-second\n'
 3|before-enter: rule "warn-touch": this command is warned about
 4|SEG1-ALPHA | ... | ... | ...
 5|$ touch warned; printf 'warned-first\n'; sleep 1.0; printf 'warned-second\n'
 6|warned-first
 7|warned-second
 8|... | ... | ... | ...
 9|$
cursor=8,2
--- late-result-at-new-prompt ---
 1|SEG1-ALPHA | ... | ... | ...
 2|$ touch warned; printf 'warned-first\n'; sleep 1.0; printf 'warned-second\n'
 3|before-enter: rule "warn-touch": this command is warned about
 4|SEG1-ALPHA | ... | ... | ...
 5|$ touch warned; printf 'warned-first\n'; sleep 1.0; printf 'warned-second\n'
 6|warned-first
 7|warned-second
 8|... | ... | ... | ...
 9|$
cursor=8,2
```

The warning printed,
the work folder held `warned`,
and the command printed `warned-first` and `warned-second`.
The worker check during the command reported `dead`.
Outcome:
right for the warning,
command,
history and new prompt;
the result written during the check was discarded at command start.

Control arm,
worker not ended:

```text
# screen capture: warn-control-ours-then-hook, 80x24
--- after-command ---
 1|SEG1-ALPHA | ... | ... | ...
 2|$ touch warned; printf 'warned-first\n'; sleep 1.0; printf 'warned-second\n'
 3|before-enter: rule "warn-touch": this command is warned about
 4|SEG1-ALPHA | ... | ... | ...
 5|$ touch warned; printf 'warned-first\n'; sleep 1.0; printf 'warned-second\n'
 6|warned-first
 7|warned-second
 8|... | SEG2-BETA | SEG3-GAMMA | ...
 9|$
cursor=8,2
--- late-result-at-new-prompt ---
 1|SEG1-ALPHA | ... | ... | ...
 2|$ touch warned; printf 'warned-first\n'; sleep 1.0; printf 'warned-second\n'
 3|before-enter: rule "warn-touch": this command is warned about
 4|SEG1-ALPHA | ... | ... | ...
 5|$ touch warned; printf 'warned-first\n'; sleep 1.0; printf 'warned-second\n'
 6|warned-first
 7|warned-second
 8|... | SEG2-BETA | SEG3-GAMMA | SEG4-DELTA
 9|$
cursor=8,2
```

Outcome:
wrong on the new prompt,
mending at the next prompt;
warning,
command,
history and output were right in both arms.
The worker check reported `alive`.

### A held line answered with run

Done:
typed `touch held; printf 'held-first\n'; sleep 1.0; printf 'held-second\n'`,
rule `ask` held it and offered `touch changed`,
`SEG1-ALPHA` before Enter,
`SEG2-BETA` during the check,
`SEG3-GAMMA` while the question was up,
`SEG4-DELTA` while the rewritten command ran after Enter answered run,
and `SEG5-EPSILON` after the new prompt in the old result folder.
The worker-ended history entry:

```text
# history file: hold-run-ended-ours-then-hook
touch changed; printf 'held-first\n'; sleep 1.0; printf 'held-second\n'
fc -W
```

The worker-ended screens:

```text
# screen capture: hold-run-ended-ours-then-hook, 80x24
--- before-enter ---
 1|SEG1-ALPHA | ... | ... | ... | ...
 2|$ touch held; printf 'held-first\n'; sleep 1.0; printf 'held-second\n'
cursor=1,70
--- during-check ---
 1|SEG1-ALPHA | ... | ... | ... | ...
 2|$ touch held; printf 'held-first\n'; sleep 1.0; printf 'held-second\n'
cursor=1,70
--- question-up ---
 1|SEG1-ALPHA | ... | ... | ... | ...
 2|$ touch held; printf 'held-first\n'; sleep 1.0; printf 'held-second\n'
 3|  before-enter: rule "ask" held the line
 4|> 1  touch changed; printf 'held-first\n'; sleep 1.0; printf 'held-second\n'
 5|        ask
 6|  0  touch held; printf 'held-first\n'; sleep 1.0; printf 'held-second\n'
 7|        as you typed it
 8|  Enter or number run   Up/Down choose   Tab edit   Esc/Ctrl+C drop
cursor=1,70
--- during-question ---
 1|SEG1-ALPHA | ... | ... | ... | ...
 2|$ touch held; printf 'held-first\n'; sleep 1.0; printf 'held-second\n'
 3|  before-enter: rule "ask" held the line
 4|> 1  touch changed; printf 'held-first\n'; sleep 1.0; printf 'held-second\n'
 5|        ask
 6|  0  touch held; printf 'held-first\n'; sleep 1.0; printf 'held-second\n'
 7|        as you typed it
 8|  Enter or number run   Up/Down choose   Tab edit   Esc/Ctrl+C drop
cursor=1,70
--- during-command ---
 1|SEG1-ALPHA | ... | ... | ... | ...
 2|$ touch changed; printf 'held-first\n'; sleep 1.0; printf 'held-second\n'
 3|held-first
cursor=3,0
--- after-command ---
 1|SEG1-ALPHA | ... | ... | ... | ...
 2|$ touch changed; printf 'held-first\n'; sleep 1.0; printf 'held-second\n'
 3|held-first
 4|held-second
 5|... | ... | ... | ... | ...
 6|$
cursor=5,2
--- late-result-at-new-prompt ---
 1|SEG1-ALPHA | ... | ... | ... | ...
 2|$ touch changed; printf 'held-first\n'; sleep 1.0; printf 'held-second\n'
 3|held-first
 4|held-second
 5|... | ... | ... | ... | ...
 6|$
cursor=5,2
```

The rewritten command ran and created `changed`,
not `held`;
the work folder held `changed`.
The worker check said `alive` at the question and `dead` during the command.
Outcome:
right for the question,
rewrite,
command,
history and new prompt.
The question rows 3 through 8 stayed intact while `SEG2-BETA` arrived during the check
and `SEG3-GAMMA` arrived during the question;
neither painted while the question was up.

Control arm,
worker not ended:

```text
# screen capture: hold-run-control-ours-then-hook, 80x24
--- after-command ---
 1|SEG1-ALPHA | ... | ... | ... | ...
 2|$ touch changed; printf 'held-first\n'; sleep 1.0; printf 'held-second\n'
 3|held-first
 4|held-second
 5|... | SEG2-BETA | SEG3-GAMMA | SEG4-DELTA | ...
 6|$
cursor=5,2
--- late-result-at-new-prompt ---
 1|SEG1-ALPHA | ... | ... | ... | ...
 2|$ touch changed; printf 'held-first\n'; sleep 1.0; printf 'held-second\n'
 3|held-first
 4|held-second
 5|... | SEG2-BETA | SEG3-GAMMA | SEG4-DELTA | SEG5-EPSILON
 6|$
cursor=5,2
```

Outcome:
wrong on the new prompt,
mending at the next prompt;
question,
rewrite,
command,
history and output were right in both arms.
The worker check reported `alive`.
The events log showed all three queued results handled after the new prompt's `precmd`:

```text
events log: hold-run-control-ours-then-hook, excerpt
worker gen 1 wrote s2 value SEG2-BETA at 1797804818.818476
worker gen 1 wrote s3 value SEG3-GAMMA at 1797804819.307649
preexec gen 1 worker 1075 end-worker=no at 1797804819.4665730000
worker gen 1 wrote s4 value SEG4-DELTA at 1797804819.776493
precmd gen 2 worker 1109 at 1797804820.4737796783
handler fd 11 id s2 value SEG2-BETA gen 2 at 1797804820.4740159512
handler fd 11 id s3 value SEG3-GAMMA gen 2 at 1797804820.4741268158
handler fd 11 id s4 value SEG4-DELTA gen 2 at 1797804820.4742393494
```

### A held line handed back for edit

Done:
same typed line and rule;
pressed Tab at the question,
then `SEG4-DELTA` after the handback,
then Enter to run the edited line,
with `SEG5-EPSILON` during the second check and `SEG6-ZETA` during the command,
then `SEG6-LATE` after the new prompt.
The worker-ended history entry:

```text
# history file: hold-edit-ended-ours-then-hook
touch changed; printf 'held-first\n'; sleep 1.0; printf 'held-second\n'
fc -W
```

The worker-ended screens:

```text
# screen capture: hold-edit-ended-ours-then-hook, 80x24
--- question-up ---
 1|SEG1-ALPHA | ... | ... | ... | ... | ...
 2|$ touch held; printf 'held-first\n'; sleep 1.0; printf 'held-second\n'
 3|  before-enter: rule "ask" held the line
 4|> 1  touch changed; printf 'held-first\n'; sleep 1.0; printf 'held-second\n'
 5|        ask
 6|  0  touch held; printf 'held-first\n'; sleep 1.0; printf 'held-second\n'
 7|        as you typed it
 8|  Enter or number run   Up/Down choose   Tab edit   Esc/Ctrl+C drop
cursor=1,70
--- during-question ---
 1|SEG1-ALPHA | ... | ... | ... | ... | ...
 2|$ touch held; printf 'held-first\n'; sleep 1.0; printf 'held-second\n'
 3|  before-enter: rule "ask" held the line
 4|> 1  touch changed; printf 'held-first\n'; sleep 1.0; printf 'held-second\n'
 5|        ask
 6|  0  touch held; printf 'held-first\n'; sleep 1.0; printf 'held-second\n'
 7|        as you typed it
 8|  Enter or number run   Up/Down choose   Tab edit   Esc/Ctrl+C drop
cursor=1,70
--- after-edit ---
 1|SEG1-ALPHA | SEG2-BETA | SEG3-GAMMA | ... | ... | ...
 2|$ touch changed; printf 'held-first\n'; sleep 1.0; printf 'held-second\n'
cursor=1,73
--- after-edit-segment ---
 1|SEG1-ALPHA | SEG2-BETA | SEG3-GAMMA | SEG4-DELTA | ... | ...
 2|$ touch changed; printf 'held-first\n'; sleep 1.0; printf 'held-second\n'
cursor=1,73
--- during-check-after-edit ---
 1|SEG1-ALPHA | SEG2-BETA | SEG3-GAMMA | SEG4-DELTA | ... | ...
 2|$ touch changed; printf 'held-first\n'; sleep 1.0; printf 'held-second\n'
cursor=1,73
--- during-command ---
 1|SEG1-ALPHA | SEG2-BETA | SEG3-GAMMA | SEG4-DELTA | ... | ...
 2|$ touch changed; printf 'held-first\n'; sleep 1.0; printf 'held-second\n'
 3|held-first
cursor=3,0
--- after-command ---
 1|SEG1-ALPHA | SEG2-BETA | SEG3-GAMMA | SEG4-DELTA | ... | ...
 2|$ touch changed; printf 'held-first\n'; sleep 1.0; printf 'held-second\n'
 3|held-first
 4|held-second
 5|... | ... | ... | ... | ... | ...
 6|$
cursor=5,2
--- late-result-at-new-prompt ---
 1|SEG1-ALPHA | SEG2-BETA | SEG3-GAMMA | SEG4-DELTA | ... | ...
 2|$ touch changed; printf 'held-first\n'; sleep 1.0; printf 'held-second\n'
 3|held-first
 4|held-second
 5|... | ... | ... | ... | ... | ...
 6|$
cursor=5,2
```

No command ran at Tab;
the line at the prompt became the rewritten one;
the worker was `alive` after the edit and `dead` during the command;
the edited line ran and created `changed`.
Outcome:
right for the question,
handback,
worker continuation,
second check,
command,
history and new prompt.
`SEG2-BETA` and `SEG3-GAMMA` painted on the same prompt as soon as Tab closed the question,
and `SEG4-DELTA` painted there after the handback.

Control arm,
worker not ended:

```text
# screen capture: hold-edit-control-ours-then-hook, 80x24
--- after-command ---
 1|SEG1-ALPHA | SEG2-BETA | SEG3-GAMMA | SEG4-DELTA | ... | ...
 2|$ touch changed; printf 'held-first\n'; sleep 1.0; printf 'held-second\n'
 3|held-first
 4|held-second
 5|... | ... | ... | ... | SEG5-EPSILON | SEG6-ZETA
 6|$
cursor=5,2
--- late-result-at-new-prompt ---
 1|SEG1-ALPHA | SEG2-BETA | SEG3-GAMMA | SEG4-DELTA | ... | ...
 2|$ touch changed; printf 'held-first\n'; sleep 1.0; printf 'held-second\n'
 3|held-first
 4|held-second
 5|... | ... | ... | ... | SEG5-EPSILON | SEG6-LATE
 6|$
cursor=5,2
```

Outcome:
wrong on the new prompt,
mending at the next prompt;
question,
handback,
command,
history and output were right in both arms.
The worker check reported `alive` after the edit and during the command.

### A held line answered with drop

Done:
same typed line and rule;
pressed Escape at the question,
then `SEG4-DELTA` after the drop,
then typed `sleep 0.8; printf 'post-drop\n'` and pressed Enter,
with `SEG5-EPSILON` during its check and `SEG6-ZETA` during the command,
then `SEG6-LATE` after the new prompt.
The worker-ended history entry:

```text
# history file: hold-drop-ended-ours-then-hook
sleep 0.8; printf 'post-drop\n'
fc -W
```

The worker-ended screens:

```text
# screen capture: hold-drop-ended-ours-then-hook, 80x24
--- after-drop ---
 1|SEG1-ALPHA | SEG2-BETA | SEG3-GAMMA | ... | ... | ...
 2|$
cursor=1,2
--- after-drop-segment ---
 1|SEG1-ALPHA | SEG2-BETA | SEG3-GAMMA | SEG4-DELTA | ... | ...
 2|$
cursor=1,2
--- during-check-post-drop ---
 1|SEG1-ALPHA | SEG2-BETA | SEG3-GAMMA | SEG4-DELTA | ... | ...
 2|$ sleep 0.8; printf 'post-drop\n'
cursor=1,33
--- during-command ---
 1|SEG1-ALPHA | SEG2-BETA | SEG3-GAMMA | SEG4-DELTA | ... | ...
 2|$ sleep 0.8; printf 'post-drop\n'
cursor=2,0
--- after-command ---
 1|SEG1-ALPHA | SEG2-BETA | SEG3-GAMMA | SEG4-DELTA | ... | ...
 2|$ sleep 0.8; printf 'post-drop\n'
 3|post-drop
 4|... | ... | ... | ... | ... | ...
 5|$
cursor=4,2
--- late-result-at-new-prompt ---
 1|SEG1-ALPHA | SEG2-BETA | SEG3-GAMMA | SEG4-DELTA | ... | ...
 2|$ sleep 0.8; printf 'post-drop\n'
 3|post-drop
 4|... | ... | ... | ... | ... | ...
 5|$
cursor=4,2
```

No command ran at Escape;
neither `held` nor `changed` was created,
and the work folder held nothing.
The worker was `alive` after the drop and `dead` during the post-drop command.
Outcome:
right for the drop,
worker continuation,
post-drop command,
history and new prompt.
The held line did not enter history;
the queued `SEG2-BETA` and `SEG3-GAMMA` painted after Escape,
and `SEG4-DELTA` painted on the same prompt after the drop.

Control arm,
worker not ended:

```text
# screen capture: hold-drop-control-ours-then-hook, 80x24
--- after-command ---
 1|SEG1-ALPHA | SEG2-BETA | SEG3-GAMMA | SEG4-DELTA | ... | ...
 2|$ sleep 0.8; printf 'post-drop\n'
 3|post-drop
 4|... | ... | ... | ... | SEG5-EPSILON | SEG6-ZETA
 5|$
cursor=4,2
--- late-result-at-new-prompt ---
 1|SEG1-ALPHA | SEG2-BETA | SEG3-GAMMA | SEG4-DELTA | ... | ...
 2|$ sleep 0.8; printf 'post-drop\n'
 3|post-drop
 4|... | ... | ... | ... | SEG5-EPSILON | SEG6-LATE
 5|$
cursor=4,2
```

Outcome:
wrong on the new prompt,
mending at the next prompt;
drop,
post-drop command,
history and output were right in both arms.
The worker check reported `alive`.

### Ctrl+C at the question

Done:
same typed line and rule;
pressed Ctrl+C at the question,
then `SEG4-DELTA` after the drop,
then `Ctrl+U` and typed `sleep 0.8; printf 'post-ctrlc\n'` and pressed Enter,
with `SEG5-EPSILON` during its check and `SEG6-ZETA` during the command,
then `SEG6-LATE` after the new prompt.
The worker-ended history entry:

```text
# history file: ask-ctrl-c-ended-ours-then-hook
sleep 0.8; printf 'post-ctrlc\n'
fc -W
```

The worker-ended screens:

```text
# screen capture: ask-ctrl-c-ended-ours-then-hook, 80x24
--- after-ctrl-c ---
 1|SEG1-ALPHA | SEG2-BETA | SEG3-GAMMA | ... | ... | ...
 2|$
cursor=1,2
--- after-ctrl-c-segment ---
 1|SEG1-ALPHA | SEG2-BETA | SEG3-GAMMA | SEG4-DELTA | ... | ...
 2|$
cursor=1,2
--- during-check-post-ctrl-c ---
 1|SEG1-ALPHA | SEG2-BETA | SEG3-GAMMA | SEG4-DELTA | ... | ...
 2|$ sleep 0.8; printf 'post-ctrlc\n'
cursor=1,34
--- during-command ---
 1|SEG1-ALPHA | SEG2-BETA | SEG3-GAMMA | SEG4-DELTA | ... | ...
 2|$ sleep 0.8; printf 'post-ctrlc\n'
cursor=2,0
--- after-command ---
 1|SEG1-ALPHA | SEG2-BETA | SEG3-GAMMA | SEG4-DELTA | ... | ...
 2|$ sleep 0.8; printf 'post-ctrlc\n'
 3|post-ctrlc
 4|... | ... | ... | ... | ... | ...
 5|$
cursor=4,2
--- late-result-at-new-prompt ---
 1|SEG1-ALPHA | SEG2-BETA | SEG3-GAMMA | SEG4-DELTA | ... | ...
 2|$ sleep 0.8; printf 'post-ctrlc\n'
 3|post-ctrlc
 4|... | ... | ... | ... | ... | ...
 5|$
cursor=4,2
```

Ctrl+C cleared the question and the line;
no command ran at Ctrl+C;
the work folder held nothing.
The worker was `alive` after Ctrl+C and `dead` during the post-Ctrl+C command.
Outcome:
right for Ctrl+C dropping the line,
worker continuation,
post-Ctrl+C command,
history and new prompt.
The held line did not enter history;
the queued `SEG2-BETA` and `SEG3-GAMMA` painted after Ctrl+C,
and `SEG4-DELTA` painted on the same prompt after it.

Control arm,
worker not ended:

```text
# screen capture: ask-ctrl-c-control-ours-then-hook, 80x24
--- after-command ---
 1|SEG1-ALPHA | SEG2-BETA | SEG3-GAMMA | SEG4-DELTA | ... | ...
 2|$ sleep 0.8; printf 'post-ctrlc\n'
 3|post-ctrlc
 4|... | ... | ... | ... | SEG5-EPSILON | SEG6-ZETA
 5|$
cursor=4,2
--- late-result-at-new-prompt ---
 1|SEG1-ALPHA | SEG2-BETA | SEG3-GAMMA | SEG4-DELTA | ... | ...
 2|$ sleep 0.8; printf 'post-ctrlc\n'
 3|post-ctrlc
 4|... | ... | ... | ... | SEG5-EPSILON | SEG6-LATE
 5|$
cursor=4,2
```

Outcome:
wrong on the new prompt,
mending at the next prompt;
Ctrl+C,
post-Ctrl+C command,
history and output were right in both arms.
The worker check reported `alive`.

### A line of several lines

Done:
typed `if true; then`,
Enter,
then `touch typed; printf 'multi-first\n'; sleep 1.0; printf 'multi-second\n'`,
Enter,
then `fi`,
with rule `touch-typed-to-changed`;
`SEG1-ALPHA` before the first Enter,
`SEG2-BETA` during the first check,
`SEG3-GAMMA` during the first PS2 prompt,
`SEG4-DELTA` during the second line's check,
`SEG5-EPSILON` during the final check,
`SEG6-ZETA` during the command,
and `SEG6-LATE` after the new prompt in the old result folder.
The worker-ended history entry:

```text
# history file: multiline-ended-ours-then-hook
if true; then\
touch changed; printf 'multi-first\n'; sleep 1.0; printf 'multi-second\n'\
fi
fc -W
```

The worker-ended screens:

```text
# screen capture: multiline-ended-ours-then-hook, 80x24
--- before-enter ---
 1|SEG1-ALPHA | ... | ... | ... | ... | ...
 2|$ if true; then
cursor=1,15
--- during-check-line1 ---
 1|SEG1-ALPHA | ... | ... | ... | ... | ...
 2|$ if true; then
cursor=1,15
--- at-ps2-line1 ---
 1|SEG1-ALPHA | ... | ... | ... | ... | ...
 2|$ if true; then
 3|>
cursor=2,2
--- during-ps2 ---
 1|SEG1-ALPHA | ... | ... | ... | ... | ...
 2|$ if true; then
 3|>
cursor=2,2
--- during-check-line2 ---
 1|SEG1-ALPHA | ... | ... | ... | ... | ...
 2|$ if true; then
 3|> touch typed; printf 'multi-first\n'; sleep 1.0; printf 'multi-second\n'
cursor=2,73
--- at-ps2-line2 ---
 1|SEG1-ALPHA | ... | ... | ... | ... | ...
 2|$ if true; then
 3|> touch typed; printf 'multi-first\n'; sleep 1.0; printf 'multi-second\n'
 4|before-enter: you typed: touch typed; printf 'multi-first\n'; sleep 1.0; printf
 5|'multi-second\n'
 6|> touch changed; printf 'multi-first\n'; sleep 1.0; printf 'multi-second\n'
 7|>
cursor=6,2
--- during-final-check ---
 1|SEG1-ALPHA | ... | ... | ... | ... | ...
 2|$ if true; then
 3|> touch typed; printf 'multi-first\n'; sleep 1.0; printf 'multi-second\n'
 4|before-enter: you typed: touch typed; printf 'multi-first\n'; sleep 1.0; printf
 5|'multi-second\n'
 6|> touch changed; printf 'multi-first\n'; sleep 1.0; printf 'multi-second\n'
 7|> fi
cursor=6,4
--- during-command ---
 1|SEG1-ALPHA | ... | ... | ... | ... | ...
 2|$ if true; then
 3|> touch typed; printf 'multi-first\n'; sleep 1.0; printf 'multi-second\n'
 4|before-enter: you typed: touch typed; printf 'multi-first\n'; sleep 1.0; printf
 5|'multi-second\n'
 6|> touch changed; printf 'multi-first\n'; sleep 1.0; printf 'multi-second\n'
 7|> fi
 8|multi-first
cursor=8,0
--- after-command ---
 1|SEG1-ALPHA | ... | ... | ... | ... | ...
 2|$ if true; then
 3|> touch typed; printf 'multi-first\n'; sleep 1.0; printf 'multi-second\n'
 4|before-enter: you typed: touch typed; printf 'multi-first\n'; sleep 1.0; printf
 5|'multi-second\n'
 6|> touch changed; printf 'multi-first\n'; sleep 1.0; printf 'multi-second\n'
 7|> fi
 8|multi-first
 9|multi-second
10|... | ... | ... | ... | ... | ...
11|$
cursor=10,2
--- late-result-at-new-prompt ---
 1|SEG1-ALPHA | ... | ... | ... | ... | ...
 2|$ if true; then
 3|> touch typed; printf 'multi-first\n'; sleep 1.0; printf 'multi-second\n'
 4|before-enter: you typed: touch typed; printf 'multi-first\n'; sleep 1.0; printf
 5|'multi-second\n'
 6|> touch changed; printf 'multi-first\n'; sleep 1.0; printf 'multi-second\n'
 7|> fi
 8|multi-first
 9|multi-second
10|... | ... | ... | ... | ... | ...
11|$
cursor=10,2
```

The whole rewritten command ran and printed `multi-first` and `multi-second`;
`touch changed` created `changed`,
not `typed`,
and the work folder held `changed`.
`before-enter` checked each line:
the second line's check printed its warning rows 4 and 5 and rewrote line 6.
The worker check during the command reported `dead`.
Outcome:
right for the rewrite,
command,
history and new prompt;
wrong for display during the PS2 prompt and the checks.
During PS2,
`SEG2-BETA` and `SEG3-GAMMA` arrived and their handlers ran,
but `zle reset-prompt` did not redraw the first line at row 1.
The value stayed unshown and was dropped at the next prompt;
the typed and rewritten lines were not overwritten.
`SEG4-DELTA` and `SEG5-EPSILON` written during checks were not painted there or later in the worker-ended arm.

Control arm,
worker not ended:

```text
# screen capture: multiline-control-ours-then-hook, 80x24
--- after-command ---
 1|SEG1-ALPHA | ... | ... | ... | ... | ...
 2|$ if true; then
 3|> touch typed; printf 'multi-first\n'; sleep 1.0; printf 'multi-second\n'
 4|before-enter: you typed: touch typed; printf 'multi-first\n'; sleep 1.0; printf
 5|'multi-second\n'
 6|> touch changed; printf 'multi-first\n'; sleep 1.0; printf 'multi-second\n'
 7|> fi
 8|multi-first
 9|multi-second
10|... | ... | ... | ... | SEG5-EPSILON | SEG6-ZETA
11|$
cursor=10,2
--- late-result-at-new-prompt ---
 1|SEG1-ALPHA | ... | ... | ... | ... | ...
 2|$ if true; then
 3|> touch typed; printf 'multi-first\n'; sleep 1.0; printf 'multi-second\n'
 4|before-enter: you typed: touch typed; printf 'multi-first\n'; sleep 1.0; printf
 5|'multi-second\n'
 6|> touch changed; printf 'multi-first\n'; sleep 1.0; printf 'multi-second\n'
 7|> fi
 8|multi-first
 9|multi-second
10|... | ... | ... | ... | SEG5-EPSILON | SEG6-LATE
11|$
cursor=10,2
```

Outcome:
wrong on the new prompt,
mending at the next prompt;
rewrite,
command,
history and output were right in both arms.
The worker check reported `alive`.
`SEG2-BETA`,
`SEG3-GAMMA` and `SEG4-DELTA` were handled during the PS2 prompts
and did not show there or at the next prompt;
the queued `SEG5-EPSILON` and `SEG6-ZETA` painted on the new prompt.

## Ending the worker when a command starts

Done:
the prototype defines zsh's special `preexec` function,
which runs before an accepted command starts;
it calls `end_prompt_work`.
In the worker-ended arm,
`end_prompt_work` removes each prompt descriptor handler with `zle -F $fd`,
closes the descriptor with `exec {fd}>&-`,
and sends `SIGTERM` to the worker recorded for the current prompt.
In the control arm,
`end_prompt_work` logged the `preexec` call and returned without doing any of that.

Both loading orders worked because `before-enter`'s zsh hook defines no `preexec`,
no `precmd` and no prompt string;
it replaces the `accept-line` widget and calls the previous one.
Our block replaced no widget.
The loading-order check is in the next section.

The worker-process checks in the harness read the worker pid file and sent signal 0 to it.
In every worker-ended case it reported `dead` during the command;
in every control case it reported `alive` during the command.
In the worker-ended edit,
drop and Ctrl+C cases,
the worker was `alive` after the answer,
because no command had started and `preexec` did not run;
a result written after the answer painted on the same prompt.

The worker-ended screens for the late result during the command and after the
new prompt showed clean placeholders and no stale segment,
as in the blocks in section `Case results`.
The control screens showed the old worker's queued results painting on the next prompt's first line.
Unlike bash's outside writer,
the zsh `zle -F` handler did not paint into a command's output in either arm:
zle did not poll the descriptor while the shell ran the command,
so a late result waited in the FIFO.
With the worker ended,
the descriptor removal and close discarded that waiting result;
without the worker ended,
it painted on the next prompt.

## Both orders of loading the two hooks

Done:
every case in section `Case results` ran once with the prototype block before
`eval "$(/work/bin/before-enter init zsh)"`
and once with that `eval` line before the prototype block.
All captures and `.zsh_history` files were compared between the two orders for each of the eight cases in each arm.
Outcome:
right in both orders;
no capture or history entry differed.
The hook mark `bc05c5c4d3e6ea95` was in the printed hook;
the prototype changed no `accept-line` binding and `before-enter` set no `precmd` or `preexec` function,
so the order did not change either hook's work.

## What breaks, and what mends

- While the check or the question is up,
  zle is executing the `accept-line` widget and is not polling descriptors.
  A result that arrives then is written to the FIFO by the worker or left in its result folder,
  but `handle_segment_fd` does not run and no repaint happens.
  The question's rows 3 through 8 stayed intact in every held case;
  no repaint drew over the question or moved its rows.
  This answers the reading in section `Question`:
  the risk did not occur in this route,
  because zsh makes no repaint while `before-enter` holds the widget.
- When the question closes with edit,
  drop or Ctrl+C,
  zle polls again and the queued results paint on the same prompt;
  the worker stays alive until a command starts.
  When the line runs,
  `preexec` kills the worker and removes and closes its descriptor,
  so a result that arrived during the check or question is discarded.
  With the worker not ended,
  those queued results painted on the next prompt's first line as stale text.
- A result that arrives during a command's output never painted into that output in zsh,
  in either arm,
  because the `zle -F` handler is not polled while the command runs.
  Without the worker end it painted on the next prompt;
  with the worker end it did not.
- During a PS2 continuation prompt,
  zle is polling and the handler does run,
  but `zle reset-prompt` did not redraw the `PS1` first line.
  A result arriving during PS2 never showed;
  it was dropped at the next prompt.
  This matches [the zsh record][zsh-repaint].
  `before-enter`'s rewritten line and warning rows for the second line survived and the whole command ran.
- `before-enter`'s rewrite and warning rows survived every segment paint,
  and the question rows survived every result that arrived during the question.
  The prompt row zsh redrew with a rewritten or warned command showed the segment values from before the check,
  because no repaint ran during the check.
- Without the worker end,
  each prompt's worker stayed alive across commands and new prompts,
  and old descriptor handlers remained installed.
  Those handlers could paint old prompt results on later prompts.
  With the worker end,
  the current prompt's worker was `dead` during the command and its handler was removed,
  so no old result painted on the new prompt.
- An old prompt's result written after the new prompt appeared did not paint in the worker-ended arm,
  while in the control arm the old worker and handler painted it on the new prompt.
- The multi-line case showed one more cost:
  the `before-enter` rewrite of the second line happened during its own check,
  and a result arriving during that check or during PS2 did not display.
  The command,
  history and rewritten line were right in both arms.

## Answer

Yes in the recorded run:
with the real `before-enter` hook and the `zle -F` repaint loaded together,
each worked in full in both loading orders and both arms.
No rule,
rewrite,
warning,
held line answered with run,
edit or drop,
Ctrl+C at the question,
or several-line command changed its command,
history entry,
work file or question layout.
The prompt before Enter painted each arriving result as it arrived.

`before-enter`'s question was not drawn over or moved by a repaint:
while the check or the question is up,
zle does not poll the descriptor,
so no `zle reset-prompt` runs then.
The cost is that a result arriving during a check,
during the question or during a PS2 continuation prompt is not displayed then.
After a handback,
drop or Ctrl+C it paints on the same prompt;
after a command starts it is discarded with the worker and descriptor.

The prompt's work can be ended when a command starts through zsh's `preexec` function beside `before-enter`'s hook:
it killed the prompt's worker,
removed and closed its descriptor handler,
and kept a late result off both the command output and the next prompt.
With the worker not ended,
command output stayed intact in zsh,
but queued and late results painted stale values on the next prompt's first
line and stayed in scrollback until the following prompt.
What breaks is display during the check,
the question and PS2,
not the hooks' work.

[planning]: ../bash-prompt-to-replace-starship.md
[design]: ../async-prompt-a-shell-prompt-whose-segments-arrive-on-their-own.md
[zsh-repaint]: repaint-of-a-prompt-in-zsh-2026-12-20.md
[bash-beside]: before-enter-beside-the-repaint-in-bash-2026-12-20.md
[precedent]: before-enter-as-the-precedent-for-a-program-on-the-shells-hot-path-2026-12-20.md
