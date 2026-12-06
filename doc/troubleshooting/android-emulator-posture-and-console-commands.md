# The emulator's posture and console commands: `adb emu` is a host command, and the state's name is in `dumpsys`

The facts a capture of the half-opened Fold needs,
each measured on this machine on 2026-12-03 against the private
AVD copy `Pixel9ProFold_GalleryCaptures` (android-37.2,
`google_apis_playstore_ps16k`,
x86_64).

## `adb emu` is the host's route to the console, never a shell command

A capture step written as `adb shell emu posture 2` fails with the guest's own answer:

```text
adb shell emu posture 2 failed with status 127: /system/bin/sh: emu: inaccessible or not found
```

`emu` is a command of the adb **host** program,
which speaks to the emulator's console port;
no system image has a
shell program called `emu`.
The working form drops `shell`:

```bash
adb -s emulator-38581 emu posture 2   # answers OK
adb -s emulator-38581 emu rotate      # rotates once, answers OK
```

Both print `KO` and exit nonzero when the console refuses,
so a run must check the status rather than assume the
command landed.

## The half-opened posture is confirmed from `dumpsys device_state`, not `print-state`

After `adb emu posture 2` the two reports say different things:

```text
$ adb shell cmd device_state print-state
1

$ adb shell dumpsys device_state
DEVICE STATE MANAGER (dumpsys device_state)
  mCommittedState=Optional[DeviceState{identifier=1, name='HALF_OPENED', app_accessible=true, ...}]
  mBaseState=Optional[DeviceState{identifier=1, name='HALF_OPENED', app_accessible=true, ...}]
```

`cmd device_state` lists `CLOSED`,
`HALF_OPENED`,
`OPENED` and `REAR_DISPLAY_MODE`.
`print-state` prints the state's identifier,
which names nothing a reader can check;
the service's own dump prints
`name='HALF_OPENED'`.
A check that looked for `HALF_OPENED` in `print-state` therefore failed on a guest that had taken
the posture,
which is how this was found.

The console's own answer is also not proof:
`OK` means the console accepted the command,
not that the platform
committed the state,
so the run reads the dump afterwards.

## An emulator started with `-ports` registers as `emulator-<console>`, and `adb emu kill` needs that serial

An emulator started with `-ports <console>,<adb>` registers in `adb devices` as `emulator-<console>`,
the console port and not the adb port beside it.
A round of 2026-12-03 named the serial after the adb port,
so every adb command missed the guest and the boot wait burned its whole bound.
The serial is read from `adb devices` after the launch,
never built from the arguments.

`adb emu kill` aimed at a serial that is not there exits 1 with `could not connect to TCP port <console>`
and leaves the emulator's unit active,
so a stop step checks the status rather than assuming the console answered.

The private server itself is started as `adb -P <port> --one-device <serial> start-server`,
and the run waits until `adb -P <port> devices` lists exactly that serial before it drives anything;
`doc/troubleshooting/adb-server-of-an-emulator-run-claims-the-owners-usb-phone.md`
has that command and why it is needed.

## A fresh `HOME` for the emulator makes every adb call unauthorized

An emulator started with a `HOME` whose `.android/adbkey` the guest has not accepted answers every call with:

```text
adb: device unauthorized.
This adb server's $ADB_VENDOR_KEYS is not set
```

The key is per `HOME`,
and the guest accepts it once,
into its own userdata,
when it is the key the emulator process
itself carries.
A private run must therefore reuse one `HOME` for both the emulator and its `adb` calls
(`<scratch>/home-fold` for the Fold,
`<scratch>/home-phone` for the phone) across runs,
and a probe that invents a new
`HOME` per attempt never gets past the boot check.
