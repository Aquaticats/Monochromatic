# Claude Code 2.1.339 turns double `Ctrl+C` and `/exit` into a detach once a session has moved to the background

A terminal session that has moved into Claude Code's background service
 (agent view's supervisor) no longer ends on a double `Ctrl+C`,
 a double `Ctrl+D`
 or `/exit`:
 each of them only detaches the terminal,
 and the conversation keeps running.
Anthropic documents this as intended.
The surprise is that a session can move to the background without anyone typing `/bg`,
 and from then on it still fills the terminal like a foreground session.

## Symptom

On 2026-12-07 the owner found that `Ctrl+C` in session `c9a9678c` offered to detach it instead of quitting,
 though they had started it as an ordinary `claude` session in that terminal.
On 2.1.339 the first press prints `ctrl+c again to detach (session keeps running)`.
The session was a background one by then:

- `claude agents --json` lists it with `"kind": "background"` and a `pid`.
- That `pid` is a `claude bg-spare` process under `claude bg-pty-host`,
   under `claude daemon run --origin transient`,
   and the commands the session runs are its children.

The keys that leave a session running once it is in the background,
 by Anthropic's agent view page
 ([Detaching never stops a background session][av-detach]):
 `←` on an empty prompt,
 `Ctrl+Z`,
 `/exit`,
 a double `Ctrl+C`,
 and a double `Ctrl+D`.
The interactive mode page still describes `Ctrl+C` for a foreground session
 ([a second press exits Claude Code][im-ctrl-c]) and names no exception for a background one.

## Root cause

Claude Code ships as a closed binary,
 and the `anthropics/claude-code` repository holds no CLI source,
 so nothing here is traced in source;
 each claim rests on Anthropic's documentation,
 the local logs,
 or a run.

### The documented behaviour

The agent view page says,
 for a session you are attached to:

```text
`Ctrl+C` keeps its standard interrupt behavior while attached: it cancels a running response
or `!` shell command rather than detaching. Pressing `Ctrl+C` twice on an empty prompt detaches.

Detaching never stops a background session: `←`, `Ctrl+Z`, `/exit`, and double `Ctrl+C` or
double `Ctrl+D` all leave it running. [...] To end a session from inside it, run `/stop`.
```

([Pressing Ctrl+C twice on an empty prompt detaches][av-ctrl-c],
 [To end a session from inside it][av-stop].)

### How this session became a background one

The session's transcript
 (`~/.claude/projects/-home-user-Monochromatic/c9a9678c-078c-4f91-aae8-81ad6b4835a4.jsonl`) records,
 while the agent was inside a `Poll` tool call:

```json
{"type":"system","subtype":"informational","content":"Backgrounding after the current tool finishes…","timestamp":"2026-12-07T22:35:26.866Z"}
```

The supervisor's log (`~/.claude/daemon.log`) starts four seconds later and takes the session over:

```text
[2026-12-07T22:35:29.877Z] [supervisor] ─── daemon start ─── version=2.1.339 pid=2358317 origin=transient
[2026-12-07T22:35:30.022Z] [bg] bg claimed-spare c9a9678c (slash)
```

The transcript records no `/bg`,
 `/background`
 or `/exit`:
 its only slash commands are `/compact`.
Issue [#102637][gh-102637] measured which inputs move a session on 2.1.292
 and found that only `←` on an empty prompt did,
 with the same `(slash)` entry in `daemon.log`
 ([Only ← moves the session][gh-102637-only-left]).
The agent view page documents that gesture
 ([press ← on an empty prompt in a session you started][av-left]) and says that while a tool runs,
 Claude Code waits for it before moving the session,
 which matches the message the transcript holds.
So the likeliest trigger is one `←` press on the empty prompt;
 no keystroke log exists,
 so this is an inference and not a measurement.

The same log shows the session's process ending and a new one taking the same id twelve seconds later:

```text
[2026-12-08T01:27:05.643Z] [bg] bg settled c9a9678c (done)
[2026-12-08T01:27:17.975Z] [bg] bg claimed-spare c9a9678c (fleet)
```

A `/stop` and a later `claude attach` of the same session produce this pair.
On the throwaway session `30cd0883`,
 `/stop` logged `bg settled 30cd0883 (done)` at 2026-12-08T01:33:13.979Z,
 and the next `claude attach 30cd0883` logged `bg claimed-spare 30cd0883 (fleet)` at 01:33:22.120Z.
Nothing on record says what ended the owner's session at 01:27:05Z
 or what opened it again.

### Since when

Not new in 2.1.339.
Agent view arrived in 2.1.139 (published 2026-05-11T18:09:28Z),
 and the changelog entry of 2.1.295 (published 2026-10-08T18:22:58Z) already says
 "pressing it twice detaches and the loop keeps running"
 of `Ctrl+C` at the idle prompt of an attached background session.
Two entries of 2.1.337 (published 2026-12-04T17:10:04Z) bear on why it can look new:

```text
- Improved key hints in many dialogs: one order and wording, and the first Ctrl+C says what a second one does
- Changed `←` to open agent view on the first press right after you empty the prompt or move through prompt history, instead of asking for a second press
```

The second entry makes a stray `←` move a session to the background sooner than before.
The publication times come from `npm view @anthropic-ai/claude-code time --json`,
 and the entries from `CHANGELOG.md` of `anthropics/claude-code`.

## Verification

Claude Code 2.1.339 (`claude --version`),
 on CachyOS Linux,
 2026-12-07.
The harness starts a throwaway background session,
 attaches to it in a pseudo-terminal,
 sends keys,
 and reads `claude agents --json --all` after each step;
 it runs as its own `systemd-run --user` unit.

The run of 2026-12-08T01:34:23Z to 01:35:30Z,
 on throwaway session `436ee3df` after it had answered its one prompt
 (`pid` 338603,
 `status` `idle`):

- A double `Ctrl+C` on the empty prompt detaches.
   The first press printed `ctrl+c again to detach (session keeps running)`,
   the second replaced the session with agent view,
   and afterwards the session's process was still alive
   (`pid` 338603,
   `status` `idle`).
- `/stop` ends it.
   It printed `Session stopped.`
   and returned to agent view,
   and afterwards `claude agents --json --all` showed no `pid` for the session.
   Its `state` stayed `done`,
   because the session had finished its prompt before it was stopped.

A separate run on throwaway session `2b8b454c` checked `claude stop` from a shell,
 and whether a stopped session stays stopped:
 `claude stop 2b8b454c` printed `stopped 2b8b454c` at 2026-12-08T01:39:23Z,
 `daemon.log` recorded `bg settled 2b8b454c (killed)`,
 and `claude agents --json --all` showed no `pid` for it at each look over the next 240 seconds,
 with no new `claimed-spare` line.
`/stop` settles a session as `done`;
 `claude stop` settles it as `killed`.

A first attempt ran two copies of the driver against one session at once,
 so its results were discarded and the session removed.

```python
# drive-attach-in-a-pty.py: argument 1 is the path the JSON result is written to
import json, os, pty, select, subprocess, sys, time, re
out = {}
def agents(all_=False):
    args = ['claude', 'agents', '--json'] + (['--all'] if all_ else [])
    return json.loads(subprocess.run(args, capture_output=True, text=True, timeout=60).stdout or '[]')
def find(sid):
    for a in agents(True):
        if a.get('id') == sid: return a
    return None
r = subprocess.run(['claude', '--bg', '--name', 'throwaway-ctrl-c-and-stop-check-clean', 'Reply with the single word ok and nothing else. Use no tools.'], capture_output=True, text=True, timeout=120, cwd='/home/user/Monochromatic')
out['bg_stdout'] = r.stdout[-800:]; out['bg_exit'] = r.returncode
m = re.search(r'backgrounded\s*\S\s*([0-9a-f]{8})', r.stdout)
if not m:
    out['error'] = 'no id'; print(json.dumps(out)); sys.exit(0)
sid = m.group(1); out['id'] = sid
t0 = time.time()
while time.time() - t0 < 180:
    a = find(sid)
    if a and a.get('status') in ('idle', 'waiting') or (a and a.get('state') in ('done', 'blocked')): break
    time.sleep(3)
out['before'] = find(sid)
def attach_and_send(keys, label):
    pid, fd = pty.fork()
    if pid == 0:
        os.environ['TERM'] = 'xterm-256color'
        os.execvp('claude', ['claude', 'attach', sid])
    buf = b''
    def pump(secs):
        nonlocal buf
        end = time.time() + secs
        while time.time() < end:
            r_, _, _ = select.select([fd], [], [], 0.2)
            if r_:
                try: buf += os.read(fd, 65536)
                except OSError: return True
        return False
    pump(10)
    eof = False
    for k, delay in keys:
        os.write(fd, k); eof = pump(delay) or eof
    eof = pump(6) or eof
    wp, status = os.waitpid(pid, os.WNOHANG)
    exited = wp != 0
    if not exited:
        os.kill(pid, 9); os.waitpid(pid, 0)
    text = re.sub(rb'\x1b\[[0-9;?<>=]*[ -/]*[@-~]|\x1b\][^\x07]*(\x07|\x1b\\)|\x1b[@-_]', b' ', buf).decode('utf8', 'replace')
    text = re.sub(r'\s+', ' ', text)
    out[label] = {'client_exited_by_itself': exited, 'screen_tail': text[-1500:], 'session_after': find(sid)}
attach_and_send([(b'\x03', 0.4), (b'\x03', 3)], 'double_ctrl_c')
time.sleep(3)
attach_and_send([(b'/stop', 1.0), (b'\r', 8)], 'slash_stop')
time.sleep(3)
out['final'] = find(sid)
open(sys.argv[1], 'w').write(json.dumps(out, indent=1))
```

```bash
# run from the repository root; afterwards remove the throwaway session with claude rm <id>
systemd-run --user --unit=claude-code-background-session-ctrl-c-and-stop-check --collect \
  --expand-environment=no --property=MemoryMax=2G --property=CPUQuota=200% \
  --property=TasksMax=512 --property=IOWeight=1 --property=RuntimeMaxSec=600 \
  --setenv=PATH="${HOME}/.local/bin:/usr/local/bin:/usr/bin:/bin" --setenv=HOME="${HOME}" \
  --working-directory="${PWD}" -- python3 -I drive-attach-in-a-pty.py result.json
```

## Verified workarounds

To end a background session:

- Run `/stop` at its prompt (measured).
   The conversation is kept,
   and attaching to the session again restarts it
   (measured on `30cd0883`).
   What happens to background commands the session had started was not checked.
- From any other shell,
   run `claude stop <id>` (`claude kill <id>` is the same command,
   [Stop a session. Also accepts][av-stop-cmd] `claude kill`).
   The short id is the `id` field of `claude agents --json`.
   Measured:
   the session stayed stopped for the 240 seconds checked.
   `claude stop --help` says `claude attach <id>` resumes it later.
- In agent view,
   press `Ctrl+X` on the session's row to stop it,
   and again within two seconds to remove it from the list.
   Not run here.

To keep sessions from moving to the background at all,
 set `"disableAgentView": true` in `~/.claude/settings.json`
 or `CLAUDE_CODE_DISABLE_AGENT_VIEW=1` in the environment
 ([To turn off background agents and agent view entirely][av-off]).
That turns off `claude --bg`,
 agent view,
 `/background`
 and `/fork` as a session copy,
 for every session of this user.
Issue [#102165][gh-102165] reports that with it set,
 a session still running in the background cannot be reopened by either command `claude --resume` suggests,
 so stop background sessions before setting it.
Not applied here.

## What does not work

- A double `Ctrl+C` in an attached background session only detaches it
   (measured,
   see the section Verification).
- A double `Ctrl+D`,
   `/exit`,
   `←`
   and `Ctrl+Z` only detach it too,
   by the agent view page;
   these were not run here.

## Upstream filing decision

`.out-of-scope/claude-code-upstream-bugs.md` exempts Claude Code bugs from upstream filing,
 so no issue or comment is drafted.
The duplicate search on 2026-12-08 found the behaviour reported and declined:

- [#102637][gh-102637] (open):
   a session moves to the background with no `/bg` typed,
   and `/exit` then only detaches.
- [#92187][gh-92187],
   closed as not planned at 2026-11-10T22:12:22Z:
   `/exit` backgrounds a plain session
   ([A second /exit actually quits][gh-92187-exit]).
- [#82192][gh-82192],
   closed as not planned at 2026-09-12T22:16:40Z:
   the same for a `--worktree` session.
- [#102166][gh-102166],
   closed as not planned at 2026-12-07T22:17:48Z:
   a way to quit agent view without `Ctrl+C`.
- [#111182][gh-111182] (open on Windows):
   the agent view footer said [ctrl+c twice exits and ends it][gh-111182-footer],
   while the documentation says a double `Ctrl+C` only detaches.

[av-detach]: https://code.claude.com/docs/en/agent-view#:~:text=Detaching%20never%20stops%20a%20background%20session
[av-ctrl-c]: https://code.claude.com/docs/en/agent-view#:~:text=Pressing%20Ctrl%2BC%20twice%20on%20an%20empty%20prompt%20detaches
[av-stop]: https://code.claude.com/docs/en/agent-view#:~:text=To%20end%20a%20session%20from%20inside%20it
[av-stop-cmd]: https://code.claude.com/docs/en/agent-view#:~:text=Stop%20a%20session.%20Also%20accepts
[av-left]: https://code.claude.com/docs/en/agent-view#:~:text=press%20%E2%86%90%20on%20an%20empty%20prompt%20in%20a%20session%20you%20started
[av-off]: https://code.claude.com/docs/en/agent-view#:~:text=To%20turn%20off%20background%20agents%20and%20agent%20view%20entirely
[im-ctrl-c]: https://code.claude.com/docs/en/interactive-mode#:~:text=a%20second%20press%20exits%20Claude%20Code
[gh-102637]: https://github.com/anthropics/claude-code/issues/102637
[gh-102637-only-left]: https://github.com/anthropics/claude-code/issues/102637#:~:text=Only%20%E2%86%90%20moves%20the%20session
[gh-92187]: https://github.com/anthropics/claude-code/issues/92187
[gh-92187-exit]: https://github.com/anthropics/claude-code/issues/92187#:~:text=A%20second%20/exit%20actually%20quits
[gh-82192]: https://github.com/anthropics/claude-code/issues/82192
[gh-102166]: https://github.com/anthropics/claude-code/issues/102166
[gh-102165]: https://github.com/anthropics/claude-code/issues/102165
[gh-111182]: https://github.com/anthropics/claude-code/issues/111182
[gh-111182-footer]: https://github.com/anthropics/claude-code/issues/111182#:~:text=ctrl%2Bc%20twice%20exits%20and%20ends%20it
