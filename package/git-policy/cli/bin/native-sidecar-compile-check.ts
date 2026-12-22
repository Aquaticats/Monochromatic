/**
 The sidecars beside this package, and the check that each still compiles against the types this package publishes.

 A sidecar such as `package/git-policy/cli.fuzz` links this package by path and builds this package's types into its own
 fuzz targets, so a type this package moves can leave the sidecar uncompilable while this package's own checks stay
 green. Issue 6683 is that failure twice over: `PolicyFinding::commit_correction` (`fa29175b9e`,
 2026-11-27T17:30:35-05:00) and `RepositoryLocation::common_directory_outside_a_worktree` (`4b93e55708`,
 2026-11-26T11:37:01-05:00) left the sidecar unable to compile on `main` for two days. The lock check beside this file
 compares the two lockfiles and cannot see a moved type, and the workflow that compiled the sidecar
 (`.github/workflows/git-policy-cli-fuzz.yml`, the `git-policy-cli-fuzz` check of `.github/workflows/push-checks.yml`
 since 2026-12-06) failed on `main` where no check of this repository reads it.

 The command is the sidecar's own: `cargo check --all-targets --locked --offline` is the first command of the
 `lint.types` target this file's caller points a person at, so this check refuses nothing that target would accept. It runs
 in the sidecar's directory, so cargo writes that sidecar's own `target/` and nothing of this package's.
 */
import { basename, } from 'node:path';

import {
  pantsTaskCommandOf,
  sidecarDirectories,
} from './native-sidecar-lock-check.ts';
import { runCommand, } from '@monochromatic-dev/test-container-core/ts/native-verification-process.ts';

/**
 Milliseconds in one second.
 */
const MILLISECONDS_PER_SECOND: number = 1_000;

/**
 Seconds in one minute.
 */
const SECONDS_PER_MINUTE: number = 60;

/**
 Milliseconds in one minute, which the bound below is a count of.
 */
const MILLISECONDS_PER_MINUTE: number = MILLISECONDS_PER_SECOND * SECONDS_PER_MINUTE;

/**
 Minutes a sidecar's compile may run.

 Three times the slower of the two cold compiles of this sidecar that
 `doc/troubleshooting/daily-update-times-out-a-rust-check-named-lint-types.md` measured (584 s at a 66% CPU quota), so
 the bound stops a hung compiler instead of leaving a `lint` run that never answers.
 */
const MINUTES_A_SIDECAR_COMPILE_MAY_RUN: number = 30;

/**
 Longest a sidecar's compile may run, in milliseconds.
 */
export const COMPILE_TIMEOUT_MS: number = MINUTES_A_SIDECAR_COMPILE_MAY_RUN * MILLISECONDS_PER_MINUTE;

/**
 One sidecar crate that cargo refused to compile against this package: the sidecar's directory name, such as
 `cli.fuzz`, its absolute directory, which names the task that compiles it, and what cargo refused with, which is its
 first error line or its exit state when it printed no line.
 */
export type SidecarCompileProblem = {
  readonly sidecar: string;
  readonly directory: string;
  readonly refusal: string;
};

/**
 The line of cargo's own output that says what it refused.

 Cargo prints progress, lock waits and warnings before an error, and a compile prints one `error` block per failure, so
 the line a person needs is the first one that starts with `error`.

 @param output - everything the compile wrote on standard error

 @returns first `error` line, or the last non-empty line when cargo named none

 @example
 ```ts
 const refusal = compileRefusalLine({ output: '    Checking x v1\nerror[E0063]: missing field `a`\n' });
 ```
 */
export function compileRefusalLine({ output, }: {
  readonly output: string;
},): string {
  /**
   Every non-empty line the compile wrote, trimmed.
   */
  const lines = output.split('\n',)
    .map(function trimmed(line) {
      return line.trim();
    },)
    .filter(function isNotEmpty(line) {
      return line !== '';
    },);
  return lines.find(function isError(line) {
    return line.startsWith('error',);
  }) ?? lines.at(-1)
    ?? '';
}

/**
 Whether one sidecar compiles, as cargo answers it.

 @param directory - sidecar's absolute directory, which holds its `Cargo.toml`

 @returns what cargo refused with, and an empty string when it compiled

 @example
 ```ts
 const refusal = await compileRefusal({ directory: '/repo/package/git-policy/cli.fuzz' });
 ```
 */
export async function compileRefusal({ directory, }: {
  readonly directory: string;
},): Promise<string> {
  /**
   What cargo answered; a refusal is an outcome here, not a throw, because its own words are the report.
   */
  const outcome = await runCommand({
    command: 'cargo',
    args: [
      'check',
      '--all-targets',
      '--locked',
      '--offline',
    ],
    capture: true,
    allowFailure: true,
    cwd: directory,
    deadlineMilliseconds: COMPILE_TIMEOUT_MS,
  },);
  if (outcome.status === 0)
    return '';
  /**
   What cargo's own output says it refused with, empty when no line of it says anything.
   */
  const refusal: string = compileRefusalLine({ output: outcome.stderr, },);
  // A compile that died without a line of its own is still a refusal, and its exit state is what says so.
  if (refusal === '')
    return [
      'cargo ended without printing an error line:',
      `status ${String(outcome.status ?? 'none')},`,
      `signal ${outcome.signal ?? 'none'}`,
    ].join(' ',);
  return refusal;
}

/**
 Every sidecar beside one package that no longer compiles against it.

 @param packageDirectory - subject package's directory, whose neighbours are the sidecars

 @returns one entry per sidecar cargo refused, empty when every sidecar compiled

 @example
 ```ts
 const problems = await sidecarCompileProblems({ packageDirectory: '/repo/package/git-policy/cli' });
 ```
 */
export async function sidecarCompileProblems({ packageDirectory, }: {
  readonly packageDirectory: string;
},): Promise<readonly SidecarCompileProblem[]> {
  /**
   The crates beside this package that link it.
   */
  const sidecars = await sidecarDirectories({ packageDirectory, });
  /**
   One answer per sidecar, in sidecar order and checked at once, which is one list that is empty when it compiled.
   */
  const answersBySidecar: readonly SidecarCompileProblem[][] = await Promise.all(sidecars.map(async function answerOf(
    directory,
  ): Promise<SidecarCompileProblem[]> {
    /**
     The first error line, empty when this sidecar compiled.
     */
    const refusal = await compileRefusal({ directory, },);
    if (refusal === '')
      return [];
    return [{
      sidecar: basename(directory,),
      directory,
      refusal,
    }];
  },));
  return answersBySidecar.flat();
}

/**
 The lines that tell a person which sidecar no longer compiles against this package, and what compiles it.

 @param problem - one sidecar's refusal

 @returns cargo's own error line and the command that compiles the sidecar the same way

 @example
 ```ts
 console.error(describeCompileProblem({ problem })); // 'cli.fuzz: its sources no longer compile against cli/...'
 ```
 */
export function describeCompileProblem({ problem, }: {
  readonly problem: SidecarCompileProblem;
},): string {
  /**
   The command that shows the whole compile of the sidecar.
   */
  const command = pantsTaskCommandOf({
    directory: problem.directory,
    task: 'lint.types',
  },);
  /**
   What the person is told: which sidecar, cargo's own words, and the task that compiles it.
   */
  return [
    `${problem.sidecar}: no longer compiles against the types this package publishes`,
    `  ${problem.refusal}`,
    `Run \`${command}\` to see the whole compile.`,
  ].join('\n',);
}
