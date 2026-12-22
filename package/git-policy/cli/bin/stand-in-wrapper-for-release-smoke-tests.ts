/**
 A stand-in for the wrapper's executable, which the release smoke step's controls run in place of a real build.

 It is a stand-in and says so: it answers from the JSON a control hands it in an environment variable, and no claim about a
 release's behaviour rests on it. What the controls hand it for the passing case is copied from a real build, release
 `0.6.1-alpha.55`'s `x86_64-unknown-linux-gnu` archive, extracted on this machine on 2026-11-29:

 - `monochromatic-git-policy-cli monochromatic-git-policy-cli --help` printed
   `Usage: git monochromatic-git-policy-cli <command> [options]` as its first line,
 - `history_event-mount_git_worktree_clone_datasets --version` and
   `monochromatic-git-policy-cli monochromatic-git-policy-cli zfs-root --version` each printed
   `monochromatic-git-policy-cli zfs-root 0.6.1-alpha.55`,
 - the same binary's own `--version`, without either selector, printed
   `monochromatic-git-policy-cli 0.6.1-alpha.55, shadowing git at /usr/bin/git`, which is the answer both root-mode
   routes must never give.

 The stand-in also refuses `--version` under its own file name, so a control that ran the binary where the ZED history
 event's link belongs fails instead of passing on the stand-in's good will.
 */
import {
  chmod,
  copyFile,
  mkdir,
  mkdtemp,
  rm,
} from 'node:fs/promises';
import { homedir } from 'node:os';
import {
  dirname,
  join,
} from 'node:path';

import { environmentAFixtureChildMayInherit, } from './fixture-git-environment-for-tests.ts';
import { writeStandInNodePrograms, } from '@monochromatic-dev/test-harness-core/ts/stand-in-node-program-files-for-tests.ts';
import {
  type SmokeCommandRunner,
  zedletStartName,
} from './native-release-smoke-checks.ts';
import type { GateCommandOutcome, } from './native-gate-run.ts';
import { runReleaseSmokeCommand, } from './native-release-smoke-run.ts';

/**
 Version the captures below were taken from.
 */
export const capturedReleaseVersion = '0.6.1-alpha.55';

/**
 The wrapper's command word, as the captures spell it.
 */
export const capturedCommandWord = 'monochromatic-git-policy-cli';

/**
 The group word of the root modes, as the captures spell it.
 */
export const capturedRootModeGroupWord = 'zfs-root';

/**
 The first line the real help printed.
 */
export const capturedHelpLine: string = `Usage: git ${capturedCommandWord} <command> [options]`;

/**
 The line both root-mode routes printed for `--version`.
 */
export const capturedRootModeVersionLine: string
  = `${capturedCommandWord} ${capturedRootModeGroupWord} ${capturedReleaseVersion}`;

/**
 The line the binary's own `--version` printed, which names no root mode.
 */
export const capturedWrapperVersionLine: string
  = `${capturedCommandWord} ${capturedReleaseVersion}, shadowing git at /usr/bin/git`;

/**
 Permission bits that give the owner alone access, and what an executable is started with.
 */
const ownerOnlyMode = 0o700;

/**
 Permission bits of a program an archive carries.
 */
const executableMode = 0o755;

/**
 Scratch parent of every fixture directory; never the system temporary directory, whose backing device is unknowable
 (`AGENTS.md`, rule `ATH`).
 */
const scratchParent = join(
  homedir(),
  'temp',
  'agent',
);

/**
 Environment variable that carries the answers the stand-in prints.
 */
const answersVariable = 'STAND_IN_SMOKE_ANSWERS';

/**
 Milliseconds one stand-in route may take.
 */
const standInDeadlineMilliseconds = 60_000;

/**
 What the stand-in answers, one field for each route it knows.

 A field left as the passing capture is a route the stand-in answers as a good build does; a field a control changes is
 the one way that control's build is wrong.
 */
export type StandInSmokeAnswers = {
  /**
   The first line `--help` prints.
   */
  readonly helpLine: string;
  /**
   The status the `--help` route exits with.
   */
  readonly helpStatus: number;
  /**
   The stream the stand-in writes its answer lines on.
   */
  readonly lineStream: 'stdout' | 'stderr';
  /**
   What `--version` prints under the ZED history event's own name.
   */
  readonly zedletVersionLine: string;
  /**
   What `--version` prints under the root modes' words.
   */
  readonly rootModeVersionLine: string;
};

/**
 The answers a good build gives, which are the captures above.
 */
export const goodAnswers: StandInSmokeAnswers = {
  helpLine: capturedHelpLine,
  helpStatus: 0,
  lineStream: 'stdout',
  zedletVersionLine: capturedRootModeVersionLine,
  rootModeVersionLine: capturedRootModeVersionLine,
};

/**
 The stand-in program: it reads the words it was given and its own start name, and answers or refuses.
 */
const standInProgram = `// A stand-in for the wrapper's executable, and a stand-in only: it answers from the JSON its caller hands it, and no
// claim about a release's behaviour rests on it.
const { basename } = require('node:path');
const answers = JSON.parse(process.env.${answersVariable});
const words = process.argv.slice(2);
const startName = basename(process.argv[1]);
const output = answers.lineStream === 'stderr' ? process.stderr : process.stdout;
if (words.length === 1 && words[0] === '--version') {
  if (startName !== '${zedletStartName}') {
    process.stderr.write('the stand-in was asked for --version under a name that is not the ZED history event\\n');
    process.exit(2);
  }
  output.write(answers.zedletVersionLine + '\\n');
  process.exit(0);
}
if (words.at(-1) === '--help') {
  output.write(answers.helpLine + '\\n');
  process.exit(answers.helpStatus);
}
if (words.length === 3 && words[1] === '${capturedRootModeGroupWord}' && words[2] === '--version') {
  output.write(answers.rootModeVersionLine + '\\n');
  process.exit(0);
}
process.stderr.write('the stand-in was asked for words it does not answer\\n');
process.exit(2);
`;

/**
 A stand-in executable of one fixture, the environment it runs with, and the runner the smoke step's checks are given.
 */
export type StandInWrapper = AsyncDisposable & {
  /**
   The fixture's own directory.
   */
  readonly directory: string;
  /**
   Path of the stand-in executable, which a control may hand the smoke step as its binary.
   */
  readonly programPath: string;
  /**
   How one route of the smoke step is started against this stand-in.
   */
  readonly runCommand: SmokeCommandRunner;
  /**
   Copies this stand-in into a folder, so a control can put it in an archive.

   @param where - the folder the copy goes into, made when it is not there

   @returns the copy's path
   */
  readonly copyInto: (where: string,) => Promise<string>;
};

/**
 Creates the stand-in executable of one fixture.

 @param answers - what it answers, which is the passing capture unless a control changes one field

 @returns the fixture; declare it with `await using`

 @example
 ```ts
 await using wrapper = await createStandInWrapper({ answers: goodAnswers });
 ```
 */
export async function createStandInWrapper({ answers, }: { readonly answers: StandInSmokeAnswers; },): Promise<StandInWrapper> {
  await mkdir(
    scratchParent,
    {
      recursive: true,
      mode: ownerOnlyMode,
    },
  );
  /**
   Fresh directory for this fixture.
   */
  const directory = await mkdtemp(join(
    scratchParent,
    'git-policy-release-smoke-',
  ),);
  await writeStandInNodePrograms({
    folder: directory,
    programs: { 'monochromatic-git-policy-cli': standInProgram },
  });
  /**
   The stand-in executable's path.
   */
  const programPath = join(
    directory,
    'monochromatic-git-policy-cli',
  );
  /**
   The environment every route of this fixture runs with: this process's, without the two places that name this session,
   and with `node` and the system's own programs on the search path.
   */
  const environment: NodeJS.ProcessEnv = {
    ...environmentAFixtureChildMayInherit(),
    PATH: [
      dirname(process.execPath,),
      '/usr/bin',
      '/bin',
    ].join(':',),
    [answersVariable]: JSON.stringify(answers,),
  };
  return {
    directory,
    programPath,
    runCommand({
      program,
      args,
    }: {
      readonly program: string;
      readonly args: readonly string[];
    },): Promise<GateCommandOutcome> {
      return runReleaseSmokeCommand({
        program,
        args,
        deadlineMilliseconds: standInDeadlineMilliseconds,
        environment,
      },);
    },
    async copyInto(where: string,): Promise<string> {
      /**
       The copy's path, which keeps the executable's own name so a release's layout is the one copied.
       */
      const copyPath = join(
        where,
        'monochromatic-git-policy-cli',
      );
      await mkdir(
        where,
        { recursive: true, },
      );
      await copyFile(
        programPath,
        copyPath,
      );
      // A release's executable is started by its path, so the copy keeps the mode that lets it be.
      await chmod(
        copyPath,
        executableMode,
      );
      return copyPath;
    },
    async [Symbol.asyncDispose](): Promise<void> {
      await rm(
        directory,
        {
          recursive: true,
          force: true,
        },
      );
    },
  };
}
