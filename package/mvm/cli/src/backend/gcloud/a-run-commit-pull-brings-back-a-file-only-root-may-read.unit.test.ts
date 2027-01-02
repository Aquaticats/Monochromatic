/**
 Files a Google Cloud `run-commit --pull` brings back from below the guest's
 `/root`, through the built `mvm`, against the stand-in `gcloud` and a pretend
 guest (`./fixture.gcloud-guest-files.ts`). The stand-ins model Google Cloud and
 its guest; nothing here is a claim about what the real ones do.
 */

import { randomBytes, } from 'node:crypto';
import {
  readFile,
} from 'node:fs/promises';
import { join, } from 'node:path';

import {
  describe,
  expect,
} from '@monochromatic-dev/test-harness-core/ts';

import {
  RUN_COMMIT_MACHINE_GONE_EXIT_STATUS,
  RUN_COMMIT_METRICS_PATH,
  RUN_COMMIT_REPOSITORY_DIR,
  SPOT_MACHINE_LOG_DIR_ENV,
  SPOT_MACHINE_LOG_FILE_NAME,
} from '../../../dist/final/node/index.mjs';
import {
  createSandbox,
  runCli,
} from '../../fixture.cli-harness.ts';
import { it, } from '../../fixture.test-limits.ts';
import {
  ENDED_RUN_NAME,
  endedRunOffers,
  prepareEndedRun,
} from './fixture.gcloud-ended-run.ts';
import {
  prepareStandInGuest,
  temporaryEntriesOtherThanRunnerFolders,
} from './fixture.gcloud-guest-files.ts';
import {
  gcloudCalls,
  readGcloudWorld,
  type GcloudWorld,
} from './fixture.gcloud-world.ts';

/**
 Size of the file the runs of issue 7303 could not bring back, as `ls -l`
 printed it in their log.
 */
const LARGE_FILE_BYTES = 27_133_152;

/**
 Every value a byte can have, so a copy that reads bytes as text shows.
 */
const EVERY_BYTE: Buffer = Buffer.from(Array.from(
  { length: 256, },
  function byteAt(_unused, index,) {
    return index;
  },
),);

/**
 Project id of the stand-in, which no message may hold whole.
 */
const PROJECT = 'blue-example-project';

/**
 One run of `run-commit` that pulls the named files out of a pretend guest.

 @param pull - paths named after `--pull`, relative to the guest's checkout

 @param files - contents of the guest's files by name

 @param links - targets of the guest's symbolic links by name

 @param programs - shell lines of programs the guest has in place of the host's

 @param world - what else the stand-in does

 @returns what the run answered and left behind
 */
async function pulledFrom({
  again = false,
  command = ['true',],
  env = {},
  pull,
  files = {},
  links = {},
  programs = {},
  world = {},
}: {
  readonly again?: boolean;
  readonly command?: readonly string[];
  readonly env?: Readonly<Record<string, string>>;
  readonly pull: readonly string[];
  readonly files?: Readonly<Record<string, Uint8Array>>;
  readonly links?: Readonly<Record<string, string>>;
  readonly programs?: Readonly<Record<string, string>>;
  readonly world?: GcloudWorld;
},) {
  /**
   Folders of this case.
   */
  const sandbox = await createSandbox({},);
  /**
   Guest holding the files.
   */
  const guest = await prepareStandInGuest({
    files,
    folder: join(
      sandbox.state,
      'guest',
    ),
    links,
    programs,
    repository: RUN_COMMIT_REPOSITORY_DIR,
  },);
  /**
   Checkout and stand-in world of the run.
   */
  const prepared = await prepareEndedRun({
    sandbox,
    world: {
      ...endedRunOffers(),
      guestFolder: guest.folder,
      project: PROJECT,
      ...world,
    },
  },);
  /**
   Folder the run writes its spot-machine log to.
   */
  const logDir = join(
    sandbox.home,
    'spot-log',
  );
  /**
   What the run answered.
   */
  const result = await runCli({
    args: [
      'run-commit',
      ...(again ? ['--again-when-taken-away',] : []),
      '--name',
      ENDED_RUN_NAME,
      ...pull.flatMap(function named(path,) {
        return [
          '--pull',
          path,
        ];
      },),
      '--',
      ...command,
    ],
    backendWords: [
      '--backend',
      'gcloud',
    ],
    cwd: prepared.work,
    env: {
      ...prepared.env,
      [SPOT_MACHINE_LOG_DIR_ENV]: logDir,
      ...env,
    },
    sandbox,
  },);
  /**
   Every `gcloud` call of the run, as one line each, oldest first.
   */
  const calls = (await gcloudCalls({ state: prepared.state, },)).map(function line(words,) {
    return words.join(' ',);
  },);
  return {
    calls,
    guest,
    result,
    state: prepared.state,
    work: prepared.work,
    async logLines(): Promise<readonly Record<string, unknown>[]> {
      try {
        return (await readFile(
          join(
            logDir,
            SPOT_MACHINE_LOG_FILE_NAME,
          ),
          'utf8',
        )).split('\n',)
          .filter(function nonEmpty(line,) {
            return line !== '';
          },)
          .map(function parsed(line,): Record<string, unknown> {
            return JSON.parse(line,) as Record<string, unknown>;
          },);
      }
      catch (error: unknown) {
        if (Error.isError(error,) && ('code' in error)
          && (error.code === 'ENOENT'))
          return [];
        throw error;
      }
    },
    async [Symbol.asyncDispose](): Promise<void> {
      // The closed folder opens before the case's folders are removed.
      await guest[Symbol.asyncDispose]();
      await sandbox[Symbol.asyncDispose]();
    },
  };
}

/**
 Whether a value names one run-commit machine of the named run: mvm's prefix,
 the run name, a hyphen and hexadecimal digits.

 @param machineName - machine name under test

 @param runName - run name the machine belongs to

 @returns whether it is that run's machine name
 */
function isRunMachineName(
  machineName: unknown,
  runName: string,
): boolean {
  /**
   Prefix every machine of this run carries.
   */
  const prefix = `mvm-${runName}-`;
  if ((typeof machineName) !== 'string')
    return false;
  if (!machineName.startsWith(prefix,))
    return false;
  /**
   Random hexadecimal suffix after the run name.
   */
  const suffix = machineName.slice(prefix.length,);
  return (suffix !== '')
    && (suffix.split('',)
      .every(function hexDigit(c,) {
        return '0123456789abcdef'.includes(c,);
      },));
}

/**
 Position of the first call holding the text, or -1 when none does.

 @param calls - every call of a run

 @param text - what the call holds

 @returns its position
 */
function positionOf({
  calls,
  text,
}: {
  readonly calls: readonly string[];
  readonly text: string;
},): number {
  return calls.findIndex(function holds(call,) {
    return call.includes(text,);
  },);
}

await describe({
  name: 'a gcloud run-commit --pull of a file below the guest\'s /root',
  children: [
    it({
      name: 'brings back a small and a large file the login account may not read, and removes its copies',
      fn: async () => {
        const large = randomBytes(LARGE_FILE_BYTES,);
        const pulled = [
          'small.bin',
          'large.bin',
        ];
        await using run = await pulledFrom({
          files: {
            'large.bin': large,
            'small.bin': EVERY_BYTE,
          },
          pull: pulled,
        },);
        expect(run.result.exitCode,).toBe(0,);
        expect((await readFile(join(
          run.work,
          'small.bin',
        ),)).equals(EVERY_BYTE,),).toBe(true,);
        expect((await readFile(join(
          run.work,
          'large.bin',
        ),)).equals(large,),).toBe(true,);
        const copies = run.calls.filter(function isCopy(call,) {
          return call.startsWith('compute scp ',);
        },);
        // One copy for each file the caller named, and one for the guest metrics
        // file the run report pulls while the machine stands.
        expect(copies,).toHaveLength(pulled.length + 1,);
        expect(positionOf({
          calls: run.calls,
          text: RUN_COMMIT_METRICS_PATH,
        },),).toBeGreaterThanOrEqual(0,);
        for (const copy of copies) {
          expect(copy,).not.toContain(`:${RUN_COMMIT_REPOSITORY_DIR}`,);
        }
        // The second way was not needed.
        expect(positionOf({
          calls: run.calls,
          text: '\'base64\'',
        },),).toBe(-1,);
        expect(await temporaryEntriesOtherThanRunnerFolders(run.guest.temporary,),).toEqual([],);
      },
    },),
    it({
      name: 'reads the file as root over SSH when scp cannot fetch the copy',
      fn: async () => {
        const large = randomBytes(LARGE_FILE_BYTES,);
        await using run = await pulledFrom({
          files: { 'large.bin': large, },
          pull: ['large.bin',],
          world: { scpFails: 'scp: Connection closed', },
        },);
        expect(run.result.exitCode,).toBe(0,);
        expect((await readFile(join(
          run.work,
          'large.bin',
        ),)).equals(large,),).toBe(true,);
        expect(run.result.stderr,).toContain('root reads it over SSH',);
        expect(run.result.stderr,).toContain('scp: Connection closed',);
        expect(await temporaryEntriesOtherThanRunnerFolders(run.guest.temporary,),).toEqual([],);
      },
    },),
    it({
      name: 'says what stands at the path after both ways, before the machine is destroyed',
      fn: async () => {
        await using run = await pulledFrom({ pull: ['nothing at all.txt',], },);
        expect(run.result.exitCode,).toBe(1,);
        expect(run.result.stderr,).toContain('failed in both ways',);
        expect(run.result.stderr,).toContain('What stands at that path on the machine:',);
        // The words of `namei`, which prints them for the last step of the path.
        expect(run.result.stderr,).toContain('nothing at all.txt - No such file or directory',);
        const copiedByRoot = positionOf({
          calls: run.calls,
          text: 'mktemp',
        },);
        const readOverSsh = positionOf({
          calls: run.calls,
          text: '\'base64\'',
        },);
        const lookedAt = positionOf({
          calls: run.calls,
          text: 'namei',
        },);
        const destroyed = positionOf({
          calls: run.calls,
          text: 'compute instances delete',
        },);
        expect(copiedByRoot,).toBeGreaterThanOrEqual(0,);
        expect(readOverSsh,).toBeGreaterThan(copiedByRoot,);
        expect(lookedAt,).toBeGreaterThan(readOverSsh,);
        expect(destroyed,).toBeGreaterThan(lookedAt,);
        expect(await temporaryEntriesOtherThanRunnerFolders(run.guest.temporary,),).toEqual([],);
        expect((await readGcloudWorld({ state: run.state, },)).instances ?? [],).toEqual([],);
      },
    },),
    it({
      name: 'shows the file that stands there when neither way brings it, with the project id shortened',
      fn: async () => {
        // Words of a program that failed and named the project, as a `gcloud` troubleshooting line does.
        const fails = `printf '%s\\n' "$0 failed for --project=${PROJECT}" >&2; exit 1`;
        await using run = await pulledFrom({
          files: { 'small.bin': EVERY_BYTE, },
          programs: {
            base64: fails,
            install: fails,
          },
          pull: ['small.bin',],
        },);
        expect(run.result.exitCode,).toBe(1,);
        expect(run.result.stderr,).toContain('install failed for --project=bl...',);
        expect(run.result.stderr,).toContain('base64 failed for --project=bl...',);
        expect(run.result.stderr,).not.toContain(PROJECT,);
        // `ls -l` prints the entry's size.
        expect(run.result.stderr,).toContain(` ${String(EVERY_BYTE.length,)} `,);
        expect(run.result.stderr,).toContain('-rw-',);
        expect(await temporaryEntriesOtherThanRunnerFolders(run.guest.temporary,),).toEqual([],);
      },
    },),
    it({
      name: 'brings the file back and says so when its copy on the machine cannot be removed',
      fn: async () => {
        await using run = await pulledFrom({
          files: { 'small.bin': EVERY_BYTE, },
          programs: { rm: 'exit 1', },
          pull: ['small.bin',],
        },);
        expect(run.result.exitCode,).toBe(0,);
        expect((await readFile(join(
          run.work,
          'small.bin',
        ),)).equals(EVERY_BYTE,),).toBe(true,);
        expect(run.result.stderr,).toContain('was not removed',);
      },
    },),
    it({
      name: 'shortens the project id in what the machine says stands there',
      fn: async () => {
        await using run = await pulledFrom({
          links: { 'link.txt': `${PROJECT}-gone`, },
          pull: ['link.txt',],
        },);
        expect(run.result.exitCode,).toBe(1,);
        expect(run.result.stderr,).toContain('link.txt -> bl...-gone',);
        expect(run.result.stderr,).not.toContain(PROJECT,);
      },
    },),
    ...[
      {
        way: 'scp',
        world: {},
      },
      {
        way: 'SSH',
        world: { scpFails: 'scp: Connection closed', },
      },
    ].map(function caseOf({
      way,
      world,
    },) {
      return it({
        name: `takes a file name a shell would read otherwise as a name, over ${way}`,
        fn: async () => {
          const name = 'a "b" \'c\' $(touch ran) ; `touch ran`\nd.bin';
          await using run = await pulledFrom({
            files: { [name]: EVERY_BYTE, },
            pull: [name,],
            world,
          },);
          expect(run.result.exitCode,).toBe(0,);
          expect((await readFile(join(
            run.work,
            name,
          ),)).equals(EVERY_BYTE,),).toBe(true,);
          /**
           Whether the second way was asked, which only a failed `scp` does.
           */
          const askedOverSsh = positionOf({
            calls: run.calls,
            text: '\'base64\'',
          },) >= 0;
          expect(askedOverSsh,).toBe(way === 'SSH',);
          expect(await temporaryEntriesOtherThanRunnerFolders(run.guest.temporary,),).toEqual([],);
        },
      },);
    },),
    it({
      name: 'says the machine is gone and ends 121 when Google took it back after the command and before the pull',
      fn: async () => {
        await using run = await pulledFrom({
          files: { 'small.bin': EVERY_BYTE, },
          pull: ['small.bin',],
          world: { guestVanishesAfterCommand: true, },
        },);
        expect(run.result.exitCode,).toBe(RUN_COMMIT_MACHINE_GONE_EXIT_STATUS,);
        expect(run.result.stderr,).toContain('mvm: the spot machine mvm-',);
        expect(run.result.stderr,).toContain('on gcloud was taken back by Google',);
        expect(run.result.stderr,).not.toContain('failed in both ways',);
        expect(run.result.stderr,).not.toContain('Check that the command writes a file at this path',);
      },
    },),
    it({
      name: 'says the failed command\'s status too and ends 121 when its machine is gone before the pull',
      fn: async () => {
        await using run = await pulledFrom({
          command: [
            'sh',
            '-c',
            'exit 7',
          ],
          files: { 'small.bin': EVERY_BYTE, },
          pull: ['small.bin',],
          world: { guestVanishesAfterCommand: true, },
        },);
        expect(run.result.exitCode,).toBe(RUN_COMMIT_MACHINE_GONE_EXIT_STATUS,);
        expect(run.result.stderr,).toContain('the command ended with status 7',);
        expect(run.result.stderr,).toContain('on gcloud was taken back by Google',);
        expect(run.result.stderr,).not.toContain('Check that the command writes a file at this path',);
      },
    },),
    it({
      name: 'runs again on a new machine when Google took the first one back before the pull and --again-when-taken-away is given',
      fn: async () => {
        await using run = await pulledFrom({
          again: true,
          files: { 'small.bin': EVERY_BYTE, },
          pull: ['small.bin',],
          world: { guestVanishesAfterCommand: true, },
        },);
        expect(run.result.exitCode,).toBe(0,);
        expect((await readFile(join(
          run.work,
          'small.bin',
        ),)).equals(EVERY_BYTE,),).toBe(true,);
        expect(run.result.stderr,).toContain('on the gcloud provider was taken away after',);
        expect(run.result.stderr,).toContain('running the command again on mvm-',);
        expect(run.calls.filter(function isCreate(call,) {
          return call.startsWith('compute instances create ',);
        },),).toHaveLength(2,);
        const lines = await run.logLines();
        const taken = lines.filter(function isTaken(line,) {
          return line.end === 'taken-away';
        },);
        expect(taken,).toHaveLength(1,);
        expect(taken[0],).toMatchObject({
          end: 'taken-away',
          provider: 'gcloud',
          reason: 'spot-taken-back',
        },);
        expect(isRunMachineName(
          taken[0]?.machineName,
          ENDED_RUN_NAME,
        ),).toBe(true,);
      },
    },),
    it({
      name: 'writes a kept line and does not start again when Google recorded the machine deleted by somebody',
      fn: async () => {
        await using run = await pulledFrom({
          again: true,
          files: { 'small.bin': EVERY_BYTE, },
          pull: ['small.bin',],
          world: {
            guestVanishesAfterCommand: true,
            vanishOperationType: 'delete',
          },
        },);
        expect(run.result.exitCode,).toBe(RUN_COMMIT_MACHINE_GONE_EXIT_STATUS,);
        expect(run.result.stderr,).toContain('is gone because Google recorded that the machine was deleted',);
        expect(run.calls.filter(function isCreate(call,) {
          return call.startsWith('compute instances create ',);
        },),).toHaveLength(1,);
        const lines = await run.logLines();
        expect(lines,).toHaveLength(1,);
        expect(lines[0],).toMatchObject({
          end: 'kept',
          provider: 'gcloud',
        },);
        expect(isRunMachineName(
          lines[0]?.machineName,
          ENDED_RUN_NAME,
        ),).toBe(true,);
        expect(lines[0]?.reason,).toBeUndefined();
      },
    },),
    it({
      name: 'starts again and writes the spot machine as taken away without a reason when the operation question fails',
      fn: async () => {
        await using run = await pulledFrom({
          again: true,
          files: { 'small.bin': EVERY_BYTE, },
          pull: ['small.bin',],
          world: {
            guestVanishesAfterCommand: true,
            operationsFails: 'permission denied',
            vanishOperationType: 'none',
          },
        },);
        expect(run.result.exitCode,).toBe(0,);
        expect(run.result.stderr,).toContain('is gone and no reason is known',);
        expect(run.calls.filter(function isCreate(call,) {
          return call.startsWith('compute instances create ',);
        },),).toHaveLength(2,);
        const lines = await run.logLines();
        expect(lines,).toHaveLength(2,);
        const taken = lines.filter(function isTaken(line,) {
          return line.end === 'taken-away';
        },);
        expect(taken,).toHaveLength(1,);
        expect(taken[0],).toMatchObject({
          end: 'taken-away',
          provider: 'gcloud',
          reason: 'unknown',
        },);
        expect(lines.filter(function isKept(line,) {
          return line.end === 'kept';
        },),).toHaveLength(1,);
      },
    },),
    it({
      name: 'waits for a late Google preemption operation and logs it as taken away',
      fn: async () => {
        await using run = await pulledFrom({
          again: true,
          env: {
            MVM_GCLOUD_ANSWER_PAUSE_MS: '1',
            MVM_GCLOUD_GONE_OPERATION_WAIT_MS: '3000',
          },
          files: { 'small.bin': EVERY_BYTE, },
          pull: ['small.bin',],
          world: {
            guestVanishesAfterCommand: true,
            operationListingsBeforeGoneOperation: 1,
            vanishOperationType: 'preempted',
          },
        },);
        expect(run.result.exitCode,).toBe(0,);
        expect(run.result.stderr,).toContain('on the gcloud provider was taken away after',);
        expect(run.calls.filter(function isCreate(call,) {
          return call.startsWith('compute instances create ',);
        },),).toHaveLength(2,);
        const lines = await run.logLines();
        const taken = lines.filter(function isTaken(line,) {
          return line.end === 'taken-away';
        },);
        expect(taken,).toHaveLength(1,);
        expect(taken[0],).toMatchObject({
          end: 'taken-away',
          provider: 'gcloud',
          reason: 'spot-taken-back',
        },);
        expect(isRunMachineName(
          taken[0]?.machineName,
          ENDED_RUN_NAME,
        ),).toBe(true,);
        const operationsCalls = run.calls.filter(function isOperations(call,) {
          return call.startsWith('compute operations list ',);
        },);
        expect(operationsCalls.length,).toBeGreaterThanOrEqual(2,);
        expect(operationsCalls.every(function namesMachine(call,) {
          return call.includes(`targetLink:instances/mvm-${ENDED_RUN_NAME}-`,);
        },),).toBe(true,);
      },
    },),
  ],
},);
