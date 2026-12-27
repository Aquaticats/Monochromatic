# sudo asks for a security key touch or the password

On this workstation,
`sudo` asks for a touch of the registered Nitrokey FIDO2,
or for the account's password.
One answer counts only for the terminal it was given in,
until `sudo` has gone unused there for 5 minutes.
For a program without a terminal,
it counts only for commands started by the same shell or script.

The owner asked on 2026-12-25:
"sudo to require a password or a touch of a plugged in passkey every few minutes."
**Written by Claude**:
the 5 minutes,
the touch being asked before the password,
and the exemption for the hardware watcher.
Asked who may use an approval,
the owner chose "Per terminal" the same day,
over asking every time and over one approval shared by the whole account,
which Claude had set first.
Sharing was dropped because any program running as the account could become root on a touch given for something else;
[MITRE advises against it](https://attack.mitre.org/techniques/T1548/003/).

## What a session or script meets

- `sudo --non-interactive` fails with `sudo: a password is required` unless the same terminal,
shell or script was answered recently.
- Plain `sudo` makes the key blink and waits for a touch,
  also without a terminal.
  Tell the owner what is asking before running it,
  and put work that needs several `sudo` commands in one script,
  so that one touch covers it.
- With the key plugged in and not touched,
  the wait lasted 32 seconds in the one run measured;
  then `sudo` asks for the password,
  or fails when there is no terminal.
- Without the key,
  `sudo` asks for the password at once.
- Ordinary use of `sudo` renews the 5 minutes.
- `sudo dmesg --color=never` never asks and does not renew them.
  `hardware-error-watch.service` runs it about once a minute.
  Any other `dmesg` option asks.

While `sudo` waits,
a notification says which program is asking,
which command and from which folder,
and goes by itself once `sudo` has its answer.
It comes from [`package/config/sudo-request-notice`](../../package/config/sudo-request-notice/README.md),
which also says what it cannot protect from.
Without it `sudo` asks the same way.

The Nitrokey Pro is not used:
`fido2-token -L` lists only the Nitrokey FIDO2.

## The files

```text
# /etc/pam.d/sudo
#%PAM-1.0
# Shows on the desktop which command is asking (package/config/sudo-request-notice). It never decides anything:
# default=ignore drops every result, and it runs in the background with the rights of whoever called sudo.
auth [default=ignore] pam_exec.so quiet quiet_log /usr/bin/bash -c [/usr/bin/setsid --fork /usr/bin/node /usr/local/lib/sudo-request-notice/show-sudo-request.mjs $PPID $$]
# A touch of a key listed in /etc/u2f_mappings is enough. No key, or no touch in time: the password.
auth		sufficient				pam_u2f.so cue [cue_prompt=sudo (pam_u2f): Touch your FIDO key. Do not touch if unexpected. After a short wait, this falls back to password or fails.] origin=pam://cachyos-pc1 appid=pam://cachyos-pc1 authfile=/etc/u2f_mappings
# The auth lines of system-auth, with one difference: a password prompt nobody could answer (a program
# without a terminal) ends here and is not counted as a wrong password. Counted, three of them lock the account.
auth		required				pam_faillock.so preauth
-auth		[success=2 default=ignore]		pam_systemd_home.so
auth		[success=1 conv_err=die authtok_err=die default=bad]	pam_unix.so try_first_pass nullok
auth		[default=die]				pam_faillock.so authfail
auth		optional				pam_permit.so
auth		required				pam_env.so
auth		required				pam_faillock.so authsucc
account		include		system-auth
session		include		system-auth
session		optional	pam_systemd.so class=none
```

Why it repeats lines of `system-auth`:
[an unanswered prompt locks the account](../troubleshooting/pam-faillock-locks-the-account-when-sudo-has-nobody-to-ask.md).
The `sudo` package owns this file,
so an update leaves its own version beside it as `/etc/pam.d/sudo.pacnew`.

```text
# /etc/sudoers.d/20-ask-for-a-key-touch-or-the-password
# sudo asks for a touch of the registered security key, or the password (/etc/pam.d/sudo).
# One answer counts only for the terminal it was given in, until sudo has gone unused there for 5 minutes.
# Without a terminal it counts only for commands started by the same shell or script.
Defaults timestamp_type=tty
Defaults timestamp_timeout=5

# hardware-error-watch.service reads the kernel's messages about once a minute with nobody there to answer.
# This exact read-only command never asks, and does not lengthen the 5 minutes.
user ALL=(root) NOPASSWD: /usr/bin/dmesg --color=never
```

```text
# /etc/sudoers.d/10-installer
%wheel ALL=(ALL:ALL) ALL
```

`/etc/u2f_mappings` holds the registered keys,
one line for the account.
Only root can change it,
so a program running as the account cannot register a key of its own.

The AppArmor profile `sudo` needed no added rule:
`sudo` reached the key with and without one.

## Register another key

1.  Plug in only the new key and run this as the account.
    It asks for the key's PIN if it has one,
    then for a touch,
    and prints one line that starts with `:`.

    ```bash
    pamu2fcfg --nouser --origin=pam://cachyos-pc1 --appid=pam://cachyos-pc1
    ```

2.  Append that text to the end of the `user:` line,
    with no space or line break between them.

    ```bash
    sudoedit /etc/u2f_mappings
    ```

3.  Check it.
    The new key blinks,
    and a touch prints `works`.

    ```bash
    sudo --reset-timestamp true && echo works
    ```

For a lost key,
delete its part of the line,
from its `:` to the next one.

## Go back to sudo that never asks

The files from before the change are in `/root/sudo-files-before-the-key-touch-2026-12-25/`.

```bash
sudo sh -c 'cd /root/sudo-files-before-the-key-touch-2026-12-25 && install --mode=440 sudoers.d-10-installer /etc/sudoers.d/10-installer && rm /etc/sudoers.d/20-ask-for-a-key-touch-or-the-password && install --mode=644 pam.d-sudo /etc/pam.d/sudo && visudo --check'
```

If `sudo` itself is broken,
`su` with root's password gives a root shell for the same commands.

## What was checked on 2026-12-25

On this workstation:
a touch,
the password with no key registered,
a touch after the switch,
an untouched request without a terminal,
the watcher's command after the switch,
one touch covering a second command of the same script,
and another shell being refused before and after that touch.

In a container,
with a stand-in for the touch:
the watcher's command does not renew the 5 minutes,
ordinary use does,
and three wrong passwords still lock the account.

The owner typed the password with the key unplugged,
after the change that stopped counting unanswered prompts,
and it worked.

With the notice's line in `/etc/pam.d/sudo`,
a touch let a command through on this workstation,
and the owner saw the notice appear and go.
In a container,
a notice that crashes,
never ends or is missing changed nothing about who gets through,
and a request that nobody answered was refused while the notice ran.

## Prompt wording

The default `pam_u2f` `cue` message (`Please touch the FIDO authenticator.`) is compiled into `pam_u2f.so`.
On 2026-12-27,
`/etc/pam.d/sudo` replaced it with `[cue_prompt=...]` so the line names `sudo` and `pam_u2f`,
says `FIDO key`,
warns not to touch if unexpected,
and states without a fixed time that no touch falls back to the password prompt or fails.
The owner chose those terms and approved the exact string in chat.
The previous `/etc/pam.d/sudo` was saved to `/root/pam-d-sudo-before-cue-prompt-2026-12-27`.
`sudo --reset-timestamp true` printed the new prompt verbatim and succeeded after a touch.
