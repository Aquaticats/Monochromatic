# fish 4.9.3 runs several lines typed ahead as one command when the binding of Enter asks for a repaint before `execute`

## Symptom

A function bound to Enter prints something,
calls `commandline -f repaint` so that the prompt is drawn again,
and then calls `commandline -f execute`.
While nobody types ahead it works.
When several lines were typed or pasted while an earlier command ran,
they run as one command without an error message:
`ran one`,
`ran two` and `ran three` become `ran oneran tworan three`.

A paste is affected when it arrives as plain keys,
as `tmux send-keys` sends it.
A bracketed paste arrives as one piece of text and is not.

## Root cause

The manual says that functions given to `commandline -f` run
["before any additional actual key presses"](https://github.com/fish-shell/fish-shell/blob/6cf31373e9468f1a261319aceb8730e5d1c47e58/doc_src/cmds/commandline.rst?plain=1#L33-L36).
That holds only while no repaint is waiting.

`commandline -f` calls [`reader_execute_readline_cmd`](https://github.com/fish-shell/fish-shell/blob/6cf31373e9468f1a261319aceb8730e5d1c47e58/src/reader/reader.rs#L1157-L1187):

```rust
// src/reader/reader.rs:1167
    if matches!(
        readline_cmd_evt.cmd,
        ReadlineCmd::ClearScreenAndRepaint
            | ReadlineCmd::ForceRepaint
            | ReadlineCmd::RepaintMode
            | ReadlineCmd::Repaint
    ) {
        data.queued_repaint = true;
    }
    if data.queued_repaint {
        data.input_data.queue_char(ch);
        return;
    }
```

Without a waiting repaint the function goes on and handles the event at once,
so `execute` ends the line before another key is read.
With one,
the repaint and everything after it go through
[`queue_char`](https://github.com/fish-shell/fish-shell/blob/6cf31373e9468f1a261319aceb8730e5d1c47e58/src/input/input.rs#L393-L397),
which adds them at the back of the queue:

```rust
// src/input/input.rs:395
    pub fn queue_char(&mut self, ch: CharEvent) {
        self.queue.push_back(ch);
    }
```

Keys that were typed ahead are in that queue already.
They are added to the line first,
and `execute` runs what has come together.

The order is a known compromise.
The commit that made it,
[a19ff4989a13](https://github.com/fish-shell/fish-shell/commit/a19ff4989a1322cde2feed7567d1bc06d26f75ee)
("Prevent out-of-order execution following repaint"),
says "The implementation feels hacky; we might find odd situations."

## Verification

fish 4.9.3 (package `fish 4.9.3-2`),
source read at commit `6cf31373e9468f1a261319aceb8730e5d1c47e58`,
which is the tag `4.9.3`.
Save this as `fish-enter-after-a-repaint.py` and run it with `python3`:

```python
# fish-enter-after-a-repaint.py: needs fish and Python on Linux; everything it writes goes into a new folder.
import os, pty, select, tempfile, time
BINDINGS = {
    'execute': 'commandline -f execute',
    'execute, then repaint': 'commandline -f execute; commandline -f repaint',
    'repaint, then execute': 'commandline -f repaint; commandline -f execute',
    'repaint and execute in one call': 'commandline -f repaint execute',
    'force-repaint and execute': 'commandline -f force-repaint execute',
    'repaint-mode and execute': 'commandline -f repaint-mode execute',
}
for name, binding in BINDINGS.items():
    home = tempfile.mkdtemp(prefix='fish-enter-', dir=os.environ['HOME'])
    os.makedirs(home + '/.config/fish')
    with open(home + '/.config/fish/config.fish', 'w') as config:
        config.write('function fish_prompt; echo -n "P> "; end\nfunction fish_greeting; end\n'
                     'function ran; echo "$argv" >> $HOME/ran.log; end\n'
                     'function on_enter; ' + binding + '; end\nbind enter on_enter\n')
    child, terminal = pty.fork()
    if child == 0:
        os.execvpe('fish', ['fish', '-i'], {'HOME': home, 'PATH': os.environ['PATH'], 'TERM': 'xterm-256color'})
    def read_for(seconds):
        end = time.time() + seconds
        while time.time() < end:
            if select.select([terminal], [], [], 0.05)[0]:
                output = os.read(terminal, 65536)
                if b'\x1b[c' in output or b'\x1b[0c' in output: os.write(terminal, b'\x1b[?62;c')
                if b'\x1b[6n' in output: os.write(terminal, b'\x1b[1;1R')
    read_for(2)
    os.write(terminal, b'sleep 1\rran one\rran two\rran three\r')
    read_for(4)
    os.kill(child, 9); os.waitpid(child, 0)
    print(name + ':', open(home + '/ran.log').read().splitlines())
```

What worked:

- `execute` alone:
  `['one', 'two', 'three']`.

What failed:

- `execute`,
  then `repaint`:
  `['one', 'tworan three']`.
  The repaint of the first line is still waiting when the second one is accepted.
- `repaint`,
  then `execute`,
  in two calls or in one:
  `['oneran tworan three']`.
- `force-repaint` and `repaint-mode` before `execute`:
  `['oneran tworan three']`.

## Verified workarounds

Print at the `fish_preexec` event and ask for no repaint.
fish draws the line itself when it accepts it,
and the event comes right after that and before the command runs:

```fish
function tell --on-event fish_preexec
  set -q messages[1]; and printf '%s\n' $messages >&2
  set -g messages
end
function on_enter
  set -g messages 'something to say'
  commandline -f execute
end
bind enter on_enter
```

What it costs:
the text stands below the line and not above it,
and nothing is printed when fish refuses to run the line,
for example because of a syntax error.
`package/before-enter/cli/src/answering_the_shell_and_the_person/hook_for_fish.fish` does this,
and leaves a line with a syntax error to fish.

A line that stays at the prompt can still use `repaint`,
because no `execute` follows it.

## What does not work

- Printing without a repaint.
  fish writes only what it thinks has changed,
  so `touch typed-a` turned into `touch changed-a` was shown as `chatouch changed-a`.
- Both functions in one call of `commandline -f`,
  and the other kinds of repaint,
  as listed under "Verification".

## Upstream filing decision

Nothing is filed and no fix was prototyped,
because fish accepts no reports or patches made with AI tools.

1.  Upstream's fault:
    yes,
    the manual promises another order.
2.  Fixable:
    yes,
    the commit message names a way.
3.  Supported use:
    yes,
    the manual documents `commandline -f` for bindings.
4.  Contribution welcome:
    no.
    The [AI Contributions Policy](https://github.com/fish-shell/fish-shell/blob/6cf31373e9468f1a261319aceb8730e5d1c47e58/CONTRIBUTING.rst?plain=1#L593-L600) says
    "Do not submit pull requests,
    GitHub issues or comments,
    artwork,
    where the output has been created by or edited with one of these tools."
5.  Likely to be fixed:
    the commit message plans it ("Let's try to do that in future").
6.  Prototype:
    none,
    because point 4 rules a filing out.

`gh search issues --repo fish-shell/fish-shell --include-prs`,
run 2026-12-17 with `"commandline -f repaint" execute`,
`repaint typeahead`,
`queued_repaint`,
`"commandline -f execute" order` and `repaint "type ahead"`,
gave no title that describes this.
No entry of `.out-of-scope/` is about fish.
