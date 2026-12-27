# @monochromatic-dev/config-sudo-request-notice

Shows on the desktop which command is asking for `sudo`,
while `sudo` waits for a security key touch or a password.
A key only blinks,
so without this a person cannot see what a touch approves.

```text
claude is asking for sudo
sudo pacman --remove plasma-browser-integration
Folder: /home/me/project
Not expected? Do not touch the key or type your password.
```

The notice stays until `sudo` has its answer,
and goes by itself then.
Linux only.

## How it works

One line in `/etc/pam.d/sudo`,
before the lines that ask for the touch and the password,
starts the program in the background.
The line is [`config/pam-auth-line.txt`](config/pam-auth-line.txt).

- PAM runs that line only when `sudo` has to ask.
  A command allowed without asking,
  an answer that still counts and `sudo --non-interactive` show nothing.
- The program reads the command from the running `sudo` process itself (`/proc/<pid>/cmdline`),
  and who asks from the processes that started it.
- `sudo` says nowhere that it has its answer.
  The program sees it by what `sudo` does then:
  it starts the command,
  or it ends.

## What it cannot do to sudo

- It decides nothing:
  `default=ignore` drops whatever the line returns.
- It does not hold `sudo` up:
  the line ends as soon as the program is started,
  about 2 ms against 20 ms for a start of Node
  (middle of 15 turns on 2026-12-25).
- It has no more rights than whoever called `sudo`:
  `sudo` runs as root while it asks,
  `bash` gives that up when it starts,
  and the program refuses to run if it still had it.

## What it does not protect from

- A program running as the same person can close the notice,
  or show one that looks like it.
- `sudo ./script` shows the name of the script and not what is in it.
- The name of the asking program is the one it gives itself.

What a program could hide in its command is written out:
line breaks,
characters without a width and marks that turn the reading direction appear as `\u{202e}`,
each word is quoted where a shell would need it,
and a long command shows its start,
its end and how much is missing.

The notice follows the shell of the person who started `sudo`:
bash,
zsh,
fish and PowerShell 7 are passed over to name the program behind them,
and the command is quoted the way that shell reads it.
A single quote inside a word is written as `'\''` in bash and zsh,
as `\'` in fish and as `''` in PowerShell 7.
Without a shell in the chain,
or with one the notice does not know,
the command is quoted the POSIX way.

## Install

The program and the notification library lie side by side in a folder only root can change.
From the root of the checkout:

```bash
pants --no-pantsd export-codegen //package/config/sudo-request-notice:build
sudo install -D --mode=644 --target-directory=/usr/local/lib/sudo-request-notice \
  package/config/sudo-request-notice/dist/final/node/show-sudo-request.mjs \
  package/desktop-notification/core/dist/native/desktop-notification-linux-x64.so
```

Then add the line of `config/pam-auth-line.txt` as the first `auth` line of `/etc/pam.d/sudo`.
Keep a root shell open in another terminal while editing that file:
a mistake in it can keep everyone from using `sudo`.

It needs `/usr/bin/node` 26.9 or newer,
`/usr/bin/bash` and `/usr/bin/setsid`.
Without any of them `sudo` asks as before and there is no notice.

To remove it,
delete the line and then the folder.

## When no notice appears

- `/run/user/<uid>/sudo-request-notice-last-failure.log` holds why the last one could not be shown.
- System Settings lists the notices as "Sudo requests",
  where they can be switched off.
- The program reads `/proc`,
  so a system that hides other people's processes (`hidepid`) shows none.

## Checks

```text
pants --no-pantsd export-codegen //package/config/sudo-request-notice:buildAndTest
pants --no-pantsd export-codegen //package/config/sudo-request-notice:lint
```

The tests post on a private bus with a recording notification service,
never on the session bus,
and need `dbus-daemon` and Cargo.

## Status

Written by Claude at the owner's request of 2026-12-25.
