/**
 Cases for the state a record step carries: every check that keeps a red list carries it with a passed check, so the next
 push reads the record instead of calling it malformed and running everything.

 @module
 */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import {
  CHECK_CATALOGUE,
  carryTokenOf,
  planOf,
  recordedOf,
  recordStepNameOf,
  type ChangedPaths,
  type CheckDecision,
  type PushCheck,
} from '../dist/final/node/ci-push-checks-testing.mjs';

/**
 The commit the record names.
 */
const PASSED = 'a'.repeat(40,);
/**
 The commit of the push that did not need the check.
 */
const SKIPPED = 'b'.repeat(40,);

/**
 The checks of the catalogue that keep a red list.
 */
const CHECKS_WITH_STATE: readonly PushCheck[] = CHECK_CATALOGUE.filter(function keepsState(check,): boolean {
  return [
    'closure-rust',
    'oxlint-packages',
    'package-tests',
    'rust-lint',
    'windows-crate-tests',
    'windows-firewall-tests',
  ].includes(check.id,);
},);

await describe({
  name: '',
  children: [
    describe({
      name: carryTokenOf.name,
      children: CHECKS_WITH_STATE.map(function caseOfCheck(check,) {
        return it({
          name: `carries an empty red list with the pass of ${check.id} on a push that did not need it, and the next push reads it`,
          fn: async () => {
            /**
             What the quick job's carry step writes for the check.
             */
            const carry = carryTokenOf({
              check,
              kind: 'push-main',
              decision: {
                id: check.id,
                run: false,
                start: PASSED,
                reason: 'nothing it reads changed',
                record: 'always',
                fail: false,
              },
              record: {
                kind: 'found',
                commit: PASSED,
                state: 'state=0',
              },
              headCommit: SKIPPED,
            },);
            /**
             What the store reads back from that step's name.
             */
            const [mark,] = recordedOf(`${recordStepNameOf({ check, },)} ${carry}`,);
            expect(mark?.state,).toBe('state=0',);
            /**
             The next push's plan, which changed only a file no package reads.
             */
            const decisions: readonly CheckDecision[] = await planOf({
              kind: 'push-main',
              headCommit: 'c'.repeat(40,),
              baseCommit: '',
              dayStart: '',
              checks: [check,],
              graph: {
                folderOfName: new Map(),
                declares: new Map(),
              },
              cargoFolders: new Set(['package/a/core',],),
              recordOf: function carried() {
                return {
                  kind: 'found',
                  commit: mark?.passed ?? '',
                  ...(mark?.state === undefined ? {} : { state: mark.state, }),
                };
              },
              changedPathsFrom: async function readme(start: string,): Promise<ChangedPaths> {
                return {
                  start,
                  paths: new Set(['README.md',],),
                };
              },
            },);
            expect(decisions[0]?.run,).toBe(false,);
          },
        },);
      },),
    },),
  ],
},);
