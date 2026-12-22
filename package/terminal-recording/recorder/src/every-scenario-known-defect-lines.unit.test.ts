/**
 Tests for the recorder's known-defect line that holds for every scenario:
 the logger file sink notice of issue 7174 moving around the program output.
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
 Real logger fallback notice of issue 7174.
 */
const NOTICE =
  'logger file sink: No ancestor node_modules directory was found; using fallback "/home/recorder/.local/state/monochromatic/log"';

/**
 Bracketed-paste end and carriage return attached to the first line after a
 command.
 */
const FIRST_LINE_PREFIX = '\u001B[?2004l\r';

/**
 Recorded command line before the program output.
 */
const COMMAND = 'recorder@recording:~$ git-clone-size --color=never .\r';

/**
 First program output line of the committed cast.
 */
const FIRST_OUTPUT =
  '{"basis":["prior (no signals yet)"],"done":false,"full":{"confidence":"low","point":{"bytes":52428800,"human":"50.0 MiB"}}}\r';

/**
 Changed program output line beside a moved logger notice.
 */
const CHANGED_OUTPUT =
  '{"basis":["local pack-objects (exact)"],"done":true,"full":{"confidence":"very high","point":{"bytes":896,"human":"896 B"}}}\r';

/**
 Closing prompt line of the recorded session.
 */
const EXIT_PROMPT = 'recorder@recording:~$ exit\r';

/**
 Builds an asciicast-v3 text carrying one output event.

 @param output - recorded output text

 @returns cast text

 @example
 ```ts
 const cast = castText(`${COMMAND}\n`);
 ```
 */
function castText(output: string,): string {
  /**
   Asciicast-v3 header matching the recorder fixture casts.
   */
  const header = {
    version: 3,
    term: {
      cols: 100,
      rows: 30,
      type: 'xterm-256color',
    },
    timestamp: 100,
    command: '/bin/bash --noprofile --rcfile /recording/input/recording-bashrc -i',
    title: 'Every-scenario defect fixture',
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
 Builds output with the logger notice before the first program line.

 @param programLine - first program output line

 @returns recorded output text

 @example
 ```ts
 const output = noticeBeforeOutput(FIRST_OUTPUT);
 ```
 */
function noticeBeforeOutput(programLine: string,): string {
  return `${[
    COMMAND,
    `${FIRST_LINE_PREFIX}${NOTICE}\r`,
    programLine,
    EXIT_PROMPT,
  ].join('\n',)}\n`;
}

/**
 Builds output with the logger notice after the first program line.

 @param programLine - first program output line

 @returns recorded output text

 @example
 ```ts
 const output = noticeAfterOutput(FIRST_OUTPUT);
 ```
 */
function noticeAfterOutput(programLine: string,): string {
  return `${[
    COMMAND,
    `${FIRST_LINE_PREFIX}${programLine}`,
    `${NOTICE}\r`,
    EXIT_PROMPT,
  ].join('\n',)}\n`;
}

/**
 Builds output without the logger notice.

 @param programLine - first program output line

 @returns recorded output text

 @example
 ```ts
 const output = noNoticeOutput(FIRST_OUTPUT);
 ```
 */
function noNoticeOutput(programLine: string,): string {
  return `${[
    COMMAND,
    `${FIRST_LINE_PREFIX}${programLine}`,
    EXIT_PROMPT,
  ].join('\n',)}\n`;
}

await describe({
  name: '',
  children: [
    describe({
      name: compareCasts.name,
      children: [
        it({
          name: 'matches the logger notice before the first program line',
          fn: async () => {
            const result = compareCasts({
              left: castText(noticeBeforeOutput(FIRST_OUTPUT,),),
              right: castText(noticeBeforeOutput(FIRST_OUTPUT,),),
            },);
            expect(result.equal,).toBe(true,);
            expect(result.differences,).toEqual([],);
          },
        },),
        it({
          name: 'matches the logger notice after the first program line',
          fn: async () => {
            const result = compareCasts({
              left: castText(noticeBeforeOutput(FIRST_OUTPUT,),),
              right: castText(noticeAfterOutput(FIRST_OUTPUT,),),
            },);
            expect(result.equal,).toBe(true,);
            expect(result.differences,).toEqual([],);
          },
        },),
        it({
          name: 'matches a replay where the logger notice is absent',
          fn: async () => {
            const result = compareCasts({
              left: castText(noticeBeforeOutput(FIRST_OUTPUT,),),
              right: castText(noNoticeOutput(FIRST_OUTPUT,),),
            },);
            expect(result.equal,).toBe(true,);
            expect(result.absentDefectLines,).toEqual([{
              issue: 7_174,
              text: NOTICE,
              maxOccurrences: 1,
              presentInLeft: 1,
              presentInRight: 0,
              absentOccurrences: 1,
            },],);
          },
        },),
        it({
          name: 'matches a replay that adds one logger notice the cast did not have',
          fn: async () => {
            const result = compareCasts({
              left: castText(noNoticeOutput(FIRST_OUTPUT,),),
              right: castText(noticeBeforeOutput(FIRST_OUTPUT,),),
            },);
            expect(result.equal,).toBe(true,);
          },
        },),
        it({
          name: 'still reports a changed program line beside a moved logger notice',
          fn: async () => {
            const result = compareCasts({
              left: castText(noticeBeforeOutput(FIRST_OUTPUT,),),
              right: castText(noticeAfterOutput(CHANGED_OUTPUT,),),
            },);
            expect(result.equal,).toBe(false,);
            expect(result.differences[0],).toMatchObject({
              region: 'session',
            },);
            expect(result.differences[0]?.left,).toContain('"prior (no signals yet)"',);
            expect(result.differences[0]?.right,).toContain('"local pack-objects (exact)"',);
          },
        },),
        it({
          name: 'still reports one logger notice too many',
          fn: async () => {
            const right = `${[
              COMMAND,
              `${FIRST_LINE_PREFIX}${FIRST_OUTPUT}`,
              `${NOTICE}\r`,
              `${NOTICE}\r`,
              EXIT_PROMPT,
            ].join('\n',)}\n`;
            const result = compareCasts({
              left: castText(noticeBeforeOutput(FIRST_OUTPUT,),),
              right: castText(right,),
            },);
            expect(result.equal,).toBe(false,);
            expect(result.differences[0],).toMatchObject({
              region: 'session',
            },);
            expect(result.differences[0]?.right,).toContain(NOTICE,);
          },
        },),
      ],
    },),
  ],
},);
