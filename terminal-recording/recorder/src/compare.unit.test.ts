/**
 Tests for cast parsing and comparison masks.
 */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';

import {
  CLOCK_MASK,
  compareCasts,
  COMPARISON_MASKS,
  DURATION_MASK,
  FS_ID_MASK,
  LOG_FILE_MASK,
  parseCast,
  PROCESS_MASK,
  SPAWN_ID_MASK,
  stagedCommandPositionMask,
  VERSION_MASK,
  type TextMask,
} from '../dist/final/node/index.mjs';

/**
 Hexadecimal characters in a SHA-256 digest.
 */
const SHA256_HEX_LENGTH = 64;

/**
 Recording image reference with a digest placeholder in the default test cast.
 */
const DEFAULT_IMAGE_REFERENCE =
  `localhost/monochromatic/terminal-recording:latest@sha256:${'0'.repeat(SHA256_HEX_LENGTH)}`;

/**
 Builds a minimal asciicast-v3 text.

 @param options - output text, header timestamp, title, exit status, size and image

 @returns the cast text
 */
function castText({
  output,
  timestamp = 100,
  title = 'Demo',
  exitCode = '0',
  cols = 100,
  rows = 30,
  image = DEFAULT_IMAGE_REFERENCE,
}: {
  readonly output: string;
  readonly timestamp?: number;
  readonly title?: string;
  readonly exitCode?: string;
  readonly cols?: number;
  readonly rows?: number;
  readonly image?: string;
},): string {
  const header = {
    version: 3,
    term: { cols, rows, type: 'xterm-256color', },
    timestamp,
    command: '/bin/bash --noprofile --rcfile /recording/input/recording-bashrc -i',
    title,
    env: {
      USER: 'recorder',
      SHELL: '/bin/bash',
      TERM: 'xterm-256color',
      RECORDING_IMAGE: image,
    },
  };
  return [
    JSON.stringify(header,),
    JSON.stringify([0.01, 'o', output,],),
    JSON.stringify([0.02, 'x', exitCode,],),
  ].join('\n',);
}

/**
 One mask case: two outputs that differ only inside the mask's covered text.
 */
type MaskCase = {
  readonly mask: TextMask;
  readonly left: string;
  readonly right: string;
};

/**
 The cases that cover each declared mask.

 @returns one case per mask
 */
function maskCases(): readonly MaskCase[] {
  return [
    {
      mask: CLOCK_MASK,
      left: 'started at 2026-12-21T10:11:12Z and ended 23:59:58',
      right: 'started at 2027-01-02T03:04:05+02:00 and ended 00:00:01',
    },
    {
      mask: LOG_FILE_MASK,
      left: 'open /home/recorder/.local/state/monochromatic/log/2026-12-22/2026-12-22T07-47-47.160Z.c68d140b-74e4-4445-aaa7-471588baa617.log.jsonl failed',
      right: 'open /home/recorder/.local/state/monochromatic/log/2027-01-02/2027-01-02T00-00-01.000Z.00000000-0000-4000-8000-000000000000.log.jsonl failed',
    },
    {
      mask: DURATION_MASK,
      left: 'finished in 12 ms',
      right: 'finished in 1.5 seconds',
    },
    {
      mask: VERSION_MASK,
      left: 'tool version v1.2.3 ready',
      right: 'tool version 9.8.7-beta.1 ready',
    },
    {
      mask: DURATION_MASK,
      left: 'finished in \u001B[32m12 ms\u001B[0m',
      right: 'finished in \u001B[32m1.5 seconds\u001B[0m',
    },
    {
      mask: VERSION_MASK,
      left: 'tool version \u001B[1;34mv1.2.3\u001B[0m ready',
      right: 'tool version \u001B[1;34m9.8.7-beta.1\u001B[0m ready',
    },
    {
      mask: PROCESS_MASK,
      left: 'worker pid 4321 running',
      right: 'worker PID: 9876 running',
    },
    {
      mask: FS_ID_MASK,
      left: '/proc\tf-fsid_f700000000\truntime\tno fs-uuid: findmnt printed no UUID for this filesystem',
      right: '/proc\tf-fsid_1b00000000\truntime\tno fs-uuid: findmnt printed no UUID for this filesystem',
    },
    {
      mask: SPAWN_ID_MASK,
      left: '{"spawnId":"11111111-1111-4111-8111-111111111111"}',
      right: '{"spawnId":"22222222-2222-4222-8222-222222222222"}',
    },
  ];
}

await describe({
  name: '',
  children: [
    describe({
      name: parseCast.name,
      children: [
        it({
          name: 'parses a version 3 header, output events and the exit event',
          fn: async () => {
            const cast = parseCast(castText({ output: 'hello', },),);
            expect(cast.header.version,).toBe(3,);
            expect(cast.header.term,).toEqual({
              cols: 100,
              rows: 30,
              type: 'xterm-256color',
            },);
            expect(cast.events,).toHaveLength(2,);
            expect(cast.events[0]?.code,).toBe('o',);
          },
        },),
        it({
          name: 'refuses an empty cast, a different version and malformed lines',
          fn: async () => {
            const failures: string[] = [];
            const cases = [
              '',
              '{"version":2}\n',
              '{"version":3}\nnot-json\n',
              '{"version":3}\n[1, "o"]\n',
            ];
            for (const text of cases) {
              try {
                parseCast(text,);
              }
              catch (error) {
                failures.push(caughtValueText(error,),);
              }
            }
            expect(failures,).toHaveLength(4,);
            expect(failures[0],).toContain('empty',);
            expect(failures[1],).toContain('version must be 3',);
            expect(failures[2],).toContain('is not JSON',);
            expect(failures[3],).toContain('non-string event data',);
          },
        },),
      ],
    },),
    describe({
      name: compareCasts.name,
      children: [
        it({
          name: 'matches two replays of the same masked session and names the masks',
          fn: async () => {
            const result = compareCasts({
              left: castText({ output: 'hello world', },),
              right: castText({ output: 'hello world', },),
            },);
            expect(result.equal,).toBe(true,);
            expect(result.report,).toContain('match',);
            expect(result.masks,).toEqual([
              'clock',
              'log-file',
              'duration',
              'version',
              'process',
              'fs-id',
              'spawn-id',
            ],);
            expect(COMPARISON_MASKS,).toHaveLength(7,);
          },
        },),
        ...maskCases().map(function makeMaskTest(entry,) {
          return it({
            name: `masks a difference covered by the ${entry.mask.name} mask`,
            fn: async () => {
              const left = castText({ output: entry.left, },);
              const right = castText({ output: entry.right, },);
              const masked = compareCasts({
                left,
                right,
                masks: [entry.mask,],
              },);
              expect(masked.equal,).toBe(true,);
              const unmasked = compareCasts({
                left,
                right,
                masks: [],
              },);
              expect(unmasked.equal,).toBe(false,);
            },
          },);
        },),
        it({
          name: 'masks a hyphen-separated time in a generated file name',
          fn: async () => {
            expect(CLOCK_MASK.apply('deps-cube-2026-12-22T15-08-57Z.html',),).toBe(
              'deps-cube-<clock>.html',
            );
            expect(CLOCK_MASK.apply('deps-cube-2027-01-02T03-04-05Z.html',),).toBe(
              'deps-cube-<clock>.html',
            );
          },
        },),
        it({
          name: 'masks line and column positions only in the staged command path',
          fn: async () => {
            const stagedCommandFiles = ['/recording/input/bin/deps-update',];
            const mask = stagedCommandPositionMask({ stagedCommandFiles, });
            expect(
              mask.apply('plain /recording/input/bin/deps-update:7 and file:///recording/input/bin/deps-update:8:9',),
            ).toBe(
              'plain /recording/input/bin/deps-update:<line> and file:///recording/input/bin/deps-update:<line>:<column>',
            );
            expect(
              mask.apply('other /recording/input/bin/other:7 and /tmp/notes:8:9 and retry 5',),
            ).toBe('other /recording/input/bin/other:7 and /tmp/notes:8:9 and retry 5',);
          },
        },),
        it({
          name: 'masks changed positions in a staged command file while requiring its caret line to match',
          fn: async () => {
            const stagedCommandFiles = ['/recording/input/bin/deps-update',];
            const source = [
              'file:///recording/input/bin/deps-update:12288',
              '\tthrow new ImmaturePicksError(report)',
              '\t      ^',
              '',
              'ImmaturePicksError: refused',
              '    at file:///recording/input/bin/deps-update:12288:8',
            ].join('\n',);
            const moved = source
              .replaceAll('12288', '12345',)
              .replaceAll(':8', ':19',);
            const matching = compareCasts({
              left: castText({ output: `${source}\n`, },),
              right: castText({ output: `${moved}\n`, },),
              stagedCommandFiles,
            },);
            expect(matching.equal,).toBe(true,);
            expect(matching.masks,).toContain('staged-command-position',);
            const caretMoved = source.replace('\t      ^', '\t       ^',);
            const caretChanged = compareCasts({
              left: castText({ output: `${source}\n`, },),
              right: castText({ output: `${caretMoved}\n`, },),
              stagedCommandFiles,
            },);
            expect(caretChanged.equal,).toBe(false,);
          },
        },),
        it({
          name: 'keeps changed staged command messages, file names and numbers elsewhere different',
          fn: async () => {
            const stagedCommandFiles = ['/recording/input/bin/deps-update',];
            const base = [
              'file:///recording/input/bin/deps-update:10',
              'message: refused',
              'remaining 5 items',
              '    at file:///recording/input/bin/deps-update:10:5',
              '',
            ].join('\n',);
            const variants = [
              base.replace('refused', 'blocked',),
              base.replace('/recording/input/bin/deps-update', '/recording/input/bin/other',),
              base.replace('5 items', '6 items',),
            ];
            for (const variant of variants) {
              const changed = compareCasts({
                left: castText({ output: base, },),
                right: castText({ output: variant, },),
                stagedCommandFiles,
              },);
              expect(changed.equal,).toBe(false,);
            }
          },
        },),
        it({
          name: 'masks every filesystem identity mechanism and keeps the mechanism name',
          fn: async () => {
            const identities = [
              'fs-uuid_1234abcd-0000-4000-8000-000000000001',
              'volume-uuid_1234abcd-0000-4000-8000-000000000002',
              'volume-serial_0000abcd',
              'zfs-fsid_6c1a9140005bf82a',
              'f-fsid_f700000000',
              'device-number_243',
            ];
            const expected = [
              'fs-uuid_<fs-id>',
              'volume-uuid_<fs-id>',
              'volume-serial_<fs-id>',
              'zfs-fsid_<fs-id>',
              'f-fsid_<fs-id>',
              'device-number_<fs-id>',
            ];
            for (const [index, identity,] of identities.entries()) {
              expect(FS_ID_MASK.apply(identity,),).toBe(expected[index],);
            }
          },
        },),
        it({
          name: 'leaves lookalike text that is not a filesystem identity alone',
          fn: async () => {
            for (const text of ['my-f-fsid_f700000000', 'xfs-uuid_1234', 'f-fsid_', 'F-FSID_f700000000']) {
              expect(FS_ID_MASK.apply(text,),).toBe(text,);
            }
          },
        },),
        it({
          name: 'masks generated spawn identifiers after their contexts and keeps the label',
          fn: async () => {
            const identifier = 'c68d140b-74e4-4445-aaa7-471588baa617';
            expect(SPAWN_ID_MASK.apply(`{"spawnId":"${identifier}"}`),).toBe(
              '{"spawnId":"<spawn-id>"}',
            );
            expect(SPAWN_ID_MASK.apply(`CLAUDE_SPAWN_ID=${identifier}`),).toBe(
              'CLAUDE_SPAWN_ID=<spawn-id>',
            );
            expect(
              SPAWN_ID_MASK.apply(`/home/recorder/.claude/spawn-results/spawns/${identifier}.json`),
            ).toBe('/home/recorder/.claude/spawn-results/spawns/<spawn-id>.json');
          },
        },),
        it({
          name: 'leaves a UUID alone outside a spawn identifier context',
          fn: async () => {
            const text = 'drive uuid 1234abcd-0000-4000-8000-000000000001';
            expect(SPAWN_ID_MASK.apply(text),).toBe(text,);
          },
        },),
        it({
          name: 'masks a prompt clock directly after an ANSI style sequence',
          fn: async () => {
            const left = castText({
              output: '\u001B[1;36m~\u001B[0m \u001B[1;33m07:39:32\u001B[0m\r\n',
            },);
            const right = castText({
              output: '\u001B[1;36m~\u001B[0m \u001B[1;33m07:49:12\u001B[0m\r\n',
            },);
            const result = compareCasts({
              left,
              right,
              masks: [CLOCK_MASK,],
            },);
            expect(result.equal,).toBe(true,);
            expect(CLOCK_MASK.apply('\u001B[1;33m07:39:32\u001B[0m',),).toBe(
              '\u001B[1;33m<clock>\u001B[0m',
            );
          },
        },),
        it({
          name: 'masks a bare ISO calendar date without touching a generated log file path',
          fn: async () => {
            expect(CLOCK_MASK.apply('Beam price list read on 2026-12-23',),).toBe(
              'Beam price list read on <clock>',
            );
            const logPath = '/home/recorder/.local/state/monochromatic/log/2026-12-22/2026-12-22T07-47-47.160Z.c68d140b-74e4-4445-aaa7-471588baa617.log.jsonl';
            expect(CLOCK_MASK.apply(logPath,),).toBe(logPath,);
            const left = castText({ output: `open ${logPath} failed\n`, },);
            const right = castText({
              output: 'open /home/recorder/.local/state/monochromatic/log/2027-01-02/2027-01-02T00-00-01.000Z.00000000-0000-4000-8000-000000000000.log.jsonl failed\n',
            },);
            expect(compareCasts({ left, right, },).equal,).toBe(true,);
          },
        },),
        it({
          name: 'masks a colon-stripped ISO date-time used as a folder name',
          fn: async () => {
            const left = castText({
              output: 'bak/2026-12-22T161251.872Z/notes.md\n',
            },);
            const right = castText({
              output: 'bak/2027-01-02T030405.007Z/notes.md\n',
            },);
            const result = compareCasts({
              left,
              right,
              masks: [CLOCK_MASK,],
            },);
            expect(result.equal,).toBe(true,);
            expect(CLOCK_MASK.apply('2026-12-22T161251.872Z',),).toBe('<clock>',);
          },
        },),
        it({
          name: 'ignores the cast header timestamp while reporting other header changes',
          fn: async () => {
            const timestampOnly = compareCasts({
              left: castText({ output: 'same', timestamp: 100, },),
              right: castText({ output: 'same', timestamp: 999, },),
            },);
            expect(timestampOnly.equal,).toBe(true,);
            const titleChanged = compareCasts({
              left: castText({ output: 'same', title: 'One', },),
              right: castText({ output: 'same', title: 'Two', },),
            },);
            expect(titleChanged.equal,).toBe(false,);
            expect(titleChanged.differences[0],).toMatchObject({
              region: 'header',
            },);
            expect(titleChanged.report,).toContain('Two',);
          },
        },),
        it({
          name: 'matches casts whose recording image differs only in digest or tag',
          fn: async () => {
            const leftImage = `localhost/monochromatic/terminal-recording:latest@sha256:${'a'.repeat(SHA256_HEX_LENGTH)}`;
            const rightImage = `localhost/monochromatic/terminal-recording:latest@sha256:${'b'.repeat(SHA256_HEX_LENGTH)}`;
            const result = compareCasts({
              left: castText({ output: 'same', image: leftImage, },),
              right: castText({ output: 'same', image: rightImage, },),
            },);
            expect(result.equal,).toBe(true,);
            const rebuildImage = `localhost/monochromatic/terminal-recording:${'c'.repeat(SHA256_HEX_LENGTH)}@sha256:${'d'.repeat(SHA256_HEX_LENGTH)}`;
            const rebuildResult = compareCasts({
              left: castText({ output: 'same', image: leftImage, },),
              right: castText({ output: 'same', image: rebuildImage, },),
            },);
            expect(rebuildResult.equal,).toBe(true,);
          },
        },),
        it({
          name: 'reports a changed recording image name and terminal size',
          fn: async () => {
            const imageNameChanged = compareCasts({
              left: castText({ output: 'same', },),
              right: castText({
                output: 'same',
                image: `localhost/monochromatic/other:latest@sha256:${'0'.repeat(SHA256_HEX_LENGTH)}`,
              },),
            },);
            expect(imageNameChanged.equal,).toBe(false,);
            expect(imageNameChanged.differences[0],).toMatchObject({
              region: 'header',
            },);
            const sizeChanged = compareCasts({
              left: castText({ output: 'same', cols: 100, rows: 30, },),
              right: castText({ output: 'same', cols: 80, rows: 24, },),
            },);
            expect(sizeChanged.equal,).toBe(false,);
            expect(sizeChanged.differences[0],).toMatchObject({
              region: 'header',
            },);
            expect(sizeChanged.report,).toContain('80',);
          },
        },),
        it({
          name: 'reports a deliberate change in the session text with its line',
          fn: async () => {
            const result = compareCasts({
              left: castText({ output: 'first line\nsecond line\n', },),
              right: castText({ output: 'first line\nchanged line\n', },),
            },);
            expect(result.equal,).toBe(false,);
            expect(result.differences[0],).toMatchObject({
              region: 'session',
              line: 2,
              left: 'second line',
              right: 'changed line',
            },);
            expect(result.report,).toContain('session line 2 differs',);
            expect(result.report,).toContain('changed line',);
          },
        },),
        it({
          name: 'reports a changed exit status',
          fn: async () => {
            const result = compareCasts({
              left: castText({ output: 'same', exitCode: '0', },),
              right: castText({ output: 'same', exitCode: '1', },),
            },);
            expect(result.equal,).toBe(false,);
            expect(result.report,).toContain('[exit 1]',);
          },
        },),
      ],
    },),
    it({
      name: 'leaves the terminal modes and colors around a word alone',
      fn: async () => {
        for (const text of [
          '\u001B[?2004h\u001B[1;32mrecorder',
          '\u001B[32ms',
          '\u001B[38;5;12ms',
        ]) {
          for (const mask of COMPARISON_MASKS)
            expect(mask.apply(text,),).toBe(text,);
        }
      },
    },),
    it({
      name: 'masks a process number behind blanks and a sign, and reads a long run of blanks once',
      fn: async () => {
        for (const written of ['pid 12', 'pid:12', 'PID = 12', 'process  #12', 'pid12',])
          expect(PROCESS_MASK.apply(written,),).toBe('<process>',);
        expect(PROCESS_MASK.apply('pid := 12',),).toBe('pid := 12',);
        /**
         A text on which a search that starts again at each character takes many seconds, and one that does not a few milliseconds.
         */
        const text = `process${' '.repeat(300_000,)}x`;
        /**
         The processor time used before the search, in microseconds.
         */
        const before = process.cpuUsage();
        expect(PROCESS_MASK.apply(text,),).toBe(text,);
        /**
         What the search used.
         */
        const { user, } = process.cpuUsage(before,);
        expect(user,).toBeLessThan(1_000_000,);
      },
    },),
  ],
},);
