# `adb` 1.0.41 of `android-tools` 37.0.1 cannot open an app file outside Downloads and refuses to install it

Found on 2026-12-26 while installing a released file of the music player on a phone.
Written by Claude.

## Symptom

`adb install -r <file>` says "Permission denied" about a file the account owns and can read:

```text
# adb install -r
Performing Streamed Install
adb: failed to open <file>.apk: Permission denied
```

The file lay under `~/temp/agent`.
The device was authorized.
The same denial also affected `adb push` from this folder.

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

The initial installation test predated the local rule.
The later transfer test confirmed the denial in the audit log.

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

## System ADB can read the agent scratch folder, verified 2026-12-31T07:19:16-05:00

The owner asked "Make the system adb be able to too."
Codex checked the denials,
added the rule and verified the result on a Pixel 6.
The owner has not reviewed this record.

With `/usr/bin/adb` from `android-tools` 37.0.1,
`adb push` failed with `Permission denied` on a benchmark,
its fixture folder and a 37-byte text file.
In `/var/log/audit/audit.log`,
events 582925,
582926 and 583147 showed `apparmor="DENIED"`,
`operation="open"`,
`profile="adb"`,
`denied_mask="r"` and matching owner and filesystem user IDs.

Line 37 of `/etc/apparmor.d/adb` includes the local override if present.
The [profile change and rollback](cachyos-apparmor-enforcement-workload-tuning.md) cover only the scratch folder.
With `adb (enforce)` still listed under `/sys/kernel/security/apparmor/profiles`,
the system tool pushed the same text,
the 1,878,664-byte benchmark and 11 FLAC fixtures totaling 3,914,079 bytes.
Reading back the text,
benchmark and `tone.flac` with `adb exec-out cat` gave a byte match with `cmp` for each.
This checked local reads and device transfer without installing an app.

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
