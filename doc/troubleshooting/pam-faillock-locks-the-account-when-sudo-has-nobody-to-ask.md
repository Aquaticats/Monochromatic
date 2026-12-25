# pam_faillock (Linux-PAM 1.7.3, pambase 20260616) counts a sudo prompt nobody could answer as a wrong password, and three lock the account

## Symptom

A program without a terminal runs `sudo` while `sudo` needs a password:

```text
sudo: a terminal is required to read the password; either use the -S option to read from standard input or configure an askpass helper
sudo: a password is required
```

After the third time the system journal says:

```text
pam_faillock(sudo:auth): Consecutive login failures for user user account temporarily locked
```

The right password is then refused,
by default for 10 minutes (`unlock_time` in `faillock.conf(5)`),
though nobody typed a wrong one.

## Root cause

Without a terminal,
`sudo` cannot pass the prompt on,
so `pam_unix` gets an error in place of a password and [returns that error][pam-unix]:

```c
// linux-pam 1.7.3, modules/pam_unix/pam_unix_auth.c lines 152 to 156
retval = pam_get_authtok(pamh, PAM_AUTHTOK, &p , NULL);
if (retval != PAM_SUCCESS) {
	if (retval != PAM_CONV_AGAIN) {
		pam_syslog(pamh, LOG_CRIT,
		    "auth could not identify password for [%s]", name);
```

`pambase` treats every result but success alike:

```text
# /etc/pam.d/system-auth
auth       [success=1 default=bad]     pam_unix.so          try_first_pass nullok
auth       [default=die]               pam_faillock.so      authfail
```

`default=bad` goes on to the next line,
and `authfail` records a failure.

## Verification

Observed on 2026-12-25 with `sudo` 1.9.17p2,
on this workstation with `pam` 1.7.3-1.1 and in a CachyOS container with `pam` 1.7.4-1.1.
The harness is this command,
run as an account that needs a password,
then `faillock --user <account>`:

```bash
setsid --wait sudo --reset-timestamp true </dev/null
```

In the container,
with `auth include system-auth` in `/etc/pam.d/sudo`:

- three unanswered prompts:
  three failures recorded,
  and the right password was refused afterwards.

With the workaround's lines:

- four unanswered prompts:
  none recorded.
- the right password:
  accepted.
- a wrong password:
  refused and recorded.
- the right password after three wrong ones:
  refused.

On this workstation the workaround recorded nothing after one unanswered prompt.

## Verified workarounds

In `/etc/pam.d/sudo`,
replace `auth include system-auth` with that file's `auth` lines,
and end at once when there was no answer:

```text
# /etc/pam.d/sudo, the changed line
auth [success=1 conv_err=die authtok_err=die default=bad] pam_unix.so try_first_pass nullok
```

The whole file is in [the runbook](../runbook/sudo-asks-for-a-security-key-touch-or-the-password.md).

Tradeoffs:

- A later change to the `auth` lines of `system-auth` does not reach `sudo` by itself.
- Pressing Ctrl+C at the prompt takes the same path,
  so it is expected not to count either.
  That was not run.

`sudo --non-interactive` avoids the problem without any change:
it fails before PAM is asked.

## What does not work

- `faillock --user <account> --reset` clears the lock,
  and the next three unanswered prompts bring it back.
- Requiring a terminal in `/etc/pam.d/sudo` was not built:
  it would also refuse `sudo --stdin` and `sudo --askpass` from programs without one.

## Upstream filing decision

Nothing was filed,
and this record makes no recommendation to file.
No entry in `.out-of-scope/` covers it.
Searches of `linux-pam/linux-pam` for "faillock conversation" and "conv_err" on 2026-12-25 found no report.

1.  **Upstream's fault:**
    unclear.
    `pam_unix` reports the difference,
    and the distribution's `system-auth` does not use it.
2.  **Can upstream fix it:**
    yes,
    in `pambase`,
    with the changed line.
3.  **Supported use:**
    not checked.
4.  **Contributions welcome:**
    not checked.
5.  **Likely to be fixed:**
    not checked.
6.  **Prototype:**
    the changed line works in `/etc/pam.d/sudo`.
    It was not tried in `system-auth`.

Filing puts a person's account in front of maintainers,
so it stays the owner's decision.

[pam-unix]: https://github.com/linux-pam/linux-pam/blob/28fce1fd55b003fec90f34e5bc785e9439b216f2/modules/pam_unix/pam_unix_auth.c#L150-L157
