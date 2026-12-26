# `adb` 1.0.41 of `android-tools` 37.0.1 cannot open an app file outside Downloads and refuses to install it

Found on 2026-12-26 while installing a released file of the music player on a phone.
**Written by Claude.**

## Symptom

`adb install -r <file>` says "Permission denied" about a file the account owns and can read:

```text
# adb install -r
Performing Streamed Install
adb: failed to open <file>.apk: Permission denied
```

The file lay under `~/temp/agent`.
Every other `adb` command works,
so the phone and its authorization are not the cause.

## Root cause

An AppArmor profile confines `/usr/bin/adb`.
`/etc/apparmor.d/adb` attaches to that program and to an SDK under `/usr/lib`,
and names the account's files through one line:

```text
# /etc/apparmor.d/adb
include <abstractions/user-download-strict>
```

That file allows the desktop and the download folder and nothing else in the home folder:

```text
# /etc/apparmor.d/abstractions/user-download-strict
owner @{HOME}/@{XDG_DESKTOP_DIR}/** rwlk,
owner @{user_download_dirs}/** rwlk,
```

There was no `/etc/apparmor.d/local/adb` that widens it.
The audit log belongs to root and was not read.

## Verification

Both programs were given the same file on the same phone within two minutes:

- `/usr/bin/adb`:
  the message in "Symptom",
  and the phone kept the old version.
- `~/Android/Sdk/platform-tools/adb`,
  which no profile names:
  `Success`.

Both are version 1.0.41 and use the same running server,
so neither restarts it for the other.

## Verified workarounds

- Use the `adb` of the app's own toolchain,
  `$ANDROID_HOME/platform-tools/adb`,
  as the app's README says.
  The cost:
  this program runs without a profile.

## Not tried

- Widening the profile,
  which this repository prefers for a denial.
  It needs root,
  and nothing here needs it while the toolchain's `adb` is used:

  ```text
  # /etc/apparmor.d/local/adb
  owner @{HOME}/temp/agent/** r,
  ```

- Putting the file into the download folder,
  which the profile allows by its text.

## What does not work

- Changing the file's mode or owner:
  both were right already (`-rw-r--r--`,
  the account's own).

## Upstream filing decision

Do not file.
The profile comes from [`apparmor.d`](https://github.com/roddhjav/apparmor.d),
and its abstraction is named strict:
the narrow scope is that project's choice,
not a fault,
so the first of the six constraints fails.
No search for an earlier report was made for that reason.
