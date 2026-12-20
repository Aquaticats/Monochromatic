/**
 The step a launcher takes after its unit ended: which processes are the run's own work, the note a resumed agent gets, the words
 it is resumed with, and the bound on the wait.

 The folder the run's own work is read from is the seam: a test writes its own process folder of working-folder links and never
 reads this machine's process table.

 @module
 */

import {
  chmod,
  mkdir,
  mkdtemp,
  readFile,
  readlink,
  rm,
  symlink,
  writeFile,
} from 'node:fs/promises';
import { join, } from 'node:path';
import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import { scratchRoot, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';
import {
  OWN_WORK_GRACE_SECONDS,
  OWN_WORK_GRACE_VARIABLE,
  WAKE_LIMIT,
  type LookAtTheRunsWork,
  type OwnWorkProcess,
  WOKEN_ABOUT_FILE_NAME,
  wokenAboutRecordOf,
  WORK_POLL_MILLISECONDS,
  type ProcessAtAFolder,
  type ReadsOfAProcessFolder,
  type WorktreeLauncherOptions,
  isOwnFolder,
  ownComponentOf,
  ownWorkGraceSecondsOf,
  parseWorktreeLauncherOptions,
  processesAtTheirFolders,
  processesStillWorkingFor,
  wakePromptOf,
  wakeResumeWordsOf,
  wakeIfItsOwnWorkOutlivesItsTurn,
  workWaitMillisecondsOf,
} from '../dist/final/node/index.mjs';

/**
 The note a resumed agent reads, which replaces the run's first prompt.
 */
const WAKE_PROMPT = '/runs/a-1/wake-prompt.md';

/**
 The session file a resumed run continues.
 */
const RESUMED_SESSION = '/sessions/a.jsonl';

/**
 The first prompt of the run a case resumes, which the wake replaces with its own note.
 */
const FIRST_PROMPT = '/runs/a-prompt.md';

/**
 The values every launcher's command line carries, so a case below writes only the option it is about.
 */
const REQUIRED_LAUNCHER_VALUES: readonly (readonly [string, string])[] = [
  ['name', 'a',],
  ['branch', 'feat/a',],
  ['prompt', FIRST_PROMPT,],
  ['cpu-percent', '800',],
  ['memory', '1G',],
  ['tasks', '100',],
  ['wall', '600',],
];

/**
 One option of the launcher's command line: the name it is written under, a value a case writes for it, and what the launcher reads
 from that value.
 */
type LauncherOptionCase = {
  readonly option: string;
  readonly value: string;
  readonly expected: unknown;
  readonly read: (options: WorktreeLauncherOptions) => unknown;
};

/**
 The options a wake carries over, each with the value a case writes for it and what the launcher reads from it.
 */
const CARRIED_OPTIONS: readonly LauncherOptionCase[] = [
  {
    option: 'name',
    value: 'a',
    expected: 'a',
    read: function name(options,) {
      return options.name;
    },
  },
  {
    option: 'branch',
    value: 'feat/a',
    expected: 'feat/a',
    read: function branch(options,) {
      return options.branch;
    },
  },
  {
    option: 'base',
    value: 'main',
    expected: 'main',
    read: function base(options,) {
      return options.base;
    },
  },
  {
    option: 'cpu-percent',
    value: '800',
    expected: 800,
    read: function cpuPercent(options,) {
      return options.cpuPercent;
    },
  },
  {
    option: 'memory',
    value: '1G',
    expected: '1G',
    read: function memory(options,) {
      return options.memory;
    },
  },
  {
    option: 'tasks',
    value: '100',
    expected: 100,
    read: function taskCount(options,) {
      return options.taskCount;
    },
  },
  {
    option: 'wall',
    value: '600',
    expected: 600,
    read: function wallSeconds(options,) {
      return options.wallSeconds;
    },
  },
  {
    option: 'provider',
    value: 'neuralwatt',
    expected: 'neuralwatt',
    read: function provider(options,) {
      return options.provider;
    },
  },
  {
    option: 'model',
    value: 'deepseek-v4.1-flash',
    expected: 'deepseek-v4.1-flash',
    read: function model(options,) {
      return options.model;
    },
  },
  {
    option: 'turn-cap',
    value: '400',
    expected: 400,
    read: function turnCap(options,) {
      return options.turnCap;
    },
  },
  {
    option: 'idle-seconds',
    value: '60',
    expected: 60,
    read: function idleSeconds(options,) {
      return options.idleSeconds;
    },
  },
  {
    option: 'runs-folder',
    value: '/runs',
    expected: '/runs',
    read: function runsFolder(options,) {
      return options.runsFolder;
    },
  },
  {
    option: 'checkout-folder',
    value: '/repo',
    expected: '/repo',
    read: function checkoutFolder(options,) {
      return options.checkoutFolder;
    },
  },
];

/**
 The options a wake replaces, each with what a resumed launch must read instead of the value the first command line wrote, and the
 word the wake itself writes for it where the resumed launch needs one.
 */
const REPLACED_OPTIONS: readonly (LauncherOptionCase & { readonly replacement?: string })[] = [
  {
    option: 'prompt',
    value: FIRST_PROMPT,
    expected: WAKE_PROMPT,
    replacement: `--prompt=${WAKE_PROMPT}`,
    read: function promptFile(options,) {
      return options.promptFile;
    },
  },
  {
    option: 'session',
    value: '/sessions/before-this-wake.jsonl',
    expected: RESUMED_SESSION,
    replacement: `--session=${RESUMED_SESSION}`,
    read: function session(options,) {
      return options.session;
    },
  },
  {
    option: 'run',
    value: '5',
    expected: undefined,
    read: function runNumber(options,) {
      return options.runNumber;
    },
  },
];

/**
 The words of every launcher option that must be there for a command line to be read at all, without the one a case writes itself.

 @param option - the option a case writes for itself, or nothing to carry every required option

 @returns the words

 @example
 ```ts
 const words = requiredWordsWithout('name');
 ```
 */
function requiredWordsWithout(option?: string,): readonly string[] {
  return REQUIRED_LAUNCHER_VALUES
    .filter(function isAnotherOne([name,],) {
      return name !== option;
    },)
    .map(function asOneWord([name, value,],) {
      return `--${name}=${value}`;
    },);
}

/**
 The spellings Node's own option parser accepts for one option and one value: attached, detached, either of them written before
 every other option, and both at once. A command line here carries every option a launcher needs.

 @param optionCase - the option a case is about

 @returns one label and one command line per spelling

 @example
 ```ts
 const spellings = spellingsOf({ option: 'run', value: '5', expected: undefined, read },);
 ```
 */
function spellingsOf(optionCase: LauncherOptionCase,): readonly (readonly [string, readonly string[]])[] {
  /**
   The values the launcher needs, without the option a case writes for itself.
   */
  const others = requiredWordsWithout(optionCase.option,);
  return [
    ['attached', [...others, `--${optionCase.option}=${optionCase.value}`,],],
    ['detached', [...others, `--${optionCase.option}`, optionCase.value,],],
    [
      'attached before the other options',
      [`--${optionCase.option}=${optionCase.value}`, ...others,],
    ],
    [
      'detached before the other options',
      [`--${optionCase.option}`, optionCase.value, ...others,],
    ],
    [
      'written both ways at once',
      [...others, `--${optionCase.option}=${optionCase.value}`, `--${optionCase.option}`, optionCase.value,],
    ],
  ];
}

/**
 Reads a launcher command line the way a launcher does.

 @param commandLine - the words to read

 @returns what the launcher was asked for

 @example
 ```ts
 const options = launcherOptionsIn(['--name=a', '--run=5',]);
 ```
 */
function launcherOptionsIn(commandLine: readonly string[],): WorktreeLauncherOptions {
  return parseWorktreeLauncherOptions({
    commandLine,
    checkoutFolder: '/repo',
  },);
}

/**
 Reads the words a wake resumes a run with.

 @param commandLine - the launcher's own words

 @returns the words for the resumed launch

 @example
 ```ts
 const words = resumedWordsOf(['--name=a',]);
 ```
 */
function resumedWordsOf(commandLine: readonly string[],): readonly string[] {
  return wakeResumeWordsOf({
    commandLine,
    wakePrompt: WAKE_PROMPT,
    sessionFile: RESUMED_SESSION,
  },);
}

/**
 A folder a test throws away.

 @returns the folder, and how to remove it

 @example
 ```ts
 await using folder = await makeFolder();
 ```
 */
async function makeFolder(): Promise<{
  readonly path: string;
  readonly [Symbol.asyncDispose]: () => Promise<void>
}> {
  /**
   The folder.
   */
  const path = await mkdtemp(join(scratchRoot(), 'pi-wake-',),);
  return {
    path,
    async [Symbol.asyncDispose]() {
      await rm(path, { recursive: true, force: true, },);
    },
  };
}

/**
 Writes one process into a process folder: the folder it works in and the program it runs.

 @param request - the process folder, the process's number and the folder it works in

 @example
 ```ts
 await writeProcess({ folder: processes, pid: '12', worksIn: '/repo/.claude/worktrees/pi-a' });
 ```
 */
async function writeProcess({
  folder,
  pid,
  worksIn,
  command = 'cargo',
}: {
  readonly folder: string;
  readonly pid: string;
  readonly worksIn: string;
  readonly command?: string;
}): Promise<void> {
  await mkdir(join(folder, pid,), { recursive: true, },);
  await symlink(worksIn, join(folder, pid, 'cwd',),);
  await writeFile(join(folder, pid, 'comm',), `${command}\n`,);
}

/**
 Builds an error shaped like the one Node raises for a failed system call.

 @param code - the name the operating system gave the failure, such as `ESRCH`

 @param syscall - the call the message names

 @returns the error, carrying its code as a property of its own, as Node's does

 @example
 ```ts
 const refused = systemCallError({ code: 'ESRCH', syscall: 'read', },);
 ```
 */
function systemCallError({
  code,
  syscall,
}: {
  readonly code: string;
  readonly syscall: string;
},): NodeJS.ErrnoException {
  const error: NodeJS.ErrnoException = new Error(`${code}: no such process, ${syscall}`,);
  error.code = code;
  error.syscall = syscall;
  return error;
}

/**
 Reads of a process folder a test hands over, where one record of one process answers an error instead.

 Every other record is read as it really is, so a case says which record the kernel answers an error for and nothing else moves.

 @param read - which read of the record answers the error: the text of one record, or the link a folder is read through

 @param suffix - the end of the path whose record answers the error

 @param thrown - what that read throws

 @returns the reads, for the folder a case wrote

 @example
 ```ts
 const reads = readsRefusingTheRecord({ read: 'text', suffix: '/13/comm', thrown: refused, },);
 ```
 */
function readsRefusingTheRecord({
  read,
  suffix,
  thrown,
}: {
  readonly read: 'text' | 'link';
  readonly suffix: string;
  readonly thrown: NodeJS.ErrnoException;
},): ReadsOfAProcessFolder {
  return {
    text: async function textOf(path: string,) {
      if ((read === 'text') && path.endsWith(suffix,)) {
        throw thrown;
      }
      return await readFile(path, 'utf8',);
    },
    link: async function linkAt(path: string,) {
      if ((read === 'link') && path.endsWith(suffix,)) {
        throw thrown;
      }
      return await readlink(path,);
    },
  };
}

/**
 One process the step reads as a run's work, as the look hands it over.

 @param request - its number, the kernel's short name, the head of its command line, how long it has run, the unit or scope it is in, and when it started on the boot clock

 @returns the process

 @example
 ```ts
 const process = anOwnWorkProcess({ pid: 3_475_704 });
 ```
 */
function anOwnWorkProcess({
  pid = 3_475_704,
  command = 'node-MainThread',
  commandHead = 'node --input-type=commonjs -e',
  ageSeconds = 2_700,
  unitName = 'run-p1-i2.scope',
  startedSecondsAfterBoot = 1_000,
}: {
  readonly pid?: number;
  readonly command?: string;
  readonly commandHead?: string;
  readonly ageSeconds?: number;
  readonly unitName?: string;
  readonly startedSecondsAfterBoot?: number;
} = {},): OwnWorkProcess {
  return {
    pid,
    command,
    commandHead,
    ageSeconds,
    unitName,
    startedSecondsAfterBoot,
  };
}

/**
 Says what one look at the run's work answers, for the processes a case hands over.

 @param request - the processes the run started, and the ones that stood there before it did

 @returns the look

 @example
 ```ts
 const look = aLookAt({ startedByTheRun: [anOwnWorkProcess()] });
 ```
 */
function aLookAt({
  startedByTheRun = [],
  olderThanTheRun = [],
}: {
  readonly startedByTheRun?: readonly OwnWorkProcess[];
  readonly olderThanTheRun?: readonly OwnWorkProcess[];
} = {},): LookAtTheRunsWork {
  return {
    startedByTheRun,
    olderThanTheRun,
  };
}

await describe({
  name: '',
  children: [
    describe({
      name: ownComponentOf.name,
      children: [
        it({
          name: 'reads the name a folder of a review or an audit carries, and leaves every other run name whole',
          fn: async () => {
            expect(ownComponentOf({ runName: 'kimi-review-a-round-8', },),).toBe('a-round-8',);
            expect(ownComponentOf({ runName: 'review-a-round-8', },),).toBe('a-round-8',);
            expect(ownComponentOf({ runName: 'kimi-audit-b', },),).toBe('b',);
            expect(ownComponentOf({ runName: 'copy-route', },),).toBe('copy-route',);
          },
        },),
      ],
    },),
    describe({
      name: isOwnFolder.name,
      children: [
        it({
          name: 'answers for the whole worktree, a folder inside it, and a folder carrying the run name as one of its own components',
          fn: async () => {
            expect(isOwnFolder({
              folder: '/repo/.claude/worktrees/pi-a',
              ownFolders: ['/repo/.claude/worktrees/pi-a',],
              ownComponent: 'a',
            },),).toBe(true,);
            expect(isOwnFolder({
              folder: '/repo/.claude/worktrees/pi-a/package/x',
              ownFolders: ['/repo/.claude/worktrees/pi-a',],
              ownComponent: 'a',
            },),).toBe(true,);
            expect(isOwnFolder({
              folder: '/fixture/homedir/temp/agent/kimi-reviews/a-round-8',
              ownFolders: ['/repo/.claude/worktrees/pi-kimi-review-a-round-8',],
              ownComponent: 'a-round-8',
            },),).toBe(true,);
          },
        },),
        it({
          name: 'never answers for a folder that merely holds the run name inside a longer name, which tied launchers to another agent reviews',
          fn: async () => {
            /**
             The run of the five round 211 re-merge launchers that matched the Kimi review of its own branch.
             */
            const folder = '/repo/.claude/worktrees/pi-kimi-review-kimi-findings-merge-asides-never-lose-a-save-round-208';
            expect(isOwnFolder({
              folder,
              ownFolders: ['/repo/.claude/worktrees/pi-kimi-findings-merge-asides-never-lose-a-save',],
              ownComponent: 'kimi-findings-merge-asides-never-lose-a-save',
            },),).toBe(false,);
            expect(isOwnFolder({
              folder: '/fixture/homedir/temp/agent/kimi-reviews/a',
              ownFolders: [],
              ownComponent: 'a',
            },),).toBe(true,);
            expect(isOwnFolder({
              folder: '/fixture/homedir/temp/agent/kimi-reviews/a-round-208',
              ownFolders: [],
              ownComponent: 'a',
            },),).toBe(false,);
          },
        },),
      ],
    },),
    describe({
      name: processesAtTheirFolders.name,
      children: [
        it({
          name: 'reads the folder every process of a process folder works in and the program it runs, and leaves a process that has none out',
          fn: async () => {
            await using folder = await makeFolder();
            /**
             The process folder a test writes.
             */
            const processes = join(folder.path, 'proc',);
            await writeProcess({
              folder: processes,
              pid: '12',
              worksIn: '/repo/.claude/worktrees/pi-a',
            },);
            await writeProcess({
              folder: processes,
              pid: '13',
              worksIn: '/elsewhere',
              command: 'sleep',
            },);
            await mkdir(join(processes, '14',), { recursive: true, },);
            await mkdir(join(processes, 'not-a-number',), { recursive: true, },);
            // A process of another account, whose folder this one may not read: a process list always holds one, and the first
            // of them is process 1, which is what ended remove-finished-worktrees on 2026-11-11.
            await writeProcess({
              folder: processes,
              pid: '1',
              worksIn: '/root',
            },);
            // The folder a link is in decides whether the link may be read, so an unsearchable one is what another account's
            // process looks like from here. It is made searchable again when this test ends, whether it ends well or not, so the
            // folder it made can be removed.
            await chmod(join(processes, '1',), 0o000,);
            await using madeReadableAgain = {
              async [Symbol.asyncDispose]() {
                await chmod(join(processes, '1',), 0o700,);
              },
            };
            /**
             What each readable process is, smallest number first.
             */
            const read = (await processesAtTheirFolders({ processFolder: processes, },))
              .map(function pidOf(process,) {
                return process.pid;
              },)
              .toSorted(function smallestFirst(
                left,
                right,
              ) {
                return left - right;
              },);
            expect(read,).toEqual([
              12,
              13,
            ],);
            expect(await processesAtTheirFolders({ processFolder: join(folder.path, 'not-a-folder',), },),).toEqual([],);
          },
        },),
        it({
          name: 'treats a program the kernel answers ESRCH for as one that is already gone, reading it as a process whose program is unknown',
          fn: async () => {
            await using folder = await makeFolder();
            /**
             The process folder a test writes.
             */
            const processes = join(folder.path, 'proc',);
            await writeProcess({
              folder: processes,
              pid: '12',
              worksIn: '/repo/.claude/worktrees/pi-a',
            },);
            await writeProcess({
              folder: processes,
              pid: '13',
              worksIn: '/elsewhere',
              command: 'sleep',
            },);
            // A process whose record of the program it runs is already gone, which is what a process the kernel released reads as.
            await mkdir(join(processes, '14',), { recursive: true, },);
            await symlink('/elsewhere', join(processes, '14', 'cwd',),);
            /**
             What each process of a scan is, smallest number first.

             @param reads - the reads the scan makes of the folder

             @returns one `pid program` entry per process it kept, in order
             */
            async function readProcesses(reads: {
              readonly text: (path: string) => Promise<string>;
              readonly link: (path: string) => Promise<string>;
            },): Promise<readonly string[]> {
              return (await processesAtTheirFolders({
                processFolder: processes,
                reads,
              },)).map(function described(process,) {
                return `${String(process.pid,)} ${process.command}`;
              },)
                .toSorted();
            }
            // The program a process runs, which the kernel answers `ESRCH` for once it released the task the entry named: kept as
            // a process whose program is unknown, which is the entry a record already gone gives, rather than a read that failed.
            const commEnded = readsRefusingTheRecord({
              read: 'text',
              suffix: '/13/comm',
              thrown: systemCallError({ code: 'ESRCH', syscall: 'read', },),
            },);
            expect(await readProcesses(commEnded,),).toEqual([
              '12 cargo',
              '13 ?',
              '14 ?',
            ],);
            // A read that failed for a reason that names no ended process still reaches the caller.
            const refused = systemCallError({ code: 'EIO', syscall: 'read', },);
            const broken = readsRefusingTheRecord({
              read: 'text',
              suffix: '/13/comm',
              thrown: refused,
            },);
            /**
             What the read threw, when it threw.
             */
            let thrown: unknown;
            try {
              await readProcesses(broken,);
            }
            catch (error) {
              thrown = error;
            }
            expect(thrown,).toBe(refused,);
          },
        },),
        it({
          name: 'treats a cwd link the kernel answers ESRCH for as a process that ended mid-scan, leaving it out exactly as a link that is already gone',
          fn: async () => {
            await using folder = await makeFolder();
            /**
             The process folder a test writes.
             */
            const processes = join(folder.path, 'proc',);
            await writeProcess({
              folder: processes,
              pid: '12',
              worksIn: '/repo/.claude/worktrees/pi-a',
            },);
            await writeProcess({
              folder: processes,
              pid: '13',
              worksIn: '/elsewhere',
              command: 'sleep',
            },);
            // The link a process works through, which no kernel among the ones the troubleshooting page pins answers `ESRCH` for.
            // A kernel that ever did would be answering for a task it released, which is a process already gone rather than a
            // read that failed.
            /**
             What the scan read, for a link the kernel answers `ESRCH` for.
             */
            const linkEnded = readsRefusingTheRecord({
              read: 'link',
              suffix: '/13/cwd',
              thrown: systemCallError({ code: 'ESRCH', syscall: 'readlink', },),
            },);
            expect(await processesAtTheirFolders({
              processFolder: processes,
              reads: linkEnded,
            },),).toEqual([{
              pid: 12,
              folder: '/repo/.claude/worktrees/pi-a',
              command: 'cargo',
            },],);
            // A link read that failed for a reason naming no ended process still reaches the caller.
            const refused = systemCallError({ code: 'EIO', syscall: 'readlink', },);
            const broken = readsRefusingTheRecord({
              read: 'link',
              suffix: '/13/cwd',
              thrown: refused,
            },);
            /**
             What the read threw, when it threw.
             */
            let thrown: unknown;
            try {
              await processesAtTheirFolders({
                processFolder: processes,
                reads: broken,
              },);
            }
            catch (error) {
              thrown = error;
            }
            expect(thrown,).toBe(refused,);
          },
        },),
      ],
    },),
    describe({
      name: processesStillWorkingFor.name,
      children: [
        it({
          name: 'names the run own work and its own folder, leaves another agent folder whose name holds this run name out, and never names the launcher itself',
          fn: async () => {
            /**
             The processes a machine might report.
             */
            const processes: readonly ProcessAtAFolder[] = [
              {
                pid: 12,
                folder: '/repo/.claude/worktrees/pi-a',
                command: 'cargo',
              },
              {
                pid: 13,
                folder: '/runs/a-1/reproductions',
                command: 'node',
              },
              {
                pid: 14,
                folder: '/repo/.claude/worktrees/pi-kimi-review-a-round-208',
                command: 'cargo',
              },
              {
                pid: 15,
                folder: '/fixture/homedir/temp/agent/kimi-reviews/a-round-208',
                command: 'node',
              },
            ];
            expect(processesStillWorkingFor({
              runName: 'a',
              worktree: '/repo/.claude/worktrees/pi-a',
              runFolder: '/runs/a-1',
              processes,
              excludingPid: 15,
            },),).toEqual(['12 cargo', '13 node',],);
            expect(processesStillWorkingFor({
              runName: 'kimi-review-a-round-208',
              worktree: '/repo/.claude/worktrees/pi-kimi-review-a-round-208',
              runFolder: '/runs/kimi-review-a-round-208-1',
              processes,
              excludingPid: 0,
            },),).toEqual(['14 cargo', '15 node',],);
          },
        },),
        it({
          name: 'counts a build a scope started, which runs outside the run\'s unit, because its working folder is the review\'s own',
          fn: async () => {
            /**
             A build a review started in its own scratch folder, and a build of another review, which the scope keeps running
             under systemd rather than under the run's unit.
             */
            const processes: readonly ProcessAtAFolder[] = [
              {
                pid: 21,
                folder: '/fixture/homedir/temp/agent/change-reviews/a-round-208/run/home',
                command: 'cargo',
              },
              {
                pid: 22,
                folder: '/fixture/homedir/temp/agent/change-reviews/b-round-208/run/home',
                command: 'cargo',
              },
            ];
            expect(processesStillWorkingFor({
              runName: 'review-a-round-208',
              worktree: '/repo/.claude/worktrees/pi-review-a-round-208',
              runFolder: '/runs/review-a-round-208-1',
              processes,
              excludingPid: 0,
            },),).toEqual(['21 cargo',],);
          },
        },),
      ],
    },),
    describe({
      name: wakePromptOf.name,
      children: [
        it({
          name: 'names each process and the seconds the launcher really waited, and says this is the only wake that process gets',
          fn: async () => {
            /**
             The process the note is about.
             */
            const aProcessThatStands = anOwnWorkProcess({
              pid: 3_475_704,
              ageSeconds: 9_900,
              unitName: 'run-p1-i2.scope',
            });
            /**
             The seconds the launcher really waited, which are not the run's wall clock.
             */
            const THE_SECONDS_REALLY_WAITED = 300;
            /**
             The note a resumed agent reads.
             */
            const note = wakePromptOf({
              stillWorking: [aProcessThatStands,],
              waitedSeconds: THE_SECONDS_REALLY_WAITED,
            },);
            expect(note,).toContain(`after ${String(THE_SECONDS_REALLY_WAITED,)} s`,);
            expect(note,).toContain('process 3475704',);
            expect(note,).toContain('2 h 45 min',);
            expect(note,).toContain('scope run-p1-i2.scope',);
            expect(note,).toContain('node --input-type=commonjs -e',);
            expect(note,).toContain('This is the only wake that process gets',);
            expect(note,).toContain('Read what it produced inside this turn',);
            // Neither a clock the launcher was given nor a promise a second launch will not keep.
            expect(note,).not.toContain('wall clock',);
            expect(note,).not.toContain('you are resumed when it ends',);
          },
        },),
        it({
          name: 'says the work has ended, with the seconds waited, when it ended inside the grace',
          fn: async () => {
            /**
             The note for work that ended inside the grace.
             */
            const note = wakePromptOf({
              stillWorking: [],
              waitedSeconds: 12,
            },);
            expect(note,).toContain('has now ended, after 12 s',);
            expect(note,).toContain('Read its results and continue your task',);
            expect(note,).not.toContain('only wake',);
            expect(note,).not.toContain('owner',);
            expect(note,).not.toContain('the user said',);
            expect(note,).not.toContain('I ',);
            expect(note,).not.toContain(' me ',);
            expect(note,).not.toContain(' my ',);
          },
        },),
      ],
    },),
    describe({
      name: wakeResumeWordsOf.name,
      children: [
        ...CARRIED_OPTIONS.map(function keepsOneOption(optionCase,) {
          return it({
            name: `keeps --${optionCase.option} with the value the launcher read, whether it is written attached, detached, before the other options, after them, or both ways at once`,
            fn: async () => {
              for (const [spelling, commandLine,] of spellingsOf(optionCase,)) {
                /**
                 What the launcher read from the command line as it was written.
                 */
                const readAsWritten = optionCase.read(launcherOptionsIn(commandLine,),);
                expect(`${spelling}: ${String(readAsWritten,)}`,).toBe(`${spelling}: ${String(optionCase.expected,)}`,);
                /**
                 The words the session is resumed with.
                 */
                const resumed = resumedWordsOf(commandLine,);
                expect(resumed,).toContain(`--${optionCase.option}=${optionCase.value}`,);
                /**
                 What the launcher reads from the words the session is resumed with.
                 */
                const readAsResumed = optionCase.read(launcherOptionsIn(resumed,),);
                expect(`${spelling}: ${String(readAsResumed,)}`,).toBe(`${spelling}: ${String(optionCase.expected,)}`,);
              }
            },
          },);
        },),
        ...REPLACED_OPTIONS.map(function replacesOneOption(optionCase,) {
          return it({
            name: `replaces --${optionCase.option} in every spelling the launcher reads, so no word of the first command line carries it into the resumed run`,
            fn: async () => {
              for (const [spelling, commandLine,] of spellingsOf(optionCase,)) {
                /**
                 The words the session is resumed with.
                 */
                const resumed = resumedWordsOf(commandLine,);
                /**
                 What the launcher reads from those words.
                 */
                const readAsResumed = optionCase.read(launcherOptionsIn(resumed,),);
                expect(`${spelling}: ${String(readAsResumed,)}`,).toBe(`${spelling}: ${String(optionCase.expected,)}`,);
                /**
                 The resumed words that name the option at all, which is the wake's own word for it where it needs one.
                 */
                const naming = resumed.filter(function namesIt(word,) {
                  return (word === `--${optionCase.option}`) || word.startsWith(`--${optionCase.option}=`,);
                },);
                expect(`${spelling}: ${JSON.stringify(naming,)}`,).toBe(`${spelling}: ${JSON.stringify((optionCase.replacement === undefined) ? [] : [optionCase.replacement,],)}`,);
              }
            },
          },);
        },),
        it({
          name: 'drops the folder number however its digits are written, so the resumed run takes a folder no run holds',
          fn: async () => {
            for (const written of ['5', '05', '5.0', '0x5', '5e0', '+5', ' 5',]) {
              expect(launcherOptionsIn([...requiredWordsWithout('run',), '--run', written,],).runNumber,).toBe(5,);
              expect(launcherOptionsIn(resumedWordsOf([...requiredWordsWithout('run',), '--run', written,],),).runNumber,).toBeUndefined();
            }
          },
        },),
        it({
          name: 'drops a run number written twice, of which the launcher reads the last',
          fn: async () => {
            /**
             A command line naming two numbers, one of them detached.
             */
            const commandLine = ['--run=5', '--run', '6', ...requiredWordsWithout('run',),];
            expect(launcherOptionsIn(commandLine,).runNumber,).toBe(6,);
            expect(launcherOptionsIn(resumedWordsOf(commandLine,),).runNumber,).toBeUndefined();
          },
        },),
        it({
          name: 'replaces the prompt and the session, drops the run number so the resumed run writes a folder of its own, and keeps every other word',
          fn: async () => {
            expect(wakeResumeWordsOf({
              commandLine: [
                '--name=a',
                '--branch=feat/a',
                '--prompt=/runs/a-prompt.md',
                '--run=1',
                '--session=/sessions/old.jsonl',
                '--wall=600',
              ],
              wakePrompt: '/runs/a-1/wake-prompt.md',
              sessionFile: '/sessions/new.jsonl',
            },),).toEqual([
              '--name=a',
              '--branch=feat/a',
              '--wall=600',
              '--prompt=/runs/a-1/wake-prompt.md',
              '--session=/sessions/new.jsonl',
            ],);
          },
        },),
      ],
    },),
    describe({
      name: wakeIfItsOwnWorkOutlivesItsTurn.name,
      children: [
        it({
          name: 'does nothing for a run that left no work of its own running',
          fn: async () => {
            /**
             The lines the step reported.
             */
            const reported: string[] = [];
            expect(await wakeIfItsOwnWorkOutlivesItsTurn({
              runName: 'a',
              wallSeconds: 600,
              wakesSoFar: 0,
              readOwnWork: async function noWork() {
                return aLookAt();
              },
              report: function report(line,) {
                reported.push(line,);
              },
              wait: async function noWait() {
                // Nothing is waited for when the first look finds nothing.
              },
              now: Date.now,
              resume: async function noResume() {
                throw new Error('a run with no work of its own was resumed',);
              },
            },),).toEqual({ step: 'nothing-to-wake', },);
            expect(reported,).toEqual([],);
          },
        },),
        it({
          name: 'never waits for a process that started before the run did, and names it in one line instead',
          fn: async () => {
            /**
             The process a test of the round before this run left standing in this run's worktree.
             */
            const olderThanTheRun = anOwnWorkProcess({
              pid: 3_475_704,
              ageSeconds: 10_146,
              unitName: 'run-p1234-i5678.scope',
            });
            /**
             The lines the step reported.
             */
            const reported: string[] = [];
            expect(await wakeIfItsOwnWorkOutlivesItsTurn({
              runName: 'a',
              wallSeconds: 600,
              wakesSoFar: 0,
              readOwnWork: async function onlyAStranger() {
                return aLookAt({ olderThanTheRun: [olderThanTheRun,], });
              },
              report: function report(line,) {
                reported.push(line,);
              },
              wait: async function noWait() {
                throw new Error('a process that started before the run did was waited for',);
              },
              now: Date.now,
              resume: async function noResume() {
                throw new Error('a process that started before the run did woke the run',);
              },
            },),).toEqual({ step: 'nothing-to-wake', },);
            expect(reported,).toHaveLength(1,);
            expect(reported[0],).toContain('started before this run did is not its work',);
            expect(reported[0],).toContain('process 3475704',);
            expect(reported[0],).toContain('2 h 49 min',);
            expect(reported[0],).toContain('scope run-p1234-i5678.scope',);
          },
        },),
        it({
          name: 'waits for the work the run started and wakes the session once when it ends inside the grace',
          fn: async () => {
            /**
             The run's own process, which ends during the wait.
             */
            const theRunsOwn = anOwnWorkProcess({ pid: 4_321, command: 'cargo', commandHead: 'cargo build', unitName: 'pi-a.service', },);
            /**
             What each look answers, one after another.
             */
            const looks: readonly LookAtTheRunsWork[] = [
              aLookAt({ startedByTheRun: [theRunsOwn,], }),
              aLookAt({ startedByTheRun: [theRunsOwn,], }),
              aLookAt(),
            ];
            /**
             Which look is next, and how the wait passes time, both of which the seams below move.
             */
            const clock = { at: 0, next: 0, };
            /**
             What resuming the session was asked with.
             */
            const asked: { readonly stillWorking: readonly OwnWorkProcess[]; readonly waitedSeconds: number }[] = [];
            expect(await wakeIfItsOwnWorkOutlivesItsTurn({
              runName: 'a',
              wallSeconds: 600,
              wakesSoFar: 0,
              readOwnWork: async function nextLook() {
                const answer = looks[clock.next] ?? aLookAt();
                clock.next += 1;
                return answer;
              },
              report: function report() {
                // The lines are checked by the case above.
              },
              wait: async function moveTheClock(milliseconds,) {
                clock.at += milliseconds;
              },
              now: function now() {
                return clock.at;
              },
              resume: async function resume({ stillWorking, waitedSeconds, },) {
                asked.push({
                  stillWorking,
                  waitedSeconds,
                },);
                return {
                  resumed: true,
                  status: 0,
                };
              },
            },),).toEqual({
              step: 'resumed',
              status: 0,
            },);
            // One wake, about nothing that still runs: the work ended inside the grace and only its result is left to read.
            expect(asked,).toHaveLength(1,);
            expect(asked[0]?.stillWorking,).toEqual([],);
            // The seconds the step states are the seconds its own clock moved, and never the bound it was given: the work ended at
            // the second look, which is one wait of the poll interval after the turn ended.
            expect(asked[0]?.waitedSeconds,).toBe(Math.round(clock.at / 1_000,),);
            // The look that found it ended is the second one, so the clock moved for two waits and never for the whole grace.
            expect(clock.at,).toBe(2 * WORK_POLL_MILLISECONDS,);
            expect(asked[0]?.waitedSeconds,).toBeLessThan(OWN_WORK_GRACE_SECONDS,);
          },
        },),
        it({
          name: 'wakes the session once about a process that never ends, naming it and the seconds really waited',
          fn: async () => {
            /**
             The process of the run's own that never ends, which is what a test of a round leaves behind when it dies first.
             */
            const neverEnds = anOwnWorkProcess({ pid: 3_475_704, ageSeconds: 600, },);
            /**
             How the wait passes time, and what the step was asked to resume with.
             */
            const clock = { at: 0, };
            const asked: { readonly stillWorking: readonly OwnWorkProcess[]; readonly waitedSeconds: number }[] = [];
            expect(await wakeIfItsOwnWorkOutlivesItsTurn({
              runName: 'a',
              wallSeconds: 600,
              wakesSoFar: 0,
              readOwnWork: async function alwaysTheSame() {
                return aLookAt({ startedByTheRun: [neverEnds,], });
              },
              report: function report() {
                // The lines are checked elsewhere.
              },
              wait: async function moveTheClock(milliseconds,) {
                clock.at += milliseconds;
              },
              now: function now() {
                return clock.at;
              },
              resume: async function resume({ stillWorking, waitedSeconds, },) {
                asked.push({
                  stillWorking,
                  waitedSeconds,
                },);
                return {
                  resumed: true,
                  status: 0,
                };
              },
            },),).toEqual({
              step: 'resumed',
              status: 0,
            },);
            // Exactly one wake, and it is about the process: the note it writes names what the launcher really waited for, which is
            // the seconds its own clock moved while it looked, and not a clock it was handed.
            expect(asked,).toHaveLength(1,);
            expect(asked[0]?.stillWorking,).toEqual([neverEnds,],);
            expect(asked[0]?.waitedSeconds,).toBe(Math.round(clock.at / 1_000,),);
            expect(asked[0]?.waitedSeconds,).toBeGreaterThanOrEqual(OWN_WORK_GRACE_SECONDS,);
          },
        },),
        it({
          name: 'ends the launch without a wait and without a wake when the same process has had its one wake and still runs',
          fn: async () => {
            /**
             The process one earlier wake of this launch's chain was about.
             */
            const alreadyWoken = anOwnWorkProcess({ pid: 3_475_704, ageSeconds: 900, },);
            expect(await wakeIfItsOwnWorkOutlivesItsTurn({
              runName: 'a',
              wallSeconds: 600,
              wakesSoFar: 1,
              readOwnWork: async function stillThere() {
                return aLookAt({ startedByTheRun: [alreadyWoken,], });
              },
              report: function report() {
                // The line that names the process is checked at the launcher, where a reader meets it.
              },
              wait: async function noWait() {
                throw new Error('a process that has had its one wake was waited for a second time',);
              },
              now: Date.now,
              resume: async function noResume() {
                throw new Error('a process that has had its one wake was woken about twice',);
              },
              wokenAbout: [alreadyWoken,],
            },),).toEqual({
              step: 'work-still-runs',
              ownWork: [alreadyWoken,],
            },);
          },
        },),
        it({
          name: 'gives each process its own single wake, and never two for one',
          fn: async () => {
            /**
             Two processes of the run's own: one that has had its wake, and one that has not.
             */
            const theFirst = anOwnWorkProcess({ pid: 3_475_704, ageSeconds: 900, },);
            const theSecond = anOwnWorkProcess({ pid: 3_475_799, ageSeconds: 800, },);
            /**
             How the wait passes time, and what each wake was asked about.
             */
            const clock = { at: 0, };
            const asked: { readonly stillWorking: readonly OwnWorkProcess[]; readonly waitedSeconds: number }[] = [];
            /**
             What the step answers for a look that holds both, where one has had its wake.
             */
            const outcome = await wakeIfItsOwnWorkOutlivesItsTurn({
              runName: 'a',
              wallSeconds: 600,
              wakesSoFar: 1,
              readOwnWork: async function both() {
                return aLookAt({ startedByTheRun: [theFirst, theSecond,], });
              },
              report: function report() {
                // The lines are checked elsewhere.
              },
              wait: async function moveTheClock(milliseconds,) {
                clock.at += milliseconds;
              },
              now: function now() {
                return clock.at;
              },
              resume: async function resume({ stillWorking, waitedSeconds, },) {
                asked.push({
                  stillWorking,
                  waitedSeconds,
                },);
                return {
                  resumed: true,
                  status: 0,
                };
              },
              wokenAbout: [theFirst,],
            },);
            expect(outcome,).toEqual({
              step: 'resumed',
              status: 0,
            },);
            // The wake is about the process that has not had one, and never about the one that has.
            expect(asked,).toHaveLength(1,);
            expect(asked[0]?.stillWorking,).toEqual([theSecond,],);
            // A third look, where both have had their wake, ends the launch without a second wake for either.
            const afterBoth = await wakeIfItsOwnWorkOutlivesItsTurn({
              runName: 'a',
              wallSeconds: 600,
              wakesSoFar: 2,
              readOwnWork: async function both() {
                return aLookAt({ startedByTheRun: [theFirst, theSecond,], });
              },
              report: function report() {
                // The lines are checked elsewhere.
              },
              wait: async function noWait() {
                throw new Error('two processes that have each had a wake were waited for',);
              },
              now: Date.now,
              resume: async function noResume() {
                throw new Error('two processes that have each had a wake were woken about again',);
              },
              wokenAbout: [theFirst, theSecond,],
            },);
            expect(afterBoth,).toEqual({
              step: 'work-still-runs',
              ownWork: [theFirst, theSecond,],
            },);
          },
        },),
        it({
          name: 'keeps the worktree when the run has been woken as often as it may be, and when its session cannot be resumed',
          fn: async () => {
            /**
             The run's own process, which never ends in either half of this case.
             */
            const neverEnds = anOwnWorkProcess({ pid: 4_321, command: 'cargo', commandHead: 'cargo build', },);
            /**
             What the step answers for a run woken as often as it may be.
             */
            const tooManyWakes = await wakeIfItsOwnWorkOutlivesItsTurn({
              runName: 'a',
              wallSeconds: 600,
              wakesSoFar: WAKE_LIMIT,
              readOwnWork: async function ownWork() {
                return aLookAt({ startedByTheRun: [neverEnds,], });
              },
              report: function report() {
                // Nothing to report in this test.
              },
              wait: async function noWait() {
                throw new Error('a run woken as often as it may be was waited for',);
              },
              now: Date.now,
              resume: async function noResume() {
                throw new Error('a run woken as often as it may be was resumed',);
              },
            },);
            expect(tooManyWakes,).toEqual({
              step: 'work-still-runs',
              ownWork: [neverEnds,],
            },);
            /**
             What each look answers for the run whose summary names no session: the work is there, then it ends.
             */
            const looks: readonly LookAtTheRunsWork[] = [
              aLookAt({ startedByTheRun: [neverEnds,], }),
              aLookAt(),
            ];
            /**
             Which look is next, which is a field of an object so the seam below can move it.
             */
            const next = { at: 0, };
            /**
             What the step answers for a run whose summary names no session.
             */
            const noSession = await wakeIfItsOwnWorkOutlivesItsTurn({
              runName: 'a',
              wallSeconds: 600,
              wakesSoFar: 0,
              readOwnWork: async function nextLook() {
                const answer = looks[next.at] ?? aLookAt();
                next.at += 1;
                return answer;
              },
              report: function report() {
                // Nothing to report in this test.
              },
              wait: async function noWait() {
                // The first look already found the work, and the second found none.
              },
              now: Date.now,
              resume: async function resume() {
                return {
                  resumed: false,
                  problem: 'a-1 names no session file',
                };
              },
            },);
            expect(noSession,).toEqual({
              step: 'could-not-resume',
              ownWork: [],
              problem: 'a-1 names no session file',
            },);
          },
        },),
        it({
          name: 'leaves the record a wake is read by beside its note, one process per line with the boot clock it started on',
          fn: async () => {
            expect(wokenAboutRecordOf({
              runStartedSecondsAfterBoot: 189_000,
              processes: [
                anOwnWorkProcess({ pid: 3_475_704, startedSecondsAfterBoot: 189_800, },),
                anOwnWorkProcess({ pid: 3_475_799, startedSecondsAfterBoot: 190_000, },),
              ],
            },),).toBe('run-start 189000\n3475704 189800\n3475799 190000\n',);
            expect(WOKEN_ABOUT_FILE_NAME,).toBe('own-work-woken.txt',);
          },
        },),
      ],
    },),
    describe({
      name: workWaitMillisecondsOf.name,
      children: [
        it({
          name: 'bounds the wait for a run own work by the grace, and never by a wall clock longer than it',
          fn: async () => {
            // The case a real run met on 2026-12-08: a resumed run's wall clock was 112800 seconds, and a launcher that waited it
            // out held the round's name, and its slot, for thirty-one hours after the run's summary was written.
            const A_WALL_CLOCK_FAR_BEYOND_THE_GRACE = 112_800;
            expect(workWaitMillisecondsOf({
              environment: {},
              wallSeconds: A_WALL_CLOCK_FAR_BEYOND_THE_GRACE,
            },),).toBe(OWN_WORK_GRACE_SECONDS * 1_000,);
            // A run allowed less than the grace is never outwaited by its own work.
            const A_WALL_CLOCK_BELOW_THE_GRACE = OWN_WORK_GRACE_SECONDS - 1;
            expect(workWaitMillisecondsOf({
              environment: {},
              wallSeconds: A_WALL_CLOCK_BELOW_THE_GRACE,
            },),).toBe(A_WALL_CLOCK_BELOW_THE_GRACE * 1_000,);
            expect(WAKE_LIMIT,).toBeGreaterThan(0,);
            expect(WORK_POLL_MILLISECONDS,).toBeGreaterThan(0,);
            expect(OWN_WORK_GRACE_SECONDS,).toBeGreaterThan(0,);
          },
        },),
        it({
          name: 'reads the grace a test names, and keeps the shipped one for a word that is no grace',
          fn: async () => {
            /**
             The grace a test names.
             */
            const A_GRACE_A_TEST_NAMES = 2;
            expect(ownWorkGraceSecondsOf({
              environment: { [OWN_WORK_GRACE_VARIABLE]: String(A_GRACE_A_TEST_NAMES,) },
            },),).toBe(A_GRACE_A_TEST_NAMES,);
            // No word, an empty word and a word that is no positive number all leave the shipped grace standing, so a mistaken
            // setting can never make a launcher wait forever or not at all.
            for (const word of ['', 'soon', '0', '-1',]) {
              expect(ownWorkGraceSecondsOf({
                environment: { [OWN_WORK_GRACE_VARIABLE]: word },
              },),).toBe(OWN_WORK_GRACE_SECONDS,);
            }
            expect(ownWorkGraceSecondsOf({ environment: {}, },),).toBe(OWN_WORK_GRACE_SECONDS,);
            // The word a launcher's own test writes as a literal, so a control can run against a build that does not read it yet.
            expect(OWN_WORK_GRACE_VARIABLE,).toBe('PI_RUNS_OWN_WORK_GRACE_SECONDS',);
          },
        }),
      ],
    },),
  ],
},);
