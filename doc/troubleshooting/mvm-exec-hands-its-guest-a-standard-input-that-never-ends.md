# mvm exec handed a guest command a standard input that never ended, and joined its words into another command

## Symptom

On 2026-12-01 a round's call of this shape did not return for 13,474 seconds:

```sh
mvm exec <machine> -- bash -c 'bash script.sh a b; cat log'
```

The same day a call of this shape answered status 0 having run nothing:

```sh
mvm exec <machine> -- bash -c "echo <text> | base64 --decode | bash"
```

Both are one call of `mvm exec` against a machine reached over ssh.
Both faults come out of the same two lines of mvm.
The words after `--` were joined with single spaces into one string,
so a quoted word of several words lost its quotes.
The ssh was started with a standard input this process never closed,
so the guest's command read input that never ended.

What a person saw is a call that hangs with no output,
or one that answers 0 with nothing printed,
while the guest's process list holds the wrong command:

```text
# inside the guest, while the call above was open
    PID    PPID     ELAPSED COMMAND
   2324    2323       00:18 bash -c bash -c bash /tmp/ua-script.sh; cat /tmp/ua-log
   2325    2324       00:18 bash
```

The named script never ran.
`/tmp/ua-log` did not exist.
The plain `bash` under the first line waited on an input that never came.

## Root cause

`mvm` is this repository's own.
The first two citations are its own sources.

### The join lost the words

`package/mvm/cli/src/index-parsers-cmds.ts` built the command by joining the
parsed words after `--` with single spaces.
That was so before commit `b3116f58f8`.
The join is what the guest's shell read.
A caller's argv of `bash`,
`-c`,
and of `bash script.sh a b; cat log`,
therefore reached the guest as one line:

```text
bash -c bash script.sh a b; cat log
```

The guest's shell reads that as `bash -c bash` with arguments.
That is a `bash` with no script.
The `cat log` after it is a command of its own.

### ssh's standard input was a pipe nothing closed

The two ssh backends of `package/mvm/cli` started ssh through `nano-spawn`.
That is `src/backend/ovh/ssh.ts` and `src/backend/hetzner/ssh.ts`.
Neither passed a `stdin` option.
The installed types say what that option defaults to:

```text
# node_modules/nano-spawn/source/index.d.ts
- `'pipe'` (default value): use `nodeChildProcess.stdin` stream.
```

That default is passed through to `node:child_process`:

```text
# node_modules/nano-spawn/source/options.js
	const stdioOption = Array.isArray(stdio) ? [...stdio] : stdio ?? [stdin, stdout, stderr];
```

So the child's standard input is a pipe.
mvm never wrote to it and never ended it.
It stayed open for the life of the call.
OpenSSH forwards its own standard input to the remote command.
That is why the guest's `bash` waited on it.
The wait was the ssh's own open pipe.
It was one process away.

### The guest agent path was never the one that hung

A libvirt guest's command is started by the QEMU guest agent.
That agent creates a pipe for input only when the caller sends input data.
`qga/commands.c` at tag v10.0.0 starts the command like this:

```text
    ret = g_spawn_async_with_pipes(NULL, argv, envp, flags,
            guest_exec_task_setup, &has_merge, &pid, input_data ? &in_fd : NULL,
            has_output ? &out_fd : NULL, has_output ? &err_fd : NULL, &gerr);
```

mvm sends no input data,
so no input pipe is made for the command.
The command inherits the agent's own standard input,
which the distro's `qemu-guest-agent.service` leaves at `/dev/null`.
An earlier reading of this round took the hang for a fault of the guest agent too.
The source in section `The guest agent path was never the one that hung` says otherwise.
The libvirt path is therefore held by a refusal rather than by a repair.
See "Verified workarounds".

## Verification

The machine was one OVHcloud `b3-8-flex` instance,
rented and destroyed by the round that read this.
It ran Ubuntu 26.04 with two vCPUs and 8 GiB.
Both faults were shown there first with `main`'s `mvm`.
They were then shown mended with the branch's own `package/mvm/cli/src/cli.ts`.

### The hang

The call ran under a five-minute bound.
The guest's process list was read through a second call while the first was open.

```sh
# the caller's side, with main's mvm; the bound ended it five minutes later
mvm --backend ovh exec ua-1 -- bash -c 'bash /tmp/ua-script.sh; cat /tmp/ua-log'

# a second call, reading the guest's process list while the first was open
mvm --backend ovh exec ua-1 -- "ps -eo pid,ppid,etime,args | sed -n \"1p;/bash/p;/cat/p\"; echo ---; ls -l /tmp/ua-log 2>&1"
#   2324    2323       00:18 bash -c bash -c bash /tmp/ua-script.sh; cat /tmp/ua-log
#   2325    2324       00:18 bash
# ---
# ls: cannot access '/tmp/ua-log': No such file or directory
```

The first call's own exit status was 124 from `timeout 300`.

### The call that answered 0 having run nothing

The payload is a base64 line the guest's `bash` was to decode and run.

```sh
mvm --backend ovh exec ua-1 -- bash -c 'echo ZWNobyBwYXlsb2FkLXJhbiA+IC90bXAvdWEtcGF5bG9hZA== | base64 --decode | bash'
# status=0, nothing printed

mvm --backend ovh exec ua-1 -- 'ls -l /tmp/ua-payload; cat /tmp/ua-payload'
# ls: cannot access '/tmp/ua-payload': No such file or directory
```

### The README's wrong-form example does not hang

That example returns at once on `main` with status 0.
Standard error holds `grep`'s usage error.
Standard output holds `nproc`'s `2`.
The join turned the example into `sh -c grep MemTotal /proc/meminfo; nproc`.
There `grep` has no pattern,
and it does not read its input.
The issue's parenthetical that this example reads its input is wrong.
The quote loss is what the example shows.

### The same calls on the branch

```sh
node package/mvm/cli/src/cli.ts exec ua-1 -- sh -c 'grep MemTotal /proc/meminfo; nproc'
# MemTotal:        7932648 kB
# 2

node package/mvm/cli/src/cli.ts exec ua-1 -- bash -c 'bash /tmp/ua-script.sh; cat /tmp/ua-log'
# several-words-reached-the-guest

node package/mvm/cli/src/cli.ts exec ua-1 -- bash -c 'echo words-arrived > /tmp/ua-words-after; sleep 25'
# status 0 after the sleep; /tmp/ua-words-after held "words-arrived" (14 bytes)

printf 'a\nb\nc\n' | node package/mvm/cli/src/cli.ts exec --stdin ua-1 -- 'sleep 8; wc --lines'
# 3
```

### Unit controls that run no machine

- The control in `package/mvm/cli/src/backend/ssh-exec-standard-input.unit.test.ts`
  runs both ssh backends against a stand-in ssh.
  That stand-in reads its own input and reports whether it ended.
  The default input ends at once and holds nothing.
  `standardInput: 'forward'` carries the caller's input through.
  One word reaches the remote shell as the whole line.
  Several words reach it as words.
  No word is refused before ssh starts.
- `package/mvm/cli/src/exec-shell.unit.test.ts` holds the composition itself.
  It runs the composed line through a real POSIX shell,
  and reads back what a shell does with it.

## Verified workarounds

The mend lives in `package/mvm/cli`.

- `sshExec` gives the command an input already at its end,
  through `{ stdin: 'ignore' }`.
  It hands the command this process's own input only when the caller asks,
  through `{ stdin: 'inherit' }`.
  The CLI's `--stdin` is what asks.
  Its tradeoff is a caller that meant to pipe a script into `mvm exec`,
  which must now say `--stdin`.
  Without it the command reads the end of an input and returns.
- `shellLineFromWords` builds the line from the words.
  One word is handed over unchanged,
  so a whole shell line keeps its pipes and its quoting.
  Several words are each single-quoted for a POSIX shell.
  Its tradeoff is a call whose several words were meant as shell syntax,
  which now reaches the guest as those words.
  A separator given in a word of its own stays a word.
  A Windows guest keeps the join,
  because PowerShell parses the whole `-Command` text itself,
  and no rule derives its quoting from one word.
- The libvirt backend refuses `--stdin` with a sentence.
  That sentence names `mvm push` and the ssh backends.
  The flag is refused rather than dropped,
  because the guest agent path creates no input pipe.
  A silently dropped flag would run a command with no input it was promised.

## What does not work

- Detecting a terminal would forward input whenever standard input is not one.
  A round's call is started with an input that never ends either,
  so the hang returns.
  The input must be at its end by default,
  and forwarded only on request.
- Refusing every command of several words.
  The README's `exec dev-01 -- uname -a` is a form in use everywhere.
  The wrapper's own guest driver passes `sh <path>` as several words,
  and passes `tail --lines=1 <path>` as several words.
- Handing the libvirt guest's command its input through `guest-exec`.
  mvm's `agentCommand` sends no input data.
  Adding it would carry the whole input in one base64 QMP argument.

## Upstream filing decision

Nothing to file.
No draft is kept.

1. Is it really upstream's fault?
   No.
   nano-spawn documents `stdin: 'pipe'` as its default,
   and it does what it says.
   mvm passed no `stdin` option.
2. Can upstream fix it?
   Not applicable.
   There is no upstream defect to fix.
3. Are they supporting this use case?
   Yes.
   They document it.
4. Would the repo welcome our contribution?
   Not reached.
5. Will they likely fix it?
   Not reached.
6. Have we prototyped a minimal fix compatible with their architecture?
   Not reached.
   The fix belongs in this repository's own call.

The QEMU guest agent behaves as its own source says as well.
There is nothing to file there either.
