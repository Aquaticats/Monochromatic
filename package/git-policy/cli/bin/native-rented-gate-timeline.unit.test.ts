/**
 The stages a rented gate's two files show, read from a log and a samples file built the way the machine's own producers
 build them.

 The line shapes here are the producers' own: `STEP n/m:` and `COMMIT <image>` are what `podman build` prints, which is the
 buildah output this repository's gate logs quote (`~/temp/agent/gate/gpc-gate-wrapper-next-alpha-on-16d3943026-*.log`,
 the 2026-11-30T18:07:39-05:00 run), and the container names are the gate's own, `<run id>-suite` and `<run id>-clippy`.
 The epoch seconds in front of them are this repository's filter's, not the gate's, and the numbers here are made up: they
 place the lines, and no claim about the real run's lengths rests on them.

 The cases that matter are the absences: a machine that held the derived base prints no commit for it, so a run has no
 image-build stage, and a log that ends before its test image's commit has no compile stage. A reader that answered a
 zero for either would report a stage that never ran.

 Unapproved and non-final: the owner declares completion.
 */
import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import {
  machineSamplesOf,
  timedLinesOf,
} from './native-rented-gate-log-lines.ts';
import {
  gateStagesOf,
  highestMemoryMibOf,
} from './native-rented-gate-timeline.ts';

/**
 The epoch second every fixture line's clock is built from, so a length in the assertions is a difference of two stamps.
 */
const firstSecond = 1_796_091_000;

/**
 Milliseconds in one second, which a stage's length is reported in.
 */
const millisecondsPerSecond = 1_000;

/**
 One stamped log line.

 @param offsetSeconds - how many seconds after {@link firstSecond} the line was written

 @param text - the line itself

 @returns the line as the machine's filter writes it

 @example
 ```ts
 stamped({ offsetSeconds: 0, text: 'STEP 1/17: FROM abc' });
 ```
 */
function stamped({
  offsetSeconds,
  text,
}: {
  readonly offsetSeconds: number;
  readonly text: string;
},): string {
  return `${String(firstSecond + offsetSeconds,)} ${text}`;
}

/**
 A whole gate's log, as the machine writes it: the derived base's build, the test image's build and its commit, the
 suite's start, and the run's own end.

 @param options - whether the derived base was built, and when the test image's commit stands

 @returns the log's text

 @example
 ```ts
 const text = logOf({ builtTheBase: true, commitOffsetSeconds: 120 });
 ```
 */
function logOf({
  builtTheBase,
  commitOffsetSeconds = 120,
}: {
  readonly builtTheBase: boolean;
  readonly commitOffsetSeconds?: number;
},): string {
  return [
    stamped({ offsetSeconds: 0, text: 'Gate run id native-fixture', },),
    ...(builtTheBase
      ? [
        stamped({ offsetSeconds: 1, text: 'STEP 1/12: FROM docker.io/cachyos/cachyos-v4:latest', },),
        stamped({ offsetSeconds: 40, text: 'COMMIT localhost/git-policy-native-test-base:7722ecd8adce-4e1f', },),
      ]
      : []),
    stamped({ offsetSeconds: builtTheBase ? 41 : 1, text: 'STEP 1/17: FROM 7722ecd8adce7cbac7cdfbe1a8cc70a9914fa15f89b5a97ef842731155d5e4ec', },),
    stamped({ offsetSeconds: commitOffsetSeconds, text: 'COMMIT localhost/git-policy-native-test:development', },),
    stamped({ offsetSeconds: commitOffsetSeconds + 1, text: 'gate container suite: name gpc-gate-native-fixture-suite', },),
    stamped({ offsetSeconds: commitOffsetSeconds + 200, text: '    Summary [ 200.000s] 10 tests run: 10 passed', },),
    stamped({ offsetSeconds: commitOffsetSeconds + 201, text: 'GATE-END=0', },),
    // The checks' lines follow the gate's end, which is why the reader bounds the gate by the line above.
    stamped({ offsetSeconds: commitOffsetSeconds + 400, text: 'CHECKS-END=0', },),
    '',
  ].join('\n',);
}

/**
 A samples file whose suite and Clippy containers live where the log says they started.

 @param options - when the suite's container starts and ends, and when Clippy's does

 @returns the samples' text

 @example
 ```ts
 const text = samplesOf({ suiteStart: 121, suiteEnd: 321, clippyStart: 121, clippyEnd: 200 });
 ```
 */
function samplesOf({
  suiteStart,
  suiteEnd,
  clippyStart,
  clippyEnd,
}: {
  readonly suiteStart: number;
  readonly suiteEnd: number;
  readonly clippyStart: number;
  readonly clippyEnd: number;
},): string {
  /**
   One line a second from the first second to the last, naming the containers that were running then.
   */
  const lines: string[] = [];
  for (let offset = 0; offset <= Math.max(suiteEnd, clippyEnd,); offset += 1) {
    /**
     The containers running at that second, as `podman ps` would name them.
     */
    const names = [
      ...((offset >= suiteStart) && (offset <= suiteEnd) ? ['gpc-gate-native-fixture-suite',] : []),
      ...((offset >= clippyStart) && (offset <= clippyEnd) ? ['gpc-gate-native-fixture-clippy',] : []),
    ];
    lines.push(`${String(firstSecond + offset,)} ${String(4_000 + offset,)} ${names.join(',',)}`,);
  }
  return `${lines.join('\n',)}\n`;
}

await describe({
  name: '',
  children: [
    describe({
      name: 'the stages one rented gate\'s files show',
      children: [
        it({
          name: 'reads the derived base\'s build, the compile, the suite and Clippy',
          fn: async () => {
            /**
             The stages this log and these samples show.
             */
            const stages = gateStagesOf({
              lines: timedLinesOf({ text: logOf({ builtTheBase: true, },), },),
              samples: machineSamplesOf({
                text: samplesOf({
                  suiteStart: 121,
                  suiteEnd: 321,
                  clippyStart: 121,
                  clippyEnd: 200,
                },),
              },),
            },);
            expect(stages.imageBuild?.seconds,).toBe(39,);
            expect(stages.compile?.seconds,).toBe(79,);
            expect(stages.suite?.seconds,).toBe(200,);
            expect(stages.clippy?.seconds,).toBe(79,);
            expect(stages.endMilliseconds,).toBe((firstSecond + 321) * millisecondsPerSecond,);
          },
        },),
        it({
          name: 'shows no image build when the machine already held the derived base',
          fn: async () => {
            /**
             The stages of a log that pulled a base it already held.
             */
            const stages = gateStagesOf({
              lines: timedLinesOf({ text: logOf({ builtTheBase: false, },), },),
              samples: machineSamplesOf({ text: '', },),
            },);
            expect(stages.imageBuild,).toBeUndefined();
            expect(stages.compile?.seconds,).toBe(119,);
            expect(stages.suite,).toBeUndefined();
          },
        },),
        it({
          name: 'shows no compile when the log ends before the test image\'s commit',
          fn: async () => {
            /**
             A log whose build never finished.
             */
            const text = [
              stamped({ offsetSeconds: 0, text: 'STEP 1/17: FROM abc', },),
              stamped({ offsetSeconds: 5, text: 'Error: building at STEP "RUN cargo"', },),
              '',
            ].join('\n',);
            expect(gateStagesOf({
              lines: timedLinesOf({ text, },),
              samples: [],
            },).compile,).toBeUndefined();
          },
        },),
        it({
          name: 'bounds the gate by its own end line, not by the checks that follow it',
          fn: async () => {
            expect(gateStagesOf({
              lines: timedLinesOf({ text: logOf({ builtTheBase: false, },), },),
              samples: [],
            },).endMilliseconds,).toBe((firstSecond + 120 + 201) * millisecondsPerSecond,);
          },
        },),
        it({
          name: 'reads the highest memory in use, and says nothing when no sample held one',
          fn: async () => {
            expect(highestMemoryMibOf({
              samples: machineSamplesOf({
                text: samplesOf({
                  suiteStart: 0,
                  suiteEnd: 2,
                  clippyStart: 0,
                  clippyEnd: 0,
                },),
              },),
            },),).toEqual({
              found: true,
              peakMib: 4_002,
            },);
            expect(highestMemoryMibOf({ samples: [], },),).toEqual({ found: false, },);
            expect(highestMemoryMibOf({ samples: machineSamplesOf({ text: '1796091000 \n', },), },),).toEqual({ found: false, },);
          },
        },),
        it({
          name: 'drops a line no producer could have stamped rather than placing it first',
          fn: async () => {
            expect(timedLinesOf({ text: `no stamp here\n${stamped({ offsetSeconds: 1, text: 'one', },)}\n`, },),).toEqual([{
              atMilliseconds: (firstSecond + 1) * millisecondsPerSecond,
              text: 'one',
            },],);
          },
        },),
      ],
    },),
  ],
},);
