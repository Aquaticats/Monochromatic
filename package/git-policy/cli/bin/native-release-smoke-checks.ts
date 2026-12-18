/**
 The three routes the wrapper's release smoke step runs, and what makes one of their answers a refusal.

 The step used to be a shell body of eleven lines that piped each program's output into `grep`, which the workflows'
 `shell/no-pipe` ratchet allows twice in `.github/workflows/cargo-publish.yml` and the `zfs-root` arm's third pipe broke
 (`.github/workflows/monochromatic-lint.config.jsonc`; issue 6706). Every check it made is made here instead, in one
 program the step runs with a single command:

 - the wrapper answers its own command's `--help` with the line `Usage: git monochromatic-git-policy-cli`,
 - a start under the ZED history event's own file name answers `--version` as the root modes,
 - the words `monochromatic-git-policy-cli zfs-root --version` answer as the root modes.

 The two root-mode lines are what `doctor` and `native:install` compare, and the two routes are two different selectors
 of the same mode (`src/the_parts_that_run_as_root_and_the_scans_they_make/the_root_modes_that_attach_and_unmount_zfs_clones/root_mode_names.rs`: the name is compared as the whole last
 path component and the words are read before it), so a build that lost either selector is a build every install of it
 would answer wrongly.

 The lines a good answer carries are copied from a real build and not from the source: release `0.6.1-alpha.55`'s
 `x86_64-unknown-linux-gnu` archive, extracted 2026-11-29, answered
 `Usage: git monochromatic-git-policy-cli <command> [options]` to the first route and
 `monochromatic-git-policy-cli zfs-root 0.6.1-alpha.55` to the other two. The same binary's own `--version` answered
 `monochromatic-git-policy-cli 0.6.1-alpha.55, shadowing git at /usr/bin/git`, which is the line the ZED name's route
 must never answer.

 Each required line is read from standard output and standard error one stream at a time, so a build whose answer is on
 either stream passes and a line split across both streams is not one line.
 */
import {
  stat,
  symlink,
} from 'node:fs/promises';
import {
  join,
  resolve,
} from 'node:path';

import type { GateCommandOutcome, } from './native-gate-run.ts';
import { answerTextOf, } from './native-release-smoke-run.ts';
import { isMissingPathError, } from './native-gate-paths.ts';
import { NativeReleaseSmokeError, } from './native-release-smoke-error.ts';

//region The words and the lines each route answers with

/**
 The wrapper's own command word: `git monochromatic-git-policy-cli` hands the wrapper this word, and the wrapper's help
 names the words `git` puts before it.
 */
export const commandWord = 'monochromatic-git-policy-cli';

/**
 The group word the root modes sit under, which is what the words route spells after the command word.
 */
export const rootModeGroupWord = 'zfs-root';

/**
 The word that prints a build's version, which both root-mode routes are started with.
 */
export const versionWord = '--version';

/**
 The word that prints the wrapper's help, which the first route runs.
 */
export const helpWord = '--help';

/**
 The line the wrapper's own help must carry.

 The prefix is the whole first line of the real help without its trailing argument list, so a program that answers
 another program's help fails here.
 */
export const helpLinePrefix: string = `Usage: git ${commandWord}`;

/**
 The line each root-mode route must carry for `--version`.

 The trailing space is the check: the mode word alone is not an answer, and the version must follow it, which is exactly
 what the shell step's `grep -q '^monochromatic-git-policy-cli zfs-root '` required.
 */
export const rootModeVersionLinePrefix: string = `${commandWord} ${rootModeGroupWord} `;

/**
 The ZED history event's own file name, the one start name that selects a root mode.

 The name is the wrapper's own constant, `ZEDLET_START_NAME` in
 `src/the_parts_that_run_as_root_and_the_scans_they_make/the_root_modes_that_attach_and_unmount_zfs_clones/root_mode_names.rs`, and the control beside this program reads that file to fail
 on the day the two disagree.
 */
export const zedletStartName = 'history_event-mount_git_worktree_clone_datasets';

//endregion

//region What one route is, and what one refusal says

/**
 One route the smoke step runs, and the line its answer must carry.
 */
export type SmokeCheck = {
  /**
   What the route proves, as a failed run names it.
   */
  readonly name: string;
  /**
   The program the route starts: the binary itself, or the link one route needs.
   */
  readonly program: string;
  /**
   The words handed to it, each kept whole so no shell reads them.
   */
  readonly arguments: readonly string[];
  /**
   The first characters a line of the program's standard output or standard error must carry.
   */
  readonly requiredLinePrefix: string;
  /**
   The whole line standard output or standard error must carry, when the call named the release this build must report.

   A route that has this line to answer is judged by the line itself, which is what `native:install` compares
   (`rootModesVersionLine` in `bin/native-install-steps.ts`); a prefix alone would pass a build that named another
   release's version.
   */
  readonly requiredLine?: string;
};

/**
 One way the smoke step refused a build, named by the route that refused it.
 */
export type SmokeFinding = {
  /**
   The route, as {@link SmokeCheck.name} spells it.
   */
  readonly name: string;
  /**
   What the route answered instead, in the words a person acts on.
   */
  readonly reason: string;
};

/**
 What the three routes of one build answered: the ones that answered what they must, and every refusal.
 */
export type SmokeVerdict = {
  /**
   The routes that answered what they must, in route order.
   */
  readonly answered: readonly SmokeCheck[];
  /**
   Every way a route refused the build, in route order.
   */
  readonly refused: readonly SmokeFinding[];
};

/**
 Runs one route without a shell and answers how it ended.

 The entry hands in `runGateCommand` with a deadline; the controls hand in a runner of their own where a route's own words
 are the subject, so a control never needs a real build of the wrapper.
 */
export type SmokeCommandRunner = (options: {
  readonly program: string;
  readonly args: readonly string[];
},) => Promise<GateCommandOutcome>;

/**
 The route names, as a failed run and the report spell them.

 Each is a function of the constants above so a renamed word renames the line that reports it (`AGENTS.md`, rule `MGN`).
 */
export const routeNames: {
  readonly help: string;
  readonly zedletName: string;
  readonly rootModeWords: string;
} = {
  /**
   The wrapper's own help.
   */
  help: `the wrapper answers ${helpWord} with its own command`,
  /**
   The ZED history event's name selecting a root mode.
   */
  zedletName: `a start named ${zedletStartName} answers ${versionWord} as the root modes`,
  /**
   The root modes' words selecting a root mode.
   */
  rootModeWords: `the words ${commandWord} ${rootModeGroupWord} answer ${versionWord} as the root modes`,
};

//endregion

//region Reading one answer

/**
 Tells whether any line of either output stream starts with a prefix.

 @param outcome - the route's standard output and standard error

 @param prefix - the line's first characters

 @returns true when one line starts with the prefix

 @example
 ```ts
 carriesLine({ outcome: { stdout: 'monochromatic-git-policy-cli zfs-root 0.6.1-alpha.55\n', stderr: '' }, prefix: rootModeVersionLinePrefix });
 ```
 */
export function carriesLine({
  outcome,
  prefix,
}: {
  readonly outcome: Pick<GateCommandOutcome, 'stdout' | 'stderr'>;
  readonly prefix: string;
},): boolean {
  return [
    outcome.stdout,
    outcome.stderr,
  ]
    .some(function streamStartsWithPrefix(text,) {
      return text.split('\n',)
        .some(function startsWithPrefix(line,) {
          return line.startsWith(prefix,);
        },);
    },);
}

/**
 Tells whether any line of either output stream is exactly a line.

 @param outcome - the route's standard output and standard error

 @param line - the whole line either stream must carry

 @returns true when one line equals it

 @example
 ```ts
 carriesExactLine({ outcome: { stdout: 'monochromatic-git-policy-cli zfs-root 0.6.1-alpha.55\n', stderr: '' }, line: 'monochromatic-git-policy-cli zfs-root 0.6.1-alpha.55' });
 ```
 */
export function carriesExactLine({
  outcome,
  line,
}: {
  readonly outcome: Pick<GateCommandOutcome, 'stdout' | 'stderr'>;
  readonly line: string;
},): boolean {
  return [
    outcome.stdout,
    outcome.stderr,
  ]
    .some(function streamEqualsLine(text,) {
      return text.split('\n',)
        .some(function equalsLine(candidate,) {
          return candidate === line;
        },);
    },);
}

/**
 Judges one route's answer: it must have run to a zero exit and printed the line its route requires.

 A nonzero exit is judged as well as the line, because the shell step this replaces failed on either: `set -euo pipefail`
 stopped at a failing command substitution, and `grep -q` refused an output missing the line.

 @param check - the route and the line it requires

 @param outcome - how the route ended

 @returns one finding per way the answer was refused, empty when it was not

 @example
 ```ts
 checkFindings({ check: smokeChecks({ programPath, linkPath })[0], outcome });
 ```
 */
export function checkFindings({
  check,
  outcome,
}: {
  readonly check: SmokeCheck;
  readonly outcome: GateCommandOutcome;
},): readonly SmokeFinding[] {
  /**
   Every way this route refused the build, in the order the step used to fail on them.
   */
  const findings: SmokeFinding[] = [];
  if (outcome.status !== 0) {
    findings.push({
      name: check.name,
      reason: `exited with status ${String(outcome.status,)}: ${answerTextOf({ outcome, },)}`,
    },);
  }
  /**
   The line this route requires whole, when the call named the release the build must report.
   */
  const { requiredLine, } = check;
  if (requiredLine === undefined) {
    if (!carriesLine({
      outcome,
      prefix: check.requiredLinePrefix,
    },)) {
      findings.push({
        name: check.name,
        reason: `printed no line starting "${check.requiredLinePrefix}": ${answerTextOf({ outcome, },)}`,
      },);
    }
    return findings;
  }
  if (!carriesExactLine({
    outcome,
    line: requiredLine,
  },)) {
    findings.push({
      name: check.name,
      reason: `printed no line equal to "${requiredLine}": ${answerTextOf({ outcome, },)}`,
    },);
  }
  return findings;
}

//endregion

//region The routes of one binary

/**
 The three routes, for one binary and the link one of them needs.

 @param programPath - the binary's absolute path

 @param linkPath - where the ZED history event's own name is a link to that binary

 @param expectedVersion - the release the build must report, absent only for a check of the routes alone

 @returns the routes, in the order the step used to run them

 @example
 ```ts
 smokeChecks({ programPath: '/w/target/release/monochromatic-git-policy-cli', linkPath: '/tmp/x/history_event-mount_git_worktree_clone_datasets', expectedVersion: '0.6.1-alpha.55' });
 ```
 */
export function smokeChecks({
  programPath,
  linkPath,
  expectedVersion,
}: {
  readonly programPath: string;
  readonly linkPath: string;
  readonly expectedVersion?: string;
},): readonly SmokeCheck[] {
  /**
   The whole line both root-mode routes must answer, when the call named the release this build must report.
   */
  const requiredRootModeLine = expectedVersion === undefined
    ? undefined
    : `${rootModeVersionLinePrefix}${expectedVersion}`;
  return [
    {
      name: routeNames.help,
      program: programPath,
      arguments: [
        commandWord,
        helpWord,
      ],
      requiredLinePrefix: helpLinePrefix,
    },
    {
      name: routeNames.zedletName,
      program: linkPath,
      arguments: [versionWord,],
      requiredLinePrefix: rootModeVersionLinePrefix,
      ...(requiredRootModeLine === undefined ? {} : { requiredLine: requiredRootModeLine, }),
    },
    {
      name: routeNames.rootModeWords,
      program: programPath,
      arguments: [
        commandWord,
        rootModeGroupWord,
        versionWord,
      ],
      requiredLinePrefix: rootModeVersionLinePrefix,
      ...(requiredRootModeLine === undefined ? {} : { requiredLine: requiredRootModeLine, }),
    },
  ];
}

/**
 Whether one path is a regular file, answering false for a path that is not there.

 @param programPath - the path the command was handed

 @returns whether a regular file is there

 @throws Error when the path is there and cannot be looked at, which is this host's failure and not a missing build

 @example
 ```ts
 await isRegularFile({ programPath: '/w/bin/monochromatic-git-policy-cli' });
 ```
 */
async function isRegularFile({ programPath, }: { readonly programPath: string; },): Promise<boolean> {
  try {
    return (await stat(programPath,)).isFile();
  }
  catch (error) {
    // A missing path is an answer this reads as "no file"; any other failure is this host's and is rethrown.
    if (isMissingPathError({ error, },)) return false;
    throw error;
  }
}

/**
 Refuses a path that is not a file, so a missing binary is one sentence about the input and not three failed routes.

 @param programPath - the path the command was handed

 @throws NativeReleaseSmokeError when nothing is there, or when what is there is not a regular file

 @example
 ```ts
 await refuseUnlessFile({ programPath: '/w/target/release/monochromatic-git-policy-cli' });
 ```
 */
async function refuseUnlessFile({ programPath, }: { readonly programPath: string; },): Promise<void> {
  /**
   Whether the path is a regular file, which answers for a file, a folder and a link to either.
   */
  const regular = await isRegularFile({ programPath, },);
  if (regular) return;
  throw new NativeReleaseSmokeError(
    `the smoke step was handed ${programPath}, which is not a file: a release archive holds one executable, and the `
      + 'build step leaves it at the path the step names',
  );
}

/**
 Runs the three routes of one binary and answers what each did.

 The ZED history event's name is the one selector no argument can reach, so its route runs through a link the step makes
 beside the binary's own path: a link is what the release's install makes as well (`Cargo.toml`'s postinstall names it),
 and a binary that answers one start name and not the other fails here before anything is packaged.

 @param binaryPath - the executable the step is checking

 @param linkDirectory - a folder the caller made and will remove, where the ZED name becomes a link to the binary

 @param runCommand - how each route is started

 @param expectedVersion - the release the build must report, absent only for a check of the routes alone

 @returns which routes answered what they must, and every refusal

 @throws NativeReleaseSmokeError when the binary is not there

 @example
 ```ts
 const verdict = await runReleaseSmokeChecks({ binaryPath, linkDirectory, runCommand });
 ```
 */
export async function runReleaseSmokeChecks({
  binaryPath,
  linkDirectory,
  runCommand,
  expectedVersion,
}: {
  readonly binaryPath: string;
  readonly linkDirectory: string;
  readonly runCommand: SmokeCommandRunner;
  readonly expectedVersion?: string;
},): Promise<SmokeVerdict> {
  /**
   The binary's absolute path, because the link's target is read from the link's own folder.
   */
  const programPath = resolve(binaryPath,);
  await refuseUnlessFile({ programPath, },);
  /**
   The path whose last component is the ZED history event's own name.
   */
  const linkPath = join(
    resolve(linkDirectory,),
    zedletStartName,
  );
  await symlink(
    programPath,
    linkPath,
  );
  /**
   Every route's answer, gathered before any is judged, so one refusal never hides the next.
   */
  const answered = await Promise.all(smokeChecks({
    programPath,
    linkPath,
    ...(expectedVersion === undefined ? {} : { expectedVersion, }),
  },)
    .map(async function answer(check,): Promise<{
      readonly check: SmokeCheck;
      readonly outcome: GateCommandOutcome
    }> {
      return {
        check,
        outcome: await runCommand({
          program: check.program,
          args: check.arguments,
        },),
      };
    },));
  /**
   The routes that answered what they must, and every refusal, both in route order.
   */
  const verdict: {
    answered: SmokeCheck[];
    refused: SmokeFinding[]
  } = {
    answered: [],
    refused: [],
  };
  for (const {
    check,
    outcome,
  } of answered) {
    /**
     Every way this route refused the build, which is empty when it answered what it must.
     */
    const findings = checkFindings({
      check,
      outcome,
    },);
    if (findings.length === 0) {
      verdict.answered
        .push(check,);
      continue;
    }
    verdict.refused
      .push(...findings,);
  }
  return verdict;
}
