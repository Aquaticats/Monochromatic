/**
 How many `aws` calls a line starts at once from the memory left and the
 processor allowance, and when a line reads its places again.

 @module
 */

import { setImmediate as eventLoopTurn, } from 'node:timers/promises';

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import {
  awsCallsAtOnce,
  AWS_CALL_MEMORY_BYTES,
  createCallLine,
} from '../../../dist/final/node/index.mjs';

await describe({
  name: '',
  children: [
    //region Sizing one line

    describe({
      name: awsCallsAtOnce.name,
      children: [
        it({
          name: 'gives few calls at once when little memory is left',
          fn: async () => {
            expect(awsCallsAtOnce({
              availableBytes: 4 * AWS_CALL_MEMORY_BYTES,
              processors: 8,
            },),).toBe(2,);
          },
        },),
        it({
          name: 'takes at most half of the memory left for its programs',
          fn: async () => {
            expect(awsCallsAtOnce({
              availableBytes: 10 * AWS_CALL_MEMORY_BYTES,
              processors: 16,
            },),).toBe(5,);
          },
        },),
        it({
          name: 'gives one call per processor when no memory limit is met',
          fn: async () => {
            expect(awsCallsAtOnce({
              availableBytes: 1_024 * AWS_CALL_MEMORY_BYTES,
              processors: 8,
            },),).toBe(8,);
          },
        },),
        it({
          name: 'still gives one call when less than one call fits',
          fn: async () => {
            expect(awsCallsAtOnce({
              availableBytes: AWS_CALL_MEMORY_BYTES / 4,
              processors: 8,
            },),).toBe(1,);
          },
        },),
        it({
          name: 'caps calls at the processors the quota allows',
          fn: async () => {
            expect(awsCallsAtOnce({
              availableBytes: 1_024 * AWS_CALL_MEMORY_BYTES,
              processors: 2,
            },),).toBe(2,);
          },
        },),
      ],
    },),

    //endregion Sizing one line

    //region Reading places again

    describe({
      name: createCallLine.name,
      children: [
        it({
          name: 'reads places when a call joins an empty line and reuses them until it drains',
          fn: async () => {
            /**
             Places each read answers.
             */
            const answers = [1, 2,];
            /**
             Times the reader ran.
             */
            const readState = { reads: 0, };
            /**
             Calls holding inside the line, by label.
             */
            const ends = new Map<string, () => void>();
            /**
             Call labels in the order they started.
             */
            const started: string[] = [];
            /**
             Line with a fresh read each time it is empty.
             */
            const inLine = createCallLine(async function places(): Promise<number> {
              /**
               Answer of this read.
               */
              const answer = answers[readState.reads] ?? 1;
              readState.reads += 1;
              return answer;
            },);
            /**
             Runs one call that holds until its end is released.
             */
            async function held(label: string,): Promise<string> {
              return await inLine(async function work(): Promise<string> {
                started.push(label,);
                await new Promise<void>(function hold(resolve,) {
                  ends.set(label, resolve,);
                },);
                return label;
              },);
            }
            /**
             First call, which starts alone on the one-place line.
             */
            const first = held('first',);
            await eventLoopTurn();
            expect(started,).toEqual(['first',],);
            expect(readState.reads,).toBe(1,);
            /**
             Second call joining while the line is busy, which waits without a read.
             */
            const second = held('second',);
            await eventLoopTurn();
            expect(started,).toEqual(['first',],);
            expect(readState.reads,).toBe(1,);
            ends.get('first',)?.();
            await eventLoopTurn();
            expect(started,).toEqual(['first', 'second',],);
            expect(readState.reads,).toBe(1,);
            ends.get('second',)?.();
            expect(await Promise.all([first, second,],),).toEqual(['first', 'second',],);
            await eventLoopTurn();
            /**
             Two calls after the line drained, which read two places and start together.
             */
            const third = held('third',);
            const fourth = held('fourth',);
            await eventLoopTurn();
            expect(started,).toEqual(['first', 'second', 'third', 'fourth',],);
            expect(readState.reads,).toBe(2,);
            ends.get('third',)?.();
            ends.get('fourth',)?.();
            expect(await Promise.all([third, fourth,],),).toEqual(['third', 'fourth',],);
          },
        },),
      ],
    },),

    //endregion Reading places again
  ],
},);
