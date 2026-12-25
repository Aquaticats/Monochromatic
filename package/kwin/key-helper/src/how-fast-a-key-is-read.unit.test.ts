/**
 What reading key events takes, against the least a reader of the same stream must do.

 The daemon reads every key the person presses on every keyboard it watches,
 so what it does with one event is done for every event.
 Both sides read the same records from a stream in memory, in turns, in this thread:
 no device is opened and nothing the owner types is read.

 Processor time of this thread is compared and not time on the clock, which a busy computer stretches.

 @module
 */

import { Readable, } from 'node:stream';

import {
  describe,
  expect,
  expectWithinTimesOfControl,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import { startEvdevMonitor, } from '../dist/final/node/testing.mjs';

//region The records a keyboard sends

/**
 Size of one `struct input_event` on 64-bit Linux.
 */
const EVENT_SIZE = 24;

/**
 Byte offsets of the fields of a record.
 */
const TYPE_OFFSET = 16;
const CODE_OFFSET = 18;
const VALUE_OFFSET = 20;

/**
 evdev `type` values of a report's end, a key and the scan code that precedes a key.
 */
const EV_SYN = 0;
const EV_KEY = 1;
const EV_MSC = 4;

/**
 Codes of the keys typed here: left Shift and a letter.
 */
const KEY_LEFTSHIFT = 42;
const KEY_A = 30;

/**
 Keys pressed and released in one turn, each letter after the last: enough that a turn takes some tens of milliseconds
 of processor time, many times the step in which the system counts it.
 */
const KEYS_PER_TURN = 100_000;

/**
 One key in this many is Shift, two of them in a row, so that the double-tap detector also fires.
 */
const KEYS_BETWEEN_SHIFTS = 20;

/**
 Bytes a read of a device delivers at once, which is no whole number of records, so that records straddle reads.
 */
const CHUNK_BYTES = 4_096;

/**
 One record.

 @param type - evdev type

 @param code - evdev code

 @param value - evdev value

 @returns the record's bytes

 @example
 ```ts
 recordOf({ type: EV_KEY, code: KEY_A, value: 1, });
 ```
 */
function recordOf(
  {
    type,
    code,
    value,
  }: {
    readonly type: number;
    readonly code: number;
    readonly value: number;
  },
): Buffer {
  /**
   Record bytes, zero-filled for the time the kernel stamps.
   */
  const record = Buffer.alloc(EVENT_SIZE,);
  record.writeUInt16LE(
    type,
    TYPE_OFFSET,
  );
  record.writeUInt16LE(
    code,
    CODE_OFFSET,
  );
  record.writeInt32LE(
    value,
    VALUE_OFFSET,
  );
  return record;
}

/**
 The reads a keyboard gives for `KEYS_PER_TURN` keys, press and release with the records around them.

 @returns chunks in order

 @example
 ```ts
 const reads = keyboardReads();
 ```
 */
function keyboardReads(): readonly Buffer[] {
  /**
   All records of the turn, in order.
   */
  const records = Array.from(
    { length: KEYS_PER_TURN, },
    function oneKey(
      _unused,
      index,
    ): Buffer {
      /**
       Which key this is.
       */
      const code = ((index % KEYS_BETWEEN_SHIFTS) < 2) ? KEY_LEFTSHIFT : KEY_A;
      return Buffer.concat([1, 0,].map(function pressThenRelease(value,): Buffer {
        return Buffer.concat([
          recordOf({
            type: EV_MSC,
            code: 4,
            value: code,
          },),
          recordOf({
            type: EV_KEY,
            code,
            value,
          },),
          recordOf({
            type: EV_SYN,
            code: 0,
            value: 0,
          },),
        ],);
      },),);
    },
  );
  /**
   The bytes of the whole turn.
   */
  const bytes = Buffer.concat(records,);
  return Array.from(
    { length: Math.ceil(bytes.length / CHUNK_BYTES,), },
    function chunkAt(
      _unused,
      index,
    ): Buffer {
      return bytes.subarray(
        index * CHUNK_BYTES,
        (index + 1) * CHUNK_BYTES,
      );
    },
  );
}

//endregion The records a keyboard sends

//region The two sides

/**
 Milliseconds of processor time this thread has used.

 @returns user and system time together

 @example
 ```ts
 const startedAt = threadMilliseconds();
 ```
 */
function threadMilliseconds(): number {
  /**
   This thread's use in microseconds.
   */
  const usage = process.threadCpuUsage();
  return (usage.user + usage.system) / 1_000;
}

/**
 The least a reader of evdev records does: puts records together across reads and reads their three fields.

 @param stream - device reads

 @returns how many key records it saw

 @example
 ```ts
 await standInReader(Readable.from(reads,),);
 ```
 */
async function standInReader(stream: Readable,): Promise<number> {
  /**
   Record being put together and how much of it there is.
   */
  const held = {
    record: Buffer.alloc(EVENT_SIZE,),
    filled: 0,
    keys: 0,
  };
  for await (const read of stream) {
    /**
     Bytes of this read.
     */
    const chunk = read as Buffer;
    for (let offset = 0; offset < chunk.length;) {
      /**
       Bytes copied into the record on this step.
       */
      const copied = Math.min(
        EVENT_SIZE - held.filled,
        chunk.length - offset,
      );
      chunk.copy(
        held.record,
        held.filled,
        offset,
        offset + copied,
      );
      held.filled += copied;
      offset += copied;
      if (held.filled !== EVENT_SIZE)
        continue;
      held.filled = 0;
      if (held.record
        .readUInt16LE(TYPE_OFFSET,) === EV_KEY) {
        /**
         Code of the key, read as any reader must to act on it.
         */
        const code = held.record
          .readUInt16LE(CODE_OFFSET,);
        /**
         Whether it was pressed or released.
         */
        const value = held.record
          .readInt32LE(VALUE_OFFSET,);
        if ((code + value) >= 0)
          held.keys += 1;
      }
    }
  }
  return held.keys;
}

//endregion The two sides

/**
 Most processor time the daemon's monitor may take, as a multiple of the reader that only reads, timed in turns.

 One and a half times the highest measured ratio, rounded up to a half.
 Measured 2026-12-24 (Linux workstation, Node 26.15.1, load average 55 to 90 on 30 threads): 1.25 to 1.62
 over seventeen runs of five turns each, fourteen of this file alone and three through this package's test task.
 */
const MOST_TIMES_ONLY_READING = 2.5;

await describe({
  name: 'how fast a key is read',
  concurrency: 1,
  children: [
    it({
      name: `reads keys within ${String(MOST_TIMES_ONLY_READING,)} times the processor time of only reading them`,
      fn: async () => {
        /**
         Reads of one turn, shared by every turn.
         */
        const reads = keyboardReads();
        /**
         Double taps the monitor saw in its turns.
         */
        const taps = { seen: 0, };
        await expectWithinTimesOfControl({
          what: 'the processor time of the monitor reading keys',
          mostTimes: MOST_TIMES_ONLY_READING,
          subject: async function monitorReads() {
            /**
             When this turn started.
             */
            const startedAt = threadMilliseconds();
            /**
             The daemon's monitor on a stand-in device.
             */
            const monitor = await startEvdevMonitor({
              devicePath: '/dev/input/event-memory',
              onDoubleShift: function countTaps() {
                taps.seen += 1;
              },
              openDevice: async function openMemory() {
                return {
                  stream: Readable.from(reads,),
                  close: async function closeMemory() {
                    await Promise.resolve();
                  },
                };
              },
            },);
            await monitor.settled;
            return threadMilliseconds() - startedAt;
          },
          control: async function onlyRead() {
            /**
             When this turn started.
             */
            const startedAt = threadMilliseconds();
            await standInReader(Readable.from(reads,),);
            return threadMilliseconds() - startedAt;
          },
        },);
        // A monitor that skipped the keys would be quick and prove nothing.
        expect(taps.seen,).toBeGreaterThan(0,);
      },
      timeout: 300_000,
    },),
  ],
},);
