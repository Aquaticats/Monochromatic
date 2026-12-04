/**
 What the daily update reads out of a plain `mpm-shadow update`'s report, and the status it reads it from.

 The texts are the ones a real run of the command printed (see `daily-update-toolchain-hold-fixture.ts`), and the status
 is held to the command's own constant and README by reading both files.

 @module
 */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import {
  readFile,
} from 'node:fs/promises';

import {
  firstWord,
  heldToolMarker,
  heldToolOf,
  NO_HELD_TOOL,
  readUpdateReport,
  THE_UPDATE_HELD_TOOLS_EXIT_CODE,
} from '../dist/final/node/testing.mjs';
import {
  REPORT_LOOKUPS_FAILED,
  REPORT_NOTHING_LOOKED_UP,
  REPORT_NOTHING_MOVED_ONE_HELD,
  REPORT_ONE_HELD_REST_MOVED,
  REPORT_ONLY_LOOKUP_TOOL_HELD,
} from './daily-update-toolchain-hold-fixture.ts';

/**
 The reason the captured report gives for the held tool.
 */
const NODE_REASON = 'SHASUMS256.txt of Node.js 26.14.0 has no row for node-v26.14.0-linux-arm64-musl.tar.gz';

/**
 The marker the issue for a held tool carries, as the hold suite's stand-in tracker answers with it.
 */
const NODE_MARKER = '<!-- toolchain-daily-update held=node -->';

/**
 The words the command's own source declares its held status with, `pub const THE_UPDATE_HELD_TOOLS_EXIT_CODE: i32 = `
 (`package/mpm-shadow/cli/src/constants.rs`), so the number is read from the declaration rather than from a pattern.
 */
const DECLARATION = 'pub const THE_UPDATE_HELD_TOOLS_EXIT_CODE: i32 = ';

await describe({
  name: 'reading the report of a toolchain update',
  children: [
    //region The status the command owns
    it({
      name: 'carries the status the command\'s own constant and README declare',
      fn: async () => {
        /**
         The command's constants, as the branch holds them.
         */
        const constants = await readFile(
          new URL('../../../../package/mpm-shadow/cli/src/constants.rs', import.meta.url,),
          'utf8',
        );
        /**
         Where the declaration of the status begins.
         */
        const declaredAt = constants.indexOf(DECLARATION,);
        expect(declaredAt,).toBeGreaterThan((-1),);
        /**
         The number the declaration holds: the digits that follow it.
         */
        const digits = constants.slice(declaredAt + DECLARATION.length,)
          .split('',)
          .findIndex(function isNoDigit(character,) {
            return (character !== undefined) && (!('0123456789'.includes(character,)));
          },);
        /**
         Where the declared number begins.
         */
        const numberAt = declaredAt + DECLARATION.length;
        /**
         Where it ends, which is the declaration's end when the file holds no digits there.
         */
        const declaredEnd = (digits === (-1)) ? constants.length : (numberAt + digits);
        /**
         The declared number, whole.
         */
        const declared = constants.slice(numberAt, declaredEnd,);
        expect(declared,).toBe(String(THE_UPDATE_HELD_TOOLS_EXIT_CODE,),);
        /**
         The command's README, where its exit codes are listed.
         */
        const readme = await readFile(
          new URL('../../../../package/mpm-shadow/cli/README.md', import.meta.url,),
          'utf8',
        );
        // The sentence the status is read for, and the list entry that declares the same number.
        expect(readme,).toContain('`update` held at least one tool whose lookup failed',);
        expect(readme,).toContain(`- \`${String(THE_UPDATE_HELD_TOOLS_EXIT_CODE,)}\`:`);
      },
    },),
    //endregion The status the command owns
    //region One held line
    it({
      name: 'reads a held line into the tool it names and the reason the command printed',
      fn: async () => {
        expect(heldToolOf(`held      node  ${NODE_REASON}`,),).toEqual({
          id: 'node',
          reason: NODE_REASON,
        },);
        // A tool's other lines hold no tool, and neither does a held line whose reason is not there.
        expect(heldToolOf('unchanged node',),).toBe(NO_HELD_TOOL,);
        expect(heldToolOf('held      node',),).toBe(NO_HELD_TOOL,);
        expect(heldToolOf('held node  a reason',),).toBe(NO_HELD_TOOL,);
        // The word a line starts with is what the summary and the tool lines are told apart by.
        expect(firstWord('toolchain update: wrote toolchain.lock.json (12 tools moved, 1 tools held)',),).toBe('toolchain',);
      },
    },),
    //endregion One held line
    //region A whole report
    it({
      name: 'reads the held tools out of a night that moved the rest, and nothing else',
      fn: async () => {
        expect(readUpdateReport({
          exitCode: THE_UPDATE_HELD_TOOLS_EXIT_CODE,
          outputScan: REPORT_ONE_HELD_REST_MOVED,
        },),).toEqual({
          kind: 'held',
          tools: [{
            id: 'node',
            reason: NODE_REASON,
          },],
          unread: [],
        },);
      },
    },),
    it({
      name: 'reads a night whose only news is the held tool as a hold, not as a night that could look nothing up',
      fn: async () => {
        const reading = readUpdateReport({
          exitCode: THE_UPDATE_HELD_TOOLS_EXIT_CODE,
          outputScan: REPORT_NOTHING_MOVED_ONE_HELD,
        },);
        expect(reading,).toEqual({
          kind: 'held',
          tools: [{
            id: 'node',
            reason: NODE_REASON,
          },],
          unread: [],
        },);
      },
    },),
    it({
      name: 'reads a night whose lookups all failed as one event, because no tool line names an answer',
      fn: async () => {
        const reading = readUpdateReport({
          exitCode: THE_UPDATE_HELD_TOOLS_EXIT_CODE,
          outputScan: REPORT_NOTHING_LOOKED_UP,
        },);
        expect(reading.kind,).toBe('nothing-was-looked-up',);
        // The plan's one entry whose request names an exact version is kept without a lookup and is not a hold.
        expect(reading.kind === 'nothing-was-looked-up' ? reading.tools.map((tool,) => tool.id,) : [],).toEqual([
          'bin',
          'mpm',
        ],);
      },
    },),
    it({
      name: 'leaves a status that is no held status to the caller, whatever the text says',
      fn: async () => {
        expect(readUpdateReport({
          exitCode: 1,
          outputScan: REPORT_LOOKUPS_FAILED,
        },),).toEqual({ kind: 'not-held', },);
        expect(readUpdateReport({
          exitCode: 0,
          outputScan: '',
        },),).toEqual({ kind: 'not-held', },);
      },
    },),
    it({
      name: 'reads a plan whose one tool that needs a lookup was held as the whole step\'s event',
      fn: async () => {
        // Every line of that report is `pinned` or `held`, so no tool answered a lookup: a plan with one tool that needs
        // one cannot tell a held tool from a night with no network, and the reading says so.
        expect(readUpdateReport({
          exitCode: THE_UPDATE_HELD_TOOLS_EXIT_CODE,
          outputScan: REPORT_ONLY_LOOKUP_TOOL_HELD,
        },).kind,).toBe('nothing-was-looked-up',);
      },
    },),
    it({
      name: 'names a line it cannot read whole, and a held status whose report names no tool',
      fn: async () => {
        /**
         A report whose last line is no line the command documents.
         */
        const reading = readUpdateReport({
          exitCode: THE_UPDATE_HELD_TOOLS_EXIT_CODE,
          outputScan: `${REPORT_NOTHING_MOVED_ONE_HELD}\nchanged every tool of the plan`,
        },);
        expect(reading.kind,).toBe('held',);
        expect(reading.kind === 'held' ? reading.unread : [],).toEqual(['changed every tool of the plan',],);
        // A status that says a tool was held over a report naming none leaves the night unreadable, never clean.
        expect(readUpdateReport({
          exitCode: THE_UPDATE_HELD_TOOLS_EXIT_CODE,
          outputScan: '',
        },),).toEqual({
          kind: 'held',
          tools: [],
          unread: [],
        },);
      },
    },),
    //endregion A whole report
    //region The marker the issue carries
    it({
      name: 'renders the marker the issue for a held tool carries, which the hold suite answers a second night with',
      fn: async () => {
        expect(heldToolMarker({ id: 'node', },),).toBe(NODE_MARKER,);
      },
    },),
    //endregion The marker the issue carries
  ],
},);
