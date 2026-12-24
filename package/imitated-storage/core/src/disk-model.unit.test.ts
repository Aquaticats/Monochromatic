/**
 Tests for what one request costs on each imitated disk.

 @module
 */

import {
  describe,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import {
  DISK_MODELS,
  type DiskState,
  SLEEP_AFTER_MS,
  SPIN_UP_MS,
} from './disk-model.ts';

/**
 A read of one block at a place.

 @param offset - first byte
 @returns the request
 */
function readAt(offset: number,): { kind: 'read'; offset: number; length: number; } {
  return { kind: 'read', offset, length: 4_096, };
}

/**
 A disk whose head stands at byte zero.

 @returns a fresh state
 */
function fresh(): DiskState {
  return { head: 0, lastEndMs: 0, writes: 0, };
}

await describe({
  name: 'DISK_MODELS',
  children: [
    it({
      name: 'a hard disk charges a jump far more than the next request in order',
      fn: async ({ expect, }) => {
        /**
         The hard disk.
         */
        const disk = DISK_MODELS['hard-disk'];
        /**
         The next request in order.
         */
        const next = disk.cost(readAt(0,), fresh(), 0,);
        /**
         A request a gibibyte away.
         */
        const far = disk.cost(readAt(1 << 30,), fresh(), 0,);
        expect(next,).toBeLessThan(1,);
        expect(far,).toBeGreaterThan(next + 10,);
      },
    },),
    it({
      name: 'a sleeping disk charges the spin up only after it stood idle',
      fn: async ({ expect, }) => {
        /**
         The sleeping disk.
         */
        const disk = DISK_MODELS['sleeping-disk'];
        /**
         Cost right after a request.
         */
        const awake = disk.cost(readAt(0,), fresh(), 1,);
        expect(disk.cost(readAt(0,), fresh(), SLEEP_AFTER_MS + 1,),).toBeCloseTo(awake + SPIN_UP_MS, 6,);
      },
    },),
    it({
      name: 'a card stalls on a flush and on every thirty-second write',
      fn: async ({ expect, }) => {
        /**
         The card.
         */
        const disk = DISK_MODELS.card;
        /**
         Writes counted across requests.
         */
        const state = fresh();
        /**
         Cost of each of thirty-two writes.
         */
        const costs = Array.from({ length: 32, }, function write(): number {
          return disk.cost({ kind: 'write', offset: 0, length: 4_096, }, state, 0,);
        },);
        expect(costs.filter(function slow(cost,): boolean {
          return cost > 100;
        },).length,).toBe(1,);
        expect(disk.cost({ kind: 'flush', offset: 0, length: 0, }, state, 0,),).toBeGreaterThan(100,);
      },
    },),
  ],
},);
