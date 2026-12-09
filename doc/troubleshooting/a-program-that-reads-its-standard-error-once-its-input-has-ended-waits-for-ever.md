# A program that reads its standard error once its input has ended waits for ever under Pi's `bash` tool (pi-coding-agent 1.8.0, Vim 9.2)

What:
under the `bash` tool of `@earendil-works/pi-coding-agent` 1.8.0,
a command's standard error is a socket pair that both ends may read,
so a program that reaches the end of its input and then reads its standard error waits for a byte nothing ever writes.
A tool call that starts such a program never ends.
The Vim of this machine is 9.2 (patches 1 to 1178),
and the code that does it is `fill_input_buf` in `src/ui.c`,
quoted below from the branch this page was written against.
No other Vim release was run for this page.

Why:
on Linux libuv makes a `pipe` stdio entry a socket pair
(`uv_socketpair(SOCK_STREAM, 0, fds, 0, 0)`),
not a pipe,
and a socket pair is readable from both ends.
Vim's `fill_input_buf` closes descriptor 0 and duplicates descriptor 2 onto it
when its input ends,
so the editor reads the tool's socket,
which the tool only ever reads.

## Symptom

One tool call of a round stood for seven hours and thirty-six minutes on 2026-12-08.
The call printed nothing after its first screen,
the agent saw no result,
and the run's own watcher found the call hours later.
The end of the round was a call the coordinating session aborted by hand.

Under the tool the process waits in a read,
with no CPU time and no output,
and the three standard descriptors it holds say why:

```text
vim pid 153580 age 3s state S<sl: fd0=socket:[1808256416] fd1=socket:[1808256414] fd2=socket:[1808256416]
fd0 equals fd2: true; fd1 is a socket
```

Descriptor 0 and descriptor 2 are the same `socket:[...]`;
descriptor 1 is a second socket of its own.
A command substitution moves the output to a pipe and leaves the state:

```text
vim pid 154404 age 3s state S<l: fd0=socket:[1808263522] fd1=pipe:[1808248807] fd2=socket:[1808263522]
fd0 equals fd2: true; fd1 is a pipe
```

The same state,
with a six-line shell program in the editor's place and nothing else of it
(the program is in "The program without an editor" below):

```text
ps: 306462  306356       4 S<s  /bin/sh ./reads-its-standard-error-once-its-input-has-ended.sh
fd0=socket:[1809533776] fd1=socket:[1809533774] fd2=socket:[1809533776]
fd0 equals fd2: true; kinds: socket socket socket
```

## Root cause

The tool spawns its shell with three standard streams,
and the first of them is the null device on Linux:

`package/pi-shared/subagent-driver/node_modules/@earendil-works/pi-coding-agent/dist/core/tools/bash.js:82`,
which is `packages/coding-agent/src/core/tools/bash.ts:140` of the published source
([earendil-works/pi at 10724db88f](https://github.com/earendil-works/pi/blob/10724db88fff5a336949d1d6619005a3b5bf7f0f/packages/coding-agent/src/core/tools/bash.ts#L135-L145)):

```js
            const child = spawn(shellConfig.shell, transport === "argv" ? [...shellConfig.args, command] : shellConfig.args, {
                cwd,
                detached: process.platform !== "win32",
                env: transport === "env" ? { ...shellEnv, [SHELL_COMMAND_ENV_VAR]: command } : shellEnv,
                stdio: [commandFromStdin ? "pipe" : "ignore", "pipe", "pipe"],
                windowsHide: true,
            });
```

The command goes in the shell's words on Linux,
so `commandFromStdin` is false and descriptor 0 is `"ignore"`,
which Node opens on `/dev/null`.
Descriptors 1 and 2 are `"pipe"`,
and on Linux libuv does not make a pipe for either
([libuv v1.x at 26f0ed0d72](https://github.com/libuv/libuv/blob/26f0ed0d723770a01cb8057a1f01595e65bd21cc/src/unix/process.c#L250-L262)):

```c
  case UV_CREATE_PIPE:
    assert(container->data.stream != NULL);
    if (container->data.stream->type != UV_NAMED_PIPE)
      return UV_EINVAL;
    else {
      ret = uv_socketpair(SOCK_STREAM, 0, fds, 0, 0);
```

Node's own manual says the same of `'pipe'`:
"These are not actual Unix pipes and therefore the child process can not use them by their descriptor files,
e.g. `/dev/fd/2` or `/dev/stdout`"
(`options.stdio` of the [`child_process` manual](https://nodejs.org/docs/latest-v24.x/api/child_process.html#optionsstdio),
Node 24).
A socket pair is readable and writable from both ends,
so the command's descriptor 2 is a stream the command itself may read,
and the tool's end of it is only ever read,
never written.

Vim reads it.
`fill_input_buf` is called when the input buffer is empty,
and its read loop does this at the end of the editor's input
([vim at 9022b9e6fe](https://github.com/vim/vim/blob/9022b9e6fe46817d42f62bf32a047a0c37aca3cf/src/ui.c#L1035-L1053)):

```c
	if (len > 0 || got_int)
	    break;
	/*
	 * If reading stdin results in an error, continue reading stderr.
	 * This helps when using "foo | xargs vim".
	 */
	if (!did_read_something && !isatty(read_cmd_fd) && read_cmd_fd == 0)
```

A few lines further in the same block,
after the terminal mode is put back:

```c
	    settmode(TMODE_COOK);
#  ifdef HAVE_DUP
	    // Use stderr for stdin, also works for shell commands.
	    close(0);
	    vim_ignored = dup(2);
```

Under the tool the first read of descriptor 0 finds `/dev/null` at its end,
which is `len == 0` and not an error,
so the editor closes descriptor 0 and reads descriptor 2 instead.
That descriptor is the socket pair's child end,
the tool holds the other end and writes nothing to it,
and the read never returns.
Nothing in the tool,
in `@monochromatic-dev/pi-shared-subagent-driver` or in this repository's plugins ended that call:
the tool's own timeout is only armed when the caller passes one,
and no bound on a tool call exists in this project.

## Verification

Version under test:
`@earendil-works/pi-coding-agent` 1.8.0 (the installed copy in this worktree),
Node 26.14.0,
libuv as shipped with it,
Vim 9.2 with patches 1 to 1178,
and `@monochromatic-dev/pi-shared-subagent-driver` at the commit of this page.

### The harness

The probe of a merge owner of 2026-12-08 ran the installed tool's own definition of `bash`
(`createBashToolDefinition(...).execute`) on two commands,
read the descriptors of the editor it started at 3 s of each call,
aborted the call,
and listed the editor again.
Its file is quoted here whole,
with one edit a scratch path needs:
the installed package's path is written as `<the package>`.

```js
// Probe: Pi's own installed bash tool (createBashToolDefinition) runs a command that starts vim with no vimrc, no viminfo, no swap file.
// While the call runs, read /proc/<vim pid>/fd/0..2 from outside, then abort the call (Pi's tool kills the process tree) and list vim again.
import { pathToFileURL } from 'node:url';
import { readlinkSync } from 'node:fs';
import { execFileSync } from 'node:child_process';
import { setTimeout as wait } from 'node:timers/promises';

const PI = '<the package>/node_modules/@earendil-works/pi-coding-agent/dist/index.js';
const { createBashToolDefinition } = await import(pathToFileURL(PI).href);
const folder = process.cwd();

function vimProcesses() {
  const rows = execFileSync('ps', ['-eo', 'pid=,ppid=,etimes=,stat=,comm='], { encoding: 'utf8' }).split('\n');
  return rows.map((r) => r.trim().split(/\s+/)).filter((c) => c[4] === 'vim');
}

for (const command of ['vim -u NONE -i NONE -n --not-a-term', 'x=$(vim -u NONE -i NONE -n --not-a-term); echo "$x"']) {
  const tool = createBashToolDefinition(folder, { exposeSessionEnvironment: false });
  const abort = new AbortController();
  const call = tool.execute('probe', { command }, abort.signal, undefined, { cwd: folder }).then(
    (answer) => ({ answered: JSON.stringify(answer.content).slice(0, 200) }),
    (error) => ({ rejected: String(error.message).slice(0, 200) }),
  );
  await wait(3000);
  console.log('command:', command);
  for (const [pid, ppid, etimes, stat] of vimProcesses()) {
    const links = [0, 1, 2].map((n) => readlinkSync(`/proc/${pid}/fd/${n}`));
    console.log(`  vim pid ${pid} age ${etimes}s state ${stat}: fd0=${links[0]} fd1=${links[1]} fd2=${links[2]}`);
    console.log(`  fd0 equals fd2: ${links[0] === links[2]}; fd1 is a ${links[1].split(':')[0]}`);
  }
  abort.abort();
  console.log('  the call after the abort:', JSON.stringify(await call));
  await wait(1000);
  console.log('  vim processes left after the abort:', vimProcesses().length);
}
```

Its output,
in the order the two commands ran:

```text
command: vim -u NONE -i NONE -n --not-a-term
  vim pid 153580 age 3s state S<sl: fd0=socket:[1808256416] fd1=socket:[1808256414] fd2=socket:[1808256416]
  fd0 equals fd2: true; fd1 is a socket
  the call after the abort: {"rejected":"\u001b[?1049h...\u001b[2;1H\u001b[94m~   ...
  vim processes left after the abort: 0
command: x=$(vim -u NONE -i NONE -n --not-a-term); echo "$x"
  vim pid 154404 age 3s state S<l: fd0=socket:[1808263522] fd1=pipe:[1808248807] fd2=socket:[1808263522]
  fd0 equals fd2: true; fd1 is a pipe
  the call after the abort: {"rejected":"Command aborted"}
  vim processes left after the abort: 0
```

### The program without an editor

A shell program of six lines does what `fill_input_buf` does and nothing else,
and shows the same state without an editor:
it reads its own standard input to its end,
closes descriptor 0,
duplicates descriptor 2 onto it and reads:

```sh
#!/bin/sh
cat >/dev/null
exec 0<&2
dd bs=1 count=1 of=/dev/null
echo "the read after the duplicate ended with status $?" >&2
exit 7
```

Through the tool,
with a 4 s bound of the probe's own because nothing else ends it:

```text
arm: red
command: "./reads-its-standard-error-once-its-input-has-ended.sh"
the call after 4077 ms: {"ended":false,"afterMs":4077}
stand-in processes at that moment: 1
  ps: 306462  306356       4 S<s  /bin/sh ./reads-its-standard-error-once-its-input-has-ended.sh
  fd0=socket:[1809533776] fd1=socket:[1809533774] fd2=socket:[1809533776]
  fd0 equals fd2: true; kinds: socket socket socket
the call did not end by itself; this probe now ends it, as the control of this measurement
the call's own answer: {"ended":true,"rejected":true,"afterMs":4161,"text":"Command aborted"}
stand-in processes left after the call: 0
```

The same program through the same tool,
behind the line the driver now puts in front of every command,
answers in 51 ms with the read's own error and the program's own status 7:

```text
arm: green
command: "exec 2> >(cat >&2)\n./reads-its-standard-error-once-its-input-has-ended.sh"
the call after 51 ms: {"ended":true,"afterMs":51,"isError":true,"text":"dd: error reading 'standard input': Bad file descriptor\n0+0 records in\n0+0 records out\n0 bytes copied, 3.514e-05 s, 0.0 kB/s\nthe read after the duplicate ended with status 1\n\n\nCommand exited with code 7","exitCode":7}
stand-in processes left after the call: 0
```

A real Pi session,
its own agent loop and its own `bash` tool,
with the driver's extension loaded and without it
(the scripted provider is Pi's faux provider,
so nothing reaches a network):

```text
toolResult isError=true text="dd: error reading 'standard input': Bad file descriptor\n0+0 records in\n0+0 records out\n0 bytes copied, 3.637e-05 s, 0.0 kB/s\nthe read after the duplicate ended with status 1\n\n\nCommand exited with code 7"
toolResult isError=true text="(no output)\n\nCommand exited with code 124"
```

The second arm ended only because its command was `timeout 2 sh ./...`:
the tool itself ends nothing.

### What works, and what fails

Works:
a command that reads its own standard input (`cat`) finds `/dev/null`,
so `cat` at the end of a call answers at once;
a command that reads its standard error behind the driver's line fails at once with `Bad file descriptor`;
a program that writes to its standard error behind that line has every byte carried to the tool.

Fails,
with no bound of its own:
every program that puts its standard error where its input was,
Vim above all;
and a command whose own program reads the socket for any other reason,
which waits the same way.

## Verified workarounds

### A pipe at every command's standard error (what the driver does now)

One shell line in front of the command:

```sh
exec 2> >(cat >&2)
```

The shell replaces its descriptor 2 with the write end of a pipe it makes with `pipe(2)`,
and the process substitution's `cat` copies that pipe onto the descriptor the tool gave the shell.

Verified through the tool in both states,
in `package/pi-shared/subagent-driver/src/a-shell-commands-standard-error-is-a-write-only-pipe.unit.test.ts`:
the state above ends in 51 ms with the read's error and the program's own status;
each stream keeps its own order under 800 lines on each;
a failing command's status is the command's;
a here-document,
a pipe of the command's own and a program left in the background still work;
an aborted call leaves no process of the command's tree behind.

Trade:
one `cat` process and one pipe per call,
read from `/proc` during a call of `sleep 1`
(four processes without the line,
five behind it);
a median of 12 calls of `true`,
the two states alternating in one round:
3.1 ms without the pipe (2.4 to 5.7) and 3.8 ms behind it (3.0 to 24.7).
The ranges overlap,
so what it adds is one process and not a measurable delay;
a command's line numbers shift by one;
and it needs bash's process substitution,
so a Pi whose shell is not bash gets nothing from it.

### A wrapper that redirects the descriptor to a file

`command > out 2> err` and a reader of the files afterwards:
every byte still reaches the tool,
but the merged order of the two streams is lost,
and the files outlive the call.

### What a caller can do instead

Pass the tool's own `timeout` option,
which kills the command's process tree when it passes.
That is a bound of the caller's,
not a mend of the state:
the call still holds until it passes,
and the project's owner has made no decision about a bound on a tool call.

## What does not work

- Letting the command inherit the tool's own standard error as a pipe:
  Pi offers no hook for it.
  `spawnHook` receives the command,
  the folder and the environment and nothing else
  (`dist/core/tools/bash.d.ts:69-83` of the installed package),
  and `operations` would mean spawning the shell here instead of through Pi's own backend.
- Changing the environment:
  no variable of the tool or of Node turns its `pipe` stdio into a real pipe.
  `NODE_*` variables do not reach libuv's stdio setup.
- Giving the command the null device as its standard error:
  the tool's standard error is where a command's words must arrive,
  and a null device would drop every one of them.
- Closing the tool's end of the socket:
  nothing in the tool's answer path would then read a command's standard error at all.
- A bound on the call:
  no record of a decision about a tool call's length exists in this project,
  and a shipped bound without one is not allowed here.

## Upstream filing decision

Nothing is filed,
and the six constraints below record why.

`.out-of-scope/` holds no entry for Vim or for Pi's `bash` tool
(checked:
twelve files,
none names either).

- Constraint 1,
  is it upstream's fault:
  partly not.
  Pi's spawn is ordinary Node,
  and Vim documents the read as intended in the very comment quoted above
  ("This helps when using \"foo | xargs vim\"").
- Constraint 2,
  can upstream fix it:
  Pi could only fix it by changing what a command inherits,
  which is a design decision about a tool rather than a defect.
- Constraint 3,
  are they supporting this use case:
  a program that reads its standard error is not a use case Pi's documentation claims.
- Constraint 4,
  would the repository welcome our contribution:
  not checked,
  because the decision below is the project's owner's alone.
- Constraint 5,
  will they likely fix it:
  Vim's own comment states the behaviour is deliberate,
  so a report would be arguing against a documented choice.
- Constraint 6,
  has a minimal fix been prototyped:
  no,
  and none is proposed.

The project's owner decides whether anything is filed with either upstream.
No draft issue is kept here,
because no filing is authorized,
and filing anything is that owner's decision alone.

## The state this page answers, in this package

`package/pi-shared/subagent-driver/src/a-shell-commands-standard-error-is-a-write-only-pipe-extension.ts`
arms the line through Pi's own `tool_call` hook,
`package/pi-shared/subagent-driver/src/a-shell-commands-standard-error-is-a-write-only-pipe-in-pi.ts`
loads it with `--extension` in every Pi the driver starts,
and `README.md` of that package,
"A command cannot read its own standard error",
says what the driver does about it.
This page is the cause,
the measurement and the trade;
the package's README keeps only what that package does.

Unapproved and non-final:
written by a round of the Pi runner on 2026-12-08,
checked against the sources and the probes named above,
not declared complete by the project's owner.
