# An emulator run's private adb server (platform-tools 37.0.3) claims the owner's USB phone, so every other adb server sees no device

## Symptom

On 2026-12-03 the owner's Pixel 6 was on USB and in debugging mode
(`lsusb`:
`18d1:4ee7 Google Inc. Nexus/Pixel Device (charging + debug)`),
yet the default adb server listed nothing:

```text
$ adb devices -l
List of devices attached

```

and Gradle's install step failed with

```text
> com.android.builder.testing.api.DeviceException: No connected devices!
```

A writer round capturing the music player's README gallery had started an emulator with a private adb server of its own
(`adb -L tcp:5341 fork-server server`,
inside the unit `pi-music-player-readme-gallery-android-captures-2026-12-03.service`).
That server listed both its emulator and the phone:

```text
$ adb -P 5341 devices -l
List of devices attached
1C171FDF600KWW         device usb:7-2.4 product:oriole model:Pixel_6 device:oriole transport_id:2
emulator-5812          device product:sdk_gphone16k_x86_64 model:sdk_gphone16k_x86_64 device:emu64xa16k transport_id:1
```

The round's brief told it never to touch the phone,
and it did not send it a command;
starting the server was enough to take the phone away from every other server on the machine.

## Root cause

An adb server opens every USB device it is allowed to own,
and a server started without `--one-device` owns all of them.
The ownership test,
at commit `1cf2f017d312f73b3dc53bda85ef2610e35a80e9` of `platform/packages/modules/adb`
([`transport.cpp:903`](https://android.googlesource.com/platform/packages/modules/adb/+/1cf2f017d312f73b3dc53bda85ef2610e35a80e9/transport.cpp#903)):

```cpp
bool transport_server_owns_device(std::string_view dev_path, std::string_view serial) {
    if (!__transport_server_one_device) {
        // If the server doesn't own one device, server owns all devices.
        return true;
    }
    return serial.compare(__transport_server_one_device) == 0 ||
           dev_path.compare(__transport_server_one_device) == 0;
}
```

Only the USB back ends call it.
On Linux the native back end skips a device it does not own and otherwise opens it
([`client/usb_linux.cpp:560`](https://android.googlesource.com/platform/packages/modules/adb/+/1cf2f017d312f73b3dc53bda85ef2610e35a80e9/client/usb_linux.cpp#560)):

```cpp
    if (!transport_server_owns_device(dev_path, serial)) {
        // We aren't allowed to communicate with this device. Don't open this device.
        return;
    }
```

and the libusb back end does the same
([`client/usb_libusb_hotplug.cpp:64`](https://android.googlesource.com/platform/packages/modules/adb/+/1cf2f017d312f73b3dc53bda85ef2610e35a80e9/client/usb_libusb_hotplug.cpp#64)).
Once one server has opened the phone's adb interface,
a second server cannot open it,
so the second server lists no such device.
The emulator's own connection is not a USB device and never passes through this test.

The installed release offers the switch that sets `__transport_server_one_device`:

```text
$ adb version
Android Debug Bridge version 1.0.41
Version 37.0.3-16887417
$ adb --help
 --one-device SERIAL|USB  only allowed with 'start-server' or 'server nodaemon', server will only connect to one USB device, specified by a serial number or USB device address.
```

The source read is the `main` branch of the upstream repository at the commit named;
the help text shows the installed 37.0.3 carries the same option,
but the installed binary's exact source revision was not established.

## Verification

- Tool:
  adb 1.0.41,
  platform-tools 37.0.3-16887417,
  from the repository toolchain
  (`~/.local/share/monochromatic-dev/toolchain/android-sdk/24.0/platform-tools/adb`).
- Observed:
  the phone listed by the private server on port 5341 and by no other;
  `ps -eo pid,etimes,args | grep '[a]db .*server'` and `ss -ltnp | grep adb` named the two servers,
  and `/proc/<pid>/cgroup` put the port-5341 server inside the writer round's unit.
- Works:
  commands sent through the server that holds the phone
  (`ANDROID_ADB_SERVER_PORT=5341`,
  every command pinned with `-s 1C171FDF600KWW`),
  the route the session used for its Pixel 6 run at 2026-12-03T08:09-05:00.
- Fails:
  any command through the default server on port 5037,
  and Gradle's `installDebug` without `ANDROID_ADB_SERVER_PORT`.

## Verified workarounds

- Route device commands through the server that holds the phone:
  find it with the `ps` and `ss` lines in "Verification" and set `ANDROID_ADB_SERVER_PORT` to its port.
  Tradeoff:
  the commands depend on another run's server,
  which ends when that run ends;
  pin every command with `-s <serial>`,
  because that server also lists the run's emulator and an unpinned command fails with "more than one device/emulator".
- Not yet verified on this machine,
  because the phone was held by the round's server while this was written:
  start an emulator run's private server with `--one-device <the emulator's serial>` before any other adb command on its port
  (for example `adb -P 5341 --one-device emulator-5812 start-server`).
  By the source quoted in "Root cause",
  that server then owns no USB device,
  because no USB device has the emulator's serial or path,
  while the emulator,
  which is not a USB device,
  still connects.
  Tradeoff:
  an adb command on that port must not start a fresh server first
  (any `adb -P <port> ...` starts one without the switch when none runs),
  so the run starts the server explicitly and checks `adb -P <port> devices` lists only its emulator.
  Verify it once the phone is free:
  with the phone on USB and no other server running,
  a server started this way must not list it,
  and the default server started afterwards must.

## A run whose first read fails changes nothing on the phone

One run of the targetSdk 37 device check lost the phone mid-run,
when another round's adb server ended and took the device with it,
and it left the phone's media volume at 0 with the test folder and the debug build still installed.
The session restored all three by hand.
The check script now stops before changing anything when its first read of the phone fails,
so a run that cannot see the phone leaves it as it found it.

## What does not work

- Stopping the round's server:
  it belongs to a run that is still capturing,
  and stopping it would break that run's emulator connection.
- Unplugging and replugging the phone while the round's server runs:
  the server that is running claims the device again on hotplug.

## Upstream filing decision

Checked on 2026-12-03;
`.out-of-scope/` holds no adb or Android exemption.

1.  Is it upstream's fault?
    No:
    a server owning all USB devices unless told otherwise is the documented design,
    stated in the comment quoted in "Root cause",
    and `--one-device` exists to narrow it.
2.  Can upstream fix it?
    Not applicable after constraint 1.
3.  Supported use case?
    Several servers on one machine are supported through `--one-device` and `-L` or `-P`.
4.  Contribution welcome?
    Not checked,
    since constraint 1 fails.
5.  Likely to fix?
    Not applicable.
6.  Prototype?
    Not applicable.

Nothing is filed:
the defect is on our side,
in how emulator runs start their private server.
The fix belongs in the repository's emulator instructions (`.agents/skills/android-emulator/SKILL.md`).
