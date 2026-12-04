/**
 The one check that keeps two rounds off one file: no two briefs of a file name one file unless the later one waits for the earlier.

 The briefs here stand for the ones a session writes: the shape is the session's own, and no record of this repository decides it.

 @module
 */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import {
  type Brief,
  problemsOfTwoBriefsOnOneFile,
} from '../dist/final/node/index.mjs';

/**
 The file of briefs every line of this test names.
 */
const BRIEFS_FILE = 'briefs.json';

/**
 The file both rounds of the control touch.
 */
const SHARED_FILE = 'package/pi-shared/subagent-driver/README.md';

/**
 Reads one brief of a file, written as a stand-in of a test's own.

 @param name - the round's name

 @param files - the files its work touches

 @param waitsFor - the rounds it waits for

 @returns the brief

 @example
 ```ts
 const brief = briefOf({ name: 'a-round', files: ['a.ts'], waitsFor: [] });
 ```
 */
function briefOf({
  name,
  files,
  waitsFor,
}: {
  readonly name: string;
  readonly files: readonly string[];
  readonly waitsFor: readonly string[];
}): Brief {
  return {
    kind: 'driver-host',
    name,
    branchType: 'docs',
    title: `The round ${name}`,
    body: '## What this is\n\nA round.\n\n## Your task\n\nOne thing: add a section.\n',
    report: 'the section; and what you did not run, and why.',
    files,
    waitsFor,
    sizedAs: 'fix with a control',
  };
}

await describe({
  name: problemsOfTwoBriefsOnOneFile.name,
  children: [
    it({
      name: 'refuses a file whose two briefs name one file and the later one does not wait for the earlier, and names both',
      fn: async () => {
        expect(problemsOfTwoBriefsOnOneFile({
          briefs: [
            briefOf({
              name: 'a-round',
              files: [SHARED_FILE,],
              waitsFor: [],
            }),
            briefOf({
              name: 'b-round',
              files: [SHARED_FILE,],
              waitsFor: [],
            }),
          ],
          file: BRIEFS_FILE,
        },),).toEqual([
          `${BRIEFS_FILE}: brief 2 (b-round) names ${SHARED_FILE}, which brief 1 (a-round) also names, and it does not wait for a-round. The later round must wait for the earlier one, so two rounds stay off one file.`,
        ],);
      },
    },),
    it({
      name: 'allows two briefs on one file when the later one waits for the earlier',
      fn: async () => {
        expect(problemsOfTwoBriefsOnOneFile({
          briefs: [
            briefOf({
              name: 'a-round',
              files: [SHARED_FILE,],
              waitsFor: [],
            }),
            briefOf({
              name: 'b-round',
              files: [SHARED_FILE,],
              waitsFor: ['a-round',],
            }),
          ],
          file: BRIEFS_FILE,
        },),).toEqual([],);
      },
    },),
    it({
      name: 'allows two briefs on one file when only the later one names it',
      fn: async () => {
        expect(problemsOfTwoBriefsOnOneFile({
          briefs: [
            briefOf({
              name: 'a-round',
              files: ['package/a/src/a.ts',],
              waitsFor: [],
            }),
            briefOf({
              name: 'b-round',
              files: [SHARED_FILE,],
              waitsFor: [],
            }),
          ],
          file: BRIEFS_FILE,
        },),).toEqual([],);
      },
    },),
    it({
      name: 'names every file two briefs share, and every later brief that shares one',
      fn: async () => {
        /**
         What three briefs on two files answered.
         */
        const problems = problemsOfTwoBriefsOnOneFile({
          briefs: [
            briefOf({
              name: 'a-round',
              files: [SHARED_FILE, 'package/a/src/a.ts',],
              waitsFor: [],
            }),
            briefOf({
              name: 'b-round',
              files: [SHARED_FILE,],
              waitsFor: [],
            }),
            briefOf({
              name: 'c-round',
              files: ['package/a/src/a.ts',],
              waitsFor: ['b-round',],
            }),
          ],
          file: BRIEFS_FILE,
        },);
        expect(problems,).toHaveLength(2,);
        expect(problems.join('\n',),).toContain('brief 2 (b-round) names',);
        expect(problems.join('\n',),).toContain('brief 3 (c-round) names package/a/src/a.ts, which brief 1 (a-round) also names',);
      },
    },),
  ],
},);
