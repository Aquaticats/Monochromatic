/**
 The command that resumes every round a provider error ended, as a program with a stand-in `git` and a stand-in `systemctl` on a
 `PATH` of the test's own and a runs folder of the test's own: which rounds it names, which it leaves for somebody else, what its
 batch list holds, and what a pass that names none prints.

 No repository is read, no unit of the account's service manager is asked and no run is started.

 @module
 */

import { execFile, } from 'node:child_process';
import {
  chmod,
  mkdir,
  mkdtemp,
  readFile,
  readdir,
  rm,
  utimes,
  writeFile,
} from 'node:fs/promises';
import { delimiter, dirname, join, } from 'node:path';
import { promisify, } from 'node:util';
import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import { scratchRoot, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';
import {
  ENDS_LEFT_FOR_A_PERSON,
  endedByAPoolCut,
  leftForAPerson,
  localMomentOf,
  providerErrorKindOf,
  runOf,
  whyOf,
} from '../dist/final/node/index.mjs';

/**
 Specialized promisified `execFile`, typed through Node's own adapter contract.
 */
const promisifyExecFile: (original: typeof execFile) => typeof execFile.__promisify__ = promisify;
const execFileAsync = promisifyExecFile(execFile,);

/**
 Seconds in one hour, which the ages a fixture writes are counted in.
 */
const SECONDS_PER_HOUR = 3_600;

/**
 Seconds in one minute.
 */
const SECONDS_PER_MINUTE = 60;

/**
 The command's own program, which is run as the coordinator runs it.
 */
const COMMAND_PROGRAM = new URL('resume-every-round-a-provider-error-ended.ts', import.meta.url,).pathname;

/**
 The words one run of a fixture ended on, each the producer's own text.

 The pool's refusal is `doc/troubleshooting/pi-virtual-writer-a-request-that-finds-every-member-held-ends-the-run.md`; the `429` body
 is the flex pool's own refusal, as `retries-of-a-model-error.unit.test.ts` captures it; the two sentences are Pi's adapters' own; and
 `500 Internal Server Error` is the shape a provider's own status answer reaches a summary with.
 */
const SERVER_ERROR = '500 Internal Server Error';
const HELD_ERROR = 'There is no eligible writer-pool member: qwen is held and synthetic is held';
const FLEX_LIMIT_ERROR = '429: {"message":"You\'ve hit your concurrent flex request limit"}';
const REQUEST_FAILED_ERROR = '"Completion request failed. Please try again."';
const STALLED_ERROR = 'The model did not begin responding in time. Please retry.';

/**
 Says whether a text holds only the ten digits, which a part of a time is read by without a pattern.

 @param text - the text

 @returns whether every character of it is a digit

 @example
 ```ts
 const digits = isAllDigits('2026');
 ```
 */
function isAllDigits(text: string,): boolean {
  for (const character of text) {
    if ((character < '0') || (character > '9')) {
      return false;
    }
  }
  return true;
}

/**
 Says whether a text is one of the two signs a zone's offset is written with.

 @param text - the one character

 @returns whether it is `+` or `-`

 @example
 ```ts
 const sign = isASign('-');
 ```
 */
function isASign(text: string,): boolean {
  return (text === '+') || (text === '-');
}

/**
 One run of one round of the fixture: the number its folder carries, the error it ended on, and how long ago its summary was
 written.
 */
type FixtureRun = {
  /**
   The run's number.
   */
  readonly number: number;

  /**
   The error the run's summary names.
   */
  readonly error: string;

  /**
   How long ago the driver wrote the summary, in seconds.
   */
  readonly writtenSecondsAgo: number;
};

/**
 One round of the fixture, and what the machine says about it.
 */
type FixtureRound = {
  /**
   The round's name, which its run folders and its batch list are named from.
   */
  readonly name: string;

  /**
   The branch its work is on.
   */
  readonly branch: string;

  /**
   Its runs, oldest first.
   */
  readonly runs: readonly FixtureRun[];

  /**
   The merge on `origin/main` that names its branch, and how many commits the branch holds beyond that merge.
   */
  readonly merged?: {
    readonly merge: string;
    readonly beyond: number;
  };

  /**
   The lines its worktree's `status --short` answers with, which are the paths nobody committed.
   */
  readonly uncommitted?: readonly string[];

  /**
   The tip its worktree's log names.
   */
  readonly tip?: string;

  /**
   Whether its worktree stands, which it does unless a test says otherwise.
   */
  readonly worktree?: boolean;

  /**
   Whether its branch stands, which it does unless a test says otherwise.
   */
  readonly branchExists?: boolean;

  /**
   Whether the service manager says its unit is active.
   */
  readonly running?: boolean;

  /**
   Whether the manager cannot say what its unit is doing.
   */
  readonly stateUnreadable?: boolean;

  /**
   Whether a batch list names its own entry, which one does unless a test says otherwise.
   */
  readonly listed?: boolean;
};

/**
 One folder a start left behind, which holds no run at all.
 */
type FolderWithoutARun = {
  /**
   The folder's name, which is a round's name and a run number.
   */
  readonly folder: string;

  /**
   What the folder holds beside the launcher's note: no feed, an empty one, or one with a byte in it.
   */
  readonly feed: 'none' | 'empty' | 'bytes';
};

/**
 A folder the test throws away, holding a runs folder, a checkout whose worktrees the command reads, and stand-ins for `git` and
 `systemctl`.
 */
type Fixture = {
  /**
   The folder everything lies in.
   */
  readonly path: string;

  /**
   The runs folder the command reads and writes.
   */
  readonly runs: string;

  /**
   The checkout the rounds' worktrees are read from.
   */
  readonly checkout: string;

  /**
   The folder of stand-in programs.
   */
  readonly bins: string;

  readonly [Symbol.asyncDispose]: () => Promise<void>;
};

/**
 Writes the stand-in `git`, which answers the five questions this command asks from files the fixture wrote, in the shapes real git
 prints them.
 */
const GIT_STAND_IN = `#!/usr/bin/env bash
# A stand-in for git, written by and for this test: every answer below is read from a file the fixture wrote.
set -u
here="$FIXTURE_CHECKOUT"
branch=""
for word in "$@"; do
  case "$word" in
    --grep=*) branch="\${word#--grep=}"; branch="\${branch#Merge branch }"; branch="$(printf '%s' "$branch" | tr -d "'")" ;;
    origin/main..*) branch="\${word#origin/main..}" ;;
    refs/heads/*) branch="\${word#refs/heads/}" ;;
  esac
done
key="$(printf '%s' "\${branch}" | tr '/' '_')"
case "$*" in
  *--merges*)
    if [ -f "$here/merges/$key" ]; then cat "$here/merges/$key"; fi
    exit 0
    ;;
  *rev-list*)
    if [ -f "$here/beyond/$key" ]; then cat "$here/beyond/$key"; else printf '%s\\n' 0; fi
    exit 0
    ;;
  *status*)
    if [ -f "$PWD/.fixture-status" ]; then cat "$PWD/.fixture-status"; fi
    exit 0
    ;;
  *rev-parse*)
    if [ -f "$here/tips/$key" ]; then cat "$here/tips/$key"; exit 0; fi
    exit 1
    ;;
  *log*)
    if [ -f "$PWD/.fixture-tip" ]; then cat "$PWD/.fixture-tip"; fi
    exit 0
    ;;
esac
exit 0
`;

/**
 Writes the stand-in `systemctl`, which answers `is-active` for the units the fixture lists, `unknown` for a unit whose state cannot
 be read, and `inactive` for every other.
 */
const SYSTEMCTL_STAND_IN = `#!/usr/bin/env bash
# A stand-in for systemctl, written by and for this test: it reads the units the fixture wrote out of two files.
set -u
unit=""
for word in "$@"; do unit="$word"; done
if [ -f "$FIXTURE_FOLDER/unreadable-units" ] && grep --quiet --fixed-strings --line-regexp -- "$unit" "$FIXTURE_FOLDER/unreadable-units"; then
  printf '%s\\n' unknown
  exit 0
fi
if [ -f "$FIXTURE_FOLDER/running-units" ] && grep --quiet --fixed-strings --line-regexp -- "$unit" "$FIXTURE_FOLDER/running-units"; then
  printf '%s\\n' active
  exit 0
fi
printf '%s\\n' inactive
`;

/**
 Writes one file, making the folders it lies in.
 */
async function writeFileIn({
  path,
  text,
}: {
  readonly path: string;
  readonly text: string;
},): Promise<void> {
  await mkdir(dirname(path,), { recursive: true, },);
  await writeFile(path, text,);
}

/**
 Makes a folder with a runs folder, a checkout, and stand-ins for `git` and `systemctl`, all of the test's own.

 @param request - the rounds to write, the folders a start left behind, and whether a batch list names a round's own entry

 @returns the folder and its paths, and how to remove it

 @example
 ```ts
 await using folder = await makeFolder({ rounds: [{ name: 'a-round', branch: 'feat/a-round', runs: [{ number: 1, error: SERVER_ERROR, writtenSecondsAgo: 60 }] }] },);
 ```
 */
async function makeFolder({
  rounds = [],
  withoutARun = [],
}: {
  readonly rounds?: readonly FixtureRound[];
  readonly withoutARun?: readonly FolderWithoutARun[];
},): Promise<Fixture> {
  /**
   The folder.
   */
  const path = await mkdtemp(join(scratchRoot(), 'pi-provider-error-resume-',),);
  /**
   The runs folder.
   */
  const runs = join(path, 'runs',);
  /**
   The checkout whose worktrees the rounds work in.
   */
  const checkout = join(path, 'checkout',);
  /**
   The folder of stand-in programs.
   */
  const bins = join(path, 'bin',);
  await Promise.all([
    runs,
    bins,
    join(checkout, '.git',),
    join(checkout, '.claude', 'worktrees',),
    join(checkout, 'merges',),
    join(checkout, 'beyond',),
    join(checkout, 'tips',),
  ].map(async function make(folder,) {
    await mkdir(folder, { recursive: true, },);
  },));
  await Promise.all([
    { file: join(bins, 'git',), text: GIT_STAND_IN, },
    { file: join(bins, 'systemctl',), text: SYSTEMCTL_STAND_IN, },
  ].map(async function writeTheStandIn(standIn,) {
    await writeFile(standIn.file, standIn.text,);
    await chmod(standIn.file, 0o700,);
  },));
  /**
   The units the manager says are active, one per line.
   */
  const running = rounds.filter(function isRunning(round,) {
    return round.running === true;
  },).map(function unitOf(round,) {
    return `pi-${round.name}.service`;
  },);
  await writeFileIn({
    path: join(path, 'running-units',),
    text: (running.length === 0) ? '' : `${running.join('\n',)}\n`,
  },);
  /**
   The units the manager cannot say anything about, one per line.
   */
  const unreadable = rounds.filter(function isUnreadable(round,) {
    return round.stateUnreadable === true;
  },).map(function unitOf(round,) {
    return `pi-${round.name}.service`;
  },);
  await writeFileIn({
    path: join(path, 'unreadable-units',),
    text: (unreadable.length === 0) ? '' : `${unreadable.join('\n',)}\n`,
  },);
  await Promise.all(rounds.flatMap(function filesOf(round,) {
    return [
      ...round.runs.map(async function writeRun(run,) {
        /**
         The run folder's path.
         */
        const folder = join(
          runs,
          `${round.name}-${String(run.number,)}`,
        );
        /**
         The summary's path.
         */
        const summary = join(folder, 'summary.json',);
        await mkdir(folder, { recursive: true, },);
        await writeFile(summary, JSON.stringify({
          endReason: 'model-error',
          modelError: run.error,
        },),);
        /**
         When that run ended, which is what the six hours are read from.
         */
        const written = new Date(Date.now() - (run.writtenSecondsAgo * 1_000),);
        await utimes(summary, written, written,);
      },),
      ...(round.worktree === false
        ? []
        : [(async function writeTheWorktree() {
          /**
           Where the round's worktree stands, which the launcher's own naming gives.
           */
          const worktree = join(
            checkout,
            '.claude',
            'worktrees',
            `pi-${round.name}`,
          );
          await mkdir(worktree, { recursive: true, },);
          await Promise.all([
            writeFile(join(worktree, '.fixture-tip',), `${round.tip ?? 'abc1234'}\n`,),
            writeFile(
              join(worktree, '.fixture-status',),
              (round.uncommitted ?? []).map(function lineOf(entry,) {
                return `${entry}\n`;
              },).join('',),
            ),
          ],);
        })()]),
      ...((round.listed === false)
        ? []
        : [(async function writeItsOwnEntry() {
          await writeFileIn({
            path: join(
              runs,
              `batch-of-2026-11-29-one-round-from-a-written-brief-${round.name}.json`,
            ),
            text: `${JSON.stringify([
              {
                name: round.name,
                branch: round.branch,
                prompt: `${round.name}-prompt.md`,
              },
            ], null, 2)}\n`,
          },);
        })()]),
      ...((round.branchExists === false)
        ? []
        : [(async function writeTheTipOfTheBranch() {
          await writeFileIn({
            path: join(
              checkout,
              'tips',
              round.branch.replaceAll('/', '_',),
            ),
            text: `${round.tip ?? 'abc1234'}\n`,
          },);
        })()]),
      ...((round.merged === undefined)
        ? []
        : [(async function writeTheMerge() {
          await writeFileIn({
            path: join(
              checkout,
              'merges',
              round.branch.replaceAll('/', '_',),
            ),
            text: `${round.merged?.merge ?? ''}\n`,
          },);
          await writeFileIn({
            path: join(
              checkout,
              'beyond',
              round.branch.replaceAll('/', '_',),
            ),
            text: `${String(round.merged?.beyond ?? 0,)}\n`,
          },);
        })(),]),
    ];
  },),);
  await Promise.all(withoutARun.map(async function writeTheFolder(folder,) {
    /**
     The folder's path.
     */
    const written = join(runs, folder.folder,);
    await mkdir(written, { recursive: true, },);
    await writeFileIn({
      path: join(written, 'launcher-note.txt',),
      text: 'the launcher wrote its note and the start was refused\n',
    },);
    if (folder.feed !== 'none') {
      await writeFileIn({
        path: join(written, 'feed.jsonl',),
        text: (folder.feed === 'bytes') ? '{"type":"started"}\n' : '',
      },);
    }
  },));
  return {
    path,
    runs,
    checkout,
    bins,
    async [Symbol.asyncDispose](): Promise<void> {
      await rm(path, { recursive: true, force: true, },);
    },
  };
}

/**
 Runs the command as a program, with the stand-ins on a `PATH` of its own.

 @param request - the folder it reads, and the words after its own

 @returns the status and both streams

 @example
 ```ts
 const asked = await runTheCommand({ folder },);
 ```
 */
async function runTheCommand({
  folder,
  words = [],
}: {
  readonly folder: Fixture;
  readonly words?: readonly string[];
},): Promise<{
  readonly status: number;
  readonly stdout: string;
  readonly stderr: string;
}> {
  try {
    /**
     What the command printed.
     */
    const done = await execFileAsync(process.execPath, [
      COMMAND_PROGRAM,
      `--runs-folder=${folder.runs}`,
      `--checkout-folder=${folder.checkout}`,
      ...words,
    ], {
      cwd: folder.path,
      env: {
        PATH: [folder.bins, dirname(process.execPath,), '/usr/bin',].join(delimiter,),
        HOME: folder.path,
        DBUS_SESSION_BUS_ADDRESS: '',
        FIXTURE_CHECKOUT: folder.checkout,
        FIXTURE_FOLDER: folder.path,
      },
      encoding: 'utf8',
      timeout: 120_000,
    },);
    return {
      status: 0,
      stdout: done.stdout,
      stderr: done.stderr,
    };
  }
  catch (caught) {
    /**
     What the failure carries.
     */
    const failure = caught as {
      readonly code?: unknown;
      readonly stdout?: unknown;
      readonly stderr?: unknown;
    };
    return {
      status: ((typeof failure.code) === 'number') ? failure.code : 1,
      stdout: ((typeof failure.stdout) === 'string') ? failure.stdout : '',
      stderr: ((typeof failure.stderr) === 'string') ? failure.stderr : '',
    };
  }
}

/**
 The lines a command printed, without the empty one after the last line break.

 @param stdout - what the command printed

 @returns its lines

 @example
 ```ts
 const lines = linesOf({ stdout: asked.stdout });
 ```
 */
function linesOf({ stdout, }: { readonly stdout: string },): readonly string[] {
  return stdout.split('\n',)
    .filter(function isALine(line,) {
      return line !== '';
    },);
}

/**
 The batch list the command wrote, read out of the runs folder by the name the command printed.

 @param request - the folder it wrote into, and the batch name its `BATCH` line carried

 @returns the entries the list holds

 @example
 ```ts
 const entries = await batchListWritten({ folder, batch: 'rounds-resumed-at-131212-after-a-members-server-errors' });
 ```
 */
async function batchListWritten({
  folder,
  batch,
}: {
  readonly folder: Fixture;
  readonly batch: string;
},): Promise<readonly { readonly name: string; readonly prompt?: string; readonly sessionOf?: string }[]> {
  /**
   The lists that carry that batch's name, whatever day their own names hold.
   */
  const written = (await readdir(folder.runs,))
    .filter(function carriesTheName(entry,) {
      return entry.startsWith('batch-of-',) && entry.endsWith(`-${batch}.json`,);
    },);
  expect(written,).toHaveLength(1,);
  return JSON.parse(await readFile(
    join(
      folder.runs,
      written[0] ?? '',
    ),
    'utf8',
  ),) as readonly { readonly name: string; readonly prompt?: string; readonly sessionOf?: string }[];
}

/**
 The name the command printed in its `BATCH` line, which is empty when it printed none.

 @param lines - the lines the command printed

 @returns the batch name

 @example
 ```ts
 const batch = batchNameIn({ lines });
 ```
 */
function batchNameIn({ lines, }: { readonly lines: readonly string[] },): string {
  /**
   The line that names the batch list.
   */
  const named = lines.find(function isTheBatchLine(line,) {
    return line.startsWith('BATCH ',);
  },);
  return (named === undefined) ? '' : named.slice('BATCH '.length,);
}

/**
 A round of the fixture whose newest run ended a minute ago on a server error, which every test starts from.

 @param name - the round's name

 @returns the round

 @example
 ```ts
 const round = aRound({ name: 'a-round' });
 ```
 */
function aRound({ name, }: { readonly name: string },): FixtureRound {
  return {
    name,
    branch: `feat/${name}`,
    runs: [{
      number: 1,
      error: SERVER_ERROR,
      writtenSecondsAgo: SECONDS_PER_MINUTE,
    },],
  };
}

await describe({
  name: '',
  children: [
    //region The rule, before the command that applies it

    describe({
      name: providerErrorKindOf.name,
      children: [
        it({
          name: 'reads the pool finding every member held at once',
          fn: async () => {
            expect(providerErrorKindOf({ modelError: HELD_ERROR, },),).toEqual({ kind: 'held', },);
          },
        },),
        it({
          name: 'reads a member\'s 429, which says the pools were full',
          fn: async () => {
            expect(providerErrorKindOf({ modelError: FLEX_LIMIT_ERROR, },),).toEqual({ kind: 'full', },);
          },
        },),
        it({
          name: 'reads each of the providers\' two sentences, inside an error short enough to be that sentence',
          fn: async () => {
            expect(providerErrorKindOf({ modelError: REQUEST_FAILED_ERROR, },),).toEqual({ kind: 'failed', },);
            expect(providerErrorKindOf({ modelError: STALLED_ERROR, },),).toEqual({ kind: 'stalled', },);
          },
        },),
        it({
          name: 'reads a status beginning 5 as the provider\'s server error',
          fn: async () => {
            expect(providerErrorKindOf({ modelError: SERVER_ERROR, },),).toEqual({ kind: 'server-error', },);
          },
        },),
        it({
          name: 'names nothing for an error that is no provider\'s, and nothing for a long error that quotes one of the sentences',
          fn: async () => {
            expect(providerErrorKindOf({ modelError: 'Error: the tool crashed', },),).toEqual({},);
            expect(providerErrorKindOf({ modelError: '', },),).toEqual({},);
            /**
             A provider's sentence inside an error long enough to say something else as well.
             */
            const long = `OpenAI API error: ${REQUEST_FAILED_ERROR} while the round read forty files and then the provider closed the stream`;
            expect(long.length,).toBeGreaterThanOrEqual(80,);
            expect(providerErrorKindOf({ modelError: long, },),).toEqual({},);
          },
        },),
      ],
    },),
    describe({
      name: endedByAPoolCut.name,
      children: [
        it({
          name: 'counts the pool\'s own refusals, wherever they stand in the error',
          fn: async () => {
            expect(endedByAPoolCut({ modelError: HELD_ERROR, },),).toBe(true,);
            expect(endedByAPoolCut({ modelError: 'There is no eligible flex member: qwen is held', },),).toBe(true,);
            expect(endedByAPoolCut({ modelError: FLEX_LIMIT_ERROR, },),).toBe(true,);
            expect(endedByAPoolCut({ modelError: 'the pool said no eligible writer-pool member at all', },),).toBe(true,);
          },
        },),
        it({
          name: 'counts no provider\'s own error as a cut',
          fn: async () => {
            expect(endedByAPoolCut({ modelError: SERVER_ERROR, },),).toBe(false,);
            expect(endedByAPoolCut({ modelError: STALLED_ERROR, },),).toBe(false,);
            expect(endedByAPoolCut({ modelError: '', },),).toBe(false,);
          },
        },),
      ],
    },),
    describe({
      name: leftForAPerson.name,
      children: [
        it({
          name: 'leaves a round at its fourth end for a person, and names one at its third',
          fn: async () => {
            expect(leftForAPerson({ endsThatWereNoPoolCut: ENDS_LEFT_FOR_A_PERSON - 1, },),).toBe(false,);
            expect(leftForAPerson({ endsThatWereNoPoolCut: ENDS_LEFT_FOR_A_PERSON, },),).toBe(true,);
          },
        },),
      ],
    },),
    describe({
      name: whyOf.name,
      children: [
        it({
          name: 'gives each kind its own sentence, and quotes a server error\'s head',
          fn: async () => {
            expect(whyOf({
              kind: 'held',
              modelError: HELD_ERROR,
            },),).toContain('was held at the same moment',);
            expect(whyOf({
              kind: 'full',
              modelError: FLEX_LIMIT_ERROR,
            },),).toContain('were full, and stayed full',);
            expect(whyOf({
              kind: 'failed',
              modelError: REQUEST_FAILED_ERROR,
            },),).toContain('the completion request failed',);
            expect(whyOf({
              kind: 'stalled',
              modelError: STALLED_ERROR,
            },),).toContain('did not begin responding in time',);
            expect(whyOf({
              kind: 'server-error',
              modelError: SERVER_ERROR,
            },),).toContain('(`500 Internal Server Error`)',);
          },
        },),
      ],
    },),
    describe({
      name: runOf.name,
      children: [
        it({
          name: 'reads a round\'s name and its run number, and nothing for an entry that is no run folder',
          fn: async () => {
            expect(runOf({ entry: 'a-round-2', },),).toEqual({
              name: 'a-round',
              number: 2,
            },);
            expect(runOf({ entry: 'a-round', },),).toEqual({},);
            expect(runOf({ entry: 'a-round-', },),).toEqual({},);
            expect(runOf({ entry: 'a-round-two', },),).toEqual({},);
          },
        },),
      ],
    },),
    describe({
      name: localMomentOf.name,
      children: [
        it({
          name: 'writes a moment as a day, a clock time, a stamp and an offset',
          fn: async () => {
            /**
             One moment, in the zone this machine keeps.
             */
            const moment = localMomentOf({ milliseconds: 1_765_000_000_000, },);
            expect(moment.day.split('-',),).toHaveLength(3,);
            /**
             The day without its separators, which are the digits a date is checked by.
             */
            const dayDigits = moment.day.replaceAll('-', '',);
            const dayIsDigits = isAllDigits(dayDigits,);
            expect(dayIsDigits,).toBe(true,);
            expect(moment.clock.length,).toBe('HH:MM'.length,);
            expect(moment.clock.charAt(2,),).toBe(':',);
            /**
             The clock time without its separator.
             */
            const clockDigits = moment.clock.replaceAll(':', '',);
            const clockIsDigits = isAllDigits(clockDigits,);
            expect(clockIsDigits,).toBe(true,);
            expect(moment.stamp.length,).toBe('HHMMSS'.length,);
            const stampIsDigits = isAllDigits(moment.stamp,);
            expect(stampIsDigits,).toBe(true,);
            const offsetLeadsWithASign = isASign(moment.offset.charAt(0,),);
            expect(offsetLeadsWithASign,).toBe(true,);
            expect(moment.offset.charAt(3,),).toBe(':',);
            expect(moment.offset.length,).toBe('+HH:MM'.length,);
            /**
             The clock time's four digits, which the stamp begins with.
             */
            const clockFour = moment.clock.slice(0, 2,);
            const clockMinutes = moment.clock.slice(3,);
            expect(`${clockFour}${clockMinutes}`,).toBe(moment.stamp.slice(0, 4,),);
          },
        },),
      ],
    },),

    //endregion The rule, before the command that applies it

    //region The command, as a program

    describe({
      name: 'resume-every-round-a-provider-error-ended',
      children: [
        it({
          name: 'names the round a server error ended and prints the batch list it wrote',
          fn: async () => {
            await using folder = await makeFolder({
              rounds: [{
                ...aRound({ name: 'a-round', },),
                uncommitted: [' M a-file.ts', '?? b-file.ts',],
              },],
            },);
            /**
             What the command answered.
             */
            const asked = await runTheCommand({ folder, },);
            expect(asked.status,).toBe(0,);
            /**
             The lines it printed.
             */
            const lines = linesOf({ stdout: asked.stdout, },);
            expect(lines[0]?.startsWith('resumes: a-round | ended ',),).toBe(true,);
            expect(lines[0]?.endsWith(' | run 1 | uncommitted 2',),).toBe(true,);
            expect(lines[1]?.startsWith('BATCH rounds-resumed-at-',),).toBe(true,);
            expect(lines[1]?.endsWith('-after-a-members-server-errors',),).toBe(true,);
          },
        },),
        it({
          name: 'says in one line that a pass named no round',
          fn: async () => {
            await using folder = await makeFolder({
              rounds: [{
                name: 'old-round',
                branch: 'feat/old-round',
                runs: [{
                  number: 1,
                  error: SERVER_ERROR,
                  writtenSecondsAgo: (6 * SECONDS_PER_HOUR) + SECONDS_PER_MINUTE,
                },],
              },],
            },);
            /**
             What the command answered.
             */
            const asked = await runTheCommand({ folder, },);
            expect(asked.status,).toBe(0,);
            expect(linesOf({ stdout: asked.stdout, },),).toEqual(['nothing to resume',],);
          },
        },),
        it({
          name: 'names a round whose newest run ended a minute ago, and names nobody a run that ended six hours and a minute ago',
          fn: async () => {
            await using folder = await makeFolder({
              rounds: [
                {
                  name: 'old-round',
                  branch: 'feat/old-round',
                  runs: [{
                    number: 1,
                    error: SERVER_ERROR,
                    writtenSecondsAgo: (6 * SECONDS_PER_HOUR) + SECONDS_PER_MINUTE,
                  },],
                },
                aRound({ name: 'recent-round', },),
              ],
            },);
            /**
             What the command answered.
             */
            const asked = await runTheCommand({ folder, },);
            /**
             The lines it printed.
             */
            const lines = linesOf({ stdout: asked.stdout, },);
            expect(lines.filter(function namesOld(line,) {
              return line.includes('old-round',);
            },),).toEqual([],);
            expect(lines.filter(function namesRecent(line,) {
              return line.startsWith('resumes: recent-round ',);
            },),).toHaveLength(1,);
          },
        },),
        it({
          name: 'leaves a round at its fourth end for a person with one line, and names one whose ends were all the pool\'s cuts',
          fn: async () => {
            await using folder = await makeFolder({
              rounds: [
                {
                  name: 'fourth-end',
                  branch: 'feat/fourth-end',
                  runs: [1, 2, 3, 4,].map(function runNumberOf(number,) {
                    return {
                      number,
                      error: SERVER_ERROR,
                      writtenSecondsAgo: (SECONDS_PER_MINUTE * (5 - number)),
                    };
                  },),
                },
                {
                  name: 'fourth-cut',
                  branch: 'feat/fourth-cut',
                  runs: [1, 2, 3, 4,].map(function runNumberOf(number,) {
                    return {
                      number,
                      error: HELD_ERROR,
                      writtenSecondsAgo: (SECONDS_PER_MINUTE * (5 - number)),
                    };
                  },),
                },
              ],
            },);
            /**
             What the command answered.
             */
            const asked = await runTheCommand({ folder, },);
            /**
             The lines it printed.
             */
            const lines = linesOf({ stdout: asked.stdout, },);
            expect(lines,).toContain(`left for a person, ended ${String(ENDS_LEFT_FOR_A_PERSON,)} times: fourth-end`,);
            expect(lines.filter(function namesIt(line,) {
              return line.startsWith('resumes: fourth-end ',);
            },),).toEqual([],);
            expect(lines.filter(function namesIt(line,) {
              return line.startsWith('resumes: fourth-cut ',);
            },),).toHaveLength(1,);
          },
        },),
        it({
          name: 'names nobody whose unit the service manager says is active',
          fn: async () => {
            await using folder = await makeFolder({
              rounds: [
                {
                  ...aRound({ name: 'running-round', },),
                  running: true,
                },
                aRound({ name: 'ended-round', },),
              ],
            },);
            /**
             What the command answered.
             */
            const asked = await runTheCommand({ folder, },);
            /**
             The lines it printed.
             */
            const lines = linesOf({ stdout: asked.stdout, },);
            expect(lines.filter(function namesIt(line,) {
              return line.includes('running-round',);
            },),).toEqual([],);
            expect(lines.filter(function namesIt(line,) {
              return line.startsWith('resumes: ended-round ',);
            },),).toHaveLength(1,);
          },
        },),
        it({
          name: 'names nobody whose branch is merged and which holds nothing since, and names one that holds a commit or a change',
          fn: async () => {
            await using folder = await makeFolder({
              rounds: [
                {
                  ...aRound({ name: 'merged-round', },),
                  merged: {
                    merge: 'abc1234',
                    beyond: 0,
                  },
                },
                {
                  ...aRound({ name: 'merged-with-a-commit', },),
                  merged: {
                    merge: 'abc1234',
                    beyond: 1,
                  },
                },
                {
                  ...aRound({ name: 'merged-with-work', },),
                  merged: {
                    merge: 'abc1234',
                    beyond: 0,
                  },
                  uncommitted: [' M a-file.ts',],
                },
              ],
            },);
            /**
             What the command answered.
             */
            const asked = await runTheCommand({ folder, },);
            /**
             The lines it printed.
             */
            const lines = linesOf({ stdout: asked.stdout, },);
            expect(lines,).toContain('merged already, nothing since: merged-round (abc1234)',);
            expect(lines.filter(function namesIt(line,) {
              return line.startsWith('resumes: merged-round ',);
            },),).toEqual([],);
            expect(lines.filter(function namesIt(line,) {
              return line.startsWith('resumes: merged-with-a-commit ',);
            },),).toHaveLength(1,);
            expect(lines.filter(function namesIt(line,) {
              return line.startsWith('resumes: merged-with-work ',);
            },),).toHaveLength(1,);
          },
        },),
        it({
          name: 'writes a batch list that names each round\'s own session and the prompt it wrote',
          fn: async () => {
            await using folder = await makeFolder({ rounds: [aRound({ name: 'a-round', },),],},);
            /**
             What the command answered.
             */
            const asked = await runTheCommand({ folder, },);
            /**
             The lines it printed.
             */
            const lines = linesOf({ stdout: asked.stdout, },);
            /**
             The entries of the list it wrote.
             */
            const entries = await batchListWritten({
              folder,
              batch: batchNameIn({ lines, },),
            },);
            expect(entries,).toHaveLength(1,);
            expect(entries[0]?.name,).toBe('a-round',);
            expect(entries[0]?.sessionOf,).toBe('a-round-1',);
            expect(entries[0]?.prompt,).toBe('a-round-resume-2-after-a-members-server-errors-prompt.md',);
            /**
             The prompt that entry names.
             */
            const prompt = await readFile(
              join(
                folder.runs,
                entries[0]?.prompt ?? '',
              ),
              'utf8',
            );
            expect(prompt,).toContain('because one of the model providers answered a server error eight times in a row (`500 Internal Server Error`)',);
            expect(prompt,).toContain('This session, your worktree and your branch are as you left them',);
          },
        },),
        it({
          name: 'reads a run folder with neither a summary nor a feed as no run, so the round it belongs to is still named',
          fn: async () => {
            await using folder = await makeFolder({
              rounds: [aRound({ name: 'refused-start', },),],
              withoutARun: [
                {
                  folder: 'refused-start-2',
                  feed: 'none',
                },
                {
                  folder: 'refused-start-3',
                  feed: 'empty',
                },
              ],
            },);
            /**
             What the command answered.
             */
            const asked = await runTheCommand({ folder, },);
            /**
             The lines it printed.
             */
            const lines = linesOf({ stdout: asked.stdout, },);
            expect(lines.filter(function namesIt(line,) {
              return line.startsWith('resumes: refused-start ',);
            },),).toHaveLength(1,);
            expect(lines[0],).toContain('| run 1 |',);
          },
        },),
        it({
          name: 'names nobody whose unit\'s state cannot be read, and says so in one line',
          fn: async () => {
            await using folder = await makeFolder({
              rounds: [{
                ...aRound({ name: 'unclear-round', },),
                stateUnreadable: true,
              },],
            },);
            /**
             What the command answered.
             */
            const asked = await runTheCommand({ folder, },);
            /**
             The lines it printed.
             */
            const lines = linesOf({ stdout: asked.stdout, },);
            expect(lines[0],).toContain('its unit\'s state could not be read, so it is not resumed: unclear-round',);
            expect(lines.filter(function namesIt(line,) {
              return line.startsWith('resumes: ',);
            },),).toEqual([],);
            // A pass that names no round says so in a line of its own, which stands beside the line about a round it could not read.
            expect(lines.at(-1,),).toBe('nothing to resume',);
          },
        },),
        it({
          name: 'says in one line that no batch list names the round, and names nobody',
          fn: async () => {
            await using folder = await makeFolder({
              rounds: [{
                ...aRound({ name: 'unlisted-round', },),
                listed: false,
              },],
            },);
            /**
             What the command answered.
             */
            const asked = await runTheCommand({ folder, },);
            /**
             The lines it printed.
             */
            const lines = linesOf({ stdout: asked.stdout, },);
            expect(lines,).toContain('no batch entry found for unlisted-round',);
            expect(lines.filter(function namesIt(line,) {
              return line.startsWith('resumes: ',);
            },),).toEqual([],);
          },
        },),
        it({
          name: 'names a round whose worktree was removed but whose branch stands, and says in one line that a round left with neither is not named',
          fn: async () => {
            await using folder = await makeFolder({
              rounds: [
                {
                  ...aRound({ name: 'worktree-gone', },),
                  worktree: false,
                },
                {
                  ...aRound({ name: 'nothing-left', },),
                  worktree: false,
                  branchExists: false,
                },
              ],
            },);
            /**
             What the command answered.
             */
            const asked = await runTheCommand({ folder, },);
            /**
             The lines it printed.
             */
            const lines = linesOf({ stdout: asked.stdout, },);
            expect(lines,).toContain('no worktree and no branch for nothing-left',);
            expect(lines.filter(function namesIt(line,) {
              return line.startsWith('resumes: worktree-gone ',);
            },),).toHaveLength(1,);
            /**
             The entries of the list it wrote.
             */
            const entries = await batchListWritten({
              folder,
              batch: batchNameIn({ lines, },),
            },);
            expect(entries.map(function nameOf(entry,) {
              return entry.name;
            },),).toEqual(['worktree-gone',],);
            expect(await readFile(
              join(
                folder.runs,
                entries[0]?.prompt ?? '',
              ),
              'utf8',
            ),).toContain('Your worktree was removed after your run ended',);
          },
        },),
        it({
          name: 'says nothing about a round whose newest run ended on an error that is none of the five',
          fn: async () => {
            await using folder = await makeFolder({
              rounds: [{
                name: 'other-error',
                branch: 'feat/other-error',
                runs: [{
                  number: 1,
                  error: 'Error: the tool crashed',
                  writtenSecondsAgo: SECONDS_PER_MINUTE,
                },],
              },],
            },);
            /**
             What the command answered.
             */
            const asked = await runTheCommand({ folder, },);
            expect(linesOf({ stdout: asked.stdout, },),).toEqual(['nothing to resume',],);
          },
        },),
        it({
          name: 'prints its usage line when the caller asks for it',
          fn: async () => {
            await using folder = await makeFolder({},);
            /**
             What the command answered.
             */
            const asked = await runTheCommand({
              folder,
              words: ['--help',],
            },);
            expect(asked.status,).toBe(0,);
            expect(asked.stdout,).toContain('Usage: resume-every-round-a-provider-error-ended',);
          },
        },),

        //endregion The command, as a program
      ],
    },),
  ],
},);
