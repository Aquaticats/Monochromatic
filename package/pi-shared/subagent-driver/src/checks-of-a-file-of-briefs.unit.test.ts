/**
 What a file of briefs holds: the shape every brief carries, and one line for each brief of the file that does not carry it.

 Every brief here is a stand-in of a test's own, shaped as the session writes one: the shape is the session's, and no record of this
 repository decides it. Nothing here writes a run or starts one.

 @module
 */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import {
  BRIEF_BRANCH_TYPES,
  BRIEF_KEYS,
  BRIEF_SIZED_AS_TEXTS,
  type Brief,
  bodyProblemsOf,
  briefIn,
  briefNamedInALine,
  briefsOfAFile,
  keysLineOf,
  valueLineOf,
} from '../dist/final/node/index.mjs';

/**
 A brief that carries every key and every value this package reads, as a file of briefs holds one.

 This is a stand-in of a test's own and not a capture of any session's file: it is written to the shape the brief states, and no
 claim about a real brief rests on it.
 */
const A_WHOLE_BRIEF = {
  kind: 'driver-host',
  name: 'a-round',
  branch_type: 'feat',
  title: 'A round that reads one file',
  body: '## What this is\n\nA round of a plan.\n\n## Your task\n\nOne thing: read the file, and say what it holds.\n',
  report: 'what you read, with file and line; and what you did not run, and why.',
  files: ['package/a/src/a.ts',],
  waits_for: [],
  sized_as: 'fix with a control',
};

/**
 The file of briefs every line of this test names.
 */
const BRIEFS_FILE = 'briefs.json';

/**
 Reads one brief of a file, as the command reads it.

 @param brief - the brief, of any shape

 @returns what the brief answered

 @example
 ```ts
 const read = readOne({ ...A_WHOLE_BRIEF, kind: 'wide' });
 ```
 */
function readOne(brief: unknown,): {
  readonly brief?: Brief;
  readonly problems: readonly string[];
} {
  return briefIn({
    value: brief,
    index: 0,
    file: BRIEFS_FILE,
  },);
}

/**
 Reads a file of briefs, as the command reads it.

 @param briefs - what the file holds

 @returns what the file answered

 @example
 ```ts
 const read = readFile([A_WHOLE_BRIEF]);
 ```
 */
function readFile(briefs: unknown[] | string,): {
  readonly briefs: readonly Brief[];
  readonly problems: readonly string[];
} {
  return briefsOfAFile({
    shown: ((typeof briefs) === 'string') ? briefs : JSON.stringify(briefs,),
    file: BRIEFS_FILE,
  },);
}

await describe({
  name: '',
  children: [
    describe({
      name: briefsOfAFile.name,
      children: [
        it({
          name: 'reads a whole brief into the shape this package reads, with its waits_for empty of rounds',
          fn: async () => {
            /**
             What the file answered.
             */
            const read = readFile([A_WHOLE_BRIEF,],);
            expect(read.problems,).toEqual([],);
            expect(read.briefs,).toEqual([
              {
                kind: 'driver-host',
                name: 'a-round',
                branchType: 'feat',
                title: 'A round that reads one file',
                body: A_WHOLE_BRIEF.body,
                report: A_WHOLE_BRIEF.report,
                files: ['package/a/src/a.ts',],
                waitsFor: [],
                sizedAs: 'fix with a control',
              },
            ],);
          },
        },),
        it({
          name: 'reads every brief of the file, in its order, and keeps the ones that passed beside the ones that did not',
          fn: async () => {
            /**
             What the file answered.
             */
            const read = readFile([
              A_WHOLE_BRIEF,
              {
                ...A_WHOLE_BRIEF,
                name: 'b-round',
                kind: 'wide',
              },
              {
                ...A_WHOLE_BRIEF,
                name: 'c-round',
              },
            ],);
            expect(read.briefs.map(function nameOf(brief,) {
              return brief.name;
            },),).toEqual(['a-round', 'c-round',],);
            expect(read.problems,).toHaveLength(1,);
            expect(read.problems[0],).toContain('brief 2 (b-round)',);
          },
        },),
        it({
          name: 'refuses a file that holds no JSON, and names the file',
          fn: async () => {
            /**
             What the file answered.
             */
            const read = readFile('not json at all',);
            expect(read.briefs,).toEqual([],);
            expect(read.problems,).toHaveLength(1,);
            expect(read.problems[0],).toContain(`${BRIEFS_FILE} holds no JSON`,);
          },
        },),
        it({
          name: 'refuses a file that holds no JSON array of briefs, and writes nothing for it',
          fn: async () => {
            /**
             What the file answered.
             */
            const read = readFile('{"kind":"driver-host"}',);
            expect(read.briefs,).toEqual([],);
            expect(read.problems,).toEqual([`${BRIEFS_FILE} holds no JSON array of briefs, so nothing was read from it.`,],);
          },
        },),
        it({
          name: 'refuses two briefs of one name, naming both places: two of them would write one prompt',
          fn: async () => {
            /**
             What the file answered.
             */
            const read = readFile([A_WHOLE_BRIEF, A_WHOLE_BRIEF,],);
            expect(read.briefs,).toHaveLength(2,);
            expect(read.problems,).toHaveLength(1,);
            expect(read.problems[0],).toContain('brief 2 (a-round) names a round brief 1 (a-round) already names',);
          },
        },),
      ],
    },),
    describe({
      name: briefIn.name,
      children: [
        it({
          name: 'refuses a brief that is no JSON object, and names its place in the file',
          fn: async () => {
            expect(readOne('a-round',).problems,).toEqual([`${BRIEFS_FILE}: brief 1 is no JSON object, so it names no round.`,],);
            expect(readOne([],).problems,).toEqual([`${BRIEFS_FILE}: brief 1 is no JSON object, so it names no round.`,],);
            expect(readOne(null,).problems,).toEqual([`${BRIEFS_FILE}: brief 1 is no JSON object, so it names no round.`,],);
          },
        },),
        it({
          name: 'refuses a key this command does not read, rather than dropping it',
          fn: async () => {
            /**
             What the brief answered.
             */
            const read = readOne({
              ...A_WHOLE_BRIEF,
              sized_at: 'fix with a control',
            },);
            expect(read.brief,).toBeUndefined();
            expect(read.problems,).toHaveLength(1,);
            expect(read.problems[0],).toContain('brief 1 (a-round) names a key this command does not read: sized_at.',);
            expect(read.problems[0],).toContain(BRIEF_KEYS.join(', ',),);
          },
        },),
        it({
          name: 'refuses a brief that lacks a key every brief carries, and names each key it lacks',
          fn: async () => {
            /**
             The brief with its `report` taken away.
             */
            const { report: _dropped, ...withoutReport } = A_WHOLE_BRIEF;
            /**
             What the brief answered.
             */
            const read = readOne(withoutReport,);
            expect(read.brief,).toBeUndefined();
            expect(read.problems,).toHaveLength(1,);
            expect(read.problems[0],).toContain('brief 1 (a-round) holds none of report.',);
          },
        },),
        it({
          name: 'refuses a kind, a branch type and a sized_as outside the texts this package reads',
          fn: async () => {
            /**
             What each wrong value answered.
             */
            const read = readOne({
              ...A_WHOLE_BRIEF,
              kind: 'wide',
              branch_type: 'chore',
              sized_as: 'small',
            },);
            expect(read.problems,).toHaveLength(3,);
            expect(read.problems.join('\n',),).toContain(`kind "wide", and kind is wrapper-rented, driver-host`,);
            expect(read.problems.join('\n',),).toContain(`branch_type "chore", and branch_type is ${BRIEF_BRANCH_TYPES.join(', ',)}`,);
            expect(read.problems.join('\n',),).toContain(`sized_as "small", and sized_as is ${BRIEF_SIZED_AS_TEXTS.join(', ',)}`,);
          },
        },),
        it({
          name: 'refuses a name, a title, a body and a report that are no text, and names each one',
          fn: async () => {
            /**
             What the brief answered.
             */
            const read = readOne({
              ...A_WHOLE_BRIEF,
              name: 7,
              title: '',
              body: '   ',
              report: null,
            },);
            expect(read.problems.join('\n',),).toContain('brief 1 holds no name as text',);
            expect(read.problems.join('\n',),).toContain('brief 1 holds no title as text',);
            expect(read.problems.join('\n',),).toContain('brief 1 holds no body as text',);
            expect(read.problems.join('\n',),).toContain('brief 1 holds no report as text',);
          },
        },),
        it({
          name: 'refuses files and waits_for that are no lists of names',
          fn: async () => {
            expect(readOne({
              ...A_WHOLE_BRIEF,
              files: 'package/a/src/a.ts',
            },).problems.join('\n',),).toContain('holds files that is no list of file paths',);
            expect(readOne({
              ...A_WHOLE_BRIEF,
              waits_for: [1, 2,],
            },).problems.join('\n',),).toContain('holds waits_for that is no list of round names',);
          },
        },),
        it({
          name: 'refuses a body whose headings or one thing are not there, naming each sentence it lacks',
          fn: async () => {
            /**
             What the brief answered.
             */
            const read = readOne({
              ...A_WHOLE_BRIEF,
              body: '# A round\n\nRead the file.\n',
            },);
            expect(read.problems,).toHaveLength(3,);
            expect(read.problems.join('\n',),).toContain('has a body that does not begin "## What this is"',);
            expect(read.problems.join('\n',),).toContain('has a body that holds no "## Your task"',);
            expect(read.problems.join('\n',),).toContain('has a body that holds no "One thing:"',);
          },
        },),
        it({
          name: 'reads a wrapper-rented brief and a driver-host brief, and both are kinds this package reads',
          fn: async () => {
            expect(readOne({
              ...A_WHOLE_BRIEF,
              kind: 'wrapper-rented',
            },).brief?.kind,).toBe('wrapper-rented',);
            expect(readOne(A_WHOLE_BRIEF,).brief?.kind,).toBe('driver-host',);
          },
        },),
      ],
    },),
  ],
},);
