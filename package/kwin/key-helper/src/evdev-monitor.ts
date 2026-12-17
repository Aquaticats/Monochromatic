/**
 Monitors one evdev device stream for double-shift key taps and releases the
 device when the monitor stops or the stream ends.

 @module
 */

import { open, } from 'node:fs/promises';

import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';
import { tagged, } from '@monochromatic-dev/logger-core/ts';
import type { ForeignBorrowed, } from '@monochromatic-dev/ownership-marker-foreign-borrowed/ts';

import {
  CODE_OFFSET,
  type DecodedEvent,
  type DeviceHandle,
  type DeviceMonitor,
  type DeviceOpener,
  EV_KEY,
  EVENT_SIZE,
  KEY_LEFTSHIFT,
  KEY_RIGHTSHIFT,
  type MonitorState,
  TYPE_OFFSET,
  VALUE_OFFSET,
} from './evdev-device-definitions.ts';
import {
  INITIAL_SHIFT_STATE,
  reduceShiftEvent,
} from './evdev-parse.ts';

//region Logger

/**
 Logger for this module, re-tagged with the enclosing function name at each
 site.
 */
const evdevLogger = tagged({ tag: 'kwin-key-helper-evdev', },);

//endregion Logger

//region Event decoding and device opening

/**
 Extract the evdev `type`, `code`, and `value` from one raw event record.
 
 @param record - Exactly {@link EVENT_SIZE} bytes of one `input_event`
 
 @returns Decoded fields needed by the double-shift detector
 
 @example
 ```ts
 const { type, code, value } = decodeEvent(buf);
 ```
 */
function decodeEvent(record: Buffer): DecodedEvent {
  return {
    type: record.readUInt16LE(TYPE_OFFSET),
    code: record.readUInt16LE(CODE_OFFSET),
    value: record.readInt32LE(VALUE_OFFSET),
  };
}

/**
 Open one device for reading, keeping the socket-like byte stream alive until
 the monitor closes it.
 
 @param devicePath - Absolute path of the evdev character device
 
 @returns The device's byte stream and the way to release it
 
 @example
 ```ts
 await openDeviceStream('/dev/input/event3');
 ```
 */
async function openDeviceStream(devicePath: string): Promise<DeviceHandle> {
  /**
   Open handle for the device.
   */
  const handle = await open(
    devicePath,
    'r'
  );
  return {
    stream: handle.createReadStream({ autoClose: false, },),
    close: async function closeDevice(): Promise<void> {
      await handle.close();
    },
  };
}

//endregion Event decoding and device opening

//region Monitor

/**
 Monitor one device for double-shift, invoking `onDoubleShift` each time two
 clean Shift taps land within the detection window.

 The returned monitor reports when its stream ends or fails, so a supervisor can
 restart it, and closing it releases the device: a monitor whose read failed used
 to leave its handle open and its device unmonitored for the rest of the daemon's
 life.
 
 @param devicePath - Absolute path of the evdev device to read
 
 @param onDoubleShift - Called (fire-and-forget) when a double-shift completes
 
 @param openDevice - How to open the device, the real one by default
 
 @returns The running monitor
 
 @example
 ```ts
 await startEvdevMonitor({ devicePath: '/dev/input/event3', onDoubleShift() {} });
 ```
 */
export async function startEvdevMonitor({
  devicePath,
  onDoubleShift,
  openDevice = openDeviceStream,
}: {
  readonly devicePath: string;
  readonly onDoubleShift: () => void;
  readonly openDevice?: DeviceOpener;
}): Promise<DeviceMonitor> {
  /**
   Opened device, streamed below.
   */
  const device = await openDevice(devicePath);
  /**
   Resolves when this monitor has stopped, whatever ended it.
   */
  const {
    promise: settled,
    resolve: settle,
  } = Promise.withResolvers<void>();
  /**
   Whether a stop is already running, so the three end paths below stop once.
   */
  const stopping: { started: boolean; } = { started: false };
  /**
   Reassembly buffer for one event straddling chunk boundaries.
   */
  const record = Buffer.alloc(EVENT_SIZE);
  /**
   Mutable reassembly and detector state carried across chunks.
   */
  const monitor: MonitorState = {
    state: INITIAL_SHIFT_STATE,
    filled: 0
  };

  /**
   Stop reading and release the device.
   
   @example
   ```ts
   await stop();
   ```
   */
  async function stop(): Promise<void> {
    if (stopping.started) {
      await settled;
      return;
    }
    stopping.started = true;
    device.stream
      .destroy();
    try {
      await device.close();
    } catch (error) {
      /**
       Message for a close that failed, which happens when the stream closed the
       handle first.
       */
      const message = caughtValueText(error,);
      tagged({
        tag: stop.name,
        l: evdevLogger,
      },)
        .debug(`closing ${devicePath} failed: ${message}`,);
    }
    settle(undefined,);
  }

  device.stream
    .on(
    'data',
    function onData(chunk: Buffer): void {
      for (let offset = 0; offset < chunk.length;) {
        /**
         Bytes copied from this chunk into the record on this step.
         */
        const copied = Math.min(
          EVENT_SIZE - monitor.filled,
          chunk.length - offset
        );
        chunk.copy(
          record,
          monitor.filled,
          offset,
          offset + copied
        );
        monitor.filled += copied;
        offset += copied;
        if (monitor.filled !== EVENT_SIZE) {
          continue;
        }
        monitor.filled = 0;
        /**
         Decoded fields of the completed record.
         */
        const {
          type,
          code,
          value
        } = decodeEvent(record);
        if (type !== EV_KEY) {
          continue;
        }
        /**
         Result of folding this key event into the detector.
         */
        const {
          state: nextState,
          doubleShift
        } = reduceShiftEvent({
          state: monitor.state,
          event: (code === KEY_LEFTSHIFT) || (code === KEY_RIGHTSHIFT)
            ? {
              type: 'shift',
              key: code === KEY_LEFTSHIFT ? 'left' : 'right',
              value,
              now: performance.now()
            }
            : {
              type: 'other',
              value
            },
        });
        monitor.state = nextState;
        if (doubleShift) {
          onDoubleShift();
        }
      }
    }
    );

  device.stream
    .on(
    'error',
    function onError(error: ForeignBorrowed<Error>): void {
      tagged({
        tag: startEvdevMonitor.name,
        l: evdevLogger,
      },)
        .error(`evdev read error on ${devicePath}: ${error.message}`);
      // A failed read leaves the device unreadable until it is reopened, so
      // this monitor ends and the watcher starts a fresh one on its next scan.
      void stop();
    }
    );

  device.stream
    .on(
    'end',
    function onEnd(): void {
      tagged({
        tag: startEvdevMonitor.name,
        l: evdevLogger,
      },)
        .debug(`${devicePath} stopped returning events`,);
      void stop();
    }
    );

  device.stream
    .on(
    'close',
    function onClose(): void {
      void stop();
    }
    );

  return {
    devicePath,
    settled,
    stop,
  };
}

//endregion Monitor
