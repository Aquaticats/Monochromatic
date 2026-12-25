import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import {
  buildBranchHeadArguments,
  buildCompareArguments,
  movedForward,
  parseBranchComparison,
  parseBranchHead,
} from './branch-api.ts';
import { comparisonStatuses } from './constants.ts';
import { CrateReleaseError } from './error.ts';

/**
 Two full object names.
 */
const base = 'a'.repeat(40);
const head = 'b'.repeat(40);

/**
 Run a call that must throw and return what it threw.

 @param action - call under test
 @returns the thrown value
 */
function thrownBy(action: () => unknown): unknown {
  try {
    action();
  }
  catch (error) {
    return error;
  }
  return undefined;
}

await describe({
  name: '',
  children: [
    describe({
      name: buildBranchHeadArguments.name,
      children: [
        it({
          name: 'reads the reference of the branch under heads',
          fn: async () => {
            expect(buildBranchHeadArguments({ repo: 'o/r', branch: 'release/0.6' })).toEqual([
              'api',
              'repos/o/r/git/ref/heads/release/0.6',
            ]);
          },
        }),
        it({
          name: 'refuses a repository or a branch that could change the endpoint',
          fn: async () => {
            expect(thrownBy(() => buildBranchHeadArguments({ repo: 'o', branch: 'main' }))).toBeInstanceOf(CrateReleaseError);
            expect(thrownBy(() => buildBranchHeadArguments({ repo: 'o/r', branch: '../x' }))).toBeInstanceOf(CrateReleaseError);
            expect(thrownBy(() => buildBranchHeadArguments({ repo: 'o/r', branch: '-main' }))).toBeInstanceOf(CrateReleaseError);
          },
        }),
      ],
    }),
    describe({
      name: parseBranchHead.name,
      children: [
        it({
          name: 'reads the commit the reference points to',
          fn: async () => {
            expect(
              parseBranchHead(JSON.stringify({ object: { type: 'commit', sha: head } })),
            ).toEqual({
              found: true,
              value: head,
            });
          },
        }),
        ...[
          ['text that is not JSON', 'not json'],
          ['an answer without an object', '{}'],
          ['a reference to a tag object', JSON.stringify({ object: { type: 'tag', sha: head } })],
          ['a name that is not a full object name', JSON.stringify({ object: { type: 'commit', sha: 'abc' } })],
          ['a name that is not text', JSON.stringify({ object: { type: 'commit', sha: 5 } })],
        ].map(function missingCase([label = '', body = '']) {
          return it({
            name: `reports no head for ${label}`,
            fn: async () => {
              expect(parseBranchHead(body).found).toBe(false);
            },
          });
        }),
      ],
    }),
    describe({
      name: buildCompareArguments.name,
      children: [
        it({
          name: 'compares the base with the head by their full names',
          fn: async () => {
            expect(buildCompareArguments({ repo: 'o/r', base, head })).toEqual([
              'api',
              `repos/o/r/compare/${base}...${head}`,
            ]);
          },
        }),
        it({
          name: 'refuses a commit that is not a full object name, so no text can change the endpoint',
          fn: async () => {
            expect(thrownBy(() => buildCompareArguments({ repo: 'o/r', base: 'main', head }))).toBeInstanceOf(CrateReleaseError);
            expect(thrownBy(() => buildCompareArguments({ repo: 'o/r', base, head: `${head}/../x` }))).toBeInstanceOf(CrateReleaseError);
            expect(thrownBy(() => buildCompareArguments({ repo: 'x', base, head }))).toBeInstanceOf(CrateReleaseError);
          },
        }),
      ],
    }),
    describe({
      name: parseBranchComparison.name,
      children: [
        it({
          name: 'reads the status, whatever else the answer holds',
          fn: async () => {
            const body = JSON.stringify({ status: comparisonStatuses.ahead, files: [{ filename: 'a' }] });
            expect(parseBranchComparison(body)).toEqual({
              found: true,
              value: { status: comparisonStatuses.ahead },
            });
          },
        }),
        ...[
          ['text that is not JSON', 'not json'],
          ['an answer that is not an object', '[]'],
          ['an answer without a status', JSON.stringify({ files: [] })],
        ].map(function missingCase([label = '', body = '']) {
          return it({
            name: `reports no comparison for ${label}`,
            fn: async () => {
              expect(parseBranchComparison(body).found).toBe(false);
            },
          });
        }),
      ],
    }),
    describe({
      name: movedForward.name,
      children: [
        ...Object.values(comparisonStatuses).map(function forwardCase(status) {
          return it({
            name: `accepts a head that is ${status}`,
            fn: async () => {
              expect(movedForward({ status })).toBe(true);
            },
          });
        }),
        ...['behind', 'diverged', ''].map(function otherCase(status) {
          return it({
            name: `refuses a head that is ${JSON.stringify(status)}, which does not hold the base`,
            fn: async () => {
              expect(movedForward({ status })).toBe(false);
            },
          });
        }),
      ],
    }),
  ],
});
