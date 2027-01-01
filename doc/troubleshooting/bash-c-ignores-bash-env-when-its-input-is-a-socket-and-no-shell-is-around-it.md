# GNU Bash 5.3 ignores `BASH_ENV` for `bash -c` when its input is a socket and no shell is around it

## Symptom

`BASH_ENV` is set in the environment of `bash -c 'command'`,
and the file it names is not read.
Nothing is printed about it.

Seen on 2027-01-01 with the before-enter hook for commands without a prompt:
Claude Code started by `systemd-run --user` ran a command that the hook should have stopped,
while the same command under `systemd-run --user -- bash -c` was stopped.

## Root cause

bash takes a shell with a socket as standard input for one that a remote shell daemon started,
and reads `~/.bashrc` instead.
The [manual](https://www.gnu.org/software/bash/manual/html_node/Bash-Startup-Files.html#:~:text=Bash%20attempts%20to%20determine%20when%20it%20is%20being%20run%20with%20its%20standard%20input%20connected%20to%20a%20network%20connection) says so for a network connection.
The check is `getpeername`,
which also succeeds for a local socket pair:

```c
// bash-5.3, shell.c:1156
if (interactive_shell == 0 && no_rc == 0 && login_shell == 0 &&
    act_like_sh == 0 && command_execution_string && shell_level < 2)
// shell.c:1170
if ((run_by_ssh || isnetconn (fileno (stdin))) && shell_level < 2)
  {
    ssh_reading_startup_files = 1;
    execute_bashrc_file ();
    ssh_reading_startup_files = 0;
    return;
  }
```

```c
// bash-5.3, lib/sh/netconn.c, isnetconn
rv = getpeername(fd, &sa, &l);
return ((rv < 0 && (errno == ENOTSOCK || errno == ENOTCONN || errno == EINVAL || errno == EBADF)) ? 0 : 1);
```

The function returns before the line that reads `BASH_ENV` (`shell.c:1218`).
`shell_level` is `SHLVL` plus one,
so it is below two only when no shell is among the programs around it.
Node gives a child a socket pair for `stdio: 'pipe'` on Linux.

An earlier reading blamed Claude Code for dropping the variable.
`/proc/<process>/environ` of its bash had it.

## Verification

Tested with `bash 5.3.20-3` of CachyOS and Node 26.15.1.
The source is `bash-5.3.tar.gz` from `ftp.gnu.org`.

```ts
// run with node; prints whether the file was read
import { writeFileSync } from 'node:fs';
import { spawnSync } from 'node:child_process';
writeFileSync('marker.bash', 'echo "file was read"\n');
for (const input of ['', undefined])
  for (const SHLVL of [undefined, '0', '1']) {
    const env = { PATH: '/usr/bin', HOME: '/nonexistent', BASH_ENV: './marker.bash', ...(SHLVL ? { SHLVL } : {}) };
    const run = spawnSync('bash', ['-c', 'true'], { env, encoding: 'utf8', stdio: [input === '' ? 'pipe' : 'ignore', 'pipe', 'pipe'] });
    console.log(input === '' ? 'pipe' : 'ignore', SHLVL ?? 'unset', run.stdout.trim() || 'not read');
  }
```

The file is read:

- with `stdio` `ignore` for the input,
  whatever `SHLVL` is;
- with a socket and `SHLVL` of 1 or more.

The file is not read:

- with a socket and `SHLVL` unset;
- with a socket and `SHLVL=0`.

On this computer six running Claude Code processes had `SHLVL=1`,
and fourteen running Pi processes had `SHLVL=0`.
Pi 1.12.0 starts bash with `ignore` for the input (`dist/core/tools/bash.js`),
so its commands read the file.

## Verified workarounds

- Read the same file from `~/.bashrc` as well,
  when `$-` has no `i` and `BASH_EXECUTION_STRING` is set.
  `before-enter init --every-shell` writes that line
  (`package/before-enter/cli/src/answering_the_shell_and_the_person/checking_commands_without_a_prompt.rs`).
  Tradeoff:
  a `~/.bashrc` that returns early in shells without a prompt never comes to it.
- Start the program with `SHLVL=1`.
  Tradeoff:
  it has to be done for every such program.

## What does not work

- Looking for the variable in the environment of the shell:
  it is there in both cases.
- Testing with `bash -c` from a terminal:
  a shell is around it then,
  and the file is read.

## Upstream filing decision

Nothing to file:
the manual documents that bash reads `~/.bashrc` in this case.
