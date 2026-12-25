# Bash 5.3 before patch 17 prints a styled prompt with a multibyte character twice while typed text arrives

A test that compared bash's output byte for byte for a prompt with and without color
failed on a GitHub runner (Ubuntu 26.04,
bash 5.3.9) and passed on a workstation with bash 5.3.20.
The screen is the same on both;
only the bytes differ.
Diagnosed 2026-12-24.

## Symptom

`package/async-prompt/cli`,
test `real_bash_counts_the_prompt_width_as_the_visible_text`,
on [run 51698123273](https://github.com/Aquaticats/Monochromatic/actions/runs/51698123273):

```text
# assertion output of the test, decoded from its byte arrays
assertion `left == right` failed: bash counted the marked style bytes differently from the visible text
  styled: ESC[?2004h❯ \r❯ aaaaaaaaaaaaaaaaaa \r
  plain:  ESC[?2004h❯ aaaaaaaaaaaaaaaaaa \r
```

The styled prompt is printed,
then the cursor goes back to the first column and the prompt is printed again before the typed text.

It needs all of these:

- a prompt that holds bytes between `\001` and `\002`,
  which Readline counts as taking no column (here color sequences),
- a character of more than one byte in that prompt (here `❯`),
- a redisplay of the first screen line after the prompt was drawn,
  which typing causes.

## Root cause

Bash bundles Readline.
In `lib/readline/display.c` as of patch 16,
`update_line` decides whether the cursor stands before the last invisible byte of the prompt,
and if so prints the prompt again from the first column.
It compares a byte position in the line buffer with a column number.
[bash53-017](https://ftp.gnu.org/gnu/bash/bash-5.3-patches/bash53-017#:~:text=If%20readline%20is%20invoked%20with%20the%20cursor) names the fault:

> If readline is invoked with the cursor somewhere other than column 0,
> and
> the prompt contains multibyte characters,
> the display algorithm needs to
> use a buffer offset,
> instead of the physical prompt length,
> to determine
> whether or not to reprint the prompt from column 0 because the cursor is
> before the last invisible character in the prompt string.

The lines the patch removes:

```c
// lib/readline/display.c:1510 to 1518 before bash53-017, lines and numbers as the patch quotes them
cursor_bufpos = pmt_offset;
if (mb_cur_max == 1 || rl_byte_oriented)
  cursor_bufpos += _rl_last_c_pos;
else
  cursor_bufpos += _rl_last_c_pos + curline_invchars;
```

The patch replaces them with `cursor_bufpos = pmt_offset + local_prompt_len;`.

## Verification

Versions:
bash 5.3.9(1)-release on the GitHub image `ubuntu-26.04` 20261214.36.1
([its software list](https://github.com/actions/runner-images/blob/main/images/ubuntu/Ubuntu2604-Readme.md));
bash 5.3.20(1)-release on the workstation.

Failing:
bash 5.3.9,
the styled prompt of the symptom,
18 typed characters in a window of 20 columns,
as the test run quoted under "Symptom" observed them.

Clean:
bash 5.3.20 with the same prompt,
typed all at once,
one character at a time,
in two parts,
and before the prompt was drawn;
the plain prompt on both versions.

This harness was run on 5.3.20 only,
where each arrival pattern prints `same`.
No bash before patch 17 was available on the workstation,
so the failing bytes come from the runner's test run and not from this harness.

```python
# bash_redisplay_probe.py: run with PROBE_HOME set to an empty folder
import os, pty, sys, time, select, fcntl, termios, struct, subprocess, re

def run(prompt, typed, mode, columns=20, bash='bash'):
    master, slave = pty.openpty()
    fcntl.ioctl(master, termios.TIOCSWINSZ, struct.pack('HHHH', 24, columns, 0, 0))
    env = {'HOME': os.environ['PROBE_HOME'], 'PATH': '/usr/bin:/bin', 'TERM': 'xterm', 'LANG': 'C.UTF-8', 'LC_ALL': 'C.UTF-8',
           'PS1': '${__async_prompt_text}', '__async_prompt_text': prompt}
    def child():
        os.setsid()
        fcntl.ioctl(0, termios.TIOCSCTTY, 0)
    proc = subprocess.Popen([bash, '--norc', '--noprofile', '-i'], stdin=slave, stdout=slave, stderr=slave, env=env, preexec_fn=child, close_fds=True)
    os.close(slave)
    out = b''
    def pump(quiet, limit=3.0):
        nonlocal out
        deadline = time.time() + limit
        while time.time() < deadline:
            r, _, _ = select.select([master], [], [], quiet)
            if not r:
                return
            try:
                chunk = os.read(master, 4096)
            except OSError:
                return
            if not chunk:
                return
            out += chunk
    if mode == 'early':
        os.write(master, typed.encode())
    deadline = time.time() + 3
    while '❯'.encode() not in out and time.time() < deadline:
        r, _, _ = select.select([master], [], [], 0.05)
        if r:
            out += os.read(master, 4096)
    if mode == 'batch':
        os.write(master, typed.encode())
    elif mode == 'each':
        for ch in typed:
            os.write(master, ch.encode())
            time.sleep(0.02)
    elif mode == 'two':
        os.write(master, typed[:1].encode())
        time.sleep(0.1)
        os.write(master, typed[1:].encode())
    elif mode == 'last':
        os.write(master, typed[:-1].encode())
        time.sleep(0.1)
        os.write(master, typed[-1:].encode())
    pump(0.3)
    try:
        os.write(master, b'\x03exit\n')
    except OSError:
        pass
    time.sleep(0.05)
    proc.kill()
    proc.wait()
    os.close(master)
    return out

strip = lambda b: re.sub(rb'\x1b\[[0-9;]*m', b'', b)
styled = '\x01\x1b[1;32m\x02❯\x01\x1b[0m\x02 '
plain = '❯ '
bash = sys.argv[1] if len(sys.argv) > 1 else 'bash'
for mode in ['batch', 'each', 'two', 'last', 'early']:
    s = strip(run(styled, 'a'*18, mode, bash=bash))
    p = strip(run(plain, 'a'*18, mode, bash=bash))
    print(mode, 'same' if s == p else 'DIFFER')
    print('  styled', s.decode('utf-8', 'replace').encode('unicode_escape').decode())
    print('  plain ', p.decode('utf-8', 'replace').encode('unicode_escape').decode())
```

## Verified workarounds

Compare what a terminal shows and not the bytes:
draw both outputs on a terminal emulator and compare its rows and its cursor position.
`package/async-prompt/cli/tests/render_fixtures/mod.rs` does this with `screen_after`.
Trade-off:
a redraw that leaves the screen unchanged is no longer noticed,
which is the point,
and colors are not compared.
The test keeps its positive control:
the same prompt with the color bytes left unmarked must give a different screen.

## What does not work

- Changing how the typed text arrives.
  On 5.3.20 every arrival pattern is clean,
  and the faulty comparison in older builds does not depend on timing.
- Stripping color sequences before comparing bytes.
  The test already did;
  the difference is the carriage return and the second prompt.

## Upstream filing decision

Nothing to file:
the fault is fixed upstream in bash 5.3 patch 17.

1. Upstream's fault:
   yes.
2. Upstream can fix it:
   it has.
3. Supported use:
   yes,
   `\[` and `\]` in prompts are documented.
4. Contribution welcome:
   not asked,
   nothing to contribute.
5. Likely fixed:
   already is.
6. Prototype:
   not needed.
