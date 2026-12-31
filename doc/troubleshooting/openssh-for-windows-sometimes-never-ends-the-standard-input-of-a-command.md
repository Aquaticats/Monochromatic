# OpenSSH for Windows 10.4 sometimes never ends the standard input of a command

Status:
unapproved and non-final.
Written by Claude on 2026-12-31 from measurements taken that day on a Windows computer and source read at `v10.4.0.0`.
The owner declares completion;
no owner acceptance or edits yet.

## Symptom

A Linux OpenSSH client runs a command through the server's default shell `cmd.exe /c`.
The command is `powershell -NoProfile -NonInteractive -EncodedCommand <reader>`.
The client writes one line of letters and its line ending to standard input,
then closes it.
The server reports the banner `OpenSSH_for_Windows_10.4 Win32-OpenSSH-GitHub`.
Sometimes every byte arrives and the command is never told that its input ended.
A program that reads to the end then waits forever,
with no error.
A hung call watched for eleven minutes had PowerShell with 5 threads in `Wait/UserRequest`
and 3 in `Wait/EventPairLow`,
and had used 0.28 seconds of processor time.
Programs that read to the end and were left behind days earlier were still present on that computer.

The three readers showed this (measured 2026-12-31):

- `[Console]::In.ReadLine()` returns when the line ending arrives.
- `[Console]::In.ReadToEnd()` waits for the end of input and sometimes never returns.
- A loop over `[Console]::In.Read($buffer, 0, 4096)` that prints the running character count
  sometimes prints every character and then waits for the end forever.
  In every hung call of the loop the last printed line was the full length plus the line ending
  (`AT 20001` for 20000 letters,
  `AT 40001` for 40000 letters).

## Root cause

The source was read at tag `v10.4.0.0`,
commit `274893f8d1fe86c4d128b514c3af4bc10cdc0c99`.

### Channel end of input to the pipe close

The client's end of input arrives as `SSH2_MSG_CHANNEL_EOF`.
[`channel_input_ieof`](https://github.com/PowerShell/openssh-portable/blob/274893f8d1fe86c4d128b514c3af4bc10cdc0c99/channels.c#L3624-L3626)
calls `chan_rcvd_ieof`:

```c
// channels.c:3624
	if (channel_proxy_upstream(c, type, seq, ssh))
		return 0;
	chan_rcvd_ieof(ssh, c);
```

[`chan_rcvd_ieof`](https://github.com/PowerShell/openssh-portable/blob/274893f8d1fe86c4d128b514c3af4bc10cdc0c99/nchan.c#L255-L265)
moves the output state to wait-drain and,
when the output buffer is empty,
calls `chan_obuf_empty`:

```c
// nchan.c:255
void
chan_rcvd_ieof(struct ssh *ssh, Channel *c)
{
	debug2("channel %d: rcvd eof", c->self);
	c->flags |= CHAN_EOF_RCVD;
	if (c->ostate == CHAN_OUTPUT_OPEN)
		chan_set_ostate(c, CHAN_OUTPUT_WAIT_DRAIN);
	if (c->ostate == CHAN_OUTPUT_WAIT_DRAIN &&
	    sshbuf_len(c->output) == 0 &&
	    !CHANNEL_EFD_OUTPUT_ACTIVE(c))
		chan_obuf_empty(ssh, c);
}
```

[`chan_obuf_empty`](https://github.com/PowerShell/openssh-portable/blob/274893f8d1fe86c4d128b514c3af4bc10cdc0c99/nchan.c#L149-L160)
calls `chan_shutdown_write`:

```c
// nchan.c:149
void
chan_obuf_empty(struct ssh *ssh, Channel *c)
{
	debug2("channel %d: obuf empty", c->self);
	if (sshbuf_len(c->output)) {
		error("channel %d: chan_obuf_empty for non empty buffer",
		    c->self);
		return;
	}
	switch (c->ostate) {
	case CHAN_OUTPUT_WAIT_DRAIN:
		chan_shutdown_write(ssh, c);
		chan_set_ostate(c, CHAN_OUTPUT_CLOSED);
		break;
```

[`chan_shutdown_write`](https://github.com/PowerShell/openssh-portable/blob/274893f8d1fe86c4d128b514c3af4bc10cdc0c99/nchan.c#L389-L395)
closes the channel's write fd:

```c
// nchan.c:389
	} else {
		if (channel_close_fd(ssh, c, &c->wfd) < 0) {
			logit_f("channel %d: close() failed for "
			    "fd %d [i%d o%d]: %.100s", c->self, c->wfd,
			    c->istate, c->ostate, strerror(errno));
		}
	}
```

[`channel_close_fd`](https://github.com/PowerShell/openssh-portable/blob/274893f8d1fe86c4d128b514c3af4bc10cdc0c99/channels.c#L599-L619)
clears the wfd field before calling `close(fd)`,
so the log line above shows `fd -1`:

```c
// channels.c:599
	if (*fdp == c->wfd) {
		c->io_want &= ~SSH_CHAN_IO_WFD;
		c->io_ready &= ~SSH_CHAN_IO_WFD;
		c->wfd = -1;
		c->pfds[1] = -1;
	}
...
	ret = close(fd);
	*fdp = -1; /* probably redundant */
	return ret;
```

### The pipe behind the write fd

On Windows,
[`do_exec_windows`](https://github.com/PowerShell/openssh-portable/blob/274893f8d1fe86c4d128b514c3af4bc10cdc0c99/contrib/win32/win32compat/w32-doexec.c#L256-L269)
creates `pipein`,
makes both ends non-blocking,
and marks the write end close-on-exec:

```c
// contrib/win32/win32compat/w32-doexec.c:256
	/* Create three pipes for stdin, stdout and stderr */
	if (pipe(pipein) == -1 || pipe(pipeout) == -1 || pipe(pipeerr) == -1)
		goto cleanup;

	set_nonblock(pipein[0]);
	set_nonblock(pipein[1]);
	set_nonblock(pipeout[0]);
	set_nonblock(pipeout[1]);
	set_nonblock(pipeerr[0]);
	set_nonblock(pipeerr[1]);

	fcntl(pipein[1], F_SETFD, FD_CLOEXEC);
	fcntl(pipeout[0], F_SETFD, FD_CLOEXEC);
	fcntl(pipeerr[0], F_SETFD, FD_CLOEXEC);
```

The child gets `pipein[0]` as standard input
([`w32-doexec.c:411`](https://github.com/PowerShell/openssh-portable/blob/274893f8d1fe86c4d128b514c3af4bc10cdc0c99/contrib/win32/win32compat/w32-doexec.c#L411-L414)),
and the server keeps `pipein[1]` as the channel's write fd
([`w32-doexec.c:475`](https://github.com/PowerShell/openssh-portable/blob/274893f8d1fe86c4d128b514c3af4bc10cdc0c99/contrib/win32/win32compat/w32-doexec.c#L475-L480)):

```c
// contrib/win32/win32compat/w32-doexec.c:475
	if (pty) {
		session_set_fds(ssh, s, pipein[1], pipeout[0], -1, 1, 1);
	}
	else {
		session_set_fds(ssh, s, pipein[1], pipeout[0], pipeerr[0], s->is_subsystem, 0);
	}
```

`pipe()` is [`w32_pipe`](https://github.com/PowerShell/openssh-portable/blob/274893f8d1fe86c4d128b514c3af4bc10cdc0c99/contrib/win32/win32compat/w32fd.c#L500-L523),
which takes its two ends from `fileio_pipe`:

```c
// contrib/win32/win32compat/w32fd.c:517
	if (-1 == fileio_pipe(pio, 0))
		return -1;

	pio[0]->type = NONSOCK_FD;
	pio[1]->type = NONSOCK_FD;
	fd_table_set(pio[0], read_index);
	fd_table_set(pio[1], write_index);
```

[`fileio_pipe`](https://github.com/PowerShell/openssh-portable/blob/274893f8d1fe86c4d128b514c3af4bc10cdc0c99/contrib/win32/win32compat/fileio.c#L215-L223)
creates an overlapped named pipe with a 4096-byte buffer:

```c
// contrib/win32/win32compat/fileio.c:216
	write_handle = CreateNamedPipeA(pipe_name,
		(duplex ? PIPE_ACCESS_DUPLEX : PIPE_ACCESS_OUTBOUND ) | FILE_FLAG_OVERLAPPED,
		PIPE_TYPE_BYTE | PIPE_WAIT,
		1,
		4096,
		4096,
		0,
		&sec_attributes);
```

Writes are asynchronous.
[`fileio_write`](https://github.com/PowerShell/openssh-portable/blob/274893f8d1fe86c4d128b514c3af4bc10cdc0c99/contrib/win32/win32compat/fileio.c#L777-L782)
starts `WriteFileEx` and sets `write_details.pending`,
then returns the byte count as if the write completed.
The comment above `fileio_close` states this explicitly
([`fileio.c:1095`](https://github.com/PowerShell/openssh-portable/blob/274893f8d1fe86c4d128b514c3af4bc10cdc0c99/contrib/win32/win32compat/fileio.c#L1095-L1109)):

```c
// contrib/win32/win32compat/fileio.c:778
		if (WriteFileEx(WINHANDLE(pio), pio->write_details.buf, bytes_copied,
			&pio->write_overlapped, &WriteCompletionRoutine)) {
			pio->write_details.pending = TRUE;
			pio->write_details.remaining = bytes_copied;
		} else {
```

### The leaked write handle

[`fileio_close`](https://github.com/PowerShell/openssh-portable/blob/274893f8d1fe86c4d128b514c3af4bc10cdc0c99/contrib/win32/win32compat/fileio.c#L1102-L1114)
returns `-1` when the wait for the pending write returns nonzero,
before `CancelIo` and `CloseHandle`:

```c
// contrib/win32/win32compat/fileio.c:1102
	* If you see any process waiting here indefinitely - its because no one
	* is draining from other end of the pipe/file. This is an unfortunate
	* consequence that should otherwise have very little impact on practical
	* scenarios.
	*/
	while (pio->write_details.pending)
		if (0 != wait_for_any_event(NULL, 0, INFINITE))
			return -1;

	CancelIo(WINHANDLE(pio));
	/* let queued APCs (if any) drain */
	SleepEx(0, TRUE);
	CloseHandle(WINHANDLE(pio));
```

[`w32_close`](https://github.com/PowerShell/openssh-portable/blob/274893f8d1fe86c4d128b514c3af4bc10cdc0c99/contrib/win32/win32compat/w32fd.c#L657-L663)
drops the fd table slot regardless of that return,
so nothing closes the handle later:

```c
// contrib/win32/win32compat/w32fd.c:657
	if (pio->type == SOCK_FD)
		r = socketio_close(pio);
	else
		r = fileio_close(pio);		

	fd_table_clear(fd);
	return r;
```

The leaked handle is the write end of the command's standard-input pipe.
While it stays open,
the command's reader never receives end of input.
The server logs `close() failed for fd -1 ... Interrupted function call`
from `chan_shutdown_write` when this path is hit;
[Win32-OpenSSH issue 2496](https://github.com/PowerShell/Win32-OpenSSH/issues/2496#:~:text=sshd-session%20leaks%20a%20channel)
reports that line for two channels on one connection.

[`wait_for_any_event`](https://github.com/PowerShell/openssh-portable/blob/274893f8d1fe86c4d128b514c3af4bc10cdc0c99/contrib/win32/win32compat/signal.c#L268-L311)
returns `-1` on interrupts and unexpected wait results
([`signal.c:301`](https://github.com/PowerShell/openssh-portable/blob/274893f8d1fe86c4d128b514c3af4bc10cdc0c99/contrib/win32/win32compat/signal.c#L301-L308)):

```c
// contrib/win32/win32compat/signal.c:301
	} else { /* some other error*/
		errno = EOTHER;
		debug3("ERROR: unexpected wait end: %d", ret);
		return -1;
	}

	if (pending_signals)
		return sw_process_pending_signals();
```

It also waits on every live registered child process handle
([`signal.c:287`](https://github.com/PowerShell/openssh-portable/blob/274893f8d1fe86c4d128b514c3af4bc10cdc0c99/contrib/win32/win32compat/signal.c#L287-L294)):

```c
// contrib/win32/win32compat/signal.c:287
	DWORD ret = wait_for_multiple_objects_enhanced(num_all_events, all_events, milli_seconds, TRUE);
	if ((ret >= WAIT_OBJECT_0_ENHANCED) && (ret <= WAIT_OBJECT_0_ENHANCED + num_all_events - 1)) {
		/* woken up by event signaled
		 * is this due to a child process going down
		 */
		if (live_children && ((ret - WAIT_OBJECT_0_ENHANCED) < live_children)) {
			sigaddset(&pending_signals, W32_SIGCHLD);
			sw_child_to_zombie(ret - WAIT_OBJECT_0_ENHANCED);
		}
```

[`sw_process_pending_signals`](https://github.com/PowerShell/openssh-portable/blob/274893f8d1fe86c4d128b514c3af4bc10cdc0c99/contrib/win32/win32compat/signal.c#L229-L250)
sets `EINTR` and returns `-1` for `SIGCHLD`,
`SIGINT`,
`SIGTERM` and `SIGTSTP`;
only `SIGALRM` and `SIGWINCH` are left out of that:

```c
// contrib/win32/win32compat/signal.c:229
			if (sig_handlers[exp[i]] != W32_SIG_IGN) {
				w32_raise(exp[i]);
				/* don't set errno=EINTR on SIGALRM, sftp client is not expecting it */
				/* don't set errno=EINTR on SIGWINCH in order to avoid breaking the sequence of waiting for completion of IO operations. */
				if (exp[i] != W32_SIGALRM && exp[i] != W32_SIGWINCH)
					sig_int = TRUE;
			} else if (exp[i] == W32_SIGCHLD) /*if SIGCHLD is SIG_IGN, reap zombies*/
				sw_cleanup_child_zombies();
...
	if (sig_int) {
		debug4("process_queued_signals: WARNING - A signal has interrupted and was processed");
		errno = EINTR;
		return -1;
	}
```

The blocking write path has an `EINTR` check after the wait
([`fileio.c:794`](https://github.com/PowerShell/openssh-portable/blob/274893f8d1fe86c4d128b514c3af4bc10cdc0c99/contrib/win32/win32compat/fileio.c#L794-L802)),
while the close path does not:

```c
// contrib/win32/win32compat/fileio.c:794
	if (w32_io_is_blocking(pio)) {
		while (pio->write_details.pending) {
			if (wait_for_any_event(NULL, 0, INFINITE) == -1) {
				/* if interrupted but write has completed, we are good*/
				if ((errno != EINTR) || (pio->write_details.pending))
					return -1;
				errno = 0;
			}
		}
	}
```

### What the source shows and what it did not settle

The source shows the leak:
a pending write is awaited in `fileio_close`,
any nonzero return of `wait_for_any_event` exits before `CloseHandle`,
and `w32_close` forgets the handle.
The source also shows one trigger for that nonzero return:
a live child of the same `sshd-session` exiting sets `SIGCHLD`,
which becomes `EINTR`.
[Win32-OpenSSH issue 2496](https://github.com/PowerShell/Win32-OpenSSH/issues/2496#:~:text=Steps%20run%20one%20after%20another%20on%20one%20connection%20are%20safe)
reports that trigger with two channels on one connection
and says steps one after another on one connection are safe.

In the series measured here,
each call opened its own connection,
so its sshd-session had only the one command child.
The source trace did not establish which nonzero return,
or whether the wait instead never saw `write_details.pending` clear,
produced those hangs.
The most likely cause is the leaked handle above.
What would prove it:
a server debug log or debugger stack for a hung call showing the
`chan_shutdown_write ... close() failed` line or `fileio_close` returning `-1`,
or a handle check showing sshd-session still holds the write end of the
`W32PosixPipe` while the command waits for end of input.

Two other ideas were checked against the source:

- The write end being inherited by another process the server starts is contradicted by the source.
  `pipein[1]` gets `FD_CLOEXEC`,
  and the compat layer maps that to clearing `HANDLE_FLAG_INHERIT`
  ([`w32fd.c:676`](https://github.com/PowerShell/openssh-portable/blob/274893f8d1fe86c4d128b514c3af4bc10cdc0c99/contrib/win32/win32compat/w32fd.c#L676-L684)):

  ```c
  // contrib/win32/win32compat/w32fd.c:676
  	shi_flags = (flags & FD_CLOEXEC) ? 0 : HANDLE_FLAG_INHERIT;

  	HANDLE h = WINHANDLE(pio);

  	/*
  	* Ignore if handle is not valid yet. It will not be valid for
  	* UF_UNIX sockets that are not connected yet
  	*/
  	if (IS_VALID_HANDLE(h) && (SetHandleInformation(h, HANDLE_FLAG_INHERIT, shi_flags) == FALSE)) {
  ```

  `posix_spawn_internal` duplicates only the standard handles and auxiliary fds
  and passes a handle allow-list to `CreateProcess`
  ([`w32fd.c:1370`](https://github.com/PowerShell/openssh-portable/blob/274893f8d1fe86c4d128b514c3af4bc10cdc0c99/contrib/win32/win32compat/w32fd.c#L1370-L1381)):

  ```c
  // contrib/win32/win32compat/w32fd.c:1370
  	/*
  	 * Build an allow-list of handles for PROC_THREAD_ATTRIBUTE_HANDLE_LIST.
  	 * With bInheritHandles=TRUE the kernel would otherwise duplicate every handle in
  	 * this process marked HANDLE_FLAG_INHERIT into the child.
  	 */
  	inherit_list[STDIN_FILENO] = stdio_handles[STDIN_FILENO];
  	inherit_list[STDOUT_FILENO] = stdio_handles[STDOUT_FILENO];
  	inherit_list[STDERR_FILENO] = stdio_handles[STDERR_FILENO];
  	for (i = 0; i < file_actions->num_aux_fds; i++)
  		inherit_list[inherit_count++] = aux_handles[i];

  	attr_list = build_inherit_handle_attr_list(inherit_list, inherit_count);
  ```
- A lost wake-up when the last write and the close meet is not shown by the source.
  The channel closes right after the last write consumes the output buffer,
  but `fileio_close` waits alertably through `wait_for_any_event`
  ([`signal.c:287`](https://github.com/PowerShell/openssh-portable/blob/274893f8d1fe86c4d128b514c3af4bc10cdc0c99/contrib/win32/win32compat/signal.c#L287-L294)),
  where an I/O completion APC can run.

## Verification

Version under test (measured 2026-12-31):
server banner `OpenSSH_for_Windows_10.4 Win32-OpenSSH-GitHub`.
Client:
OpenSSH on Linux,
each call its own connection.
Source read at tag `v10.4.0.0`,
commit `274893f8d1fe86c4d128b514c3af4bc10cdc0c99`
(`Cherry-Pick October Patches (#887)`,
2026-10-20).

Harness:
one call per run,
with a 12-second timeout.
It writes `A` repeated `n` times plus a newline to the client's standard input,
then closes it:

```sh
# doc/troubleshooting/openssh-for-windows-sometimes-never-ends-the-standard-input-of-a-command.md
printf '%s\n' "$(head -c "$n" /dev/zero | tr '\0' A)" \
  | timeout 12 ssh -T <windows-host> \
      powershell -NoProfile -NonInteractive -EncodedCommand <base64 UTF-16LE of reader>
```

The readers,
as PowerShell text encoded to UTF-16LE:

```powershell
# doc/troubleshooting/openssh-for-windows-sometimes-never-ends-the-standard-input-of-a-command.md
# counting
$b = New-Object char[] 4096
$s = 0
while (($k = [Console]::In.Read($b, 0, 4096)) -gt 0) {
  $s += $k
  [Console]::Out.WriteLine("AT $s")
  [Console]::Out.Flush()
}
"GOT " + ($s - 1)

# to the end
$t = [Console]::In.ReadToEnd()
"GOT " + $t.Trim().Length

# one line
$t = [Console]::In.ReadLine()
"GOT " + $t.Length
```

In a series of 60 rounds for each reader and length (answered/hung,
fastest to slowest seconds):

- `counting`,
  6000 letters:
  60/0,
  0.49 to 0.91
- `counting`,
  20000 letters:
  57/3,
  0.49 to 0.64
- `counting`,
  40000 letters:
  58/2,
  0.48 to 0.55
- `one line`,
  6000 letters:
  60/0,
  0.43 to 0.48
- `one line`,
  20000 letters:
  60/0,
  0.43 to 0.54
- `one line`,
  40000 letters:
  60/0,
  0.43 to 2.07
- `to the end`,
  6000 letters:
  60/0,
  0.43 to 0.49
- `to the end`,
  20000 letters:
  59/1,
  0.43 to 1.08
- `to the end`,
  40000 letters:
  56/4,
  0.43 to 0.49

Patterns that work cleanly:
`[Console]::In.ReadLine()` answered all 180 calls in the 60-round series,
and all 32 calls in an earlier 8-round series at 1500,
8000,
12000 and 40000 letters.

Patterns that fail:
`counting` hung 5 times in 180 calls and `to the end` hung 5 times in 180 calls.
The earlier 8-round series hung once in 32 `to the end` calls,
at 40000 letters,
and never in 32 `one line` calls.
Killing the client after the timeout left the remote PowerShell and `cmd.exe` running;
the series left 10 such processes on the Windows computer,
and programs left that way days earlier were still present.

## Verified workarounds

Read one line and stop at its line ending instead of waiting for end of input.
The branch `perf/mvm-cli-a-sandbox-command-needs-one-host-call`
(`package/mvm/cli/src/backend/hosts/host-powershell.ts`,
commit `241e4543fa7b458a8d0188664d7be89c8e9abb06`) does this for mvm:

```ts
// package/mvm/cli/src/backend/hosts/host-powershell.ts:31
const STDIN_SCRIPT_BOOTSTRAP = [
  '# mvm-stdin-script',
  '$mvmScript = [System.Text.Encoding]::UTF8.GetString([Convert]::FromBase64String([Console]::In.ReadLine()))',
  "& ([scriptblock]::Create($mvmScript + [char]10 + 'exit [int](-not $?)'))",
].join('\n',);
```

Its comment explains the trigger (same file,
lines 20 to 22):
`It stops at the end of the line and waits for no end of the input`.
It encodes the script as one line of base64 UTF-8 before sending it (`scriptText`,
lines 86 to 90),
and rejects a caller input that holds more than one line
(`package/mvm/cli/src/backend/hosts/host-powershell.ts`,
lines 67 to 74):

```ts
// package/mvm/cli/src/backend/hosts/host-powershell.ts:67
  const inputLine = (input?.endsWith('\n',) === true)
    ? input.slice(
      0,
      -1,
    )
    : input;
  if (inputLine?.includes('\n',) === true)
    throw new Error('a PowerShell script on a Windows host reads one line of standard input, and this input holds more',);
...
  return {
    // The empty second line answers a script that asks for input it was not given.
    stdinText: (inputLine === undefined) ? `${scriptText}\n\n` : `${inputLine}\n`,
```

Tradeoffs:
a caller can pass only one line of input;
multi-line text must be encoded first (the script itself goes as one base64 line);
and a script that asks for input gets an empty second line when the caller gave none.
When the script itself needs caller input,
the caller's script must also stop at the line ending,
because reading to the end reproduces the hang.

## What does not work

- Reading to the end in PowerShell (`[Console]::In.ReadToEnd()` or a loop until `Read` returns 0):
  hung in 10 of 360 calls in the 60-round series and once in 32 calls in the earlier series.
- Shorter input as a guarantee:
  6000 letters did not hang in the 60-round series,
  20000 and 40000 letters did,
  and the earlier series hung at 40000 letters.
- Killing the client after a timeout:
  it left the PowerShell process running on the Windows computer.
- Inheriting the write end into the command:
  contradicted by the source,
  as `Root cause` quotes.
- Assuming every byte arriving means the end of input came:
  the hung loop calls had received the full length plus the line ending and still waited.

## Upstream filing decision

Nothing is filed,
and the owner decides whether to file.
Filing puts the poster's account in a public tracker,
where projects may run trust or blocklist systems;
no recommendation is made here because constraint 6 is not met.

No file in `.out-of-scope/` mentions OpenSSH or `openssh-portable` (checked 2026-12-31).
Duplicate search on 2026-12-31 used `gh api -X GET search/issues` with these terms:
`stdin eof`,
`stdin hang`,
`pipe eof`,
`close handle leak`,
`sshd-session stdin`,
and `fileio_close` in `repo:PowerShell/Win32-OpenSSH`.
It found:

- [Issue 2496](https://github.com/PowerShell/Win32-OpenSSH/issues/2496#:~:text=Steps%20run%20one%20after%20another%20on%20one%20connection%20are%20safe) (open):
  sshd-session leaks a channel's stdin pipe when `fileio_close` gets `EINTR`,
  with two channels on one connection.
- [Issue 2501](https://github.com/PowerShell/Win32-OpenSSH/issues/2501#:~:text=The%20listener%20hung%20in%20cycle) (open):
  the listener hangs in `fileio_close` after `SIGCHLD` interrupts a blocking config pipe write.
- [Issue 2305](https://github.com/PowerShell/Win32-OpenSSH/issues/2305#:~:text=Interrupted%20function%20call) (open):
  client `ssh.exe` in a command substitution hangs in the same `fileio_close` wait,
  with `chan_shutdown_write ... close() failed for fd -1`.
- [Issue 1427](https://github.com/PowerShell/Win32-OpenSSH/issues/1427#:~:text=hangs%20while%20writing%20to%20STDERR%20asynchronously) (open):
  client `ssh.exe` hangs on an asynchronous `STDERR` write.
- [Issue 2452](https://github.com/PowerShell/Win32-OpenSSH/issues/2452#:~:text=Hang%20on%20detached%20process) (open):
  a detached grandchild holds the stdout/stderr pipe,
  which is an output-pipe hang.

A draft report would hold the 60-round counts and the three readers,
the source trace in `Root cause`,
and the open single-connection question in `Root cause`.
It is not fileable as-is because constraint 6 is open:

```text
# draft comment for PowerShell/Win32-OpenSSH#2496 (do not file as-is)
Same symptom on OpenSSH for Windows 10.4 (OpenSSH_for_Windows_10.4 Win32-OpenSSH-GitHub),
with each call opening its own connection rather than two channels on one connection.
On 2026-12-31, 60 rounds each of 6000, 20000 and 40000 letters:
- [Console]::In.ReadLine(): 180 answered, 0 hung
- [Console]::In.ReadToEnd(): 175 answered, 5 hung
- a Read loop printing counts: 175 answered, 5 hung
Every hung Read loop call printed the full length plus the line ending (20001/20001, 40001/40001).
An earlier 8-round series at 1500/8000/12000/40000 letters hung once in 32 ReadToEnd calls at 40000.
Source at v10.4.0.0:
https://github.com/PowerShell/openssh-portable/blob/274893f8d1fe86c4d128b514c3af4bc10cdc0c99/contrib/win32/win32compat/fileio.c#L1107-L1114
where a nonzero wait return exits before CloseHandle, and w32_close clears the fd slot.
The trigger of the nonzero return in a one-connection call is not established;
a debug log showing `chan_shutdown_write ... close() failed` or an open write-end handle would show it.
```

The work-in-progress check was:
`gh pr list --repo PowerShell/openssh-portable --state all --search 'fileio_close OR fileio.c'`.
It returned open
[PR 895](https://github.com/PowerShell/openssh-portable/pull/895#:~:text=Set%20the%20listener%20config%20pipe%20non-blocking%20on%20Windows) (listener config pipe non-blocking),
unrelated open PRs 863,
880 and 886,
and no PR that fixes the `fileio_close` handle leak.
Recent commits on `contrib/win32/win32compat/fileio.c` end at
`274893f8d1` on 2026-10-20 (`Cherry-Pick October Patches (#887)`),
so there is no newer fix on that path.

The six-constraint check:

1. Upstream's fault:
   yes,
   `fileio_close` in `contrib/win32/win32compat/fileio.c` returns before `CloseHandle`
   and `w32_close` clears the fd slot.
2. Fixable upstream:
   yes,
   a close that still closes the handle on a failed wait,
   or retries on `EINTR`.
3. Use case supported:
   yes,
   standard input to a command is normal SSH use;
   issues 2496 and 2501 both reproduce leaks on this path.
4. Contributions welcome:
   no ban on AI-assisted reports found in `PowerShell/Win32-OpenSSH` issue template,
   in `PowerShell/openssh-portable` `.github/` (its README describes AI-assisted development),
   or in the repository root files;
   no `CONTRIBUTING.md` exists.
   A report would disclose AI assistance.
5. Likely fixed:
   no won't-fix statement found;
   issues 2496 and 2501 are open and recent,
   and open PR 895 addresses only the listener config pipe.
6. Prototyped minimal fix:
   not met.
   Verification needs a Windows server build and a Windows run to show the failure before and after,
   and this brief forbids connecting to Windows or starting a machine.
   No prototype was built or verified;
   recording the blocked step is what the brief allows.
