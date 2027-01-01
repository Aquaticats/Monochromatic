/**
 The evdev protocol constants and the device, handle and monitor contracts
 shared by device discovery, monitoring and the rescanning watcher.

 @module
 */

import type { Readable, } from 'node:stream';
import type { ShiftState, } from './evdev-parse.ts';

//region Constants

/**
 evdev `type` value for a key event.
 */
export const EV_KEY = 1;

/**
 evdev code for the left Shift key.
 */
export const KEY_LEFTSHIFT = 42;

/**
 evdev code for the right Shift key.
 */
export const KEY_RIGHTSHIFT = 54;

/**
 Size of one `struct input_event` on 64-bit Linux: `timeval`(16) + type(2) +
 code(2) + value(4).
 */
export const EVENT_SIZE = 24;

/**
 Byte offset of the `type` field within an event record.
 */
export const TYPE_OFFSET = 16;

/**
 Byte offset of the `code` field within an event record.
 */
export const CODE_OFFSET = 18;

/**
 Byte offset of the `value` field within an event record.
 */
export const VALUE_OFFSET = 20;

/**
 Directory of evdev character devices.
 */
export const INPUT_DIR = '/dev/input';

/**
 sysfs directory describing each input device.
 */
export const SYS_INPUT_DIR = '/sys/class/input';

/**
 Milliseconds between device scans, in the daemon.

 A scan is one directory listing plus a few small sysfs reads, so five seconds
 keeps its cost negligible while a keyboard that comes back after a suspend or a
 replug is monitored again within five seconds.
 */
export const DEVICE_RESCAN_MS = 5_000;

//endregion Constants

//region Types

/**
 A monitorable input device.
 
 @example
 ```ts
 const [first] = await findShiftDevices();
 ```
 */
export type Device = {
  /**
   Absolute path of the evdev character device.
   */
  readonly path: string;
  /**
   Human-readable device name from sysfs.
   */
  readonly name: string;
};

/**
 Decoded fields of one evdev event record.
 */
export type DecodedEvent = {
  /**
   evdev event type.
   */
  readonly type: number;
  /**
   evdev key code.
   */
  readonly code: number;
  /**
   evdev value: 1 press, 0 release, 2 autorepeat.
   */
  readonly value: number;
};

/**
 An open device's byte stream and the way to release it.
 
 @example
 ```ts
 const device: DeviceHandle = { stream, close: async () => {} };
 ```
 */
export type DeviceHandle = {
  /**
   Stream of raw evdev records.
   */
  readonly stream: Readable;
  /**
   Release the device.
   */
  readonly close: () => Promise<void>;
};

/**
 Opens one device for reading, so a test can supply a stream instead of a real
 `/dev/input` character device.
 
 @example
 ```ts
 const openDevice: DeviceOpener = async (devicePath) => openDeviceStream(devicePath);
 ```
 */
export type DeviceOpener = (devicePath: string) => Promise<DeviceHandle>;

/**
 One running device monitor.
 
 @example
 ```ts
 const monitor: DeviceMonitor = await startEvdevMonitor({ devicePath, onDoubleShift });
 ```
 */
export type DeviceMonitor = {
  /**
   Absolute path of the device being read.
   */
  readonly devicePath: string;
  /**
   Resolves when the stream ended, failed, or the monitor was stopped; never
   rejects.
   */
  readonly settled: Promise<void>;
  /**
   Stop reading and release the device.
   */
  readonly stop: () => Promise<void>;
};

/**
 Starts one device's monitor.
 
 @example
 ```ts
 const pair: DeviceMonitorStarter = async ({ devicePath, onDoubleShift }) => startEvdevMonitor({ devicePath, onDoubleShift });
 ```
 */
export type DeviceMonitorStarter = (request: {
  readonly devicePath: string;
  readonly onDoubleShift: () => void;
}) => Promise<DeviceMonitor>;

/**
 Mutable reassembly state for one device's byte stream, a `const` holder rather
 than function-root `let` bindings.
 */
export type MonitorState = {
  /**
   Detector state carried across events.
   */
  state: ShiftState;
  /**
   Bytes currently buffered in the record.
   */
  filled: number;
};

//endregion Types
