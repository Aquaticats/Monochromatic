/**
 The quick check that judges a changed `Cargo.lock` by the release age cargo-shadow answers, driven with stand-in
 answers and a stand-in `cargo-shadow` program so no test reaches crates.io or runs the real cargo-shadow.

 @module
 */

import {
  mkdtempDisposable,
  chmod,
  mkdir,
  readFile,
  writeFile,
} from 'node:fs/promises';
import { join, } from 'node:path';

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import { scratchRoot, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';
import spawn, { SubprocessError, } from 'nano-spawn';

import {
  checkChangedCargoLockAges,
  QUICK_CHECKS,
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
const LOCK_FILE = 'package/a/b/Cargo.lock';

/**
 The crate directory of that lock file.
 */
const CRATE_DIR = 'package/a/b';

/**
 The root the stand-in runs from.
 */
const ROOT = '/repo';

/**
 The documented exit status of cargo-shadow's `install` command for a refused policy check, from
 `package/cargo-shadow/cli/src/constants.rs:110`.
 */
const REFUSAL_STATUS = 1;

/**
 The exit status a program ends with when it succeeds.
 */
const SUCCESS_STATUS = 0;

/**
 The exit status clap gives an older cargo-shadow that does not know `--crate-dir`.
 */
const UNKNOWN_OPTION_STATUS = 2;

/**
 Cargo-shadow's refusal text, built from `package/cargo-shadow/cli/src/commands.rs:576` and
 `package/cargo-shadow/cli/src/command_report_printing.rs:64`.

 The release and both moments are a stand-in fixture chosen for this test, not a capture.
 */
const REFUSAL_OUTPUT = `${[
  '1 lockfiles, 0 did not satisfy their manifests.',
  'Install refused; no Cargo.lock was left changed: 1 finding(s).',
  '- syn@3.0.15 was published 2026-12-31T18:52:48Z and passes minimumReleaseAge (1440 minutes) at 2027-01-01T18:52:48.000Z; wait until then or add "syn" to minimumReleaseAgeExclude in rust-catalog.toml',
  'To go back to an older release instead: CARGO_SHADOW_TRUST_BASE=<commit> cargo check',
  'Settings live in rust-catalog.toml; see doc/decision/rust-dependency-catalog.md.',
].join('\n',)}\n`;

/**
 Cargo-shadow's operational failure text, copied from `package/cargo-shadow/cli/src/install_error.rs:191`.

 It is a stand-in input for a registry that could not be asked.
 */
const REGISTRY_FAILED_OUTPUT
  = 'A registry lookup failed; every lockfile this run changed was put back (a file another process wrote meanwhile is kept and named in the warnings): no such host\n';

/**
 The sentence a passed check prints when the release age could not be checked.

 It is the check's own output, so its wording is asserted where a reader meets it.
 */
const NOT_CHECKED_SENTENCE = 'Cargo release age was not checked for the changed Cargo.lock files because cargo-shadow could not look, and GitHub\'s check still looks.';

/**
 One stand-in answer of the check.

 @param answer - what the stand-in program answers

 @returns a program runner that records every request and answers with it

 @example
 ```ts
 const standIn = answerOf({ status: 0, stdout: '', stderr: '' });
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
    textsAt: async function noText(asked: readonly string[],) {
      return new Map(asked.map(function entryOf(path: string,): [string, readonly string[]] {
        return [path, ['', '',],];
      },),);
    },
  };
}

//endregion Stand-in answers

//region A stand-in program on PATH

/**
 The stand-in `git` program: it lists the lock path the check compares, and one the change deleted unless deleted
 files are left out.
 */
const STAND_IN_GIT = `${[
  '#!/bin/sh',
  'case " $* " in',
  '  *" --diff-filter=d "*) ;;',
  String.raw`  *) printf "%s\n" "package/deleted/package/Cargo.lock" ;;`,
  'esac',
  String.raw`printf "%s\n" "package/a/b/Cargo.lock"`,
].join('\n',)}\n`;

/**
 The stand-in `cargo-shadow` program: it answers the environment's text and status and records its arguments, folder
 and trust base.
 */
const STAND_IN_CARGO_SHADOW = `${[
  '#!/bin/sh',
  String.raw`printf "%s\n" "$PWD|$CARGO_SHADOW_TRUST_BASE|$*" >> "$STAND_IN_RECORD"`,
  'printf "%s" "$STAND_IN_STDOUT"',
  'printf "%s" "$STAND_IN_STDERR" >&2',
  'exit "$STAND_IN_STATUS"',
].join('\n',)}\n`;

/**
 The calls the stand-in cargo-shadow recorded, or an empty text when it never ran.

 @param record - the file the stand-in writes

 @returns one line per call

 @example
 ```ts
 await readCallsOf('/tmp/calls.txt');
 ```
 */
async function readCallsOf(record: string,): Promise<string> {
  try {
    return await readFile(record, 'utf8',);
  }
  catch (error) {
    if ((error as NodeJS.ErrnoException).code !== 'ENOENT') throw error;
    return '';
  }
}

/**
 The result one started quick-check program gave.

 @param root - the folder the program runs in

 @param answer - what the stand-in cargo-shadow answers

 @returns the exit status, both streams and the recorded stand-in calls

 @example
 ```ts
 await runCheck({ root, answer: { status: 1, stdout: '', stderr: 'refused\n' } });
 ```
 */
async function runCheck({
  root,
  answer,
}: {
  readonly root: string;
  readonly answer: {
    readonly status: number;
    readonly stdout: string;
    readonly stderr: string;
  };
},): Promise<{
  readonly status: number;
  readonly stdout: string;
  readonly stderr: string;
  readonly calls: string;
}> {
  /**
   The folder holding the stand-in programs.
   */
  const programs = join(root, 'programs',);
  /**
   The file the stand-in cargo-shadow records its calls in.
   */
  const record = join(root, 'calls.txt',);
  await mkdir(programs, { recursive: true, },);
  await writeFile(join(programs, 'git',), STAND_IN_GIT,);
  await chmod(join(programs, 'git',), 0o755,);
  await writeFile(join(programs, 'cargo-shadow',), STAND_IN_CARGO_SHADOW,);
  await chmod(join(programs, 'cargo-shadow',), 0o755,);
  /**
   The quick-check program run from source as the table runs it.
   */
  const program = join(import.meta.dirname, 'quick-checks-cargo-lock-age.ts',);
  try {
    const result = await spawn(process.execPath, [program,], {
      cwd: root,
      env: {
        PATH: `${programs}:${process.env.PATH ?? '/usr/bin:/bin'}`,
        SINCE: BASE,
        STAND_IN_RECORD: record,
        STAND_IN_STATUS: String(answer.status,),
        STAND_IN_STDOUT: answer.stdout,
        STAND_IN_STDERR: answer.stderr,
      },
    },);
    return {
      status: SUCCESS_STATUS,
      stdout: result.stdout,
      stderr: result.stderr,
      calls: await readCallsOf(record,),
    };
  }
  catch (error) {
    if (!(error instanceof SubprocessError)) throw error;
    return {
      status: error.exitCode ?? (-1),
      stdout: error.stdout,
      stderr: error.stderr,
      calls: await readCallsOf(record,),
    };
  }
}

//endregion A stand-in program on PATH

await describe({
  name: '',
  children: [
    describe({
      name: checkChangedCargoLockAges.name,
      children: [
        it({
          name: 'fails naming the lock file in front of cargo-shadow\'s unchanged refusal text',
          fn: async () => {
            const standIn = answerOf({
              status: REFUSAL_STATUS,
              stdout: '',
              stderr: REFUSAL_OUTPUT,
            },);
            const outcome = await checkChangedCargoLockAges({
              changedPaths: [LOCK_FILE,],
              base: BASE,
              root: ROOT,
              runProgram: standIn.run,
            },);
            expect(outcome.failed,).toBe(true,);
            expect(outcome.reasons,).toEqual(
              REFUSAL_OUTPUT
                .trimEnd()
                .split('\n',)
                .map(function named(line: string,): string {
                  return `${LOCK_FILE}: ${line}`;
                },),
            );
            expect(standIn.requests,).toHaveLength(1,);
            const [request,] = standIn.requests;
            expect(request?.file,).toBe('cargo-shadow',);
            expect(request?.args,).toEqual(['install', '--frozen-lockfile', '--crate-dir', CRATE_DIR,],);
            expect(request?.cwd,).toBe(ROOT,);
            expect(request?.env,).toEqual({ CARGO_SHADOW_TRUST_BASE: BASE, },);
          },
        },),
        it({
          name: 'passes when the release is exactly old enough',
          fn: async () => {
            const standIn = answerOf({
              status: SUCCESS_STATUS,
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
                return request.env?.CARGO_SHADOW_TRUST_BASE === BASE
                  ? {
                    status: SUCCESS_STATUS,
                    stdout: '{}',
                    stderr: '',
                  }
                  : {
                    status: REFUSAL_STATUS,
                    stdout: '',
                    stderr: REFUSAL_OUTPUT,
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
              changedPaths: ['package/a/b/src/main.rs',],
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
              change: changeOf(['package/a/b/src/main.rs',],),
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
          name: 'passes with the sentence when the registry cannot be asked',
          fn: async () => {
            const standIn = answerOf({
              status: REFUSAL_STATUS,
              stdout: '',
              stderr: REGISTRY_FAILED_OUTPUT,
            },);
            const outcome = await checkChangedCargoLockAges({
              changedPaths: [LOCK_FILE,],
              base: BASE,
              root: ROOT,
              runProgram: standIn.run,
            },);
            expect(outcome.failed,).toBe(false,);
            expect(outcome.reasons,).toEqual([NOT_CHECKED_SENTENCE,],);
          },
        },),
        it({
          name: 'passes with the sentence when an older cargo-shadow does not know --crate-dir',
          fn: async () => {
            const standIn = answerOf({
              status: UNKNOWN_OPTION_STATUS,
              stdout: '',
              stderr: 'error: unexpected argument \'--crate-dir\' found\n',
            },);
            const outcome = await checkChangedCargoLockAges({
              changedPaths: [LOCK_FILE,],
              base: BASE,
              root: ROOT,
              runProgram: standIn.run,
            },);
            expect(outcome.failed,).toBe(false,);
            expect(outcome.reasons,).toEqual([NOT_CHECKED_SENTENCE,],);
          },
        },),
      ],
    },),
    describe({
      name: 'the started quick-check program',
      children: [
        it({
          name: 'asks about the changed lock and not the deleted one, prints the refusal in front of its path and ends 1',
          fn: async () => {
            await using fixture = await mkdtempDisposable(join(scratchRoot(), 'quick-checks-cargo-lock-refusal-',),);
            const run = await runCheck({
              root: fixture.path,
              answer: {
                status: REFUSAL_STATUS,
                stdout: '',
                stderr: REFUSAL_OUTPUT,
              },
            },);
            expect(run.status,).toBe(REFUSAL_STATUS,);
            expect(run.stdout,).toBe(
              REFUSAL_OUTPUT
                .trimEnd()
                .split('\n',)
                .map(function named(line: string,): string {
                  return `${LOCK_FILE}: ${line}`;
                },)
                .join('\n',),
            );
            expect(run.calls,).toBe(
              `${fixture.path}|${BASE}|install --frozen-lockfile --crate-dir ${CRATE_DIR}\n`,
            );
          },
        },),
        it({
          name: 'prints one sentence and ends 0 when the registry cannot be asked',
          fn: async () => {
            await using fixture = await mkdtempDisposable(join(scratchRoot(), 'quick-checks-cargo-lock-registry-',),);
            const run = await runCheck({
              root: fixture.path,
              answer: {
                status: REFUSAL_STATUS,
                stdout: '',
                stderr: REGISTRY_FAILED_OUTPUT,
              },
            },);
            expect(run.status,).toBe(SUCCESS_STATUS,);
            expect(run.stdout,).toBe(NOT_CHECKED_SENTENCE,);
            expect(run.stderr,).toBe('',);
          },
        },),
        it({
          name: 'prints the same sentence and ends 0 with an older cargo-shadow',
          fn: async () => {
            await using fixture = await mkdtempDisposable(join(scratchRoot(), 'quick-checks-cargo-lock-older-',),);
            const run = await runCheck({
              root: fixture.path,
              answer: {
                status: UNKNOWN_OPTION_STATUS,
                stdout: '',
                stderr: 'error: unexpected argument \'--crate-dir\' found\n',
              },
            },);
            expect(run.status,).toBe(SUCCESS_STATUS,);
            expect(run.stdout,).toBe(NOT_CHECKED_SENTENCE,);
          },
        },),
      ],
    },),
  ],
},);
