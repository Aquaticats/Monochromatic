/**
 `check-a-start-after-a-merge-to-the-drivers-source` started as the session that merged starts it: the command itself, from its own
 file, as the package's task runs it, against this package's own launcher and driver.

 The command writes its own stand-ins for Pi, the two service-manager tools and the program that answers the session's `PATH`. The
 test adds the rest a real start would ask of this machine, in front of the system's programs on a `PATH` the command is given
 alone: a `git` that answers the launcher's question as the policy wrapper does and is the system's Git otherwise, a `gh` that
 answers the one issue or refuses, and a `podman` and a `notify-send` that only record. The home is the test's own, so no unit of
 this machine is asked for, no container, notification or login of this account is reached, and every folder is under the test's
 scratch root.

 The run is made inside a user and mount namespace, so this file needs a machine that allows an unprivileged one.

 @module
 */

import {
  cp,
  lstat,
  mkdir,
  mkdtemp,
  readFile,
  readlink,
  rm,
  symlink,
  writeFile,
} from 'node:fs/promises';
import {
  delimiter,
  dirname,
  join,
} from 'node:path';
import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import { standingGitProgram, } from '@monochromatic-dev/test-harness-core/ts/git-fixture-environment-for-tests.ts';
import { scratchRoot, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';
import {
  THE_ISSUE_THE_CHECK_ASKS_FOR,
  THE_REPOSITORY_THE_ISSUE_IS_IN,
  type CommandOutput,
  writeProgram,
} from '../dist/final/node/index.mjs';
import {
  entriesUnder,
  runWithOnlyTheseVariables,
} from './a-command-run-with-only-the-variables-it-is-given-fixture.ts';

//region Constants

/**
 The command's name, which also names its scratch folder and starts its own lines.
 */
const NAME = 'check-a-start-after-a-merge-to-the-drivers-source';

/**
 The command's own file, which the package's task runs.
 */
const COMMAND_FILE = 'check-a-start-after-a-merge-to-the-drivers-source.ts';

/**
 The name of the run the check starts.
 */
const RUN = 'the-start-after-a-merge';

/**
 The package's folder, which the copies with a broken driver are made from.
 */
const PACKAGE = join(import.meta.dirname, '..',);

/**
 The line the policy wrapper's help starts with, as `src/git-wrapper-preflight.ts` records it from the wrapper itself.
 */
const WRAPPER_HELP_LINE = 'Usage: git monochromatic-git-policy-cli <command> [options]';

/**
 What `gh issue view` of gh 2.108.0 wrote and ended with on this machine on 2026-12-25 with no login.
 */
const GH_WITHOUT_A_LOGIN = 'To get started with GitHub CLI, please run:  gh auth login';

/**
 The status that `gh` ended with.
 */
const GH_WITHOUT_A_LOGIN_STATUS = 4;

/**
 What the merge is made to do to the driver in the broken copy.
 */
const BROKEN_DRIVER_SENTENCE = 'the merge broke the driver';

/**
 Seconds one start of the check may take before the test ends it: the check makes a whole start, and this machine is often loaded.
 */
const CHECK_SECONDS = 300;

/**
 Milliseconds one test that makes a start may take.
 */
const START_TEST_MILLISECONDS = 400_000;

//endregion Constants

//region The bench one check runs on

/**
 One check's home, programs and environment.
 */
type TheBench = {
  readonly root: string;
  readonly home: string;
  readonly environment: Readonly<Record<string, string>>;
  readonly askedOf: (program: string) => Promise<string>;
  readonly [Symbol.asyncDispose]: () => Promise<void>;
};

/**
 The line of a stand-in program that records the words it was started with.

 @param file - the log

 @returns the shell line

 @example
 ```ts
 const line = recordingLine('/scratch/logs/gh',);
 ```
 */
function recordingLine(file: string,): string {
  return `printf '%s\\n' "$*" >> '${file}'\n`;
}

/**
 Makes one check's home and stand-in programs.

 @param ghHasALogin - whether the stand-in `gh` answers the issue

 @param gitIsTheWrapper - whether the `git` first on the `PATH` answers as the policy wrapper does

 @returns the bench, which its scope removes

 @example
 ```ts
 await using bench = await aBench({},);
 ```
 */
async function aBench({
  ghHasALogin = true,
  gitIsTheWrapper = true,
}: {
  readonly ghHasALogin?: boolean;
  readonly gitIsTheWrapper?: boolean;
},): Promise<TheBench> {
  const root = await mkdtemp(join(scratchRoot(), 'merge-check-',),);
  const home = join(root, 'home',);
  const tools = join(root, 'tools',);
  const logs = join(root, 'logs',);
  await Promise.all([
    mkdir(join(home, '.config', 'gh',), { recursive: true, },),
    mkdir(tools,),
    mkdir(logs,),
  ],);
  await writeFile(join(home, '.config', 'gh', 'hosts.yml',), '# a stand-in hosts file\n',);
  await Promise.all([
    ...(gitIsTheWrapper
      ? [writeProgram({
        folder: tools,
        name: 'git',
        body: `if [ "$1" = 'monochromatic-git-policy-cli' ] && [ "$2" = '--help' ]; then
  printf '%s\\n' '${WRAPPER_HELP_LINE}'
  exit 0
fi
exec '${standingGitProgram}' "$@"
`,
      },),]
      : []),
    writeProgram({
      folder: tools,
      name: 'gh',
      body: ghHasALogin
        ? `${recordingLine(join(logs, 'gh',),)}printf '{"number":${THE_ISSUE_THE_CHECK_ASKS_FOR}}\\n'\n`
        : `${recordingLine(join(logs, 'gh',),)}printf '%s\\n' '${GH_WITHOUT_A_LOGIN}' >&2\nexit ${String(GH_WITHOUT_A_LOGIN_STATUS,)}\n`,
    },),
    ...['podman', 'notify-send',].map(async function writeARecorder(program,) {
      return await writeProgram({
        folder: tools,
        name: program,
        body: recordingLine(join(logs, program,),),
      },);
    },),
  ],);
  return {
    root,
    home,
    environment: {
      HOME: home,
      PATH: [tools, dirname(process.execPath,), '/usr/bin', '/bin',].join(delimiter,),
    },
    async askedOf(program: string,): Promise<string> {
      return (await entriesUnder(logs,)).includes(program,) ? await readFile(join(logs, program,), 'utf8',) : '';
    },
    async [Symbol.asyncDispose](): Promise<void> {
      await rm(root, { recursive: true, force: true, },);
    },
  };
}

/**
 Runs the check from a source folder, as the package's task does.

 @param bench - the bench

 @param words - the command's words

 @param sources - the folder holding the command's file

 @returns how it ended

 @example
 ```ts
 const ran = await runTheCheck({ bench, words: ['--keep',], },);
 ```
 */
async function runTheCheck({
  bench,
  words,
  sources = import.meta.dirname,
}: {
  readonly bench: TheBench;
  readonly words: readonly string[];
  readonly sources?: string;
},): Promise<CommandOutput> {
  return await runWithOnlyTheseVariables({
    file: process.execPath,
    args: [join(sources, COMMAND_FILE,), ...words,],
    cwd: bench.root,
    env: bench.environment,
    seconds: CHECK_SECONDS,
  },);
}

/**
 The folders the checks of one home left under the folder every run's scratch lives in.

 @param bench - the bench

 @returns their names

 @example
 ```ts
 const kept = await checkFoldersOf(bench,);
 ```
 */
async function checkFoldersOf(bench: TheBench,): Promise<readonly string[]> {
  const agent = join(bench.home, 'temp', 'agent',);
  const made = await entriesUnder(bench.home,);
  if (!made.includes(join('temp', 'agent',),)) return [];
  return (await entriesUnder(agent,)).filter(function atTheTop(path,) {
    return !path.includes('/',);
  },);
}

/**
 The command lines of this machine's processes that name a folder, which after a check ended is none of its own.

 @param folder - the folder

 @returns the command lines

 @example
 ```ts
 const left = await processesNaming('/scratch/check',);
 ```
 */
async function processesNaming(folder: string,): Promise<readonly string[]> {
  const listed = await runWithOnlyTheseVariables({
    file: '/usr/bin/ps',
    args: ['-e', '-o', 'args=',],
    cwd: '/',
    env: {},
    seconds: CHECK_SECONDS,
  },);
  return listed.stdout.split('\n',)
    .filter(function names(line,) {
      return line.includes(folder,);
    },);
}

/**
 A copy of this package's sources whose driver a merge can break without touching this checkout. The copy stands as deep under a
 folder of its own as the package stands under the repository, and both folders of installed dependencies are linked, the package's
 own and the repository's, so every import of the copy finds what the package's own finds.

 @param bench - the bench the copy lives in

 @returns the copy's source folder

 @example
 ```ts
 const sources = await aCopyOfThePackage(bench,);
 ```
 */
async function aCopyOfThePackage(bench: TheBench,): Promise<string> {
  const repository = join(bench.root, 'copy-of-the-repository',);
  const copy = join(repository, 'package', 'pi-shared', 'subagent-driver',);
  await mkdir(copy, { recursive: true, },);
  await Promise.all([
    cp(join(PACKAGE, 'src',), join(copy, 'src',), { recursive: true, },),
    cp(join(PACKAGE, 'package.json',), join(copy, 'package.json',),),
    symlink(join(PACKAGE, 'node_modules',), join(copy, 'node_modules',),),
    symlink(join(PACKAGE, '..', '..', '..', 'node_modules',), join(repository, 'node_modules',),),
  ],);
  return join(copy, 'src',);
}

//endregion The bench one check runs on

await describe({
  name: `${NAME}, started as the session that merged starts it`,
  children: [
    it({
      name: 'passes a driver that takes a turn and reaches gh, prints what it read, and removes its folder',
      timeout: START_TEST_MILLISECONDS,
      fn: async () => {
        await using bench = await aBench({},);
        const ran = await runTheCheck({ bench, words: [], },);
        expect(ran.stderr,).toBe('',);
        expect(ran.status,).toBe(0,);
        const lines = ran.stdout.trimEnd().split('\n',);
        // The first line names the command and the moment it began.
        const [command, moment,] = (lines[0] ?? '')
          .split(': ',);
        expect(command,).toBe(NAME,);
        expect(
          Number.isNaN(Date.parse(moment ?? '',),),
        ).toBe(false,);
        const last = lines.at(-1,) ?? '';
        const checkFolder = last.slice('the scratch folder '.length, -' was removed'.length,);
        expect(last,).toBe(`the scratch folder ${checkFolder} was removed`,);
        expect(
          checkFolder.startsWith(join(bench.home, 'temp', 'agent', `${NAME}-`,),),
        ).toBe(true,);
        const runFolder = join(checkFolder, 'runs', `${RUN}-1`,);
        const git = join(bench.root, 'tools', 'git',);
        expect(ran.stdout,).toContain(`git: ${git} answers as the policy wrapper`,);
        expect(ran.stdout,).toContain(`\n${RUN}: the launcher ended with status 0 after `,);
        expect(ran.stdout,).toContain(
          `a round started: ${join(runFolder, 'summary.json',)} holds endReason "idle" over 1 turn(s), so Pi took a turn and this round started`,
        );
        expect(ran.stdout,).toContain(`gh login: ${runFolder}`,);
        expect(ran.stdout,).toContain(`holds gh issue view of issue ${THE_ISSUE_THE_CHECK_ASKS_FOR} answering`,);
        expect(await bench.askedOf('gh',),).toBe(
          `issue view ${THE_ISSUE_THE_CHECK_ASKS_FOR} --repo ${THE_REPOSITORY_THE_ISSUE_IS_IN} --json number\n`,
        );
        expect(await checkFoldersOf(bench,),).toEqual([],);
        expect(await processesNaming(checkFolder,),).toEqual([],);
      },
    },),
    it({
      name: 'keeps the folder of a passing check when asked, with the run folder, the launcher\'s output and a link to the gh settings',
      timeout: START_TEST_MILLISECONDS,
      fn: async () => {
        await using bench = await aBench({},);
        const ran = await runTheCheck({ bench, words: ['--keep',], },);
        expect(ran.status,).toBe(0,);
        const [kept, ...others] = await checkFoldersOf(bench,);
        expect(others,).toEqual([],);
        const checkFolder = join(bench.home, 'temp', 'agent', kept ?? '',);
        expect(ran.stdout,).toContain(`the scratch folder ${checkFolder} is kept: --keep was given\n`,);
        const top = (await entriesUnder(checkFolder,)).filter(function atTheTop(path,) {
          return !path.includes('/',);
        },);
        expect(top,).toEqual(['bin', 'home', 'launcher.log', 'prompt.md', 'repository', 'runs',],);
        const summary = await readFile(join(checkFolder, 'runs', `${RUN}-1`, 'summary.json',), 'utf8',);
        expect((JSON.parse(summary,) as { readonly endReason: string; }).endReason,).toBe('idle',);
        const link = join(checkFolder, 'home', '.config', 'gh',);
        expect((await lstat(link,)).isSymbolicLink(),).toBe(true,);
        expect(await readlink(link,),).toBe(join(bench.home, '.config', 'gh',),);
        expect(await processesNaming(checkFolder,),).toEqual([],);
      },
    },),
    it({
      name: 'refuses a Pi that never answers with status 1, says so on both streams and keeps the evidence',
      timeout: START_TEST_MILLISECONDS,
      fn: async () => {
        await using bench = await aBench({},);
        const ran = await runTheCheck({ bench, words: ['--never-answers',], },);
        expect(ran.status,).toBe(1,);
        expect(ran.stderr,).toBe(`${NAME}: no round started\n`,);
        const [kept] = await checkFoldersOf(bench,);
        const checkFolder = join(bench.home, 'temp', 'agent', kept ?? '',);
        const runFolder = join(checkFolder, 'runs', `${RUN}-1`,);
        expect(ran.stdout,).toContain(`\nno round started: `,);
        expect(ran.stdout,).toContain(
          `the scratch folder ${checkFolder} is kept, with the run folder ${runFolder} and the launcher's own output ${join(checkFolder, 'launcher.log',)}\n`,
        );
        expect((await entriesUnder(checkFolder,)).includes('launcher.log',),).toBe(true,);
        expect(await processesNaming(checkFolder,),).toEqual([],);
      },
    },),
    it({
      name: 'refuses a run whose gh has no login with status 1 and names what gh said',
      timeout: START_TEST_MILLISECONDS,
      fn: async () => {
        await using bench = await aBench({ ghHasALogin: false, },);
        const ran = await runTheCheck({ bench, words: [], },);
        expect(ran.status,).toBe(1,);
        expect(ran.stderr,).toBe(`${NAME}: no gh login in the run it started\n`,);
        expect(ran.stdout,).toContain(`holds a gh issue view that ended with status ${String(GH_WITHOUT_A_LOGIN_STATUS,)}`,);
        expect(ran.stdout,).toContain(GH_WITHOUT_A_LOGIN,);
        expect(await checkFoldersOf(bench,),).toHaveLength(1,);
      },
    },),
    it({
      name: 'refuses when the git on the PATH is not the policy wrapper, quoting the launcher',
      timeout: START_TEST_MILLISECONDS,
      fn: async () => {
        await using bench = await aBench({ gitIsTheWrapper: false, },);
        const ran = await runTheCheck({ bench, words: [], },);
        expect(ran.status,).toBe(1,);
        expect(ran.stderr,).toBe(`${NAME}: no round started\n`,);
        expect(ran.stdout,).toContain('Only this repository\'s Git policy wrapper answers that question',);
        expect(await checkFoldersOf(bench,),).toHaveLength(1,);
      },
    },),
    it({
      name: 'passes an unbroken copy of the package, and ends the same copy with status 1 once a merge broke its driver',
      timeout: START_TEST_MILLISECONDS * 2,
      fn: async () => {
        await using bench = await aBench({},);
        const sources = await aCopyOfThePackage(bench,);
        const whole = await runTheCheck({ bench, words: [], sources, },);
        expect(whole.status,).toBe(0,);
        const driver = join(sources, 'drive-pi-subagent.ts',);
        const [shebang, ...rest] = (await readFile(driver, 'utf8',)).split('\n',);
        await writeFile(
          driver,
          [shebang, `throw new Error('${BROKEN_DRIVER_SENTENCE}',);`, ...rest,].join('\n',),
        );
        const broken = await runTheCheck({ bench, words: [], sources, },);
        expect(broken.status,).toBe(1,);
        expect(broken.stderr,).toBe(`${NAME}: no round started\n`,);
        // The folder of the refused check stays, and the launcher's output in it holds the driver's own error.
        const [kept, ...others] = await checkFoldersOf(bench,);
        expect(others,).toEqual([],);
        const checkFolder = join(bench.home, 'temp', 'agent', kept ?? '',);
        const runFolder = join(checkFolder, 'runs', `${RUN}-1`,);
        expect(broken.stdout,).toContain(`\nno round started: ${runFolder} holds `,);
        expect(broken.stdout,).toContain(`${join(runFolder, 'bin',)} is a folder`,);
        expect(broken.stdout,).not.toContain('NotAnOrdinaryFileError',);
        const launcherOutput = await readFile(join(checkFolder, 'launcher.log',), 'utf8',);
        expect(launcherOutput,).toContain(BROKEN_DRIVER_SENTENCE,);
      },
    },),
    it({
      name: 'ends with the usage line, or refuses an option it does not take, and makes no folder either way',
      fn: async () => {
        await using bench = await aBench({},);
        const help = await runTheCheck({ bench, words: ['--help',], },);
        expect(help.status,).toBe(0,);
        expect(help.stdout,).toBe(`Usage: ${NAME} [--never-answers] [--keep]\n`,);
        const unknown = await runTheCheck({ bench, words: ['--keeps',], },);
        expect(unknown.status,).not.toBe(0,);
        expect(unknown.stderr,).toContain('--keeps is not an option this command takes.',);
        expect(await checkFoldersOf(bench,),).toEqual([],);
      },
    },),
    it({
      name: 'ends non-zero and changes nothing when the home it is given is not a folder',
      fn: async () => {
        await using bench = await aBench({},);
        const notAFolder = join(bench.root, 'a-file',);
        await writeFile(notAFolder, 'kept as it was\n',);
        const ran = await runTheCheck({
          bench: { ...bench, environment: { ...bench.environment, HOME: notAFolder, }, },
          words: [],
        },);
        expect(ran.status,).not.toBe(0,);
        expect(ran.stderr,).toContain('ENOTDIR',);
        expect(await readFile(notAFolder, 'utf8',),).toBe('kept as it was\n',);
      },
    },),
  ],
},);
