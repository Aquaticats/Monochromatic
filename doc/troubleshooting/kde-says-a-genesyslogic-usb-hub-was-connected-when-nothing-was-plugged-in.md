# KDE Plasma 6.8.4 says a GenesysLogic USB3.2 Hub was disconnected and connected when nothing was plugged in

## Symptom

Plasma shows "USB Device Removed",
then within about a second "USB Device Detected" with the text
"GenesysLogic USB3.2 Hub has been connected."
Nobody touched a cable,
and the owner has no external hub.

## Root cause

### The hub is a chip on the motherboard

The board is an MSI MAG B850 TOMAHAWK MAX WIFI.
Its manual lists "2x USB 5Gbps connectors (From Hub GL3523)",
which are the internal headers `JUSB2` and `JUSB3` for the case's front USB ports
([copy of the manual read for this](https://aio.lv/document/product/11241799/2147703)).
On this machine the chip appears as two devices on chipset port 2:

- `7-2`,
  `05e3:0620`,
  "USB3.2 Hub",
  the USB 3 half.
- `6-2`,
  `05e3:0610`,
  "USB2.1 Hub",
  the USB 2 half.

Nothing was attached to any of the hub's ports when this was read.

### The USB 3 half really drops off the bus and returns

```text
2026-12-17T00:31:01-05:00 kernel: usb 7-2: USB disconnect, device number 3
2026-12-17T00:31:02-05:00 kernel: usb 7-2: new SuperSpeed USB device number 4 using xhci-pci-prom21
```

The USB 2 half stayed connected for the whole boot,
so the chip did not lose power altogether.
The kernel logged no over-current,
enumeration error or system suspend beside any of the drops.

### Plasma reports it because the hub calls itself removable

Plasma announces any USB device whose `removable` attribute says `removable`
([`devicenotifications.cpp:217`](https://github.com/KDE/plasma-workspace/blob/11d97cc50dbfdbaead5b41d2145e26e1e4735d6f/devicenotifications/devicenotifications.cpp#L215-L218)):

```cpp
return sysfsProperty("removable") == QLatin1String("removable");
```

`/sys/bus/usb/devices/7-2/removable` reads `removable`,
although the chip is soldered down.
When a device returns,
Plasma closes the "removed" notice and shows the "detected" one
([`devicenotifications.cpp:532`](https://github.com/KDE/plasma-workspace/blob/11d97cc50dbfdbaead5b41d2145e26e1e4735d6f/devicenotifications/devicenotifications.cpp#L532-L582)).

### Why the link drops: the hub fails to wake from power saving

The hub has `power/control` set to `auto` and a zero autosuspend delay,
so it sleeps whenever nothing uses it.
When a sleeping device fails to resume,
the kernel treats it as disconnected and detects it again
([`hub.c:3884`](https://github.com/torvalds/linux/blob/c03c1a14507dfaf8b856c2608f9ac216021fc222/drivers/usb/core/hub.c#L3884-L3887)):

```c
if (status < 0) {
	dev_dbg(&udev->dev, "can't resume, status %d\n", status);
	hub_port_logical_disconnect(hub, port1);
```

That gives exactly the logged pair of lines,
and the reason is a debug message that is off by default.
With that message turned on,
the drop of 2026-12-17T10:02:54-05:00 showed it:

```text
10:02:52.257163 kernel: usb 7-2: usb auto-resume
10:02:54.464157 kernel: usb 7-2: can't resume, status -19
10:02:54.933169 kernel: usb 7-2: USB disconnect, device number 4
10:02:55.160169 kernel: usb 7-2: new SuperSpeed USB device number 7 using xhci-pci-prom21
```

So that drop was a failed wake.
The nine drops listed under "Verification" that came before it look the same,
but the message was off then,
so their cause is inferred.

Status -19 is `-ENODEV`.
The kernel gives a waking port up to two seconds to report a connection
([`wait_for_connected()`](https://github.com/gregkh/linux/blob/v7.3.8/drivers/usb/core/hub.c#L3756-L3775)),
and this wake failed 2.2 seconds after it began.
That fits a port that reported no connection for the whole wait.
The message that would state it,
`Waited %dms for CONNECT`,
was not turned on.

The kernel logged 24,890 wakes of `7-2` from 2026-12-17T00:36:33-05:00 up to this failure,
and no other failed one.

#### An Android debug server wakes the hub about every 1.3 seconds

Turning on the kernel's resume messages on 2026-12-17T00:36:33-05:00 showed `usb 7-2: usb auto-resume`
about every 1.3 seconds,
and the same for `6-2`.
A trace of the kernel's `rpm:rpm_resume` event named the program behind every wake of `7-2` in its eight seconds:
the thread `adb usb hotplug` of `adb -L tcp:5037 fork-server server`,
platform-tools 37.0.3.
That server had started 19 seconds after IntelliJ IDEA,
in the JetBrains Toolbox service's cgroup,
on 2026-12-15T16:31:59-05:00.

All three drops of the boot that began 2026-12-15T07:01:25-05:00 came after that start.
Whether an adb server ran at the earlier drops is not recorded.
So the hub goes through a sleep and a wake tens of thousands of times a day while that server runs,
and a wake that fails very rarely is enough to explain the drops.
adb supplies the wakes;
the failure is between the hub and the chipset.

#### Why adb polls

Platform-tools 37.0.3 made polling the default on Linux.
Its [release notes](https://developer.android.com/tools/releases/platform-tools) say the new `libadbusb` library
"uses periodic USB bus polling (1000ms default,
configurable using the ADB_USB_LINUX_POLL_INTERVAL_MS environment variable)
instead of netlink hotplug to avoid missing devices after in-place USB resets or concurrent start-server command races."
Releases 37.0.0 and 37.0.1 waited for kernel or udev events instead.
`adb server-status` on the running server prints `usb_backend: LIBADBUSB`,
so it runs the new default.

Each pass opens every USB device node,
reads its descriptors,
closes it and sleeps for 1000 ms.
Opening a node wakes the device:
`usbdev_open()` calls `usb_autoresume_device()` (`drivers/usb/core/devio.c:1058` in Linux 7.3).

Separate servers on port 5399,
each traced for eight seconds with no phone attached on 2026-12-17:

- Default settings:
  `LIBADBUSB`,
  150 opens.
- `ADB_USB_LINUX_POLL_INTERVAL_MS=10000`:
  `LIBADBUSB`,
  25 opens,
  which is one pass.
- `ADB_USB_LEGACY=1`:
  `NATIVE`,
  no opens.

#### The test that settled it

Turn on the failed-resume message and wait for the next drop.
This kernel is built with `CONFIG_DYNAMIC_DEBUG=y`,
and `/proc/dynamic_debug/control` lists the message as off.
The setting changes logging only and is lost at reboot:

```bash
echo 'file drivers/usb/core/hub.c func usb_port_resume +p' | sudo tee /proc/dynamic_debug/control
```

A `can't resume, status` line for `7-2` just before the disconnect proves the failed wake.
A drop without one rules it out.
Run this test without the udev rule in place,
because the rule keeps the hub from sleeping.
The same command with `-p` turns the message off again.
It adds a journal line at every wake,
so turn it off once the test is done.

## Verification

Read on kernel 7.3.8-1-cachyos,
`plasma-workspace` 6.8.4-1.1 and board firmware 2.A64.

```bash
journalctl _TRANSPORT=kernel --since 2026-12-01 --no-pager --output=short-iso --grep 'usb 7-2: USB disconnect'
grep "" /sys/bus/usb/devices/7-2/{removable,power/control,power/runtime_status}
```

`journalctl --dmesg` covers the current boot only,
so it undercounts;
use `_TRANSPORT=kernel`.

Drops of `7-2` in the journal kept from 2026-12-03T23:50:27-05:00 to 2026-12-17T10:03:14-05:00:

- 2026-12-05T14:04:10-05:00
- 2026-12-05T14:08:22-05:00
- 2026-12-08T00:21:13-05:00
- 2026-12-11T04:08:20-05:00
- 2026-12-11T06:57:55-05:00
- 2026-12-12T01:05:37-05:00
- 2026-12-13T05:05:30-05:00
- 2026-12-16T14:36:08-05:00
- 2026-12-17T00:31:01-05:00
- 2026-12-17T10:02:54-05:00,
  the one caught with the failed-resume message on

Every one was followed by a new SuperSpeed device on the same port within about a second.
No drop of `6-2` is in the same journal.

## Verified workarounds

### Keep the USB 3 half awake

Installed on this machine at the owner's choice,
and applied without a reboot on 2026-12-17T10:08:28-05:00.
It removes the failing step,
whatever program would have woken the hub:

```text
# /etc/udev/rules.d/61-keep-motherboard-usb3-hub-awake.rules
ACTION=="add", SUBSYSTEM=="usb", ENV{DEVTYPE}=="usb_device", ATTR{idVendor}=="05e3", ATTR{idProduct}=="0620", ATTR{power/control}="on"
```

```bash
sudo udevadm control --reload
sudo udevadm trigger --action=add /sys/bus/usb/devices/7-2
```

Before the rule,
`power/control` read `auto` and the hub's suspended time grew by about three seconds in four.
After it,
`power/control` read `on`,
the suspended time stood still for 12 seconds,
and the kernel logged no wake of `7-2` while it went on logging wakes of `6-2`.

What is not known yet:

- Whether the drops stop.
  The longest gap between drops was about three and a half days,
  so a week or more without one is needed to tell.
  The first command under "Verification" lists any new one.
- Whether the rule takes effect at boot.
  It was tested with a replayed `add` event,
  not a restart.

Tradeoffs:
the hub and its controller draw slightly more idle power,
which was not measured,
and the rule matches every hub with that id,
an external one included.
If drops continue with the rule active,
they have a second cause besides the failed wake.

To undo it,
delete the file and write `auto` to `/sys/bus/usb/devices/7-2/power/control`.

### Not tried

Stopping the adb server (`adb kill-server`) ends the constant waking until something starts it again;
IntelliJ IDEA or any `adb` command does.
It also cuts off every phone and emulator that server is serving.
This was not tried.

Setting `ADB_USB_LEGACY=1` in the environment of whatever starts the server ends the polling and keeps adb running.
It brings back the missed-device cases the new library was made to avoid.
Its effect on the polling was measured;
its effect on the drops was not.

Turning off Plasma's device notices hides the message for every USB device
and leaves the drops in place.

## What does not work

Looking for an external hub or a loose external cable:
the chip is on the board,
and no cable lies between it and the chipset.

## Upstream filing decision

Nothing to file:
a failed wake is proven for one drop,
but whether the hub's firmware,
the board,
the chipset's USB controller or the kernel is at fault is unknown,
and no fix was prototyped.

Three web searches on 2026-12-17,
for the hub's id and chip name with the error text,
autosuspend and the board family,
found no report of this failure.
The kernel mailing list was not searched directly.
The nearest hit is a [patch series for the `dwc3` controller](https://lists.openwall.net/linux-kernel/2026/12/16/1102)
tested with the same hub chip.
It covers a controller that loses power in system sleep,
which is not what happens here.

Revisit once the udev rule has run long enough to show whether the drops stop.
