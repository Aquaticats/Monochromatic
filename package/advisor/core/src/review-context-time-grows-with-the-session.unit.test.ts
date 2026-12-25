/**
 Time to build what a reviewer is sent grows with the session, not with its
 square.

 Every review turns the whole session into text before anything is asked, so
 each timing runs one shape at two sizes in turns on this thread's processor
 time and checks the ratio of the two, never an absolute time. Work in
 proportion to the session measures near 2 and work in proportion to its square
 near 4. The transcript port is the pi adapter's own, so its conversion is part
 of what is timed, as in a real review.

 @module
 */

import type { SessionEntry, } from '@earendil-works/pi-coding-agent';
import {
  describe,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import { expectLinearTimeGrowth, } from '@monochromatic-dev/test-harness-core-expect/ts';

import {
  ADVISOR_TOOL_NAME,
  buildAdvisorContext,
  DEFAULT_CONFIG,
  firstAdvisoryLine,
} from '../dist/final/node/index.mjs';
import { testAdvisorTranscriptSerialization, } from './transcript-test-fixture.ts';

//region Bound

/**
 Time ratio per doubling that separates the two growths. Ten runs of this file
 on 2026-12-24, on a 30-thread host whose load average was 43 to 77, measured
 1.78 to 2.42. The same shapes measured 3.42 and more when their code took the
 square of the input.
 */
const MAX_GROWTH_PER_DOUBLING = 3;

/**
 Time every entry of the built session carries.
 */
const TIMESTAMP = '2026-01-01T00:00:00.000Z';

//endregion Bound

/**
 One exchange of a session: a question, an answer that calls a tool, and the
 tool's result.

 @param turn - Position of the exchange

 @returns Its three entries in session order
 */
function exchange(turn: number,): SessionEntry[] {
  /**
   Position as the text every identifier of the exchange ends with.
   */
  const id = String(turn,);
  return [
    {
      type: 'message',
      id: `question-${id}`,
      parentId: null,
      timestamp: TIMESTAMP,
      message: {
        role: 'user',
        content: `question ${id}`,
        timestamp: 0,
      },
    },
    {
      type: 'message',
      id: `answer-${id}`,
      parentId: null,
      timestamp: TIMESTAMP,
      message: {
        role: 'assistant',
        content: [
          {
            type: 'text',
            text: `answer ${id}`,
          },
          {
            type: 'toolCall',
            id: `call-${id}`,
            name: 'bash',
            arguments: { command: `ls ${id}`, },
          },
        ],
        api: 'faux',
        provider: 'faux-provider',
        model: 'worker',
        usage: {
          input: 0,
          output: 0,
          cacheRead: 0,
          cacheWrite: 0,
          totalTokens: 0,
          cost: {
            input: 0,
            output: 0,
            cacheRead: 0,
            cacheWrite: 0,
            total: 0,
          },
        },
        stopReason: 'toolUse',
        timestamp: 0,
      },
    },
    {
      type: 'message',
      id: `result-${id}`,
      parentId: null,
      timestamp: TIMESTAMP,
      message: {
        role: 'toolResult',
        toolCallId: `call-${id}`,
        toolName: (turn % 2) === 0 ? ADVISOR_TOOL_NAME : 'bash',
        content: [
          {
            type: 'text',
            text: `result ${id}`,
          },
        ],
        isError: false,
        timestamp: 0,
      },
    },
  ];
}

/**
 Times one shape at two sizes, fails when the time grows faster than the
 input, and prints what was measured.

 @param shape - What the shape is, for the printed line

 @param grow - Input at a given size

 @param run - Work under test

 @param size - Size of the smaller input
 */
function expectGrowsWithInput<const Input,>({
  shape,
  grow,
  run,
  size,
}: {
  readonly shape: string;
  readonly grow: (size: number,) => Input;
  readonly run: (input: Input,) => unknown;
  readonly size: number;
},): void {
  /**
   Inputs already made, by size: making one anew for every round leaves its
   collection to land on a timed call.
   */
  const made = new Map<number, Input>();
  /**
   Timings of the two sizes.
   */
  const {
    base,
    doubled,
    ratio,
  } = expectLinearTimeGrowth({
    grow: (wanted,) => {
      /**
       Input of this size, made on the first round that asks.
       */
      const input = made.get(wanted,) ?? grow(wanted,);
      made.set(
        wanted,
        input,
      );
      return input;
    },
    run,
    size,
    maxRatio: MAX_GROWTH_PER_DOUBLING,
  },);
  console.log(
    `${shape}: size ${String(base.size,)} best ${base.bestMs.toFixed(1,)} ms, size ${
      String(doubled.size,)
    } best ${doubled.bestMs.toFixed(1,)} ms, ratio ${ratio.toFixed(2,)}`,
  );
}

await describe({
  name: '',
  concurrency: 1,
  children: [
    it({
      name: 'builds the context of a long session in time that grows with it',
      fn: async () => {
        // Very many exchanges with earlier reviews left out and half the room
        // needed: every entry is filtered, converted, serialized and then cut,
        // and adding each to the list built so far by copying it would take
        // the square of the session.
        expectGrowsWithInput({
          shape: 'session',
          grow: (turns,) =>
            Array.from(
              { length: turns, },
              function exchangeAt(_unused, turn,) {
                return exchange(turn,);
              },
            )
              .flat(),
          run: (branch,) =>
            buildAdvisorContext({
              branch,
              transcript: testAdvisorTranscriptSerialization,
              config: {
                ...DEFAULT_CONFIG,
                includePriorAdvisorResults: false,
                source: {
                  globalPath: '/fixture/global.json',
                  projectPath: '/fixture/project.json',
                  globalLoaded: false,
                  projectLoaded: false,
                },
              },
              advisorSystemPrompt: 'review carefully',
              maxContextChars: branch.length * 8,
            },),
          size: 8_000,
        },);
      },
    },),

    it({
      name: 'finds the first line of long advice in time that grows with it',
      fn: async () => {
        // Advice that is almost all headings, so the line shown is at its end
        // and every line before it is read.
        expectGrowsWithInput({
          shape: 'first line',
          grow: (headings,) => `${'## a heading\n'.repeat(headings,)}the advice itself`,
          run: firstAdvisoryLine,
          size: 100_000,
        },);
      },
    },),
  ],
},);
