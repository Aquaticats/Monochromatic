# Custom `pam_u2f` cue prompt wording for `sudo`

Decided by the owner on 2026-12-27,
with options and wording drafted by Antigravity (Gemini Helium).
This change is string-only and uses no external models:
"For this session no need to call external models.
This change should be string only."

## What triggered this

The owner asked:
"Is the "Please touch the FIDO authenticator."
wording ours?
If so,
please enhance it to be better in every way."

It is not wording from this repository.
Checks on 2026-12-27 found:

- Searching the repository for `touch the FIDO` and `FIDO authenticator` returned zero matches.
- `strings /usr/lib/security/pam_u2f.so` (`pam-u2f` `1.4.0-3.1`) contains `Please touch the FIDO authenticator.` verbatim as the built-in default for `cue`.
- `/etc/pam.d/sudo` is the only file in `/etc/pam.d/` that loads `pam_u2f`,
  and it used bare `cue` without `cue_prompt=`.
- `man pam_u2f` documents `[cue_prompt=your prompt here]` to replace the default `cue` message,
  with square brackets required so PAM preserves spaces in one argument.

## Chosen prompt

```text
# /etc/pam.d/sudo (single pam_u2f.so line)
auth		sufficient				pam_u2f.so cue [cue_prompt=sudo (pam_u2f): Touch your FIDO key. Do not touch if unexpected. After a short wait, this falls back to password or fails.] origin=pam://cachyos-pc1 appid=pam://cachyos-pc1 authfile=/etc/u2f_mappings
```

Emitted line:

```text
# terminal output from sudo --reset-timestamp true
sudo (pam_u2f): Touch your FIDO key. Do not touch if unexpected. After a short wait, this falls back to password or fails.
```

## Decision trail and rejected options

### Scope: override locally instead of keeping default

- **Accepted**:
  override the prompt locally with `[cue_prompt=...]` in `/etc/pam.d/sudo` and update
  [the sudo runbook](../runbook/sudo-asks-for-a-security-key-touch-or-the-password.md).
- **Rejected**:
  keeping `pam_u2f`'s built-in default wording,
  because it leaves the generic prompt unchanged even though `/etc/pam.d/sudo` is already customized on this host.
- **Rejected**:
  expanding scope to review our own desktop notification text in `package/config/sudo-request-notice/src/notice-text.ts`.

### Device term: `FIDO key`

- **Accepted**:
  `FIDO key`.
  The owner rejected the recommended `security key` and chose `FIDO key`:
  "FIDO key,
  because we want to avoid both mistaking multiple types of security keys and naming the exact model."
- **Rejected**:
  `security key` (could confuse multiple types of security keys,
  such as the Nitrokey Pro mentioned in the runbook alongside the Nitrokey FIDO2).
- **Rejected**:
  `Nitrokey FIDO2` (names the exact model and goes stale if another brand is registered later).
- **Rejected**:
  `passkey` (sounds like a software or synced passkey rather than a physical FIDO key).

### Source prefix: `sudo (pam_u2f):`

- **Accepted**:
  `sudo (pam_u2f):`.
  The owner required stating where the message came from:
  "Should state where this message came from."
  The prefix names both the requesting command (`sudo`) and the emitting PAM module (`pam_u2f`),
  and uses parentheses instead of square brackets so it cannot break PAM's `[cue_prompt=...]` delimiter.
- **Rejected**:
  `pam_u2f (sudo):` (puts the internal module name before the command being approved).
- **Rejected**:
  `pam_u2f:` (hides that the request is for `sudo`).
- **Rejected**:
  `sudo:` (hides that `pam_u2f` emitted the line).

### Misleading clauses caught and dropped

The initial recommended shape included:
"touch your security key to approve sudo,
or wait for the password prompt (check the desktop notice / press Ctrl+C if unexpected)."
The owner asked:
"Is 1 potentially misleading?"

Against [the sudo runbook](../runbook/sudo-asks-for-a-security-key-touch-or-the-password.md) and `/etc/pam.d/sudo`,
those clauses were false in real cases and were dropped:

- **"wait for the password prompt"**:
  false when `sudo` runs without a terminal,
  where it fails with `sudo: a password is required` instead of prompting.
- **"check the desktop notice"**:
  `sudo-request-notice` runs under `default=ignore` and is best-effort,
  so no notice appears if it is switched off,
  `node` is missing,
  or `hidepid` hides processes.
- **"press Ctrl+C"**:
  applies only in an interactive foreground terminal,
  not when a background script or agent runs `sudo`.

### Timeout, fallback, and safety wording

- **Accepted**:
  action,
  safety warning,
  and a vague timeout fallback covering both terminal and non-terminal runs.
  The owner chose that option with one edit:
  "3,
  but make the time vague."
  No fixed second count is stated because the runbook records a single measured wait of 32 seconds,
  not a guaranteed configuration value.
- **Rejected**:
  safety warning only or action only (omits what happens when no touch arrives).
- **Rejected**:
  fallback only (omits the warning against touching unexpectedly).

### Tone: direct imperative

- **Accepted**:
  direct imperative (`Touch your FIDO key.`),
  with no `Please`.
- **Rejected**:
  polite imperative (`Please touch ...`) and status prefix (`Waiting for ...`).

### Final wording and alternatives

- **Accepted**:
  `sudo (pam_u2f): Touch your FIDO key. Do not touch if unexpected. After a short wait, this falls back to password or fails.`
  It puts the safety warning right next to the action in plain sentences with no semicolon,
  and uses only punctuation safe inside PAM `[...]` quoting.
- **Rejected**:
  adding `to approve` (extra length for meaning already implied by `sudo`),
  moving the safety warning to the end (less urgent scan order),
  and clipping the subject (`Soon falls back...`).

### Rollout: applied directly in this session

- **Accepted**:
  applying `/etc/pam.d/sudo` directly from this session after backing it up,
  rather than only printing a command for a separate root shell.
  The owner selected that option and replied:
  "And I confirm."

## Application and verification

- Backup saved before editing:
  `/root/pam-d-sudo-before-cue-prompt-2026-12-27` (mode `644`,
  `root:root`).
- Single atomic replacement applied to `/etc/pam.d/sudo` via a temp file and `mv`,
  verified by `diff -u` against the backup to change only the `pam_u2f.so` line.
- First `sudo` call (the apply itself) printed the old default `Please touch the FIDO authenticator.` and exited `0`.
- `sudo --reset-timestamp true && echo "sudo-verify: ok"` exited `0` and printed:
  `sudo (pam_u2f): Touch your FIDO key. Do not touch if unexpected. After a short wait, this falls back to password or fails.`
- Runbook updated and committed at `46705e85f33` (`2026-12-27T02:07:18-05:00`),
  `docs(runbook): record custom pam_u2f cue_prompt wording`.
- Note on limits:
  the line is 122 characters,
  so it wraps on an 80-column terminal;
  an update to `sudo` still writes `/etc/pam.d/sudo.pacnew` beside the customized file;
  non-terminal timeout behavior was verified against the existing PAM stack rules,
  not re-run with a timed-out request on 2026-12-27.

## Revisit trigger

Revisit if `pam_u2f` is added to another file in `/etc/pam.d/`
(where the `sudo (pam_u2f):` prefix would be wrong),
if `sudo` stops passing `cue_prompt` cleanly after a `pam-u2f` upgrade,
or if the owner wants a shorter line for narrow terminals.
