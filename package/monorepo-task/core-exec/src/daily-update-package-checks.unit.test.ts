/**
 Tests for what the daily update reports about the packages it breaks: which checks exist, which failures are new,
 what the issue says, how it is deduplicated, and that none of it can fail or undo the update.

 Every effect is a scripted stand-in, so no test touches the network, git, the desktop or the real `gh`.

 @module
 */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import {
  cargoLockMoves,
  causeOf,
  checksFromTasks,
  compareChecks,
  dailyUpdateGroups,
  firstErrorOf,
  type CheckResult,
  type FirstError,
  type ListedTask,
  NO_ERROR_IN_OUTPUT,
  issueMarker,
  MAXIMUM_MOVE_LINES,
  NOTIFIER_VARIABLE,
  notifierEnvironment,
  notifierProgram,
  type PackageCheck,
  pnpmImporterMoves,
  publishIssues,
  renderIssue,
  runChecks,
  runUpdateWithChecks,
  taskCommandOf,
  toolchainLockMoves,
  CHECK_PASS_DEADLINE_MS,
  LISTED_ISSUE_LINES,
  RUST_CHECK_PARALLEL,
  RUST_CHECK_TIMEOUT_MS,
  TYPESCRIPT_CHECK_PARALLEL,
  TYPESCRIPT_CHECK_TIMEOUT_MS,
} from '../dist/final/node/testing.mjs';
import {
  fixture,
  FIXTURE_GLOBAL_LOCK,
  PASSES,
  type ScriptedPass,
} from './daily-update-checks-fixture.ts';
import { answerLikeAnEmptyTracker, } from './daily-update-checks-fixture-replies.ts';

/**
 The pass a scripted check has before the update in the pool test: the first times out, the second fails, the rest pass.

 @param index - position of the check

 @returns the pass
 */
function scriptedPassAt(index: number,): ScriptedPass {
  if (index === 0)
    return { exitCode: 1, timedOut: true, seconds: 5, };
  if (index === 1)
    return { exitCode: 1, seconds: 5, output: 'error TS1005: x', };
  return { exitCode: 0, seconds: 5, };
}

/**
 The first element of a list, failing the test when the list is empty.

 @param values - the list

 @returns its first element
 */
function onlyFirst<Value,>(values: readonly Value[],): Value {
  const [value,] = values;
  if (value === undefined)
    throw new Error('the list is empty',);
  return value;
}

/**
 The listing the Pants reader makes for these task names, with no command text.

 A task with no command text names neither the Rust toolchain nor a TypeScript compiler, so its check takes its kind from the task's
 name; a control that wants the command to decide the kind gives one.

 @param taskNames - full task names

 @returns the listing
 */
function listingOf(taskNames: readonly string[],): readonly ListedTask[] {
  return taskNames.map(function listed(name,) {
    return {
      name,
      command: '',
    };
  },);
}

/**
 The first error in an output, failing the test when there is none.

 @param output - check output

 @returns the first error
 */
function errorIn(output: string,): FirstError {
  const found = firstErrorOf(output,);
  if (found === NO_ERROR_IN_OUTPUT)
    throw new Error('the output has no error',);
  return found;
}

//region Fixtures: texts the tests read

/**
 A Rust output whose first error has a code and a location, followed by the usual closing error.
 */
const ZBUS_BREAK_OUTPUT = [
  '[//package/a/b:lint:clippy] $ cargo clippy --locked',
  'warning: unused import: `x`',
  ' --> src/lib.rs:1:5',
  '',
  'error[E0433]: failed to resolve: could not find `blocking` in `zbus`',
  ' --> src/session.rs:12:11',
  '  |',
  '12 | use zbus::blocking::Connection;',
  '  |           ^^^^^^^^ could not find `blocking` in `zbus`',
  '',
  'error: could not compile `a` (lib) due to 1 previous error',
].join('\n',);

/**
 The first error of that output.
 */
const ZBUS_ERROR: FirstError = errorIn(ZBUS_BREAK_OUTPUT,);

/**
 What the sidecar printed before the daily update stopped it at its bound on 2026-11-28.

 Copied from the two lines `doc/troubleshooting/daily-update-times-out-a-rust-check-named-lint-types.md` records for
 that run (issue 6692); the location lines and the closing summary of a real rustc output are left out because the
 record quotes those two lines only, and no assertion here rests on them.
 */
const SIDECAR_TIMEOUT_OUTPUT = [
  'error[E0063]: missing field `commit_correction` in initializer of `FindingEvent`',
  'error[E0063]: missing field `common_directory_outside_a_worktree` in initializer of `RepositoryLocation`',
].join('\n',);

/**
 The first error of that output.
 */
const SIDECAR_TIMEOUT_ERROR: FirstError = errorIn(SIDECAR_TIMEOUT_OUTPUT,);

/**
 A Cargo lock text with a given zbus version and one unrelated crate.

 @param zbusVersion - version recorded for zbus

 @returns lock text
 */
function cargoLock(zbusVersion: string,): string {
  return [
    '[[package]]',
    'name = "zbus"',
    `version = "${zbusVersion}"`,
    'source = "registry+https://github.com/rust-lang/crates.io-index"',
    '',
    '[[package]]',
    'name = "serde"',
    'version = "1.0.200"',
    '',
  ].join('\n',);
}

/**
 A pnpm lock text with the importers of two packages.

 @param version - version of `typescript` the first importer locks

 @param otherVersion - version of `typescript` the second importer locks

 @returns lock text
 */
function pnpmLock({
  version,
  otherVersion,
}: {
  readonly version: string;
  readonly otherVersion: string;
},): string {
  return [
    'lockfileVersion: 9',
    '',
    'importers:',
    '',
    '  package/a/b:',
    '    devDependencies:',
    "      '@types/node':",
    "        specifier: 'catalog:'",
    '        version: 22.1.0',
    '      typescript:',
    "        specifier: 'catalog:'",
    `        version: ${version}`,
    '',
    '  package/a/bc:',
    '    devDependencies:',
    '      typescript:',
    "        specifier: 'catalog:'",
    `        version: ${otherVersion}`,
    '',
    'packages:',
    '',
  ].join('\n',);
}

/**
 A toolchain lock text with the given rust and zig versions.

 @param rust - rust version

 @param zig - zig version

 @returns lock text
 */
function toolchainLock({
  rust,
  zig,
}: {
  readonly rust: string;
  readonly zig: string;
},): string {
  return JSON.stringify({ tools: { rust: { version: rust, }, zig: { version: zig, }, bin: { version: '0.29.4', }, }, },);
}

/**
 How many packages break in the scenario that checks the notification stays one.
 */
const MANY_BROKEN_PACKAGES = 30;

/**
 A recent full Rust pass time the fixture state starts with, one day before its fixed wall clock.
 */
const RECENT_RUST_PASS = '2026-12-20T00:14:00.000Z';

/**
 Toolchain lock text before the update in the scenarios.
 */
const LOCK_BEFORE: string = toolchainLock({ rust: 'nightly-2026-11-01', zig: '0.15.2', },);

/**
 Toolchain lock text after the update in the scenarios.
 */
const LOCK_AFTER: string = toolchainLock({ rust: 'nightly-2026-11-07', zig: '0.15.2', },);

/**
 A failed result of a Rust check with the zbus error.

 @param pass - package path

 @returns the result
 */
function redResult(pass: string,): CheckResult {
  const check: PackageCheck = onlyFirst(checksFromTasks({ tasks: listingOf([`//${pass}:lint:clippy`,],), },),);
  return {
    check,
    status: 'failed',
    seconds: 3,
    firstError: ZBUS_ERROR,
  };
}

//endregion Fixtures: texts the tests read

await describe({
  name: 'what the daily update reports about the packages it breaks',
  children: [
    describe({
      name: checksFromTasks.name,
      children: [
        it({
          name: 'gives a Rust crate its Clippy task and a TypeScript package its types task, and ignores other tasks',
          fn: async () => {
            const checks = checksFromTasks({
              tasks: listingOf([
                '//package/a/b:lint:clippy',
                '//package/a/b:build',
                '//package/c/d:lint:types',
                '//package/c/d:lint:oxlint',
                '//package/e/f:build',
                '//:lint:types',
              ],),
            },);
            expect(checks.map((check,) => [check.package, check.kind, check.task,],),).toEqual([
              ['package/a/b', 'rust', 'lint:clippy',],
              ['package/c/d', 'typescript', 'lint:types',],
            ],);
          },
        },),
        it({
          name: 'checks both kinds of a package that has both tasks, in a stable order, with a finite time bound each',
          fn: async () => {
            const checks = checksFromTasks({
              tasks: listingOf([
                '//package/z/z:lint:types',
                '//package/a/b:lint:types',
                '//package/a/b:lint:clippy',
              ],),
            },);
            expect(checks.map((check,) => `${check.package}:${check.task}`,),).toEqual([
              'package/a/b:lint:clippy',
              'package/a/b:lint:types',
              'package/z/z:lint:types',
            ],);
            for (const check of checks) {
              expect(Number.isFinite(check.timeoutMs,),).toBe(true,);
              expect(check.timeoutMs,).toBeGreaterThan(0,);
            }
          },
        },),
        it({
          name: 'takes the kind from what the check runs, so a Rust compile named types gets the Rust bound and the tsc'
            + ' run in a directory that also holds a Cargo.toml keeps the TypeScript one',
          fn: async () => {
            const checks = checksFromTasks({
              tasks: [
                // package/git-policy/cli.fuzz/BUILD, `lint.types`: the compile that timed out in issue 6692.
                {
                  name: '//package/git-policy/cli.fuzz:lint:types',
                  command: 'cargo check --all-targets --locked --offline\ncargo clippy --all-targets --locked --offline -- -D warnings',
                },
                // package/git-policy/cli/BUILD's `lint.types` target resolves to this tsrs run for a directory that
                // also holds a Cargo.toml.
                {
                  name: '//package/git-policy/cli:lint:types',
                  command: "node --input-type=module-typescript -e\nrunWorkspaceNode('package/monorepo-task/core-exec', 'tsrs-filter', ['--build'])",
                },
                // package/browserslist/core-rust/BUILD, `lint.types`: a directory with the same three files as
                // package/git-policy/cli, whose check is Rust.
                {
                  name: '//package/browserslist/core-rust:lint:types',
                  command: 'cargo check\ncargo clippy --release --all-targets -- -D warnings',
                },
                // package/music-player/android-app/BUILD, `lint.clippy`: the Rust crate sits in a `rust` folder,
                // so no Cargo.toml stands in the package directory, and the compile runs from a node dispatcher.
                {
                  name: '//package/music-player/android-app:lint:clippy',
                  command: '{{vars.android_clippy_dispatch}}\nrunAndroidClippy(["clippy", "--release", "--all-targets", "--", "--deny", "warnings"])\n',
                },
              ],
            },);
            expect(checks.map((check,) => [check.package, check.kind, check.timeoutMs,],),).toEqual([
              ['package/browserslist/core-rust', 'rust', RUST_CHECK_TIMEOUT_MS,],
              ['package/git-policy/cli', 'typescript', TYPESCRIPT_CHECK_TIMEOUT_MS,],
              ['package/git-policy/cli.fuzz', 'rust', RUST_CHECK_TIMEOUT_MS,],
              ['package/music-player/android-app', 'rust', RUST_CHECK_TIMEOUT_MS,],
            ],);
          },
        },),
        it({
          name: 'follows a task that runs other tasks, and gives a check that compiles Rust in any of them the Rust bound',
          fn: async () => {
            const checks = checksFromTasks({
              tasks: [
                // package/zfs/request-to-openzfs-kernel-device: `lint:types` depends on two tasks of its own.
                {
                  name: '//package/zfs/request-to-openzfs-kernel-device:lint:types',
                  command: '',
                  dependencies: [
                    '//package/zfs/request-to-openzfs-kernel-device:lint:types:crate',
                    '//package/zfs/request-to-openzfs-kernel-device:lint:types:tooling',
                  ],
                },
                {
                  name: '//package/zfs/request-to-openzfs-kernel-device:lint:types:crate',
                  command: 'cargo check\ncargo clippy --release --all-targets -- -D warnings',
                  dependencies: [],
                },
                {
                  name: '//package/zfs/request-to-openzfs-kernel-device:lint:types:tooling',
                  command: 'tsrs --noEmit --project tsconfig.json',
                  dependencies: [],
                },
                // A check that depends on a task of another package is read through that task too.
                {
                  name: '//package/a/b:lint:types',
                  command: '',
                  dependencies: ['//package/c/d:compile',],
                },
                {
                  name: '//package/c/d:compile',
                  command: 'cargo build --locked',
                  dependencies: [],
                },
              ],
            },);
            expect(checks.map((check,) => [check.package, check.kind,],),).toEqual([
              ['package/a/b', 'rust',],
              ['package/zfs/request-to-openzfs-kernel-device', 'rust',],
            ],);
          },
        },),
        it({
          name: 'takes the kind from the task name when the command names neither the Rust toolchain nor tsrs',
          fn: async () => {
            const checks = checksFromTasks({ tasks: listingOf(['//package/t/p:lint:clippy', '//package/t/p:lint:types',],), },);
            expect(checks.map((check,) => [check.task, check.kind, check.timeoutMs,],),).toEqual([
              ['lint:clippy', 'rust', RUST_CHECK_TIMEOUT_MS,],
              ['lint:types', 'typescript', TYPESCRIPT_CHECK_TIMEOUT_MS,],
            ],);
          },
        },),
      ],
    },),
    describe({
      name: taskCommandOf.name,
      children: [
        it({
          name: 'reads a peeked target from its runnable and arguments, in order',
          fn: async () => {
            expect(
              taskCommandOf({
                address: 'package/git-policy/cli.fuzz:lint.types',
                runnable: '//:node',
                args: ['cargo check --all-targets --locked --offline', 'cargo clippy --all-targets',],
              },),
            ).toBe('//:node cargo check --all-targets --locked --offline cargo clippy --all-targets',);
            expect(
              taskCommandOf({ args: ['--input-type=module-typescript', '-e', "runWorkspaceNode('a', 'tsrs-filter', [])",], },),
            ).toBe("--input-type=module-typescript -e runWorkspaceNode('a', 'tsrs-filter', [])",);
          },
        },),
        it({
          name: 'answers nothing for a target that names no command, or for a value that is no target at all',
          fn: async () => {
            expect(taskCommandOf({ address: 'package/a/b:lint', args: [1,], },),).toBe('',);
            expect(taskCommandOf({},),).toBe('',);
            expect(taskCommandOf(null,),).toBe('',);
            expect(taskCommandOf('a target',),).toBe('',);
          },
        },),
      ],
    },),
    describe({
      name: firstErrorOf.name,
      children: [
        it({
          name: 'finds the first Rust error with its code, skipping warnings and the closing summary error',
          fn: async () => {
            const error = errorIn(ZBUS_BREAK_OUTPUT,);
            expect(error.code,).toBe('E0433',);
            expect(error.message,).toBe('failed to resolve: could not find `blocking` in `zbus`',);
            expect(error.excerpt,).toContain('src/session.rs:12:11',);
            expect(error.excerpt,).not.toContain('could not compile',);
          },
        },),
        it({
          name: 'finds a TypeScript error code and a Rust error without one, and strips colors and the task prefix',
          fn: async () => {
            expect(errorIn('src/x.ts(3,5): error TS2307: Cannot find module \'foo\'.',).code,).toBe('TS2307',);
            expect(errorIn('error: failed to run custom build command for `x`',).code,).toBe('',);
            expect(errorIn('\u001B[31merror[E0425]\u001B[0m: cannot find value `y`',).code,).toBe('E0425',);
            expect(errorIn('[//package/a/b:lint:clippy] error[E0425]: cannot find value `y`',).message,).toBe(
              'cannot find value `y`',
            );
          },
        },),
        it({
          name: 'ends the excerpt before the line a task runner prints after a failed task',
          fn: async () => {
            const error = errorIn('error[E0433]: failed\n --> src/a.rs:1:1\n[//package/a/b:lint:clippy] ERROR task failed',);
            expect(error.excerpt,).toContain('src/a.rs:1:1',);
            expect(error.excerpt,).not.toContain('ERROR task failed',);
          },
        },),
        it({
          name: 'strips the clock and level Pants logs before a line, and ends the excerpt at its lifecycle line',
          fn: async () => {
            const error = errorIn([
              '11:02:55.41 [ERROR] error[E0433]: failed',
              ' --> src/a.rs:1:1',
              '11:02:55.41 [ERROR] Completed: Running the `adhoc_tool` at package/a/b:lint.clippy failed (1.0s)',
            ].join('\n',),);
            expect(error.code,).toBe('E0433',);
            expect(error.excerpt,).toContain('src/a.rs:1:1',);
            expect(error.excerpt,).not.toContain('Completed: Running',);
          },
        },),
        it({
          name: 'answers nothing for output without an error',
          fn: async () => {
            expect(firstErrorOf('all good\nwarning: something',),).toBe(NO_ERROR_IN_OUTPUT,);
          },
        },),
      ],
    },),
    describe({
      name: causeOf.name,
      children: [
        it({
          name: 'is the error code when there is one, and a digit-blind digest of the message when there is not',
          fn: async () => {
            expect(causeOf({ code: 'E0433', message: 'a at 12', excerpt: '', },),).toBe('E0433',);
            const one = causeOf({ code: '', message: 'failed to run build script at line 12', excerpt: '', },);
            const two = causeOf({ code: '', message: 'failed to run build script at line 98', excerpt: '', },);
            const other = causeOf({ code: '', message: 'linker not found', excerpt: '', },);
            expect(one,).toBe(two,);
            expect(one,).not.toBe(other,);
          },
        },),
      ],
    },),
    describe({
      name: compareChecks.name,
      children: [
        it({
          name: 'names a check newly red only when it passed before and fails after',
          fn: async () => {
            const check = onlyFirst(checksFromTasks({ tasks: listingOf(['//package/a/b:lint:clippy',],), },),);
            /**
             Builds a result with a status.
             */
            const result = (status: CheckResult['status'],): CheckResult => ({ check, status, seconds: 1, });
            const verdicts = {
              newlyRed: compareChecks({ before: [result('passed',),], after: [result('failed',),], },)[0]?.verdict,
              alreadyRed: compareChecks({ before: [result('failed',),], after: [result('failed',),], },)[0]?.verdict,
              recovered: compareChecks({ before: [result('failed',),], after: [result('passed',),], },)[0]?.verdict,
              stillGreen: compareChecks({ before: [result('passed',),], after: [result('passed',),], },)[0]?.verdict,
            };
            expect(verdicts,).toEqual({
              newlyRed: 'newly-red',
              alreadyRed: 'already-red',
              recovered: 'recovered',
              stillGreen: 'still-green',
            },);
          },
        },),
        it({
          name: 'treats a check stopped at its bound after printing an error as what it is, and a stop that printed none as unknown',
          fn: async () => {
            /**
             The sidecar's own check: a Rust compile bounded by the Rust kind.
             */
            const check = onlyFirst(checksFromTasks({
              tasks: [
                {
                  name: '//package/git-policy/cli.fuzz:lint:types',
                  command: 'cargo check --all-targets --locked --offline',
                },
              ],
            },),);
            /**
             Every result the comparison has to tell apart.
             */
            const results: Readonly<Record<'failed' | 'passed' | 'stoppedWithError' | 'stoppedWithoutError', CheckResult>> = {
              passed: {
                check,
                status: 'passed',
                seconds: 3,
              },
              failed: {
                check,
                status: 'failed',
                seconds: 3,
              },
              stoppedWithError: {
                check,
                status: 'timed-out',
                seconds: 600.5,
                firstError: SIDECAR_TIMEOUT_ERROR,
              },
              stoppedWithoutError: {
                check,
                status: 'timed-out',
                seconds: 600.5,
              },
            };
            const {stoppedWithError} = results;
            const {stoppedWithoutError} = results;
            /**
             The verdict the comparison gives one pair of results.
             */
            const verdictOf = (earlier: CheckResult, later: CheckResult,): string => {
              const [decision,] = compareChecks({ before: [earlier,], after: [later,], },);
              if (decision === undefined) throw new Error('expected one decision',);
              return decision.verdict;
            };
            expect({
              newlyRed: verdictOf(results.passed, stoppedWithError,),
              alreadyRed: verdictOf(stoppedWithError, stoppedWithError,),
              recovered: verdictOf(stoppedWithError, results.passed,),
              redBeforeFailedAfter: verdictOf(results.failed, stoppedWithError,),
              noErrorBefore: verdictOf(stoppedWithoutError, results.passed,),
              noErrorAfter: verdictOf(results.passed, stoppedWithoutError,),
            },).toEqual({
              newlyRed: 'newly-red',
              alreadyRed: 'already-red',
              recovered: 'recovered',
              redBeforeFailedAfter: 'already-red',
              noErrorBefore: 'unknown',
              noErrorAfter: 'unknown',
            },);
            expect(compareChecks({ before: [results.passed,], after: [stoppedWithError,], },)[0]?.reason,).toBe(
              'passed before the update and was stopped at its time bound after printing an error',
            );
          },
        },),
        it({
          name: 'cannot tell when either side timed out, never ran or is missing, and says why',
          fn: async () => {
            const check = onlyFirst(checksFromTasks({ tasks: listingOf(['//package/a/b:lint:clippy',],), },),);
            const result = (status: CheckResult['status'],): CheckResult => ({ check, status, seconds: 1, });
            for (
              const [before, after,] of [
                ['timed-out', 'failed',],
                ['passed', 'timed-out',],
                ['not-run', 'failed',],
                ['passed', 'not-run',],
              ] as const
            ) {
              const [comparison,] = compareChecks({ before: [result(before,),], after: [result(after,),], },);
              expect(comparison?.verdict,).toBe('unknown',);
              expect(comparison?.reason.length,).toBeGreaterThan(0,);
            }
            expect(compareChecks({ before: [], after: [result('failed',),], },)[0]?.verdict,).toBe('unknown',);
          },
        },),
      ],
    },),
    describe({
      name: 'lock moves',
      children: [
        it({
          name: `${cargoLockMoves.name} lists moved, added and removed crates and leaves unchanged ones out`,
          fn: async () => {
            const before = `${cargoLock('5.19.0',)}\n[[package]]\nname = "gone"\nversion = "0.1.0"\n`;
            const after = `${cargoLock('6.2.1',)}\n[[package]]\nname = "fresh"\nversion = "2.0.0"\n`;
            expect(cargoLockMoves({ before, after, },),).toEqual([
              { name: 'fresh', from: '', to: '2.0.0', },
              { name: 'gone', from: '0.1.0', to: '', },
              { name: 'zbus', from: '5.19.0', to: '6.2.1', },
            ],);
          },
        },),
        it({
          name: `${cargoLockMoves.name} reports only the version of a crate locked twice that moved`,
          fn: async () => {
            const lock = (second: string,) =>
              `[[package]]\nname = "syn"\nversion = "1.0.1"\n\n[[package]]\nname = "syn"\nversion = "${second}"\n`;
            expect(cargoLockMoves({ before: lock('2.0.1',), after: lock('2.0.2',), },),).toEqual([
              { name: 'syn', from: '2.0.1', to: '2.0.2', },
            ],);
          },
        },),
        it({
          name: `${pnpmImporterMoves.name} reads only the importer asked for, not one whose path starts the same`,
          fn: async () => {
            const before = pnpmLock({ version: '5.9.0', otherVersion: '5.9.0', },);
            const after = pnpmLock({ version: '6.0.1', otherVersion: '7.0.0', },);
            expect(pnpmImporterMoves({ before, after, importer: 'package/a/b', },),).toEqual([
              { name: 'typescript', from: '5.9.0', to: '6.0.1', },
            ],);
            expect(pnpmImporterMoves({ before, after, importer: 'package/a/bc', },),).toEqual([
              { name: 'typescript', from: '5.9.0', to: '7.0.0', },
            ],);
            expect(pnpmImporterMoves({ before, after, importer: 'package/none', },),).toEqual([],);
          },
        },),
        it({
          name: `${toolchainLockMoves.name} lists the tools whose locked version moved`,
          fn: async () => {
            const before = toolchainLock({ rust: 'nightly-2026-11-01', zig: '0.15.2', },);
            const after = toolchainLock({ rust: 'nightly-2026-11-07', zig: '0.15.2', },);
            expect(toolchainLockMoves({ before, after, },),).toEqual([
              { name: 'rust', from: 'nightly-2026-11-01', to: 'nightly-2026-11-07', },
            ],);
            expect(toolchainLockMoves({ before: '', after, },),).toEqual([],);
            expect(toolchainLockMoves({ before: 'not json', after, },),).toEqual([],);
          },
        },),
      ],
    },),
    describe({
      name: renderIssue.name,
      children: [
        it({
          name: 'says the update commit, what moved with the named crate first, the first error and how to reproduce it',
          fn: async () => {
            const failed = redResult('package/a/b',);
            const issue = renderIssue({
              check: failed.check,
              firstError: ZBUS_ERROR,
              updateCommits: ['d61dc1934a', 'e72ed2045b',],
              baselineCommit: 'c0ffee0001',
              moves: [
                {
                  source: 'package/a/b/Cargo.lock',
                  moves: [
                    { name: 'serde', from: '1.0.1', to: '1.0.2', },
                    { name: 'zbus', from: '5.19.0', to: '6.2.1', },
                  ],
                },
                { source: 'chromapm.lock.json', moves: [{ name: 'rust', from: 'nightly-2026-11-01', to: 'nightly-2026-11-07', },], },
              ],
            },);
            expect(issue.title,).toContain('package/a/b',);
            expect(issue.title,).toContain('lint:clippy',);
            expect(issue.title,).toContain('E0433',);
            expect(issue.labels,).toEqual(['needs-triage',],);
            expect(issue.body,).toContain('d61dc1934a',);
            expect(issue.body,).toContain('e72ed2045b',);
            expect(issue.body,).toContain('c0ffee0001',);
            expect(issue.body,).toContain('`zbus` 5.19.0 to 6.2.1',);
            expect(issue.body,).toContain('`rust` nightly-2026-11-01 to nightly-2026-11-07',);
            expect(issue.body.indexOf('`zbus`',),).toBeLessThan(issue.body.indexOf('`serde`',),);
            expect(issue.body,).toContain('error[E0433]',);
            expect(issue.body,).toContain('src/session.rs:12:11',);
            expect(issue.body,).toContain('pants --no-pantsd export-codegen //package/a/b:lint.clippy',);
            expect(issue.body.trimEnd().endsWith(issue.marker,),).toBe(true,);
            expect(issue.comment,).toContain('d61dc1934a',);
            expect(issue.comment,).toContain('E0433',);
          },
        },),
        it({
          name: 'separates its sections with one blank line, never two',
          fn: async () => {
            const issue = renderIssue({
              check: redResult('package/a/b',).check,
              firstError: ZBUS_ERROR,
              updateCommits: ['d61dc1934a',],
              baselineCommit: 'c0ffee0001',
              moves: [
                { source: 'package/a/b/Cargo.lock', moves: [{ name: 'zbus', from: '5.19.0', to: '6.2.1', },], },
                { source: 'chromapm.lock.json', moves: [{ name: 'rust', from: 'a', to: 'b', },], },
              ],
            },);
            expect(issue.body.includes('\n\n\n',),).toBe(false,);
          },
        },),
        it({
          name: 'caps the moves it lists and says how many it left out',
          fn: async () => {
            const failed = redResult('package/a/b',);
            const many = Array.from({ length: MAXIMUM_MOVE_LINES + 7, }, (_, index,) => ({
              name: `crate${String(index,).padStart(3, '0',)}`,
              from: '1.0.0',
              to: '1.0.1',
            }),);
            const issue = renderIssue({
              check: failed.check,
              firstError: ZBUS_ERROR,
              updateCommits: ['d61dc1934a',],
              baselineCommit: 'c0ffee0001',
              moves: [{ source: 'package/a/b/Cargo.lock', moves: many, },],
            },);
            expect(issue.body.split('\n',).filter((line,) => line.startsWith('- `crate',),).length,).toBe(MAXIMUM_MOVE_LINES,);
            expect(issue.body,).toContain('and 7 more',);
          },
        },),
        it({
          name: 'says plainly when no lock moved for the package, and when no update commit exists',
          fn: async () => {
            const failed = redResult('package/a/b',);
            const issue = renderIssue({
              check: failed.check,
              firstError: ZBUS_ERROR,
              updateCommits: [],
              baselineCommit: 'c0ffee0001',
              moves: [],
            },);
            expect(issue.body,).toContain('No lock of this package moved',);
            expect(issue.body,).toContain('no commit',);
          },
        },),
        it({
          name: 'builds a marker that one package never shares with another whose path starts the same',
          fn: async () => {
            const one = issueMarker({ package: 'package/a/b', task: 'lint:clippy', cause: 'E0433', },);
            const other = issueMarker({ package: 'package/a/bc', task: 'lint:clippy', cause: 'E0433', },);
            expect(one.includes(other,),).toBe(false,);
            expect(other.includes(one,),).toBe(false,);
          },
        },),
      ],
    },),
    describe({
      name: publishIssues.name,
      children: [
        it({
          name: 'creates an issue with the triage label and sends the body on standard input, never on the command line',
          fn: async () => {
            const failed = redResult('package/a/b',);
            const issue = renderIssue({
              check: failed.check,
              firstError: ZBUS_ERROR,
              updateCommits: ['d61dc1934a',],
              baselineCommit: 'c0ffee0001',
              moves: [],
            },);
            const calls: { readonly args: readonly string[]; readonly stdin: string; }[] = [];
            const outcomes = await publishIssues({
              gh: (request,) => {
                calls.push(request,);
                return Promise.resolve(answerLikeAnEmptyTracker(request,),);
              },
              issues: [issue,],
            },);
            expect(outcomes[0]?.action,).toBe('created',);
            expect(outcomes[0]?.issueNumber,).toBe(501,);
            expect(calls.map((call,) => call.args.slice(0, 2,).join(' ',),),).toEqual(['issue list', 'issue create',],);
            const create = onlyFirst(calls.slice(1,),);
            expect(create.args,).toContain('--label',);
            expect(create.args,).toContain('needs-triage',);
            expect(create.args,).toContain('--title',);
            expect(create.args.join(' ',),).not.toContain(issue.body,);
            expect(create.stdin,).toBe(issue.body,);
          },
        },),
        it({
          name: 'comments on an open issue for the same package and cause instead of opening another',
          fn: async () => {
            const failed = redResult('package/a/b',);
            const issue = renderIssue({
              check: failed.check,
              firstError: ZBUS_ERROR,
              updateCommits: ['d61dc1934a',],
              baselineCommit: 'c0ffee0001',
              moves: [],
            },);
            const calls: { readonly args: readonly string[]; readonly stdin: string; }[] = [];
            const outcomes = await publishIssues({
              gh: (request,) => {
                calls.push(request,);
                return Promise.resolve(
                  request.args[1] === 'list'
                    ? {
                      exitCode: 0,
                      stdout: JSON.stringify([{ number: 42, body: `an earlier report\n${issue.marker}`, },],),
                      stderr: '',
                    }
                    : answerLikeAnEmptyTracker(request,),
                );
              },
              issues: [issue,],
            },);
            expect(outcomes[0]?.action,).toBe('commented',);
            expect(outcomes[0]?.issueNumber,).toBe(42,);
            expect(calls.some((call,) => call.args[1] === 'create',),).toBe(false,);
            const comment = onlyFirst(calls.filter((call,) => call.args[1] === 'comment',),);
            expect(comment.args[2],).toBe('42',);
            expect(comment.stdin,).toBe(issue.comment,);
          },
        },),
        it({
          name: 'does not mistake an open issue of a package whose path starts the same for the same package',
          fn: async () => {
            const failed = redResult('package/a/b',);
            const issue = renderIssue({
              check: failed.check,
              firstError: ZBUS_ERROR,
              updateCommits: ['d61dc1934a',],
              baselineCommit: 'c0ffee0001',
              moves: [],
            },);
            const neighbor = issueMarker({ package: 'package/a/bc', task: 'lint:clippy', cause: 'E0433', },);
            const outcomes = await publishIssues({
              gh: (request,) =>
                Promise.resolve(
                  request.args[1] === 'list'
                    ? { exitCode: 0, stdout: JSON.stringify([{ number: 7, body: neighbor, },],), stderr: '', }
                    : answerLikeAnEmptyTracker(request,),
                ),
              issues: [issue,],
            },);
            expect(outcomes[0]?.action,).toBe('created',);
          },
        },),
        it({
          name: 'turns a second finding with the same marker in one run into a comment on the issue the first created',
          fn: async () => {
            const failed = redResult('package/a/b',);
            const issue = renderIssue({
              check: failed.check,
              firstError: ZBUS_ERROR,
              updateCommits: ['d61dc1934a',],
              baselineCommit: 'c0ffee0001',
              moves: [],
            },);
            const outcomes = await publishIssues({
              gh: (request,) => Promise.resolve(answerLikeAnEmptyTracker(request,),),
              issues: [issue, issue,],
            },);
            expect(outcomes.map((outcome,) => [outcome.action, outcome.issueNumber,],),).toEqual([
              ['created', 501,],
              ['commented', 501,],
            ],);
          },
        },),
        it({
          name: 'reports every issue as failed with the reason when listing fails, and when gh cannot even start',
          fn: async () => {
            const failed = redResult('package/a/b',);
            const issue = renderIssue({
              check: failed.check,
              firstError: ZBUS_ERROR,
              updateCommits: ['d61dc1934a',],
              baselineCommit: 'c0ffee0001',
              moves: [],
            },);
            const offline = await publishIssues({
              gh: () => Promise.resolve({ exitCode: 1, stdout: '', stderr: 'error connecting to api.github.com', },),
              issues: [issue,],
            },);
            expect(offline[0]?.action,).toBe('failed',);
            expect(offline[0]?.reason,).toContain('error connecting to api.github.com',);
            const missing = await publishIssues({
              gh: () => Promise.reject(new Error('spawn gh ENOENT',),),
              issues: [issue,],
            },);
            expect(missing[0]?.action,).toBe('failed',);
            expect(missing[0]?.reason,).toContain('spawn gh ENOENT',);
          },
        },),
        it({
          name: 'keeps going after one issue fails to be created and reports that one as failed',
          fn: async () => {
            const first = renderIssue({
              check: redResult('package/a/b',).check,
              firstError: ZBUS_ERROR,
              updateCommits: ['d61dc1934a',],
              baselineCommit: 'c0ffee0001',
              moves: [],
            },);
            const second = renderIssue({
              check: redResult('package/c/d',).check,
              firstError: ZBUS_ERROR,
              updateCommits: ['d61dc1934a',],
              baselineCommit: 'c0ffee0001',
              moves: [],
            },);
            let creates = 0;
            const outcomes = await publishIssues({
              gh: (request,) => {
                if (request.args[1] === 'create') {
                  creates += 1;
                  if (creates === 1)
                    return Promise.resolve({ exitCode: 1, stdout: '', stderr: 'HTTP 502', },);
                }
                return Promise.resolve(answerLikeAnEmptyTracker(request,),);
              },
              issues: [first, second,],
            },);
            expect(outcomes.map((outcome,) => outcome.action,),).toEqual(['failed', 'created',],);
          },
        },),
        it({
          name: 'asks gh for nothing when there is nothing to publish',
          fn: async () => {
            let called = false;
            const outcomes = await publishIssues({
              gh: () => {
                called = true;
                return Promise.resolve({ exitCode: 0, stdout: '', stderr: '', },);
              },
              issues: [],
            },);
            expect(outcomes,).toEqual([],);
            expect(called,).toBe(false,);
          },
        },),
      ],
    },),
    describe({
      name: runChecks.name,
      children: [
        it({
          name: 'never runs more checks side by side than the bound of each kind allows',
          fn: async () => {
            const names = [
              ...Array.from({ length: RUST_CHECK_PARALLEL + 3, }, (_, index,) => `//package/r/crate${index}:lint:clippy`,),
              ...Array.from({ length: TYPESCRIPT_CHECK_PARALLEL + 3, }, (_, index,) => `//package/t/pkg${index}:lint:types`,),
            ];
            const { checkEffects, world, } = fixture({
              tracked: {},
              checks: Object.fromEntries(names.map((name,) => [name, { before: PASSES, after: PASSES, },],),),
            },);
            const checks = checksFromTasks({ tasks: listingOf(names,), },);
            const results = await runChecks({ effects: checkEffects, checks, deadlineAt: CHECK_PASS_DEADLINE_MS, log: () => undefined, },);
            expect(results.length,).toBe(checks.length,);
            expect(results.every((result,) => result.status === 'passed',),).toBe(true,);
            expect(world.maximumInFlight,).toBeLessThanOrEqual(RUST_CHECK_PARALLEL + TYPESCRIPT_CHECK_PARALLEL,);
            expect(world.maximumInFlight,).toBeGreaterThan(1,);
          },
        },),
        it({
          name: 'keeps the first error a check printed before its time bound stopped it, and names it on the journal line',
          fn: async () => {
            /**
             Lines the pass wrote to the journal.
             */
            const lines: string[] = [];
            /**
             The check that stopped, named as the journal names it.
             */
            const stoppedCheck = '//package/git-policy/cli.fuzz:lint:types';
            const { checkEffects, } = fixture({
              tracked: {},
              checks: {
                [stoppedCheck]: {
                  before: {
                    exitCode: 1,
                    timedOut: true,
                    seconds: 600.5,
                    output: SIDECAR_TIMEOUT_OUTPUT,
                  },
                  after: PASSES,
                },
              },
            },);
            const [result,] = await runChecks({
              effects: checkEffects,
              checks: checksFromTasks({
                tasks: [{ name: stoppedCheck, command: 'cargo check --all-targets --locked --offline', },],
              },),
              deadlineAt: CHECK_PASS_DEADLINE_MS,
              log: (line,) => {
                lines.push(line,);
              },
            },);
            expect(result?.status,).toBe('timed-out',);
            expect(result?.firstError,).toEqual(SIDECAR_TIMEOUT_ERROR,);
            expect(lines,).toEqual([
              `check timed-out in 600.5 s: package/git-policy/cli.fuzz lint:types (${SIDECAR_TIMEOUT_ERROR.code})`,
              SIDECAR_TIMEOUT_ERROR.excerpt,
            ],);
          },
        },),
        it({
          name: 'marks a check that ran past its bound as timed out and one that starts after the deadline as not run',
          fn: async () => {
            const names = Array.from({ length: TYPESCRIPT_CHECK_PARALLEL + 2, }, (_, index,) => `//package/t/p${index}:lint:types`,);
            const { checkEffects, } = fixture({
              tracked: {},
              checks: Object.fromEntries(names.map((name, index,) => [
                name,
                {
                  before: scriptedPassAt(index,),
                  after: PASSES,
                },
              ],),),
            },);
            const results = await runChecks({
              effects: checkEffects,
              checks: checksFromTasks({ tasks: listingOf(names,), },),
              deadlineAt: 1,
              log: () => undefined,
            },);
            expect(results.slice(0, 2,).map((result,) => result.status,),).toEqual(['timed-out', 'failed',],);
            expect(results.slice(-2,).map((result,) => result.status,),).toEqual(['not-run', 'not-run',],);
            expect(results[1]?.firstError?.code,).toBe('TS1005',);
          },
        },),
      ],
    },),
    describe({
      name: notifierProgram.name,
      children: [
        it({
          name: 'runs the configured program when the environment names one, and notify-send otherwise',
          fn: async () => {
            expect(NOTIFIER_VARIABLE,).toBe('MONOCHROMATIC_DAILY_UPDATE_NOTIFIER',);
            expect(notifierProgram({ environment: {}, },),).toBe('notify-send',);
            expect(notifierProgram({ environment: { [NOTIFIER_VARIABLE]: '', }, },),).toBe('notify-send',);
            expect(notifierProgram({ environment: { [NOTIFIER_VARIABLE]: '/stand-in/notifier', }, },),).toBe(
              '/stand-in/notifier',
            );
          },
        },),
      ],
    },),
    describe({
      name: notifierEnvironment.name,
      children: [
        it({
          name: 'never invents a session bus address: an unset one stays unset, a set one is passed on unchanged',
          fn: async () => {
            expect('DBUS_SESSION_BUS_ADDRESS' in notifierEnvironment({ environment: { PATH: '/bin', }, },),).toBe(false,);
            expect(
              notifierEnvironment({ environment: { DBUS_SESSION_BUS_ADDRESS: 'unix:path=/nowhere', }, },).DBUS_SESSION_BUS_ADDRESS,
            ).toBe('unix:path=/nowhere',);
          },
        },),
      ],
    },),
    describe({
      name: runUpdateWithChecks.name,
      children: [
        it({
          name: 'opens one issue for the package the update broke and none for the one that was already red',
          fn: async () => {
            const { effects, checkEffects, world, } = fixture({
              tracked: {
                'chromapm.lock.json': toolchainLock({ rust: 'nightly-2026-11-01', zig: '0.15.2', },),
                'package/a/b/Cargo.lock': cargoLock('5.19.0',),
                'package/c/d/Cargo.lock': cargoLock('5.19.0',),
              },
              checkState: {
                failedPackages: ['package/c/d',],
                lastFullRustPassAt: RECENT_RUST_PASS,
              },
              checks: {
                '//package/a/b:lint:clippy': { before: PASSES, after: { exitCode: 101, output: ZBUS_BREAK_OUTPUT, }, },
                '//package/c/d:lint:clippy': {
                  before: { exitCode: 101, output: 'error[E0277]: old trouble', },
                  after: { exitCode: 101, output: 'error[E0277]: old trouble', },
                },
                '//package/e/f:lint:types': { before: PASSES, after: PASSES, },
              },
              edits: {
                'pants --no-pantsd run //:chromapm.update': {
                  'chromapm.lock.json': toolchainLock({ rust: 'nightly-2026-11-07', zig: '0.15.2', },),
                },
                'launcher exec -- cargo-shadow update': {
                  'package/a/b/Cargo.lock': cargoLock('6.2.1',),
                  'package/c/d/Cargo.lock': cargoLock('6.2.1',),
                },
              },
            },);
            const result = await runUpdateWithChecks({
              effects,
              checkEffects,
              groups: dailyUpdateGroups({ globalLockPath: FIXTURE_GLOBAL_LOCK, },),
            },);
            const creates = world.ghCalls.filter((call,) => call.args[1] === 'create',);
            expect(creates.length,).toBe(1,);
            expect(creates[0]?.stdin,).toContain('package/a/b',);
            expect(creates[0]?.stdin,).not.toContain('package/c/d',);
            expect(creates[0]?.stdin,).toContain('`zbus` 5.19.0 to 6.2.1',);
            expect(creates[0]?.stdin,).toContain('`rust` nightly-2026-11-01 to nightly-2026-11-07',);
            expect(creates[0]?.stdin,).toContain(onlyFirst(world.commits,).id,);
            expect(creates[0]?.stdin,).toContain('E0433',);
            expect(result.exitCode,).toBe(0,);
            expect(result.checks.newlyRed.map((entry,) => entry.check.package,),).toEqual(['package/a/b',],);
            expect(result.checks.alreadyRed.map((entry,) => entry.check.package,),).toEqual(['package/c/d',],);
          },
        },),
        it({
          name: 'gives a Rust compile named lint:types the Rust bound and the tsrs run beside a Cargo.toml the TypeScript one',
          fn: async () => {
            const { effects, checkEffects, world, } = fixture({
              tracked: { 'chromapm.lock.json': LOCK_BEFORE, },
              checks: {
                '//package/git-policy/cli.fuzz:lint:types': { before: PASSES, after: PASSES, },
                '//package/git-policy/cli:lint:types': { before: PASSES, after: PASSES, },
              },
              commands: {
                '//package/git-policy/cli.fuzz:lint:types': 'cargo check --all-targets --locked --offline',
                '//package/git-policy/cli:lint:types':
                  "runWorkspaceNode('package/monorepo-task/core-exec', 'tsrs-filter', ['--build'])",
              },
              edits: { 'pants --no-pantsd run //:chromapm.update': { 'chromapm.lock.json': LOCK_AFTER, }, },
            },);
            await runUpdateWithChecks({
              effects,
              checkEffects,
              groups: dailyUpdateGroups({ globalLockPath: FIXTURE_GLOBAL_LOCK, },),
            },);
            expect(
              world.checksRun.filter(function isAfter(run,) {
                return run.pass === 'after';
              },)
                .map((run,) => [run.key, run.kind, run.timeoutMs,],)
                .toSorted(function byFirst(left, right): number {
                  /**
                   The two keys as plain strings, compared by code unit as the default sort does.
                   */
                  const first = String(left[0],);
                  const second = String(right[0],);
                  if (first < second) return -1;
                  if (first > second) return 1;
                  return 0;
                },),
            ).toEqual([
              ['//package/git-policy/cli.fuzz:lint:types', 'rust', RUST_CHECK_TIMEOUT_MS,],
              ['//package/git-policy/cli:lint:types', 'typescript', TYPESCRIPT_CHECK_TIMEOUT_MS,],
            ],);
          },
        },),
        it({
          name: 'checks every package once after it commits when no failed list is recorded, and keeps the commits whatever the checks say',
          fn: async () => {
            const { effects, checkEffects, world, } = fixture({
              tracked: { 'chromapm.lock.json': LOCK_BEFORE, },
              checks: {
                '//package/a/b:lint:clippy': { before: PASSES, after: { exitCode: 101, output: ZBUS_BREAK_OUTPUT, }, },
                '//package/e/f:lint:types': { before: PASSES, after: PASSES, },
              },
              edits: { 'pants --no-pantsd run //:chromapm.update': { 'chromapm.lock.json': LOCK_AFTER, }, },
            },);
            await runUpdateWithChecks({
              effects,
              checkEffects,
              groups: dailyUpdateGroups({ globalLockPath: FIXTURE_GLOBAL_LOCK, },),
            },);
            expect(world.checksRun.map((run,) => `${run.pass}:${run.key}`,).toSorted(),).toEqual([
              'after://package/a/b:lint:clippy',
              'after://package/e/f:lint:types',
            ],);
            expect(world.commits.length,).toBe(1,);
            expect(world.files.get('/repo/chromapm.lock.json',),).toBe(LOCK_AFTER,);
            const [firstUpdateCommand,] = world.ran;
            expect(firstUpdateCommand,).toBe('pants --no-pantsd run //:chromapm.update',);
          },
        },),
        it({
          name: 'runs no check before the first update command and runs the selected check only after the commit',
          fn: async () => {
            const order: string[] = [];
            const { effects, checkEffects, } = fixture({
              tracked: { 'chromapm.lock.json': LOCK_BEFORE, },
              checks: { '//package/a/b:lint:clippy': { before: PASSES, after: PASSES, }, },
              edits: { 'pants --no-pantsd run //:chromapm.update': { 'chromapm.lock.json': LOCK_AFTER, }, },
            },);
            const run = effects.runCommand;
            const { commit, } = effects;
            const check = checkEffects.runCheck;
            await runUpdateWithChecks({
              effects: {
                ...effects,
                runCommand: (command,) => {
                  order.push(`update ${command.label}`,);
                  return run(command,);
                },
                commit: (request,) => {
                  order.push('commit',);
                  return commit(request,);
                },
              },
              checkEffects: {
                ...checkEffects,
                runCheck: (item,) => {
                  order.push(`check ${item.package}`,);
                  return check(item,);
                },
              },
              groups: dailyUpdateGroups({ globalLockPath: FIXTURE_GLOBAL_LOCK, },),
            },);
            expect(order[0],).toBe('update pants --no-pantsd run //:chromapm.update',);
            expect(order.filter((entry,) => entry === 'check package/a/b',).length,).toBe(1,);
            expect(order.lastIndexOf('check package/a/b',),).toBeGreaterThan(order.indexOf('commit',),);
            expect(order.indexOf('commit',),).toBeGreaterThan(order.indexOf('update pants --no-pantsd run //:chromapm.update',),);
          },
        },),
        it({
          name: 'checks nothing a second time and asks gh for nothing when the update moved nothing',
          fn: async () => {
            const { effects, checkEffects, world, } = fixture({
              tracked: { 'chromapm.lock.json': LOCK_BEFORE, },
              checkState: {
                failedPackages: [],
                lastFullRustPassAt: RECENT_RUST_PASS,
              },
              checks: { '//package/a/b:lint:clippy': { before: PASSES, after: { exitCode: 101, output: ZBUS_BREAK_OUTPUT, }, }, },
            },);
            const result = await runUpdateWithChecks({
              effects,
              checkEffects,
              groups: dailyUpdateGroups({ globalLockPath: FIXTURE_GLOBAL_LOCK, },),
            },);
            expect(world.checksRun,).toEqual([],);
            expect(result.checks.ran,).toBe(false,);
            expect(result.checks.skipped.length,).toBe(1,);
            expect(world.ghCalls,).toEqual([],);
          },
        },),
        it({
          name: 'comments on the open issue when the same package breaks for the same cause again',
          fn: async () => {
            const earlier = renderIssue({
              check: redResult('package/a/b',).check,
              firstError: ZBUS_ERROR,
              updateCommits: ['0000000000',],
              baselineCommit: '1111111111',
              moves: [],
            },);
            const { effects, checkEffects, world, } = fixture({
              tracked: { 'chromapm.lock.json': LOCK_BEFORE, },
              checks: { '//package/a/b:lint:clippy': { before: PASSES, after: { exitCode: 101, output: ZBUS_BREAK_OUTPUT, }, }, },
              edits: { 'pants --no-pantsd run //:chromapm.update': { 'chromapm.lock.json': LOCK_AFTER, }, },
              gh: (request,) =>
                request.args[1] === 'list'
                  ? { exitCode: 0, stdout: JSON.stringify([{ number: 9, body: earlier.marker, },],), stderr: '', }
                  : answerLikeAnEmptyTracker(request,),
            },);
            await runUpdateWithChecks({
              effects,
              checkEffects,
              groups: dailyUpdateGroups({ globalLockPath: FIXTURE_GLOBAL_LOCK, },),
            },);
            expect(world.ghCalls.some((call,) => call.args[1] === 'create',),).toBe(false,);
            expect(world.ghCalls.find((call,) => call.args[1] === 'comment',)?.args[2],).toBe('9',);
          },
        },),
        it({
          name: 'opens an issue for the check that printed an error and was stopped at its bound, naming the error',
          fn: async () => {
            const { effects, checkEffects, world, } = fixture({
              tracked: {
                'chromapm.lock.json': LOCK_BEFORE,
                'package/git-policy/cli.fuzz/Cargo.lock': cargoLock('5.19.0',),
              },
              checks: {
                '//package/git-policy/cli.fuzz:lint:types': {
                  before: PASSES,
                  after: {
                    exitCode: 1,
                    timedOut: true,
                    seconds: 600.5,
                    output: SIDECAR_TIMEOUT_OUTPUT,
                  },
                },
              },
              commands: { '//package/git-policy/cli.fuzz:lint:types': 'cargo check --all-targets --locked --offline', },
              edits: {
                'pants --no-pantsd run //:chromapm.update': { 'chromapm.lock.json': LOCK_AFTER, },
                'launcher exec -- cargo-shadow update': { 'package/git-policy/cli.fuzz/Cargo.lock': cargoLock('6.2.1',), },
              },
            },);
            const result = await runUpdateWithChecks({
              effects,
              checkEffects,
              groups: dailyUpdateGroups({ globalLockPath: FIXTURE_GLOBAL_LOCK, },),
            },);
            expect(result.checks.newlyRed.map((entry,) => entry.check.package,),).toEqual(['package/git-policy/cli.fuzz',],);
            expect(result.checks.unknown,).toEqual([],);
            const creates = world.ghCalls.filter((call,) => call.args[1] === 'create',);
            expect(creates.length,).toBe(1,);
            expect(creates[0]?.stdin,).toContain(SIDECAR_TIMEOUT_ERROR.code,);
            expect(creates[0]?.stdin,).toContain('`zbus` 5.19.0 to 6.2.1',);
          },
        },),
        it({
          name: 'never opens an issue for a check that timed out or never ran, and says so in the notification',
          fn: async () => {
            const { effects, checkEffects, world, } = fixture({
              tracked: { 'chromapm.lock.json': LOCK_BEFORE, },
              checks: { '//package/a/b:lint:clippy': { before: PASSES, after: { exitCode: 1, timedOut: true, }, }, },
              edits: { 'pants --no-pantsd run //:chromapm.update': { 'chromapm.lock.json': LOCK_AFTER, }, },
            },);
            const result = await runUpdateWithChecks({
              effects,
              checkEffects,
              groups: dailyUpdateGroups({ globalLockPath: FIXTURE_GLOBAL_LOCK, },),
            },);
            expect(world.ghCalls,).toEqual([],);
            expect(result.checks.unknown.length,).toBe(1,);
            expect(world.notifications.map((note,) => note.body,).join('\n',),).toContain('package/a/b',);
          },
        },),
        it({
          name: 'a lost history read keeps the issue, selected checks and notification without asserting an empty history',
          fn: async () => {
            const { effects, checkEffects, world, } = fixture({
              tracked: { 'chromapm.lock.json': LOCK_BEFORE, },
              checks: { '//package/a/b:lint:clippy': { before: PASSES, after: { exitCode: 101, output: ZBUS_BREAK_OUTPUT, }, }, },
              edits: { 'pants --no-pantsd run //:chromapm.update': { 'chromapm.lock.json': LOCK_AFTER, }, },
            },);
            const result = await runUpdateWithChecks({
              effects: {
                ...effects,
                commitsLandedSince: async function unavailable() {
                  throw new Error('git log lost the checkout after the update',);
                },
              },
              checkEffects,
              groups: dailyUpdateGroups({ globalLockPath: FIXTURE_GLOBAL_LOCK, },),
            },);
            expect(result.exitCode,).toBe(0,);
            expect(result.checks.selected.length,).toBe(1,);
            const creates = world.ghCalls.filter((call,) => call.args[1] === 'create',);
            expect(creates.length,).toBe(1,);
            expect(creates[0]?.stdin,).toContain('could not check for other commits',);
            expect(creates[0]?.stdin,).not.toContain('lost the checkout',);
            expect(world.notifications.length,).toBe(1,);
            const [notification,] = world.notifications;
            expect(notification?.body,).toContain('git log lost the checkout',);
            expect(notification?.body,).toContain('https://github.com/example/repository/issues/501',);
          },
        },),
        it({
          name: 'logs a gh failure, keeps the issue for the next run and still exits as the update did',
          fn: async () => {
            const { effects, checkEffects, world, } = fixture({
              tracked: { 'chromapm.lock.json': LOCK_BEFORE, },
              checks: { '//package/a/b:lint:clippy': { before: PASSES, after: { exitCode: 101, output: ZBUS_BREAK_OUTPUT, }, }, },
              edits: { 'pants --no-pantsd run //:chromapm.update': { 'chromapm.lock.json': LOCK_AFTER, }, },
              gh: () => ({ exitCode: 1, stdout: '', stderr: 'error connecting to api.github.com', }),
            },);
            const result = await runUpdateWithChecks({
              effects,
              checkEffects,
              groups: dailyUpdateGroups({ globalLockPath: FIXTURE_GLOBAL_LOCK, },),
            },);
            expect(result.exitCode,).toBe(0,);
            expect(world.pending.length,).toBe(1,);
            expect(world.notifications.map((note,) => note.body,).join('\n',),).toContain('error connecting to api.github.com',);
          },
        },),
        it({
          name: 'retries a pending issue at the next run, even when that run moves nothing, and forgets it once created',
          fn: async () => {
            const pendingIssue = renderIssue({
              check: redResult('package/a/b',).check,
              firstError: ZBUS_ERROR,
              updateCommits: ['0000000000',],
              baselineCommit: '1111111111',
              moves: [],
            },);
            const { effects, checkEffects, world, } = fixture({
              tracked: { 'chromapm.lock.json': LOCK_BEFORE, },
              checks: { '//package/a/b:lint:clippy': { before: PASSES, after: PASSES, }, },
              pending: [pendingIssue,],
            },);
            await runUpdateWithChecks({
              effects,
              checkEffects,
              groups: dailyUpdateGroups({ globalLockPath: FIXTURE_GLOBAL_LOCK, },),
            },);
            expect(world.ghCalls.filter((call,) => call.args[1] === 'create',).length,).toBe(1,);
            expect(world.pending,).toEqual([],);
          },
        },),
        it({
          name: 'sends one notification for a run in which many packages break, with the issue addresses and a bounded list',
          fn: async () => {
            const names = Array.from({ length: MANY_BROKEN_PACKAGES, }, (_, index,) => `//package/m/crate${index}:lint:clippy`,);
            const { effects, checkEffects, world, } = fixture({
              tracked: { 'chromapm.lock.json': LOCK_BEFORE, },
              checks: Object.fromEntries(names.map((name,) => [
                name,
                { before: PASSES, after: { exitCode: 101, output: ZBUS_BREAK_OUTPUT, }, },
              ],),),
              edits: { 'pants --no-pantsd run //:chromapm.update': { 'chromapm.lock.json': LOCK_AFTER, }, },
            },);
            await runUpdateWithChecks({
              effects,
              checkEffects,
              groups: dailyUpdateGroups({ globalLockPath: FIXTURE_GLOBAL_LOCK, },),
            },);
            expect(world.ghCalls.filter((call,) => call.args[1] === 'create',).length,).toBe(MANY_BROKEN_PACKAGES,);
            expect(world.notifications.length,).toBe(1,);
            const [notification,] = world.notifications;
            expect(notification?.body,).toContain('https://github.com/example/repository/issues/501',);
            expect(notification?.body,).toContain(`${MANY_BROKEN_PACKAGES} packages`,);
            expect(notification?.body.split('\n',).filter((line,) => line.includes('issue opened'),).length,).toBeLessThanOrEqual(
              LISTED_ISSUE_LINES,
            );
          },
        },),
        it({
          name: 'sends one notification, not two, when the update has a problem of its own and a package breaks',
          fn: async () => {
            const { effects, checkEffects, world, } = fixture({
              tracked: {
                'chromapm.lock.json': LOCK_BEFORE,
                'package/a/b/Cargo.lock': cargoLock('5.19.0',),
              },
              dirty: ['chromapm.lock.json',],
              checks: { '//package/a/b:lint:clippy': { before: PASSES, after: { exitCode: 101, output: ZBUS_BREAK_OUTPUT, }, }, },
              edits: { 'launcher exec -- cargo-shadow update': { 'package/a/b/Cargo.lock': cargoLock('6.2.1',), }, },
            },);
            await runUpdateWithChecks({
              effects,
              checkEffects,
              groups: dailyUpdateGroups({ globalLockPath: FIXTURE_GLOBAL_LOCK, },),
            },);
            expect(world.notifications.length,).toBe(1,);
            expect(world.notifications[0]?.body,).toContain('uncommitted changes',);
            expect(world.notifications[0]?.body,).toContain('package/a/b',);
          },
        },),
        it({
          name: 'exits 1 for a group that throws, runs the later groups, and still compares the packages after the update',
          fn: async () => {
            const { effects, checkEffects, world, } = fixture({
              // The catalog is tracked, so the group owns it and its edit is what the group commits.
              tracked: {
                'chromapm.lock.json': LOCK_BEFORE,
                'rust-catalog.toml': 'catalog-before',
              },
              checks: { '//package/a/b:lint:clippy': { before: PASSES, after: PASSES, }, },
              // The update writes the lock, then the install throws instead of answering, and the dependency group
              // lands a file so the second pass has a commit to compare across.
              edits: {
                'pants --no-pantsd run //:chromapm.update': { 'chromapm.lock.json': LOCK_AFTER, },
                'pants --no-pantsd run //:catalog.tighten': { 'rust-catalog.toml': 'catalog-after', },
              },
            },);
            const scripted = effects.runCommand;
            const result = await runUpdateWithChecks({
              effects: {
                ...effects,
                runCommand: (toRun,) => {
                  if (toRun.label === 'pants --no-pantsd run //:chromapm.install')
                    throw new Error('the stand-in threw instead of answering',);
                  return scripted(toRun,);
                },
              },
              checkEffects,
              groups: dailyUpdateGroups({ globalLockPath: FIXTURE_GLOBAL_LOCK, },),
            },);
            // The exit status is decided by the group's outcome, and a throw is that group's failure.
            expect(result.exitCode,).toBe(1,);
            expect(result.reports[0]?.outcome,).toBe('failed',);
            expect(world.files.get(`/repo/chromapm.lock.json`,),).toBe(LOCK_BEFORE,);
            expect(world.ran,).toContain('pants --no-pantsd export-codegen //:deps.update',);
            expect(result.checks.ran,).toBe(true,);
            expect(world.checksRun.filter((run,) => run.pass === 'after',).length,).toBeGreaterThan(0,);
            expect(world.notifications[0]?.body,).toContain('repository toolchain',);
          },
        },),
        it({
          name: 'finishes with the update result when listing the checks throws, and tells the owner',
          fn: async () => {
            const { effects, checkEffects, world, } = fixture({
              tracked: { 'chromapm.lock.json': LOCK_BEFORE, },
              checks: {},
              edits: { 'pants --no-pantsd run //:chromapm.update': { 'chromapm.lock.json': LOCK_AFTER, }, },
              listingFails: true,
            },);
            const result = await runUpdateWithChecks({
              effects,
              checkEffects,
              groups: dailyUpdateGroups({ globalLockPath: FIXTURE_GLOBAL_LOCK, },),
            },);
            expect(result.exitCode,).toBe(0,);
            expect(world.commits.length,).toBe(1,);
            expect(world.notifications.map((note,) => note.body,).join('\n',),).toContain('pants list failed',);
          },
        },),
      ],
    },),
  ],
},);
