/**
 What a failed command said, taken from both ends of what it printed, which is what the one line a start prints about a failed build or
 a failed step carries (issue 6792).
 */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import {
  complaintAndStatusOf,
  complaintOf,
} from '../dist/final/node/index.mjs';

//region Constants

/**
 The first line of a bundler's complaint, in the shape rolldown prints it: the announcement first, the resolved error after it.
 */
const FIRST_COMPLAINT_LINE = ' ERROR  Build failed with 1 error:';

/**
 The last line of the same complaint, which is where rolldown names the file and the line it failed on.
 */
const LAST_COMPLAINT_LINE = "   ╭─[ src/index.ts:1:23 ]";

/**
 A line a command printed that holds nothing, which a complaint drops rather than carrying an empty line.
 */
const BLANK_LINE = '   ';

//endregion Constants

await describe({
  name: '',
  children: [
    describe({
      name: complaintOf.name,
      children: [
        it({
          name: 'keeps the first and the last line of the standard error, which is where a bundler announces and names the failure',
          fn: async () => {
            const complaint = complaintOf({
              answered: {
                status: 1,
                stdout: '',
                stderr: `${FIRST_COMPLAINT_LINE}\n\n${LAST_COMPLAINT_LINE}\n`,
              },
            },);

            expect(complaint,).toBe(`${FIRST_COMPLAINT_LINE.trim()} ... ${LAST_COMPLAINT_LINE.trim()}`,);
          },
        },),
        it({
          name: 'names one line once when the command printed a single line',
          fn: async () => {
            const complaint = complaintOf({
              answered: {
                status: 1,
                stdout: '',
                stderr: `${FIRST_COMPLAINT_LINE}\n`,
              },
            },);

            expect(complaint,).toBe(FIRST_COMPLAINT_LINE.trim(),);
          },
        },),
        it({
          name: 'reads the standard output when nothing was said on the standard error, which is a script printing its reason',
          fn: async () => {
            const complaint = complaintOf({
              answered: {
                status: 1,
                stdout: `${BLANK_LINE}\nno listing: the endpoint answered 503\n`,
                stderr: '',
              },
            },);

            expect(complaint,).toBe('no listing: the endpoint answered 503',);
          },
        },),
        it({
          name: 'answers nothing when the command printed nothing at all',
          fn: async () => {
            const complaint = complaintOf({
              answered: {
                status: 1,
                stdout: '',
                stderr: '\n\n',
              },
            },);

            expect(complaint,).toBe('',);
          },
        },),
        it({
          name: 'cuts a complaint to the bytes a line keeps, because a bundler prints a stack of its own',
          fn: async () => {
            /** The line a command printed, which is longer than a line of a complaint keeps. */
            const long = 'x'.repeat(400,);

            const complaint = complaintOf({
              answered: {
                status: 1,
                stdout: '',
                stderr: `${long}\n`,
              },
            },);

            expect(complaint,).toHaveLength(240,);
          },
        },),
      ],
    },),
    describe({
      name: complaintAndStatusOf.name,
      children: [
        it({
          name: 'gives the status and what the command said after it',
          fn: async () => {
            const said = complaintAndStatusOf({
              answered: {
                status: 2,
                stdout: '',
                stderr: 'mise ERROR Task build extends template build which was not found\n',
              },
            },);

            expect(said,).toBe('2: mise ERROR Task build extends template build which was not found',);
          },
        },),
        it({
          name: 'gives the status alone when the command said nothing',
          fn: async () => {
            const said = complaintAndStatusOf({
              answered: {
                status: 1,
                stdout: '',
                stderr: '',
              },
            },);

            expect(said,).toBe('1',);
          },
        },),
      ],
    },),
  ],
},);
