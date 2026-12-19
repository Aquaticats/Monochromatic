/**
 Tests for the shared AVIF concurrency gate and host slot sizing.

 @module
 */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import {
  createConcurrencyGate,
  defaultAvifConcurrency,
  MEM_AVAILABLE_MISSING,
  MEMORY_PER_SLOT_BYTES,
  parseMemAvailableBytes,
} from './avif-concurrency-limit.ts';

await describe({
  name: 'avif-concurrency-limit',
  children: [
    describe({
      name: parseMemAvailableBytes.name,
      children: [
        it({
          name: 'parses MemAvailable in kibibytes and returns MEM_AVAILABLE_MISSING for missing or malformed lines',
          fn: async () => {
            expect(parseMemAvailableBytes('MemTotal: 100 kB\nMemAvailable:\t 2048 kB\n',),).toBe(2_048 * 1_024,);
            expect(parseMemAvailableBytes('MemTotal: 100 kB\n',),).toBe(MEM_AVAILABLE_MISSING,);
            expect(parseMemAvailableBytes('MemAvailable: nope kB\n',),).toBe(MEM_AVAILABLE_MISSING,);
            expect(parseMemAvailableBytes('MemAvailable: 100 MB\n',),).toBe(MEM_AVAILABLE_MISSING,);
          },
        },),
      ],
    },),
    describe({
      name: defaultAvifConcurrency.name,
      children: [
        it({
          name: 'caps slots by the tighter of CPU count and memory budget',
          fn: async () => {
            expect(defaultAvifConcurrency({
              availableMemoryBytes: MEMORY_PER_SLOT_BYTES * 12,
              cpuCount: 8,
            },),).toBe(8,);
            expect(defaultAvifConcurrency({
              availableMemoryBytes: MEMORY_PER_SLOT_BYTES * 3,
              cpuCount: 32,
            },),).toBe(3,);
          },
        },),
        it({
          name: 'always returns at least one slot even under low available memory',
          fn: async () => {
            expect(defaultAvifConcurrency({
              availableMemoryBytes: MEMORY_PER_SLOT_BYTES / 2,
              cpuCount: 16,
            },),).toBe(1,);
          },
        },),
      ],
    },),
    describe({
      name: createConcurrencyGate.name,
      children: [
        it({
          name: 'refuses a non-positive or non-integer concurrency limit',
          fn: async () => {
            expect(function zero() {
              createConcurrencyGate(0,);
            },).toThrow('positive integer',);
            expect(function fractional() {
              createConcurrencyGate(1.5,);
            },).toThrow('positive integer',);
          },
        },),
        it({
          name: 'enforces the cap, starts queued work in FIFO order and releases slots after errors',
          fn: async () => {
            const runLimited = createConcurrencyGate(2,);
            let active = 0;
            let peak = 0;
            const started: string[] = [];
            const results = await Promise.allSettled([
              runLimited(async () => {
                started.push('first',);
                active += 1;
                peak = Math.max(peak, active,);
                await new Promise<void>(function tick(resolve,) {
                  setImmediate(resolve,);
                },);
                active -= 1;
                throw new Error('boom',);
              },),
              runLimited(async () => {
                started.push('second',);
                active += 1;
                peak = Math.max(peak, active,);
                await new Promise<void>(function tick(resolve,) {
                  setImmediate(resolve,);
                },);
                active -= 1;
                return 'second-ok';
              },),
              runLimited(async () => {
                started.push('third',);
                active += 1;
                peak = Math.max(peak, active,);
                await new Promise<void>(function tick(resolve,) {
                  setImmediate(resolve,);
                },);
                active -= 1;
                return 'third-ok';
              },),
            ],);
            expect(peak,).toBe(2,);
            expect(started,).toEqual(['first', 'second', 'third',],);
            expect(results[0]?.status,).toBe('rejected',);
            expect(results[1]?.status,).toBe('fulfilled',);
            expect(results[2]?.status,).toBe('fulfilled',);
          },
        },),
      ],
    },),
  ],
},);
