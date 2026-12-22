import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import type { AttemptRecord, } from './ledger-fixture.ts';
import type {
  Expectations,
} from './scenario-model-fixture.ts';
import {
  FAR_HUNK,
  FIRST_AGENT_LABEL,
  FIRST_HUNK,
  HUNK_LINES,
  SECOND_AGENT_LABEL,
  SHARED_LINES,
  linesOf,
  overlappingSecondStart,
  sharedHunkContent,
} from './shared-file-hunk-fixture.ts';
import {
  type SharedHunkRun,
  sharedNonOverlappingExpectations,
  sharedOverlapExpectations,
} from './shared-file-hunk-expectations-fixture.ts';

//region Fixtures

/**
 Repository path of the shared file.
 */
const SHARED_PATH = 'shared.txt';

/**
 Stand-in for the wrapper's replay-conflict finding,
 in the same shape as `scenario-model.unit.test.ts`'s `FINDING`;
 only its code and path are read here.
 */
const CONFLICT_FINDING = '{"schemaVersion":1,"sequence":0,"type":"core-finding","trigger":"pre-forward","coreId":"concurrent-commit","code":"concurrent-commit/replay-conflict","message":"overlap on `shared.txt`"}\n';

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
function preparedArrivals(): SharedHunkRun['arrivals'] {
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
 Whether two hunk starts share at least one rewritten line.

 @param left - first hunk start

 @param right - second hunk start

 @returns true when the two hunks intersect
 */
function overlap({
  left,
  right,
}: Readonly<{
  left: number;
  right: number;
}>,): boolean {
  return Math.max(
    left,
    right,
  ) < Math.min(
    left + HUNK_LINES,
    right + HUNK_LINES,
  );
}

//endregion Fixtures

await describe({
  name: 'shared-file hunk overlap',
  children: [
    it({
      name: 'every seeded overlapping hunk start overlaps the first hunk',
      fn: async () => {
        /**
         Seeded first hunk starts whose overlapping second hunk does not intersect it.
         */
        const misses: Readonly<{
          firstFrom: number;
          secondFrom: number;
        }>[] = [];
        for (let firstFrom = FIRST_HUNK.min; firstFrom <= FIRST_HUNK.max; firstFrom++) {
          /**
           Second agent's hunk start.
           */
          const secondFrom = overlappingSecondStart(firstFrom,);
          if (!overlap({
            left: firstFrom,
            right: secondFrom,
          },))
            misses.push({
              firstFrom,
              secondFrom,
            },);
        }
        expect(misses,).toEqual([],);
      },
    },),
    it({
      name: 'independently prepares each agent hunk on the base',
      fn: async () => {
        /**
         Base lines before either agent edits.
         */
        const lines = baseLines();
        /**
         Content of both preparations.
         */
        const content = sharedHunkContent({
          baseLines: lines,
          firstFrom: FIRST_HUNK.min,
          secondFrom: FAR_HUNK.min,
        },);
        /**
         First agent's prepared lines.
         */
        const firstLines = linesOf(content.first,);
        /**
         Second agent's prepared lines.
         */
        const secondLines = linesOf(content.second,);
        expect(firstLines[FIRST_HUNK.min],).toBe(`${lines[FIRST_HUNK.min]} ${FIRST_AGENT_LABEL}_edit_${String(FIRST_HUNK.min,)}`,);
        expect(firstLines[FAR_HUNK.min],).toBe(lines[FAR_HUNK.min],);
        expect(secondLines[FIRST_HUNK.min],).toBe(lines[FIRST_HUNK.min],);
        expect(secondLines[FAR_HUNK.min],).toBe(`${lines[FAR_HUNK.min]} ${SECOND_AGENT_LABEL}_edit_${String(FAR_HUNK.min,)}`,);
      },
    },),
  ],
},);

await describe({
  name: 'shared-file expectations',
  children: [
    it({
      name: 'accepts two far-apart independent hunks that both land',
      fn: async () => {
        /**
         Intended content of both preparations.
         */
        const content = sharedHunkContent({
          baseLines: baseLines(),
          firstFrom: FIRST_HUNK.min,
          secondFrom: FAR_HUNK.min,
        },);
        /**
         Positive-control run.
         */
        const run: SharedHunkRun = {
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
          tip: content.combined,
          content,
        };
        expectFailures(
          sharedNonOverlappingExpectations(run,),
          [],
        );
      },
    },),
    it({
      name: 'rejects a tip that lost the first agent hunk',
      fn: async () => {
        /**
         Intended content of both preparations.
         */
        const content = sharedHunkContent({
          baseLines: baseLines(),
          firstFrom: FIRST_HUNK.min,
          secondFrom: FAR_HUNK.min,
        },);
        /**
         Planted run whose tip holds only the second agent's hunk.
         */
        const run: SharedHunkRun = {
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
        };
        expectFailures(
          sharedNonOverlappingExpectations(run,),
          ['tip-holds-both-hunks',],
        );
      },
    },),
    it({
      name: 'rejects a second agent that captured the first agent hunk too',
      fn: async () => {
        /**
         Intended content of both preparations.
         */
        const content = sharedHunkContent({
          baseLines: baseLines(),
          firstFrom: FIRST_HUNK.min,
          secondFrom: FAR_HUNK.min,
        },);
        /**
         Planted run whose second preparation is not independent.
         */
        const run: SharedHunkRun = {
          attempts: [
            attemptOf({
              label: FIRST_AGENT_LABEL,
              exitCode: 0,
              captured: content.first,
            },),
            attemptOf({
              label: SECOND_AGENT_LABEL,
              exitCode: 0,
              captured: content.combined,
            },),
          ],
          arrivals: preparedArrivals(),
          tip: content.combined,
          content,
        };
        expectFailures(
          sharedNonOverlappingExpectations(run,),
          ['prepared-content-matches-intended',],
        );
      },
    },),
    it({
      name: 'accepts overlapping independent hunks with the first landing and the second conflicted',
      fn: async () => {
        /**
         First agent's hunk start.
         */
        const firstFrom = FIRST_HUNK.min;
        /**
         Intended content of both preparations.
         */
        const content = sharedHunkContent({
          baseLines: baseLines(),
          firstFrom,
          secondFrom: overlappingSecondStart(firstFrom,),
        },);
        /**
         Positive-control run.
         */
        const run: SharedHunkRun = {
          attempts: [
            attemptOf({
              label: FIRST_AGENT_LABEL,
              exitCode: 0,
              captured: content.first,
            },),
            attemptOf({
              label: SECOND_AGENT_LABEL,
              exitCode: 1,
              captured: content.second,
              stderr: CONFLICT_FINDING,
            },),
          ],
          arrivals: preparedArrivals(),
          tip: content.first,
          content,
        };
        expectFailures(
          sharedOverlapExpectations(run,),
          [],
        );
      },
    },),
    it({
      name: 'rejects an already-committed finding where a replay conflict is required',
      fn: async () => {
        /**
         First agent's hunk start.
         */
        const firstFrom = FIRST_HUNK.min;
        /**
         Intended content of both preparations.
         */
        const content = sharedHunkContent({
          baseLines: baseLines(),
          firstFrom,
          secondFrom: overlappingSecondStart(firstFrom,),
        },);
        /**
         Planted run whose failing second attempt reports already-committed.
         */
        const run: SharedHunkRun = {
          attempts: [
            attemptOf({
              label: FIRST_AGENT_LABEL,
              exitCode: 0,
              captured: content.first,
            },),
            attemptOf({
              label: SECOND_AGENT_LABEL,
              exitCode: 1,
              captured: content.second,
              stderr: ALREADY_COMMITTED_FINDING,
            },),
          ],
          arrivals: preparedArrivals(),
          tip: content.first,
          content,
        };
        expectFailures(
          sharedOverlapExpectations(run,),
          ['conflict-reported',],
        );
      },
    },),
    it({
      name: 'rejects overlapping hunks that both land instead of reporting a conflict',
      fn: async () => {
        /**
         First agent's hunk start.
         */
        const firstFrom = FIRST_HUNK.min;
        /**
         Intended content of both preparations.
         */
        const content = sharedHunkContent({
          baseLines: baseLines(),
          firstFrom,
          secondFrom: overlappingSecondStart(firstFrom,),
        },);
        /**
         Planted run where the second overlapping attempt succeeds.
         */
        const run: SharedHunkRun = {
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
          tip: content.first,
          content,
        };
        expectFailures(
          sharedOverlapExpectations(run,),
          [
            'first-lands',
            'one-lands',
            'conflict-reported',
          ],
        );
      },
    },),
    it({
      name: 'rejects overlapping hunks whose tip is not the first agent edit',
      fn: async () => {
        /**
         First agent's hunk start.
         */
        const firstFrom = FIRST_HUNK.min;
        /**
         Intended content of both preparations.
         */
        const content = sharedHunkContent({
          baseLines: baseLines(),
          firstFrom,
          secondFrom: overlappingSecondStart(firstFrom,),
        },);
        /**
         Planted run whose tip changed when the conflicting second attempt did not land.
         */
        const run: SharedHunkRun = {
          attempts: [
            attemptOf({
              label: FIRST_AGENT_LABEL,
              exitCode: 0,
              captured: content.first,
            },),
            attemptOf({
              label: SECOND_AGENT_LABEL,
              exitCode: 1,
              captured: content.second,
              stderr: CONFLICT_FINDING,
            },),
          ],
          arrivals: preparedArrivals(),
          tip: content.second,
          content,
        };
        expectFailures(
          sharedOverlapExpectations(run,),
          ['tip-holds-first-hunk',],
        );
      },
    },),
  ],
},);
