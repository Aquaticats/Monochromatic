# Android emulator 37.3.10 starts its own adb server without `--one-device` when none listens, which can claim a USB phone

## Symptom

A server that can claim the owner's phone:
an adb server without `--one-device` stood on an emulator run's private port,
although the run had typed `--one-device`.
An adb server owns every USB device it may open unless it was started with that switch
([the root cause of the claim](adb-server-of-an-emulator-run-claims-the-owners-usb-phone.md)).

```text
# journalctl --user --unit=<emulator unit>
02:48:37.051 ERROR   | Unable to connect to adb daemon on port: 5162
02:48:37.563 WARNING | adb command '.../platform-tools/adb -s emulator-5762 shell getprop sys.boot_completed ' failed: '* daemon not running; starting now at tcp:5162
* daemon started successfully
```

```text
# ps -o pid,args -C adb
<pid> adb -L tcp:5162 fork-server server --reply-fd 4
```

On 2026-12-24 the same run also saw `adb: device unauthorized.` from its emulator for several launches.

## Root cause

The emulator runs the SDK's `adb` itself,
every few seconds while it boots.
An `adb` client that finds no server on its port starts one,
with no `--one-device`.
The run's command was `adb kill-server`,
a one-second sleep and `adb ... --one-device ... start-server`
while the emulator was running:
the emulator's client started its server inside that second,
and the run's `start-server` then found a server already there.
A server also appeared at an emulator launch at which none was listening.

The journal lines of "Symptom" and the process list show this.
The emulator's source was not read,
so why and how often it calls `adb` is not traced.

**Not a clash of adb versions.**
The run first put it down to the system's `adb` (37.0.1-android-tools) and the SDK's (37.0.3-16887417) differing.
That is wrong:
both report protocol 1.0.41,
and in an isolated namespace with no USB device the SDK client left a server started by the system's `adb` in place,
with the same process number and arguments.

**Why the device was unauthorized is not established.**
What was seen:
it stayed unauthorized with the system's `adb` server and with a server the emulator had started,
also after `-wipe-data`;
it was authorized at once after that server was ended and the SDK's `adb` started one with `--one-device`;
a later launch with the key made first and that server started before the launch was authorized from the start.
The emulator's journal showed it sending a public key at each launch from the second on.

## Verification

- Versions:
  emulator 37.3.10 (build 16970787),
  SDK platform-tools 37.0.3-16887417,
  system adb 37.0.1-android-tools.
- Fails:
  `kill-server`,
  then `start-server`,
  while an emulator told this port by `ANDROID_ADB_SERVER_PORT` runs.
  Seen twice in one run,
  not repeated on purpose.
- Works:
  the commands of "Verified workarounds",
  run once:
  booted,
  `device`,
  and the process list still showed `--one-device emulator-5762` after boot.

## Verified workarounds

Make the key,
start the server,
and only then launch the emulator:

```sh
# every command with the run's own HOME and ANDROID_USER_HOME
env HOME="$run_home" ~/Android/Sdk/platform-tools/adb keygen "$run_home/.android/adbkey"
env HOME="$run_home" ANDROID_USER_HOME="$run_home/.android" \
  ~/Android/Sdk/platform-tools/adb -P 5162 --one-device emulator-5762 start-server
# now launch the emulator, with ANDROID_ADB_SERVER_PORT=5162 and the same two variables
ps -o pid,args -C adb   # the server on 5162 must show --one-device
```

- Never end that server while the emulator runs.
  If it must be restarted,
  stop the emulator first.
  Tradeoff:
  an unauthorized or stuck transport then costs a new boot.
- Check `ps` after the boot.
  Tradeoff:
  it finds an unguarded server only after it has existed.

## What does not work

- `kill-server` followed by `start-server` beside a running emulator:
  the race described.
- `adb reconnect offline` on the unauthorized device:
  it stayed unauthorized.

## Upstream filing decision

Nothing to file.
An `adb` client starting a server when none listens is what `adb` does,
and the guard is a choice of whoever starts the server.
Constraint 1 (upstream's fault) is therefore not met,
and the others were not examined.
No draft is kept,
and no upstream search was made.
