/**
 What the lines of an add say: which of the wrapper's two windows holds for the step it names, and whether a line is a sign that the
 add is working or only a clock counting.

 The lines these controls read are the wrapper's own, copied from a real capture of 2026-11-27
 (`~/temp/agent/pi-runs/issue-6534-trash-removal-control-holds-threaded-start-failure.log`, quoted in the package's README) and built
 by `notice_line_on_route` in `package/git-policy/cli/src/native/worktree/add_standing_notice.rs` and by `child_wait_line` in
 `package/git-policy/cli/src/native/push/wait_progress.rs`. The two that stand for no capture are named where they are defined.

 @module
 */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import {
  type ReadingOfAnAdd,
  aFreshReading,
  meaningOfALine,
} from '../dist/final/node/index.mjs';

//region The lines a control reads

/**
 The notice of a step of the add's own work, from the capture named in this file's doc.
 */
const COPYING_NOTICE = 'monochromatic-git-policy-cli: `git worktree add` is still running after 125 seconds; it is copying the '
  + 'ignored files into the new worktree. Nothing here waits for another command to finish, so a step that lasts is working rather '
  + 'than stuck, and a step that fails names what failed.';

/**
 The notice of a Git run the wrapper counts as a quick query step, built as `notice_line_on_route` builds it.
 */
const QUICK_RUN_NOTICE = 'monochromatic-git-policy-cli: `git worktree add` is still running after 5 seconds; it is in Git\'s own '
  + '`git rev-parse`. Nothing here waits for another command to finish, so a step that lasts is working rather than stuck, and a '
  + 'step that fails names what failed.';

/**
 The notice of a Git child the wrapper waits for, from the capture named in this file's doc.
 */
const CHILD_NOTICE = 'monochromatic-git-policy-cli: still waiting for git ls-files --others --exclude-standard --directory '
  + '--no-empty-directory -z, a bulk step (process 930303) after 10 seconds; it is ended only after 300 seconds with no sign of '
  + 'work (CLI_GIT_CHILD_WAIT_SECONDS changes this). Hint: it is still running; if it looks stuck, check it with `ps` and report it.';

/**
 A line of Git's own progress meter, from the same capture.
 */
const METER_LINE = 'Updating files: 100% (26836/26836), done.';

//endregion The lines a control reads

//region Readings a control builds

/**
 Reads one line against the reading before it, and answers what the lines say after it.

 @param reading - what the lines said before it

 @param line - the line to read

 @returns whether it is a sign of work, and the reading after it

 @example
 ```ts
 const after = readOneLine({ reading: aFreshReading(), line: COPYING_NOTICE });
 ```
 */
function readOneLine({
  reading,
  line,
}: {
  readonly reading: ReadingOfAnAdd;
  readonly line: string;
},): { readonly signOfWork: boolean; readonly reading: ReadingOfAnAdd } {
  return meaningOfALine({
    reading,
    line,
  },);
}

//endregion Readings a control builds

await describe({
  name: '',
  children: [
    describe({
      name: meaningOfALine.name,
      children: [
        it({
          name: 'counts the first notice of a step as a sign of work, and says which window that step runs under',
          fn: async () => {
            /**
             What the first line of an add says.
             */
            const first = readOneLine({
              reading: aFreshReading(),
              line: COPYING_NOTICE,
            },);
            expect(first.signOfWork,).toBe(true,);
            expect(first.reading.stepClass,).toBe('bulk',);
            expect(first.reading.stepWords,).toContain('copying the ignored files',);
          },
        },),
        it({
          name: 'counts a notice that only counts while the same step goes on as no sign of work',
          fn: async () => {
            /**
             The reading after the add said which step it is in.
             */
            const said = readOneLine({
              reading: aFreshReading(),
              line: COPYING_NOTICE,
            },).reading;
            /**
             What the same notice says fifteen seconds later.
             */
            const later = readOneLine({
              reading: said,
              line: COPYING_NOTICE.replace('125', '140',),
            },);
            expect(later.signOfWork,).toBe(false,);
          },
        },),
        it({
          name: 'counts a notice of another step as a sign of work, and follows the window that step runs under',
          fn: async () => {
            /**
             The reading after the add was copying.
             */
            const copying = readOneLine({
              reading: aFreshReading(),
              line: COPYING_NOTICE,
            },).reading;
            /**
             What the add says when it enters a Git run the wrapper counts as a query.
             */
            const inAQuery = readOneLine({
              reading: copying,
              line: QUICK_RUN_NOTICE,
            },);
            expect(inAQuery.signOfWork,).toBe(true,);
            expect(inAQuery.reading.stepClass,).toBe('quick-query',);
          },
        },),
        it({
          name: 'counts a notice of the same Git run again as no sign of work, although its seconds grow',
          fn: async () => {
            /**
             The reading after the add entered the query.
             */
            const inAQuery = readOneLine({
              reading: aFreshReading(),
              line: QUICK_RUN_NOTICE,
            },).reading;
            /**
             What the same run's next notice says.
             */
            const again = readOneLine({
              reading: inAQuery,
              line: QUICK_RUN_NOTICE.replace('5 seconds', '15 seconds',),
            },);
            expect(again.signOfWork,).toBe(false,);
            expect(again.reading.stepClass,).toBe('quick-query',);
          },
        },),
        it({
          name: 'counts a notice of a child the add had not waited for as a sign of work, and one about the same child as none',
          fn: async () => {
            /**
             What the first notice of that child says.
             */
            const first = readOneLine({
              reading: aFreshReading(),
              line: CHILD_NOTICE,
            },);
            expect(first.signOfWork,).toBe(true,);
            /**
             What the same child's next notice says.
             */
            const again = readOneLine({
              reading: first.reading,
              line: CHILD_NOTICE.replace('after 10 seconds', 'after 20 seconds',),
            },);
            expect(again.signOfWork,).toBe(false,);
            /**
             What a notice of another child says.
             */
            const another = readOneLine({
              reading: again.reading,
              line: CHILD_NOTICE.replace('930303', '942519',),
            },);
            expect(another.signOfWork,).toBe(true,);
          },
        },),
        it({
          name: 'counts any line that is no timer notice as a sign of work, because only something that happened prints one',
          fn: async () => {
            /**
             What Git's own meter says.
             */
            const meter = readOneLine({
              reading: aFreshReading(),
              line: METER_LINE,
            },);
            expect(meter.signOfWork,).toBe(true,);
            // Such a line says nothing of the step, so the window the lines last named holds until another notice names one.
            expect(meter.reading,).toEqual(aFreshReading(),);
          },
        },),
        it({
          name: 'counts an empty line as no sign of work',
          fn: async () => {
            expect(readOneLine({
              reading: aFreshReading(),
              line: '   ',
            },).signOfWork,).toBe(false,);
          },
        },),
      ],
    },),
  ],
},);
