/**
 Tests for scenario-declared lines that may appear in any order.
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
 Notice line used in the comparison fixtures.
 */
const NOTICE =
  'Config for wg0.conf has no ExemptMark; Ghostty, Steam, Helium, Pale Moon, Firefox, Firefox Nightly, ChatGPT, Interpreter, Qure, OdyTTY and Pi will use the tunnel.';

/**
 Fallback notice both logger file sinks print in the fixtures.
 */
const FALLBACK =
  'logger file sink: No ancestor node_modules directory was found; using fallback "/home/recorder/.local/state/monochromatic/log"';

/**
 Masked form of the logger append error line used in the fixtures.
 */
const ERROR =
  "logger internal error: file sink batch append failed: EACCES: permission denied, open '/home/recorder/.local/state/monochromatic/log/<log-file>'";

/**
 Declared lines for the three racing writers.
 */
const DECLARED = [
  NOTICE,
  FALLBACK,
  ERROR,
];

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
    term: {
      cols: 110,
      rows: 36,
      type: 'xterm-256color',
    },
    timestamp: 100,
    command: '/bin/bash --noprofile --rcfile /recording/input/recording-bashrc -i',
    title: 'Order fixture',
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
 Builds the logger append error line for one generated path.

 @param stamp - date-time stamp embedded in the log file path

 @param identity - UUID embedded in the log file path

 @returns raw logger error line before masks

 @example
 ```ts
 const line = errorLine({ stamp: '08-07-24.668Z', identity: 'id' });
 ```
 */
function errorLine({
  stamp,
  identity,
}: {
  readonly stamp: string;
  readonly identity: string;
}): string {
  return `logger internal error: file sink batch append failed: EACCES: permission denied, open '/home/recorder/.local/state/monochromatic/log/2026-12-22/2026-12-22T${stamp}.${identity}.log.jsonl'`;
}

/**
 Builds the first evidence order: start notice first, then both logger
 fallback notices, then the logger append error.

 @returns recorded output text

 @example
 ```ts
 const output = noticeFirstOutput();
 ```
 */
function noticeFirstOutput(): string {
  return `${[
    'recorder@recording:~$ wg-quicker up wg0.conf\r',
    `\u001B[?2004l\r${NOTICE}\r`,
    `${FALLBACK}\r`,
    FALLBACK,
    errorLine({
      stamp: '08-07-24.668Z',
      identity: 'b2ed9b21-e3fe-46c2-adb7-b1f5d8e248ea',
    },),
    'recorder@recording:~$ wg show wg0\r',
  ].join('\n',)}\n`;
}

/**
 Builds the second evidence order: a logger fallback notice is first after the
 bracketed-paste prefix, the start notice moved later, and the error carries a
 different generated path.

 @returns replayed output text

 @example
 ```ts
 const output = loggerFirstOutput();
 ```
 */
function loggerFirstOutput(): string {
  return `${[
    'recorder@recording:~$ wg-quicker up wg0.conf\r',
    `\u001B[?2004l\r${FALLBACK}\r`,
    FALLBACK,
    `${NOTICE}\r`,
    errorLine({
      stamp: '09-18-35.122Z',
      identity: '4b529c4d-6c94-4067-aed7-d3ae0e56c3bd',
    },),
    'recorder@recording:~$ wg show wg0\r',
  ].join('\n',)}\n`;
}

await describe({
  name: '',
  children: [
    describe({
      name: compareCasts.name,
      children: [
        it({
          name: 'matches declared lines in the other order with terminal prefix, trailing CR and masked path differences',
          fn: async () => {
            const result = compareCasts({
              left: castText(noticeFirstOutput(),),
              right: castText(loggerFirstOutput(),),
              unorderedLines: DECLARED,
            },);
            expect(result.equal,).toBe(true,);
            expect(result.differences,).toEqual([],);
          },
        },),
        it({
          name: 'reports reordered undeclared lines when the scenario declares none',
          fn: async () => {
            const right = `${[
              'recorder@recording:~$ wg-quicker up wg0.conf\r',
              `\u001B[?2004l\r${FALLBACK}\r`,
              FALLBACK,
              errorLine({
                stamp: '09-18-35.122Z',
                identity: '4b529c4d-6c94-4067-aed7-d3ae0e56c3bd',
              },),
              `${NOTICE}\r`,
              'recorder@recording:~$ wg show wg0\r',
            ].join('\n',)}\n`;
            const result = compareCasts({
              left: castText(noticeFirstOutput(),),
              right: castText(right,),
            },);
            expect(result.equal,).toBe(false,);
            expect(result.differences[0],).toMatchObject({
              region: 'session',
              line: 2,
            },);
          },
        },),
        it({
          name: 'reports a missing repeated fallback warning',
          fn: async () => {
            const right = `${[
              'recorder@recording:~$ wg-quicker up wg0.conf\r',
              `\u001B[?2004l\r${NOTICE}\r`,
              `${FALLBACK}\r`,
              errorLine({
                stamp: '09-18-35.122Z',
                identity: '4b529c4d-6c94-4067-aed7-d3ae0e56c3bd',
              },),
              'recorder@recording:~$ wg show wg0\r',
            ].join('\n',)}\n`;
            const result = compareCasts({
              left: castText(noticeFirstOutput(),),
              right: castText(right,),
              unorderedLines: DECLARED,
            },);
            expect(result.equal,).toBe(false,);
            expect(result.differences[0],).toMatchObject({
              region: 'session',
              line: 4,
              left: FALLBACK,
              right: '',
            },);
          },
        },),
        it({
          name: 'reports an extra declared fallback line',
          fn: async () => {
            const leftLines = noticeFirstOutput()
              .split('\n',);
            const rightLines = loggerFirstOutput()
              .split('\n',);
            rightLines.splice(
              2,
              0,
              FALLBACK,
            );
            const result = compareCasts({
              left: castText(leftLines.join('\n',),),
              right: castText(rightLines.join('\n',),),
              unorderedLines: DECLARED,
            },);
            expect(result.equal,).toBe(false,);
            const [difference,] = result.differences;
            expect(difference,).toMatchObject({
              region: 'session',
              left: '',
            },);
            expect(difference?.right,).toContain('logger file sink:',);
          },
        },),
        it({
          name: 'reports a changed declared line',
          fn: async () => {
            const leftLines = noticeFirstOutput()
              .split('\n',);
            const rightLines = loggerFirstOutput()
              .split('\n',);
            rightLines[3] = `${NOTICE} changed`;
            const result = compareCasts({
              left: castText(leftLines.join('\n',),),
              right: castText(rightLines.join('\n',),),
              unorderedLines: DECLARED,
            },);
            expect(result.equal,).toBe(false,);
            const [difference,] = result.differences;
            expect(difference,).toMatchObject({
              region: 'session',
              line: 2,
            },);
            expect(difference?.left,).toContain(NOTICE,);
            expect(difference?.right,).toContain('changed',);
          },
        },),
        it({
          name: 'reports an undeclared line that moves across a declared line',
          fn: async () => {
            const left = `${[
              'start',
              NOTICE,
              FALLBACK,
              'keep',
              'end',
            ].join('\n',)}\n`;
            const right = `${[
              'start',
              NOTICE,
              'keep',
              FALLBACK,
              'end',
            ].join('\n',)}\n`;
            const result = compareCasts({
              left: castText(left,),
              right: castText(right,),
              unorderedLines: DECLARED,
            },);
            expect(result.equal,).toBe(false,);
            const [difference,] = result.differences;
            expect(difference,).toMatchObject({
              region: 'session',
              line: 3,
              right: '',
            },);
            expect(difference?.left,).toContain('logger file sink:',);
          },
        },),
        it({
          name: 'reports two undeclared lines that swap order',
          fn: async () => {
            const left = `${[
              'start',
              NOTICE,
              'first',
              'second',
            ].join('\n',)}\n`;
            const right = `${[
              'start',
              NOTICE,
              'second',
              'first',
            ].join('\n',)}\n`;
            const result = compareCasts({
              left: castText(left,),
              right: castText(right,),
              unorderedLines: DECLARED,
            },);
            expect(result.equal,).toBe(false,);
            expect(result.differences[0],).toMatchObject({
              region: 'session',
              line: 3,
              left: 'first',
              right: 'second',
            },);
          },
        },),
      ],
    },),
  ],
},);
