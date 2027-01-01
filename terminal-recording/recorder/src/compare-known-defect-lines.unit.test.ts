/**
 Tests for scenario-declared lines that belong to a known defect which comes
 and goes, including every order and presence the wg-quicker writers can
 produce for the `up` and `down` recordings.
 */

import { describe, expect, it, } from '@monochromatic-dev/test-harness-core/ts';
import { compareCasts, } from '../dist/final/node/index.mjs';

/**
 Start notice printed by the root child while the logger verifies.
 */
const NOTICE =
  'Config for wg0.conf has no ExemptMark; Ghostty, Steam, Helium, Pale Moon, Firefox, Firefox Nightly, ChatGPT, Interpreter, Qure, OdyTTY and Pi will use the tunnel.';

/**
 Logger fallback notice both the parent and the privileged child print.
 */
const FALLBACK =
  'logger file sink: No ancestor node_modules directory was found; using fallback "/home/recorder/.local/state/monochromatic/log"';

/**
 Masked form of the logger append error the non-root parent prints.
 */
const ERROR =
  "logger internal error: file sink batch append failed: EACCES: permission denied, open '/home/recorder/.local/state/monochromatic/log/<log-file>'";

/**
 Bracketed-paste end and carriage return attached to the first racing line.
 */
const FIRST_LINE_PREFIX = '\u001B[?2004l\r';

/**
 Declared unordered lines of the wg-quicker recordings.
 */
const UNORDERED_LINES = [NOTICE, FALLBACK,] as const;

/**
 Known-defect declaration for the `up` recording.
 */
const UP_DEFECT_LINES = [{ issue: 7_184, text: ERROR, maxOccurrences: 1, },] as const;

/**
 Known-defect declaration for the `down` recording.
 */
const DOWN_DEFECT_LINES = [{ issue: 7_184, text: ERROR, maxOccurrences: 2, },] as const;

/**
 Baseline racing lines of the `up` recording with both fallbacks and error.
 */
const UP_BASE = [NOTICE, FALLBACK, FALLBACK, ERROR,] as const;

/**
 Baseline racing lines after the `up` invocation inside `down`.
 */
const DOWN_FIRST_BASE = [NOTICE, FALLBACK, FALLBACK, ERROR,] as const;

/**
 Baseline racing lines after the `down` invocation.
 */
const DOWN_SECOND_BASE = [FALLBACK, FALLBACK, ERROR,] as const;

/**
 Builds a minimal asciicast-v3 text carrying one output event.

 @param output - recorded output text

 @returns cast text

 @example
 ```ts
 const cast = castText('first\n');
 ```
 */
function castText(output: string,): string {
  /**
   Asciicast-v3 header matching the other recorder fixture casts.
   */
  const header = {
    version: 3,
    term: { cols: 110, rows: 36, type: 'xterm-256color', },
    timestamp: 100,
    command: '/bin/bash --noprofile --rcfile /recording/input/recording-bashrc -i',
    title: 'Known defect fixture',
    env: {
      USER: 'recorder',
      SHELL: '/bin/bash',
      TERM: 'xterm-256color',
      RECORDING_IMAGE:
        'localhost/monochromatic/terminal-recording:latest@sha256:0000000000000000000000000000000000000000000000000000000000000000',
    },
  };
  return [
    JSON.stringify(header,),
    JSON.stringify([0.01, 'o', output,],),
    JSON.stringify([0.02, 'x', '0',],),
  ].join('\n',);
}

/**
 Prepends the terminal control prefix to the first line of a gap.

 @param gap - racing lines in order

 @returns the lines with the prefix on the first line

 @example
 ```ts
 const lines = prefixedGap(['first', 'second']);
 ```
 */
function prefixedGap(gap: readonly string[],): readonly string[] {
  return gap.map(function prefixFirst(line, index,): string {
    return (index === 0) ? `${FIRST_LINE_PREFIX}${line}` : line;
  },);
}

/**
 Builds recorded output for the `up` invocation's racing gap.

 @param gap - racing lines in order

 @returns complete recorded output text

 @example
 ```ts
 const output = upOutput([NOTICE, FALLBACK, FALLBACK]);
 ```
 */
function upOutput(gap: readonly string[],): string {
  return `${[
    'recorder@recording:~$ wg-quicker up wg0.conf\r',
    ...prefixedGap(gap,),
    'recorder@recording:~$ wg show wg0\r',
  ].join('\n',)}\n`;
}

/**
 Builds recorded output for both racing gaps of the `down` scenario.

 @param firstGap - racing lines after the `up` invocation

 @param secondGap - racing lines after the `down` invocation

 @returns complete recorded output text

 @example
 ```ts
 const output = downOutput([NOTICE, FALLBACK, FALLBACK], [FALLBACK, FALLBACK]);
 ```
 */
function downOutput(firstGap: readonly string[], secondGap: readonly string[],): string {
  return `${[
    'recorder@recording:~$ wg-quicker up wg0.conf\r',
    ...prefixedGap(firstGap,),
    'recorder@recording:~$ wg-quicker down wg0.conf\r',
    ...prefixedGap(secondGap,),
    'recorder@recording:~$ ip -4 rule show\r',
  ].join('\n',)}\n`;
}

/**
 Compares a replayed `up` gap with the committed baseline.

 @param rightGap - replayed racing lines

 @returns comparison result

 @example
 ```ts
 const result = compareUpGap([NOTICE, FALLBACK, FALLBACK]);
 ```
 */
function compareUpGap(rightGap: readonly string[],) {
  return compareCasts({
    left: castText(upOutput(UP_BASE,),),
    right: castText(upOutput(rightGap,),),
    unorderedLines: UNORDERED_LINES,
    knownDefectLines: UP_DEFECT_LINES,
  },);
}

/**
 Compares replayed `down` gaps with the committed baseline.

 @param firstGap - replayed lines after the up invocation

 @param secondGap - replayed lines after the down invocation

 @returns comparison result

 @example
 ```ts
 const result = compareDownGaps(DOWN_FIRST_BASE, DOWN_SECOND_BASE);
 ```
 */
function compareDownGaps(
  firstGap: readonly string[],
  secondGap: readonly string[],
) {
  return compareCasts({
    left: castText(downOutput(DOWN_FIRST_BASE, DOWN_SECOND_BASE,),),
    right: castText(downOutput(firstGap, secondGap,),),
    unorderedLines: UNORDERED_LINES,
    knownDefectLines: DOWN_DEFECT_LINES,
  },);
}

/**
 Produces every distinct ordering of a multiset of lines.

 @param lines - lines to order, including repeated lines

 @returns unique orderings

 @example
 ```ts
 const orders = uniquePermutations(['a', 'a', 'b']);
 ```
 */
function uniquePermutations(lines: readonly string[],): readonly (readonly string[])[] {
  /**
   Permutations accumulated for each input line, kept in one object to avoid a
   function-root `let`.
   */
  const collected: { current: string[][]; } = { current: [[]], };
  for (const line of lines) {
    /**
     Distinct orderings after placing this line.
     */
    const next = new Map<string, string[]>();
    for (const prefix of collected.current) {
      for (let position = 0; position <= prefix.length; position += 1) {
        /**
         Ordering with the line inserted at this position.
         */
        const candidate = [...prefix.slice(0, position,), line, ...prefix.slice(position,),];
        next.set(candidate.join('\u0000',), candidate,);
      }
    }
    collected.current = [...next.values(),];
  }
  return collected.current;
}

/**
 Maps racing lines to add a trailing carriage return where a mask bit is set.

 @param lines - lines without trailing carriage returns

 @param mask - bit mask choosing carriage returns by line position

 @returns lines with selected carriage returns

 @example
 ```ts
 const lines = withCarriageReturns(['first', 'second'], 1);
 ```
 */
function withCarriageReturns(lines: readonly string[], mask: number,): readonly string[] {
  return lines.map(function endingAt(line, index,): string {
    return ((mask >> index) & 1) === 1 ? `${line}\r` : line;
  },);
}

await describe({
  name: '',
  children: [
    describe({
      name: compareCasts.name,
      children: [
        it({
          name: 'accepts every order and presence the up writers can produce',
          fn: async () => {
            /**
             Orders without and with the optional append error.
             */
            const variants = [
              ...uniquePermutations([NOTICE, FALLBACK, FALLBACK,],),
              ...uniquePermutations(UP_BASE,),
            ];
            /**
             Number of orders where the append error is absent.
             */
            const absent = { count: 0, };
            for (const gap of variants) {
              /**
               Comparison of the committed baseline with this order.
               */
              const result = compareUpGap(gap,);
              expect(result.equal,).toBe(true,);
              if (gap.includes(ERROR,)) {
                expect(result.absentDefectLines,).toEqual([],);
              }
              else {
                absent.count += 1;
                expect(result.absentDefectLines,).toEqual([{
                  issue: 7_184,
                  text: ERROR,
                  maxOccurrences: 1,
                  presentInLeft: 1,
                  presentInRight: 0,
                  absentOccurrences: 1,
                },],);
              }
            }
            expect(variants,).toHaveLength(15,);
            expect(absent.count,).toBe(3,);
          },
        },),
        it({
          name: 'accepts every order and presence the down writers can produce',
          fn: async () => {
            /**
             Orders after the up invocation, with or without its error.
             */
            const firstVariants = [
              ...uniquePermutations([NOTICE, FALLBACK, FALLBACK,],),
              ...uniquePermutations(DOWN_FIRST_BASE,),
            ];
            /**
             Orders after the down invocation, with or without its error.
             */
            const secondVariants = [
              ...uniquePermutations([FALLBACK, FALLBACK,],),
              ...uniquePermutations(DOWN_SECOND_BASE,),
            ];
            /**
             Counts of compared pairs and absent-error pairs.
             */
            const counts = { compared: 0, absent: 0, };
            for (const firstGap of firstVariants) {
              for (const secondGap of secondVariants) {
                /**
                 Comparison of the committed baseline with these two orders.
                 */
                const result = compareDownGaps(firstGap, secondGap,);
                expect(result.equal,).toBe(true,);
                counts.compared += 1;
                /**
                 Append errors present in this pair of gaps.
                 */
                const present = (firstGap.includes(ERROR,) ? 1 : 0)
                  + (secondGap.includes(ERROR,) ? 1 : 0);
                if (present === 2) {
                  expect(result.absentDefectLines,).toEqual([],);
                }
                else {
                  counts.absent += 1;
                  expect(result.absentDefectLines,).toEqual([{
                    issue: 7_184,
                    text: ERROR,
                    maxOccurrences: 2,
                    presentInLeft: 2,
                    presentInRight: present,
                    absentOccurrences: 2 - present,
                  },],);
                }
              }
            }
            expect(counts.compared,).toBe(60,);
            expect(counts.absent,).toBe(24,);
          },
        },),
        it({
          name: 'accepts either line ending on every racing up and down line',
          fn: async () => {
            for (let mask = 0; mask < (1 << UP_BASE.length); mask += 1) {
              expect(compareUpGap(withCarriageReturns(UP_BASE, mask,),).equal,).toBe(true,);
            }
            for (let firstMask = 0; firstMask < (1 << DOWN_FIRST_BASE.length); firstMask += 1) {
              for (let secondMask = 0;
                secondMask < (1 << DOWN_SECOND_BASE.length);
                secondMask += 1) {
                /**
                 Comparison with this pair of line-ending masks.
                 */
                const result = compareDownGaps(
                  withCarriageReturns(DOWN_FIRST_BASE, firstMask,),
                  withCarriageReturns(DOWN_SECOND_BASE, secondMask,),
                );
                expect(result.equal,).toBe(true,);
              }
            }
          },
        },),
        it({
          name: 'still reports an undeclared missing, extra, changed or moved defect line',
          fn: async () => {
            /**
             Missing defect line without its declaration.
             */
            const undeclared = compareCasts({
              left: castText(upOutput(UP_BASE,),),
              right: castText(upOutput([NOTICE, FALLBACK, FALLBACK,],),),
              unorderedLines: UNORDERED_LINES,
            },);
            expect(undeclared.equal,).toBe(false,);
            expect(undeclared.differences[0],).toMatchObject({
              region: 'session',
              line: 5,
              left: ERROR,
            },);
            /**
             More defect lines than the declaration allows.
             */
            const extra = compareUpGap([NOTICE, FALLBACK, FALLBACK, ERROR, ERROR,],);
            expect(extra.equal,).toBe(false,);
            expect(extra.differences[0],).toMatchObject({
              region: 'session',
              right: ERROR,
            },);
            /**
             Defect line whose text changed.
             */
            const changed = compareUpGap([
              NOTICE,
              FALLBACK,
              FALLBACK,
              `${ERROR} changed`,
            ],);
            expect(changed.equal,).toBe(false,);
            /**
             Down pair with both defect lines placed in the first gap.
             */
            const moved = compareDownGaps(
              [NOTICE, FALLBACK, FALLBACK, ERROR, ERROR,],
              [FALLBACK, FALLBACK,],
            );
            expect(moved.equal,).toBe(false,);
            /**
             Missing defect line beside a missing fallback line.
             */
            const missingFallback = compareUpGap([NOTICE, FALLBACK,],);
            expect(missingFallback.equal,).toBe(false,);
            expect(missingFallback.differences[0],).toMatchObject({
              region: 'session',
              left: FALLBACK,
            },);
          },
        },),
      ],
    },),
  ],
},);
