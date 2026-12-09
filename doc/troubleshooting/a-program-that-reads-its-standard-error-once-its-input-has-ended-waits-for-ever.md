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
so the editor closes descriptor 0 and puts descriptor 2 where its input was.
That descriptor is the socket pair's child end,
and the tool holds the other end and writes nothing to it.

It does not read it yet,
and that is the part the first reading of this page got wrong.
`read_from_input_buf` calls `fill_input_buf` only when the input buffer is empty,
and the shell's terminal loop asks `select(2)` whether the descriptor has answered before it reads
(`mch_inchar` in `src/os_unix.c`,
`inchar_loop` in `src/ui.c` with `wtime == -1`,
which blocks).
Nothing is ever written to the socket,
so it never answers,
`select` never returns,
and the editor never reaches the `read(2)` that would meet the bad descriptor.
Measured on 2026-12-08 at 2.5 s of the call,
from the editor's own `/proc`:
`wchan` was `do_select`,
and descriptor 0 and descriptor 2 were the same `socket:[...]` opened `O_RDWR`,
which is what the duplicate left behind.

That is why what a program needs from this state is not a read that fails but a descriptor that answers:
a regular file answers at once,
and so does a descriptor at its end,
where a write-only pipe end and a socket nothing writes to answer never.

Nothing in the tool,
in `@monochromatic-dev/pi-shared-subagent-driver` or in this repository's plugins ended that call:
the tool's own timeout is only armed when the caller passes one,
and no bound on a tool call exists in this project.

## Verification

Version under test:
`@earendil-works/pi-coding-agent` 1.8.0 (the installed copy in this branch),
Node 26.14.0,
Vim 9.2 with patches 1 to 1178,
on the branch of 2026-12-08 merged with `origin/main` at 2026-12-08T23:36:22-05:00.

### The harness

A real Pi agent session:
Pi's own agent loop,
its own extension runner,
and its own `bash` tool,
with Pi's own faux provider scripted to make a list of `bash` calls one after another,
so nothing reaches a network.
The extension under test is loaded the way the driver loads it,
as an explicitly named extension,
and every arm alternates with a control session that loads nothing.

### The editor itself, which is what the incident was

`vim -u NONE -i NONE -n --not-a-term` through that session,
its own `/proc` read at 2.5 s of the call,
and the call aborted at 8 s because nothing else ends it.

The control session:

```text
editor at 2.5 s ["S<sl wchan=do_select fd0=socket:/O_RDWR fd1=socket: fd2=socket:/O_RDWR"]
result "… Running in Vi compatible mode … Command aborted"
```

Both descriptors are the same socket and already carry `O_RDWR`,
which says the fallback of `fill_input_buf` has run:
the editor closed descriptor 0,
duplicated descriptor 2 onto it,
and it waits in `do_select` for that socket to become readable.
Nothing writes to the socket,
so it never does,
and the editor never calls `read(2)` at all.

The same call with the pipe this round carried first (`exec 2> >(cat >&2)`):

```text
editor at 2.5 s ["S<sl wchan=do_select fd0=pipe:/O_WRONLY fd1=socket: fd2=pipe:/O_WRONLY"]
result "… Running in Vi compatible mode … Command aborted"
```

Descriptor 0 and descriptor 2 are the write-only end of a pipe the `cat` reads.
A write-only pipe end never becomes readable,
so the editor waits exactly as it did on the socket and the call had to be aborted.
That is what held the round's first attempt at this state.

The same call with a regular file at the command's standard error:

```text
editor at 2.5 s []
result "… Vim: Error reading input, exiting... Vim: Finished. … Command exited with code 1"
```

A regular file is readable at once,
so the wait ends,
the read meets a bad descriptor,
and the editor exits with its own words and status 1
before the probe's 8 s bound.
`vim a-file-of-the-round` ends the same way,
and so does `edit`.

### A program that waits the way the editor does

No editor runs in a test of this package,
so the stand-in is a program that waits for its input to become readable before it reads:
its first version waits with `select(2)` itself,
and the test suite's version asks with a shell's `read -t` a bounded number of times and then reads.
Each reads its own standard input to its end,
closes descriptor 0,
duplicates descriptor 2 onto it,
and only then reads.

The `select(2)` version through Pi's own tool:

```text
control, nothing loaded:    "Command timed out after 4 seconds"
the pipe line:              "Command aborted"      (its call was aborted by the probe at 8 s)
a regular file at its error: "the wait ended, the read said [Errno 9] Bad file descriptor … Command exited with code 4"
```

The suite's version reads the same difference:
`Bad file descriptor` and status 4 behind the file,
and the tool's own deadline ending the call when the socket is left in place.

### The words a command wrote

300 lines on each stream,
in turn,
then `exit 7`,
through the session:

- the control session kept 300 and 300,
  each stream in order,
  status 7 last;
- the session with the file kept 300 and 300,
  each stream in order,
  status 7 last,
  with the command's standard error as one block above the status line;
- an aborted call kept the words written before the abort in both sessions;
- a program the command left running and that wrote two seconds later lost its line in both sessions,
  because the tool ends a call 100 ms after its shell exits (`EXIT_STDIO_GRACE_MS` in `dist/utils/child-process.js`).

### A `tool_result` handler runs for a call that was aborted

That is what makes the words recoverable at all.
Four shapes through the session,
each with the handler reading the file the call wrote:

```text
aborted at 2 s:            result "Command aborted [the file held] before-the-abort"
command called exit 7:     result "(no output) … Command exited with code 7 [the file held] words-before-the-exit"
command replaced the shell with exec: result "(no output) [the file held] words-before-the-exec"
command ended normally:    result "(no output) [the file held] normal-words"
```

Each `tool_result` line in the handler's own log names the call,
its error flag,
and the bytes the file held.

### The two rules this repository's guardrails put on a command

The configured guardrail plugin judges the command the tool is handed,
which now begins with the line that opens the file.
Six commands,
the same verdicts in both arms:
`bun test` refused,
a deletion whose target the shell computes refused,
and the allowed commands ran.
The driver's own guard still refuses a shell command that writes into this repository's main checkout,
and allows a read of it,
in both arms.

## Verified workarounds

### A regular file at every command's standard error, with the words read back (what the driver does now)

Two handlers in one extension Pi loads with `--extension` in every run the driver starts:

- a `tool_call` handler puts `exec 2>>"<the run's temporary folder>/a-commands-standard-error-<call>"` in front of every `bash`
  call's command;
- a `tool_result` handler reads that file,
  removes it,
  and puts its words into the call's result,
  in one block above the line Pi adds for the command's status.

Verified on the editor itself and on a program that waits with `select(2)`,
as the section above shows,
and in `package/pi-shared/subagent-driver/src/a-commands-standard-error-goes-to-a-file.unit.test.ts`
through Pi's own installed tool,
in both states,
for the wait,
the words,
their order,
and the command's own status.

Trade,
measured:

- the two streams are no longer interleaved:
  of 600 alternating lines,
  380 stood out of their written place without the extension and 598 with it
  (median of five calls in each state);
- a file per call in the run's temporary folder for the call's life,
  removed once its words are read (none was left behind in the probe's folder);
- a standard error with no backpressure,
  so a command that writes without end writes a file without end;
- a command that reads its own standard error sees a regular file rather than the socket Pi gives it;
- nothing is started per call:
  a redirection is the shell's own work,
  and the file is read by Pi's process.

### A wrapper that copies the file back inside the shell, which is not enough

`exec 9>&2 2>>file …; cat file >&9; exit $status` was measured first and rejected:
a command that calls `exit` ends the shell before the copy-back runs,
and then every word it wrote is lost.
Measured:
300 lines written and `exit 7` gave 1 line in the result,
and a 1,500-line write gave 1 line,
where the control gave 300 and 1,500.
That is why the words are read by a `tool_result` handler and not by the command's own shell.

### What a caller can do instead

Pass the tool's own `timeout` option,
which kills the command's process tree when it passes.
That is a bound of the caller's,
not a mend of the state,
and the project's owner has made no decision about a bound on a tool call.

## What does not work

- A pipe at the command's standard error (`exec 2> >(cat >&2)`),
  which this round built first and the merge owner held:
  a write-only pipe end never becomes readable,
  so a program that waits for readability waits for ever,
  as the editor's `/proc` above shows.
  It also put a process between the command and the tool's own rule for ending a call:
  with the `cat` stopped for half a second,
  the armed arm returned 1 of 100 lines in 20 of 20 calls
  and the control 100 of 100 (the merge owner's probe,
  induced,
  not natural),
  and a job a command left running left one orphaned `cat` for the job's life.
- Handing a run's shell `GIT_EDITOR`,
  `GIT_SEQUENCE_EDITOR`,
  `VISUAL` and `EDITOR` set to a program that returns at once:
  it ends only the commands that open an editor without being asked for one,
  and on this machine it ends none of them.
  The profile that confines the Git wrapper (`/etc/apparmor.d/local/git`) allows it a listed set of tools and no editor,
  so a Git command that would open one ends at once by itself:
  `fatal: cannot exec 'vi': Permission denied … Please supply the message using either -m or -F option.`,
  and a program this package would hand it fails the same way
  (`fatal: cannot exec '<path>': Permission denied`).
  A command that names an editor outright (`vim a-file`) is untouched by any environment,
  and it is what this page's state is.
- Letting the command inherit the tool's own standard error as a pipe:
  Pi offers no hook for it.
  `spawnHook` receives the command,
  the folder and the environment and nothing else
  (`dist/core/tools/bash.d.ts:67-84` of the installed package),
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

`package/pi-shared/subagent-driver/src/a-commands-standard-error-goes-to-a-file-extension.ts`
puts a regular file at every shell command's standard error and reads the command's words back into the call's result,
`package/pi-shared/subagent-driver/src/a-commands-standard-error-goes-to-a-file-in-pi.ts`
loads it with `--extension` in every Pi the driver starts,
and `README.md` of that package,
"A command cannot read its own standard error",
says what the driver does about it.
This page is the cause,
the measurement and the trade;
the package's README keeps only what that package does.

The probes behind this page were written by this round of the Pi runner on 2026-12-08
and by the merge owner of lane E the same evening,
and each of their outputs is named by the section that uses it.

Unapproved and non-final:
written by a round of the Pi runner on 2026-12-08,
checked against the sources and the probes named above,
not declared complete by the project's owner.
