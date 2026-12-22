/**
 Tests for known-defect text that can land inside another writer's line,
 including the line break it adds, compared with the same text on its own line.
 */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import {
  compareCasts,
} from '../dist/final/node/index.mjs';

/**
 Logger fallback notice from issue 7174 as it appears after masks.
 */
const NOTICE =
  'logger file sink: No ancestor node_modules directory was found; using fallback "/home/recorder/.local/state/monochromatic/log"';

/**
 Declaration allowing one embedded occurrence of the logger notice.
 */
const EMBEDDED_NOTICE = [
  {
    issue: 7_174,
    text: NOTICE,
    maxOccurrences: 1,
    embedded: true,
  },
] as const;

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
   Header shared by the comparison fixtures.
   */
  const header = {
    version: 3,
    term: {
      cols: 100,
      rows: 20,
      type: 'xterm-256color',
    },
    timestamp: 100,
    command: '/bin/bash --noprofile --rcfile /recording/input/recording-bashrc -i',
    title: 'Embedded defect fixture',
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
 Prompt text whose cursor positioning ends before the notice is written.
 */
const PROMPT_LINE =
  '\u001B[?2004l\r\u001B[34m?\u001B[39m Select findings\r\n\u001B[1m↑↓\u001B[22m\u001B[?25l\u001B[57G';

/**
 Prompt with the notice appended inside its line before the redraw.
 */
const NOTICE_EMBEDDED = `${PROMPT_LINE}${NOTICE}\r\n\u001B[2K\u001B[1A\u001B[G\u001B[32m✔\u001B[39m Select findings\r\n`;

/**
 Same prompt with the notice on its own line before the prompt renders.
 */
const NOTICE_SEPARATE = `\u001B[?2004l\r${NOTICE}\r\n\u001B[34m?\u001B[39m Select findings\r\n\u001B[1m↑↓\u001B[22m\u001B[?25l\u001B[57G\u001B[2K\u001B[1A\u001B[G\u001B[32m✔\u001B[39m Select findings\r\n`;

await describe({
  name: '',
  children: [
    describe({
      name: compareCasts.name,
      children: [
        it({
          name: 'matches an embedded known-defect line with the same line on its own line',
          fn: async () => {
            /**
             Comparison after removing the notice and the line break it adds.
             */
            const result = compareCasts({
              left: castText(NOTICE_EMBEDDED,),
              right: castText(NOTICE_SEPARATE,),
              knownDefectLines: EMBEDDED_NOTICE,
            },);
            expect(result.equal,).toBe(true,);
            expect(result.absentDefectLines,).toEqual([],);
          },
        },),
        it({
          name: 'reports the moved notice when the scenario declares no embedded defect',
          fn: async () => {
            /**
             Comparison without the embedded declaration.
             */
            const result = compareCasts({
              left: castText(NOTICE_EMBEDDED,),
              right: castText(NOTICE_SEPARATE,),
            },);
            expect(result.equal,).toBe(false,);
          },
        },),
        it({
          name: 'reports a second occurrence beyond the declared maximum',
          fn: async () => {
            /**
             Cast repeating the notice in the same session.
             */
            const repeated = castText(`${NOTICE_EMBEDDED}${NOTICE}\r\n`,);
            /**
             Comparison holding one extra occurrence on the left.
             */
            const result = compareCasts({
              left: repeated,
              right: castText(NOTICE_EMBEDDED,),
              knownDefectLines: EMBEDDED_NOTICE,
            },);
            expect(result.equal,).toBe(false,);
            expect(result.differences[0],).toMatchObject({
              region: 'session',
              left: NOTICE,
            },);
          },
        },),
        it({
          name: 'reports an absent embedded occurrence as a match with a note',
          fn: async () => {
            /**
             Notice without the trailing line break on the left only.
             */
            const result = compareCasts({
              left: castText(NOTICE_EMBEDDED,),
              right: castText(PROMPT_LINE.replace(
                '\u001B[57G',
                '\u001B[57G\u001B[2K\u001B[1A\u001B[G\u001B[32m✔\u001B[39m Select findings\r\n',
              ),),
              knownDefectLines: EMBEDDED_NOTICE,
            },);
            expect(result.equal,).toBe(true,);
            expect(result.absentDefectLines,).toEqual([
              {
                issue: 7_174,
                text: NOTICE,
                maxOccurrences: 1,
                presentInLeft: 1,
                presentInRight: 0,
                absentOccurrences: 1,
              },
            ],);
          },
        },),
        it({
          name: 'still reports a changed session line after the notice is removed',
          fn: async () => {
            /**
             Right side with a different final prompt text.
             */
            const changed = castText(NOTICE_SEPARATE.replace(
              '✔\u001B[39m Select findings',
              '✔\u001B[39m Different findings',
            ),);
            /**
             Comparison whose non-defect change must remain visible.
             */
            const result = compareCasts({
              left: castText(NOTICE_EMBEDDED,),
              right: changed,
              knownDefectLines: EMBEDDED_NOTICE,
            },);
            expect(result.equal,).toBe(false,);
            expect(result.differences[0],).toMatchObject({
              region: 'session',
            },);
          },
        },),
      ],
    },),
  ],
},);
