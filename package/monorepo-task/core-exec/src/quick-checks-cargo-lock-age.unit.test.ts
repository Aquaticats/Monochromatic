/**
 The quick check that judges a changed `Cargo.lock` by the release age the repository's existing cargo-shadow check
 answers, driven with stand-in answers so no test reaches crates.io or runs cargo-shadow.

 @module
 */

import {
  mkdtempDisposable,
} from 'node:fs/promises';
import { join, } from 'node:path';

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import { scratchRoot, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';

import {
  checkChangedCargoLockAges,
  QUICK_CHECKS,
  runQuickChecks,
  selectQuickChecks,
  type Change,
  type QuickCheckProgramResult,
  type RunProgramRequest,
} from '../dist/final/node/quick-checks-testing.mjs';

//region Stand-in answers

/**
 The base commit the stand-in check compares with, standing for the merge base of `origin/main` and the branch.

 It is a made-up commit identifier, not a real object.
 */
const BASE = '1111111111111111111111111111111111111111';

/**
 The changed lock file the tests judge.
 */
const LOCK_FILE = 'package/mvm/cli-rust/Cargo.lock';

/**
 The crate directory of that lock file.
 */
const CRATE_DIR = 'package/mvm/cli-rust';

/**
 The root the stand-in runs from.
 */
const ROOT = '/repo';

/**
 The refusal heading cargo-shadow prints, copied from `package/cargo-shadow/cli/src/install_step.rs:621`.

 It is a stand-in input: the finding below is made up for the test and says its release and times are fixtures.
 */
const REFUSAL_HEADING = 'Install refused; no Cargo.lock was left changed: 1 finding(s).';

/**
 The finding line cargo-shadow builds in `package/cargo-shadow/cli/src/policy.rs:172` for a release younger than the
 release age.

 The finding is a stand-in fixture, not a capture: the release and both moments are chosen for this test.
 */
const YOUNG_FINDING = 'syn@3.0.15 was published 2026-12-31T18:52:48Z and passes minimumReleaseAge (1440 minutes) at 2027-01-01T18:52:48.000Z; wait until then or add "syn" to minimumReleaseAgeExclude in rust-catalog.toml';

/**
 The warning line the cargo shim prints when its install step could not be made, copied from
 `package/cargo-shadow/cli/src/shim.rs:355`.

 It is a stand-in input for a registry that could not be asked.
 */
const INCOMPLETE_INSTALL_LINE = 'cargo-shadow: the install step did not complete, so `--locked` is added to your cargo command; cargo stops with its own lock error where it would have changed Cargo.lock';

/**
 One stand-in answer of the check.

 @param answer - what the stand-in program answers

 @returns a program runner that records every request and answers with it

 @example
 ```ts
 const run = answerOf({ status: 0, stdout: '', stderr: '' });
 ```
 */
function answerOf(answer: QuickCheckProgramResult,): {
  readonly run: (request: RunProgramRequest,) => Promise<QuickCheckProgramResult>;
  readonly requests: RunProgramRequest[];
} {
  /**
   Every request the runner saw.
   */
  const requests: RunProgramRequest[] = [];
  return {
    requests,
    run: async function run(request: RunProgramRequest,): Promise<QuickCheckProgramResult> {
      requests.push(request,);
      return answer;
    },
  };
}

/**
 One change whose paths are the given ones.

 @param paths - repository-relative changed paths

 @returns the change the quick-checks selection reads

 @example
 ```ts
 changeOf(['Cargo.lock']);
 ```
 */
function changeOf(paths: readonly string[],): Change {
  return {
    base: BASE,
    head: '2222222222222222222222222222222222222222',
    paths,
    textAt: async function noText() {
      return ['', '',];
    },
  };
}

//endregion Stand-in answers

await describe({
  name: '',
  children: [
    describe({
      name: checkChangedCargoLockAges.name,
      children: [
        it({
          name: 'fails naming the lock file, crate, version and allowed moment when the release is too young',
          fn: async () => {
            const standIn = answerOf({
              status: 1,
              stdout: '',
              stderr: `${REFUSAL_HEADING}\n- ${YOUNG_FINDING}\n`,
            },);
            const outcome = await checkChangedCargoLockAges({
              changedPaths: [LOCK_FILE,],
              base: BASE,
              root: ROOT,
              runProgram: standIn.run,
            },);
            expect(outcome.failed,).toBe(true,);
            const reasons = outcome.reasons.join('\n',);
            expect(reasons,).toContain(LOCK_FILE,);
            expect(reasons,).toContain('syn@3.0.15',);
            expect(reasons,).toContain('2027-01-01T18:52:48.000Z',);
            expect(standIn.requests,).toHaveLength(1,);
            const [request,] = standIn.requests;
            expect(request?.file,).toBe(`${ROOT}/.cache/chromapm-bin/cargo-shadow`,);
            expect(request?.args,).toEqual(['install', '--frozen-lockfile', '--crate-dir', CRATE_DIR,],);
            expect(request?.cwd,).toBe(ROOT,);
            expect(request?.env,).toEqual({ CARGO_SHADOW_TRUST_BASE: BASE, },);
          },
        },),
        it({
          name: 'passes when the release is exactly old enough',
          fn: async () => {
            const standIn = answerOf({
              status: 0,
              stdout: '{}',
              stderr: '',
            },);
            const outcome = await checkChangedCargoLockAges({
              changedPaths: [LOCK_FILE,],
              base: BASE,
              root: ROOT,
              runProgram: standIn.run,
            },);
            expect(outcome.failed,).toBe(false,);
            expect(outcome.reasons,).toEqual([],);
          },
        },),
        it({
          name: 'passes when the young release is one main holds too and asks against main merge base',
          fn: async () => {
            /**
             The requests the stand-in saw.
             */
            const seen: RunProgramRequest[] = [];
            const outcome = await checkChangedCargoLockAges({
              changedPaths: [LOCK_FILE,],
              base: BASE,
              root: ROOT,
              runProgram: async function answer(request: RunProgramRequest,): Promise<QuickCheckProgramResult> {
                seen.push(request,);
                // The stand-in cargo-shadow answer for a release its base lockfile already holds: nothing is new.
                return request.env?.CARGO_SHADOW_TRUST_BASE === BASE
                  ? {
                    status: 0,
                    stdout: '{}',
                    stderr: '',
                  }
                  : {
                    status: 1,
                    stdout: '',
                    stderr: `${REFUSAL_HEADING}\n- ${YOUNG_FINDING}\n`,
                  };
              },
            },);
            expect(outcome.failed,).toBe(false,);
            expect(outcome.reasons,).toEqual([],);
            const [request] = seen;
            expect(request?.env,).toEqual({ CARGO_SHADOW_TRUST_BASE: BASE, },);
          },
        },),
        it({
          name: 'asks nothing when no Cargo.lock changed',
          fn: async () => {
            const outcome = await checkChangedCargoLockAges({
              changedPaths: ['package/mvm/cli-rust/src/main.rs',],
              base: BASE,
              root: ROOT,
              runProgram: async function refuse() {
                throw new Error('the check must ask nothing when no Cargo.lock changed',);
              },
            },);
            expect(outcome.failed,).toBe(false,);
            expect(outcome.reasons,).toEqual([],);
            const selected = await selectQuickChecks({
              checks: QUICK_CHECKS,
              change: changeOf(['package/mvm/cli-rust/src/main.rs',],),
            },);
            expect(
              selected.some(function isLockAge(check,) {
                return check.name.includes('Cargo lock files',);
              },),
            ).toBe(false,);
            const chosen = await selectQuickChecks({
              checks: QUICK_CHECKS,
              change: changeOf([LOCK_FILE,],),
            },);
            expect(
              chosen.some(function isLockAge(check,) {
                return check.name.includes('Cargo lock files',);
              },),
            ).toBe(true,);
          },
        },),
        it({
          name: 'passes with the sentence that the age was not checked when the registry cannot be asked',
          fn: async () => {
            const standIn = answerOf({
              status: 0,
              stdout: '{}',
              stderr: `${INCOMPLETE_INSTALL_LINE}\n`,
            },);
            const outcome = await checkChangedCargoLockAges({
              changedPaths: [LOCK_FILE,],
              base: BASE,
              root: ROOT,
              runProgram: standIn.run,
            },);
            expect(outcome.failed,).toBe(false,);
            expect(outcome.reasons,).toHaveLength(1,);
            const sentence = outcome.reasons[0] ?? '';
            expect(sentence,).toContain('release age was not checked',);
            expect(sentence,).toContain('GitHub\'s check still looks',);
          },
        },),
        it({
          name: 'passes with the same sentence when the check fails without a policy refusal',
          fn: async () => {
            const standIn = answerOf({
              status: 1,
              stdout: '',
              stderr: 'A registry lookup failed; every lockfile this run changed was put back: no such host',
            },);
            const outcome = await checkChangedCargoLockAges({
              changedPaths: [LOCK_FILE,],
              base: BASE,
              root: ROOT,
              runProgram: standIn.run,
            },);
            expect(outcome.failed,).toBe(false,);
            expect(outcome.reasons,).toHaveLength(1,);
            expect(outcome.reasons[0],).toContain('release age was not checked',);
          },
        },),
      ],
    },),
    describe({
      name: runQuickChecks.name,
      children: [
        it({
          name: 'prints the note of a passed check under its result',
          fn: async () => {
            await using fixture = await mkdtempDisposable(join(scratchRoot(), 'quick-checks-cargo-lock-note-',),);
            const sentence = 'Cargo release age was not checked because the registry could not be asked, and GitHub\'s check still looks.';
            const results = await runQuickChecks({
              checks: [{
                name: 'lock-age',
                calledBy: ['Cargo.lock',],
                runs: [['node', 'stand-in-note',],],
              },],
              change: changeOf(['Cargo.lock',],),
              root: fixture.path,
              runProgram: async function note(): Promise<QuickCheckProgramResult> {
                return {
                  status: 0,
                  stdout: `NOTE: ${sentence}\n`,
                  stderr: '',
                };
              },
            },);
            const [result,] = results.results;
            expect(result?.status,).toBe('passed',);
            expect(result?.reasons,).toEqual([sentence,],);
            expect(results.failed,).toBe(false,);
          },
        },),
      ],
    },),
  ],
},);
