import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import { splitLines, } from './content-fixture.ts';
import type { AttemptRecord, } from './ledger-fixture.ts';
import type { Expectations, } from './scenario-model-fixture.ts';
import {
  FIRST_AGENT_LABEL,
  FIRST_LINE,
  PLACEMENTS,
  SECOND_AGENT_LABEL,
  SHARED_LINES,
  type AdjacentPlacement,
  adjacentEditContent,
} from './subsumption-adjacent-edits-fixture.ts';
import {
  type AdjacentRun,
  adjacentExpectations,
} from './subsumption-adjacent-edits-expectations-fixture.ts';

//region Fixtures

/**
 Repository path of the shared file.
 */
const SHARED_PATH = 'shared.txt';

/**
 Stand-in for the wrapper's already-committed finding;
 only its code is read here.
 */
const ALREADY_COMMITTED_FINDING = '{"schemaVersion":1,"sequence":0,"type":"core-finding","trigger":"pre-forward","coreId":"concurrent-commit","code":"concurrent-commit/already-committed","message":"nothing is left to commit"}\n';

/**
 Base lines of the shared file.

 @returns base lines
 */
function baseLines(): readonly string[] {
  return Array.from(
    { length: SHARED_LINES, },
    function line(
      _unused,
      index,
    ) {
      return `base line ${String(index,)}`;
    },
  );
}

/**
 A settled attempt carrying captured text for the shared path.

 @param label - agent label

 @param exitCode - wrapper exit code

 @param captured - recorded captured text

 @param stderr - wrapper standard error, when the attempt failed

 @returns complete attempt record
 */
function attemptOf({
  label,
  exitCode,
  captured,
  stderr,
}: Readonly<{
  label: string;
  exitCode: number;
  captured: string;
  stderr?: string;
}>,): AttemptRecord {
  return {
    label,
    token: `E2E-TOKEN-${label}`,
    mode: 'explicit',
    selectedPaths: [SHARED_PATH,],
    captured: [{
      path: SHARED_PATH,
      bytes: Buffer.from(captured,),
    },],
    startedAt: 0,
    headBefore: 'seed-commit',
    expectedBranch: 'main',
    outcome: {
      exitCode,
      stdout: '',
      stderr: stderr ?? '',
      durationMs: 1,
    },
    killed: false,
    requiresRemote: true,
  };
}

/**
 Arrivals where both agents reached the preparation marker.

 @returns marker arrivals in agent order
 */
function preparedArrivals(): AdjacentRun['arrivals'] {
  return [{
    label: FIRST_AGENT_LABEL,
    arrival: 'marker',
  }, {
    label: SECOND_AGENT_LABEL,
    arrival: 'marker',
  },];
}

/**
 Names of the expectations that do not hold.

 @param expectations - expectation records to inspect

 @returns failing expectation names in order
 */
function failedNames(expectations: Expectations,): readonly string[] {
  return expectations.filter(function failed(expectation,) {
    return !expectation.holds;
  },)
    .map(function name(expectation,) {
      return expectation.name;
    },);
}

/**
 Asserts which expectations fail.

 @param expectations - expectation records to inspect

 @param expected - expected failing names
 */
function expectFailures(
  expectations: Expectations,
  expected: readonly string[],
): void {
  expect(failedNames(expectations,),).toEqual(expected,);
}

/**
 A run with both adjacent edits succeeding.

 @param at - first agent's line

 @param placement - second agent's placement

 @returns adjacent run
 */
function successfulRun({
  at,
  placement,
}: Readonly<{
  at: number;
  placement: AdjacentPlacement;
}>,): AdjacentRun {
  /**
   Intended content of both preparations.
   */
  const content = adjacentEditContent({
    baseLines: baseLines(),
    at,
    placement,
  },);
  return {
    attempts: [
      attemptOf({
        label: FIRST_AGENT_LABEL,
        exitCode: 0,
        captured: content.first,
      },),
      attemptOf({
        label: SECOND_AGENT_LABEL,
        exitCode: 0,
        captured: content.second,
      },),
    ],
    arrivals: preparedArrivals(),
    tip: content.second,
    content,
    at,
    placement,
  };
}

//endregion Fixtures

await describe({
  name: 'adjacent shared-file content',
  children: [
    it({
      name: 'places the second agent edit next to the first for every seeded line and placement',
      fn: async () => {
        /**
         Base lines before either agent edits.
         */
        const lines = baseLines();
        /**
         Placed first agent samples whose second edit is not adjacent as the placement says.
         */
        const misses: Readonly<{
          at: number;
          placement: AdjacentPlacement;
        }>[] = [];
        for (let at = FIRST_LINE.min; at <= FIRST_LINE.max; at++) {
          for (const placement of PLACEMENTS) {
            /**
             Intended content of both preparations.
             */
            const content = adjacentEditContent({
              baseLines: lines,
              at,
              placement,
            },);
            /**
             Lines with the first agent's edit only.
             */
            const firstLines = splitLines(Buffer.from(content.first,),);
            /**
             Lines with both edits.
             */
            const secondLines = splitLines(Buffer.from(content.second,),);
            if ((firstLines[at] !== `${FIRST_AGENT_LABEL} edit ${String(at,)}`)
              || (secondLines[at] !== `${FIRST_AGENT_LABEL} edit ${String(at,)}`)) {
              misses.push({
                at,
                placement,
              },);
              continue;
            }
            if (placement === 'insert') {
              if ((secondLines.length !== (lines.length + 1))
                || (secondLines[at + 1] !== `${SECOND_AGENT_LABEL} insert ${String(at + 1,)}`))
                misses.push({
                  at,
                  placement,
                },);
              continue;
            }
            /**
             Line the second agent rewrites.
             */
            const target = placement === 'after' ? at + 1 : at - 1;
            if (secondLines[target] !== `${SECOND_AGENT_LABEL} edit ${String(target,)}`)
              misses.push({
                at,
                placement,
              },);
          }
        }
        expect(misses,).toEqual([],);
      },
    },),
  ],
},);

await describe({
  name: 'adjacent shared-file expectations',
  children: [
    it({
      name: 'accepts two adjacent edits that land with the second agent captured bytes',
      fn: async () => {
        /**
         Successful run.
         */
        const run = successfulRun({
          at: FIRST_LINE.min,
          placement: 'after',
        },);
        expectFailures(
          adjacentExpectations(run,),
          [],
        );
      },
    },),
    it({
      name: 'rejects a tip that lost the second agent edit',
      fn: async () => {
        /**
         Planted successful-looking run whose tip holds only the first edit.
         */
        const planted = successfulRun({
          at: FIRST_LINE.min,
          placement: 'after',
        },);
        expectFailures(
          adjacentExpectations({
            ...planted,
            tip: planted.content.first,
          },),
          ['second-landed-as-captured',],
        );
      },
    },),
    it({
      name: 'rejects a second agent that captured only the first edit',
      fn: async () => {
        /**
         Planted run whose second attempt lacks its own edit.
         */
        const planted = successfulRun({
          at: FIRST_LINE.min,
          placement: 'insert',
        },);
        expectFailures(
          adjacentExpectations({
            ...planted,
            attempts: [planted.attempts[0], attemptOf({
              label: SECOND_AGENT_LABEL,
              exitCode: 0,
              captured: planted.content.first,
            },),],
          },),
          ['prepared-content-matches-intended',],
        );
      },
    },),
    it({
      name: 'rejects a first agent that failed as already committed',
      fn: async () => {
        /**
         Planted run whose first attempt reports already-committed.
         */
        const planted = successfulRun({
          at: FIRST_LINE.min,
          placement: 'before',
        },);
        expectFailures(
          adjacentExpectations({
            ...planted,
            attempts: [attemptOf({
              label: FIRST_AGENT_LABEL,
              exitCode: 1,
              captured: planted.content.first,
              stderr: ALREADY_COMMITTED_FINDING,
            },), planted.attempts[1],],
          },),
          ['all-commits-succeed',],
        );
      },
    },),
    it({
      name: 'rejects an agent that settled before the preparation marker',
      fn: async () => {
        /**
         Planted run whose second agent never reached the preparation marker.
         */
        const planted = successfulRun({
          at: FIRST_LINE.min,
          placement: 'after',
        },);
        expectFailures(
          adjacentExpectations({
            ...planted,
            arrivals: [{
              label: FIRST_AGENT_LABEL,
              arrival: 'marker',
            }, {
              label: SECOND_AGENT_LABEL,
              arrival: 'settled',
            },],
          },),
          ['agents-prepared-before-either-landed',],
        );
      },
    },),
  ],
},);
