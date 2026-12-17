/**
 evdev device discovery and monitoring (the I/O half of double-shift).
 
 All readable input devices that expose a Shift key are monitored, rather than
 trying to tell keyboards from mice: gaming mice (e.g. Razer Naga) expose a
 keyboard interface with programmable keys that may be bound to combos we care
 about. Each device stream is decoded into fixed-size evdev records and fed to
 the pure {@link reduceShiftEvent} detector.
 
 @module
 */

import { constants } from 'node:fs';
import {
  access,
  readdir,
  readFile,
} from 'node:fs/promises';
import type { Readable, } from 'node:stream';

import { wait, } from '@monochromatic-dev/async-time-core/ts';
import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';
import { tagged, } from '@monochromatic-dev/logger-core/ts';

import { parseBitmap, } from './evdev-parse.ts';
import {
  DEVICE_RESCAN_MS,
  type Device,
  type DeviceMonitor,
  type DeviceMonitorStarter,
  INPUT_DIR,
  KEY_LEFTSHIFT,
  KEY_RIGHTSHIFT,
  SYS_INPUT_DIR,
} from './evdev-device-definitions.ts';
import { startEvdevMonitor, } from './evdev-monitor.ts';

export type {
  Device,
  DeviceHandle,
  DeviceMonitor,
  DeviceMonitorStarter,
  DeviceOpener,
} from './evdev-device-definitions.ts';
export { startEvdevMonitor, } from './evdev-monitor.ts';

//region Logging

/**
 Logger for this module, re-tagged with the enclosing function name at each
 site.
 */
const evdevLogger = tagged({ tag: 'kwin-key-helper-evdev', },);

//endregion Logging

//region Devices

/**
 Read a small sysfs text node into a trimmed string.
 
 @param filePath - Absolute path of the sysfs node
 
 @returns Trimmed node contents
 
 @example
 ```ts
 await readSysfs('/sys/class/input/event3/device/name');
 ```
 */
async function readSysfs(filePath: string): Promise<string> {
  return (await readFile(
    filePath,
    'utf8'
  )).trim();
}

/**
 Discover every readable input device that exposes a Shift key.
 
 @returns Devices safe to open and worth monitoring for double-shift
 
 @example
 ```ts
 const devices = await findShiftDevices();
 ```
 */
export async function findShiftDevices(): Promise<readonly Device[]> {
  /**
   All entries under {@link INPUT_DIR}.
   */
  const entries = await readdir(INPUT_DIR);
  /**
   The `eventN` character-device entries.
   */
  const eventEntries = entries.filter(function isEvent(name: string): boolean {
    return name.startsWith('event');
  });
  /**
   Probe result per entry, each a zero- or one-element array so unreadable or
   non-Shift devices drop out on flatten.
   */
  const probed = await Promise.all(
    eventEntries.map(async function probeDevice(dev: string): Promise<readonly Device[]> {
      /**
       Absolute path of this candidate device.
       */
      const path = `${INPUT_DIR}/${dev}`;
      try {
        /**
         Key-capability bitmap for this device.
         */
        const bitmap = parseBitmap(await readSysfs(`${SYS_INPUT_DIR}/${dev}/device/capabilities/key`));
        if ((!bitmap.has(KEY_LEFTSHIFT)) && (!bitmap.has(KEY_RIGHTSHIFT))) {
          return [];
        }
        // Confirm the seat ACL actually lets us read the device before listing it.
        await access(
          path,
          constants.R_OK
        );
        return [{
          path,
          name: await readSysfs(`${SYS_INPUT_DIR}/${dev}/device/name`)
        }];
      } catch (error) {
        /**
         Message for an unreadable or malformed device, which is expected.
         */
        const message = caughtValueText(error,);
        tagged({
          tag: findShiftDevices.name,
          l: evdevLogger,
        },)
          .debug(`skipping input device ${path}: ${message}`,);
        return [];
      }
    }),
  );
  return probed.flat();
}

/**
 Forget a monitor once its stream ended, so the next scan starts a fresh one.

 The device is unplugged, or its read failed, or it was stopped: either way the
 device is no longer being read, and a later scan that still finds it must
 attach a new monitor.
 
 @param monitor - Monitor that was started
 
 @param devicePath - Path it was started for
 
 @param monitors - The watcher's live monitors, mutated here
 
 @example
 ```ts
 void forgetWhenSettled({ monitor, devicePath, monitors });
 ```
 */
async function forgetWhenSettled({
  monitor,
  devicePath,
  monitors,
}: {
  readonly monitor: DeviceMonitor;
  readonly devicePath: string;
  readonly monitors: Map<string, DeviceMonitor>;
}): Promise<void> {
  await monitor.settled;
  if (monitors.get(devicePath) === monitor) {
    monitors.delete(devicePath);
  }
}

/**
 Wait one scan interval before looking for devices again.
 
 @example
 ```ts
 await waitForDeviceRescan();
 ```
 */
async function waitForDeviceRescan(): Promise<void> {
  await wait(DEVICE_RESCAN_MS,);
}

//endregion Devices

//region Watching

/**
 Keep a monitor on every readable Shift-capable device, scanning again whenever
 the set of devices may have changed.

 The scan is what makes a replugged keyboard or a newly attached device work
 without restarting the daemon: `/dev/input` is re-listed on every pass, a
 device that is gone stops being scanned, and a device whose monitor ended is
 started again. A device that vanishes between the scan and the open is skipped
 for that pass and picked up by a later one.
 
 @param onDoubleShift - Called when any monitored device reports a double-shift
 
 @param discover - Lists the devices worth monitoring, {@link findShiftDevices} by default
 
 @param startMonitor - Starts one device's monitor, {@link startEvdevMonitor} by default
 
 @param waitForRescan - Waits one scan interval, the daemon's fixed delay by default
 
 @param signal - Stops the watcher and every monitor it started
 
 @example
 ```ts
 await watchShiftDevices({ onDoubleShift });
 ```
 */
export async function watchShiftDevices({
  onDoubleShift,
  discover = findShiftDevices,
  startMonitor = startEvdevMonitor,
  waitForRescan = waitForDeviceRescan,
  signal,
}: {
  readonly onDoubleShift: () => void;
  readonly discover?: () => Promise<readonly Device[]>;
  readonly startMonitor?: DeviceMonitorStarter;
  readonly waitForRescan?: () => Promise<void>;
  readonly signal?: AbortSignal;
}): Promise<void> {
  /**
   Monitors currently reading, by device path.
   */
  const monitors = new Map<string, DeviceMonitor>();
  /**
   Whether the empty-scan warning has been logged, so it is not repeated every
   five seconds on a machine with no readable keyboards.
   */
  const warned: { empty: boolean; } = { empty: false };

  for (;;) {
    if (signal?.aborted ?? false) {
      break;
    }
    /**
     Devices the current scan considers worth monitoring.
     */
    // oxlint-disable-next-line eslint/no-await-in-loop -- a scan must finish before the devices it found are started, so no device is started twice
    const devices = await discover();
    if ((devices.length === 0) && (!warned.empty)) {
      warned.empty = true;
      tagged({
        tag: watchShiftDevices.name,
        l: evdevLogger,
      },)
        .warn('no readable input devices found -- double-shift disabled until one appears',);
    }
    if (devices.length > 0) {
      warned.empty = false;
    }
    for (const device of devices) {
      if (monitors.has(device.path)) {
        continue;
      }
      try {
        /**
         Monitor just attached to this device.
         */
        // oxlint-disable-next-line eslint/no-await-in-loop -- one monitor at a time, so a device that cannot be opened does not abort the others in this scan
        const monitor = await startMonitor({
          devicePath: device.path,
          onDoubleShift
        });
        monitors.set(
          device.path,
          monitor,
        );
        tagged({
          tag: watchShiftDevices.name,
          l: evdevLogger,
        },)
          .info(`monitoring: ${device.path} (${device.name})`,);
        void forgetWhenSettled({
          monitor,
          devicePath: device.path,
          monitors,
        });
      } catch (error) {
        /**
         Message for a device that could not be opened, e.g. because it was
         unplugged after being listed.
         */
        const message = caughtValueText(error,);
        tagged({
          tag: watchShiftDevices.name,
          l: evdevLogger,
        },)
          .debug(`could not monitor ${device.path}: ${message}`,);
      }
    }
    if (signal?.aborted ?? false) {
      break;
    }
    // oxlint-disable-next-line eslint/no-await-in-loop -- the interval is the point: scanning again sooner would only spend reads on an unchanged device tree
    await waitForRescan();
  }

  await Promise.all([...monitors.values()].map(async function stopMonitor(monitor): Promise<void> {
    await monitor.stop();
  }));
}

//endregion Watching
