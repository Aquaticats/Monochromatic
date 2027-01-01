/**
 Controls for the spot-machine log: each rented spot run leaves one line with
 its provider, ready and end moments, whether the machine was kept to the end
 or taken away and why; a provider is naughty when its newest end was a
 taken-away one within the hour; torn and unknown lines are skipped; the log
 rotates at its bound; and a failed write never changes a run's result.

 @module
 */

import { existsSync, } from 'node:fs';
import {
  mkdir,
  mkdtemp,
  mkdtempDisposable,
  readFile,
  stat,
  truncate,
  writeFile,
} from 'node:fs/promises';
import { join, } from 'node:path';

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';
import { scratchRoot, } from '@monochromatic-dev/test-harness-core/ts/scratch-root.ts';

import { copyGitRepository, } from './fixture.git-repository.ts';

import type {
  RunCommitPort,
} from '../dist/final/node/index.mjs';

//region Disposable home

/**
 Home directory for this test process, set before the package loads, so the
 provider records and spot log resolve under a disposable folder.
 */
const home = await mkdtempDisposable(join(
  scratchRoot(),
  'mvm-spot-machine-log-home-',
),);
process.env.HOME = home.path;
process.env.XDG_CACHE_HOME = join(home.path, 'cache',);

const {
  RUN_COMMIT_MACHINE_GONE_EXIT_STATUS,
  SPOT_MACHINE_LOG_FILE_NAME,
  SPOT_MACHINE_LOG_MAX_BYTES,
  SPOT_MACHINE_LOG_OLDER_FILE_NAME,
  SPOT_PROVIDER_NAUGHTY_WINDOW_MS,
  appendSpotMachineEnd,
  runCommitWithPorts,
  spotProviderVerdictAt,
} = await import('../dist/final/node/index.mjs');

//endregion Disposable home

//region Fixtures

/**
 One moment a made-up run became ready; a boundary input, not a capture.
 */
const READY_AT = new Date(Date.UTC(2_026, 11, 31, 23, 0, 0,),).toISOString();

/**
 One moment Beam took a made-up spot machine back; a boundary input, not a
 capture.
 */
const TAKEN_AT = new Date(Date.UTC(2_026, 11, 31, 23, 5, 51,),).toISOString();

/**
 One later moment a made-up kept machine ended; a boundary input, not a
 capture.
 */
const KEPT_AT = new Date(Date.UTC(2_026, 11, 31, 23, 30, 0,),).toISOString();

/**
 Provider word every made-up line here names.
 */
const PROVIDER = 'beam';

/**
 Builds one fresh folder for a case.

 @returns its path
 */
async function caseFolder(): Promise<string> {
  return await mkdtemp(join(home.path, 'case-',),);
}

/**
 Reads the current log's non-empty lines as parsed JSON values.

 @param dir - folder holding the log

 @returns each line's parsed value
 */
async function currentLines(dir: string,): Promise<unknown[]> {
  /**
   Whole text of the current log.
   */
  const text = await readFile(
    join(
      dir,
      SPOT_MACHINE_LOG_FILE_NAME,
    ),
    'utf8',
  );
  return text.split('\n',)
    .filter(function nonEmpty(line,) {
      return line !== '';
    },)
    .map(function parsed(line,): unknown {
      const value: unknown = JSON.parse(line,);
      return value;
    },);
}

/**
 What streaming one made-up guest command came to.
 */
type MadeUpOutcome =
  | {
    readonly code: number;
    readonly kind: 'exited';
  }
    | {
      readonly code?: number;
      readonly detail: string;
      readonly goneReason?: {
        readonly kind: 'because';
        readonly words: string;
      } |
        {
          readonly kind: 'spot-taken-back';
        } |
        {
          readonly kind: 'unknown';
        };
      readonly kind: 'connection-lost';
    };

/**
 Builds one stand-in port whose machine is marked spot or not, and whose
 command streams the given outcome.

 @param spot - whether the made-up machine is a rented spot machine

 @param outcome - what the made-up command stream answers

 @returns the port
 */
function fakeSpotPort({
  outcome = {
    code: 0,
    kind: 'exited',
  },
  spot = false,
}: {
  readonly outcome?: MadeUpOutcome;
  readonly spot?: boolean;
},): RunCommitPort {
  return {
    claimsGuestPhaseStart: false,
    createMachine: async function createMachine(request,) {
      return {
        provider: PROVIDER,
        providerName: `mvm-${request.name}`,
        sizeLine: 'made-up size line',
        ...(spot ? { rental: 'spot' as const, } : {}),
      };
    },
    createTemplate: async () => {},
    destroyMachine: async () => {},
    fullNameOf: function fullNameOf(name,) {
      return `mvm-${name}`;
    },
    isRecoverableCreateFailure: () => false,
    kind: PROVIDER,
    listTemplates: async () => [],
    mayStillStandSentence: function mayStillStandSentence(name,) {
      return `may still stand: ${name}`;
    },
    pullFile: async () => Buffer.from('',),
    removeTemplate: async () => {},
    streamCommand: async () => 0,
    streamCommandOutcome: async function streamCommandOutcome({ phase, },) {
      if (phase === 'setup') {
        return {
          code: 0,
          kind: 'exited',
        };
      }
      return outcome;
    },
    templateBeforeCommand: true,
    validateName: () => {},
  };
}

/**
 Runs one made-up run-commit through the core in a fresh pushed checkout.

 @param port - stand-in provider port

 @param logDir - folder the spot log lives in

 @returns the core's outcome
 */
async function runOnFakePort({
  logDir,
  port,
}: {
  readonly logDir: string;
  readonly port: RunCommitPort;
},): Promise<Awaited<ReturnType<typeof runCommitWithPorts>>> {
  /**
   Folder holding this case's copied checkout.
   */
  const caseRoot = await caseFolder();
  /**
   Copied pushed checkout the run starts in.
   */
  const { work, } = await copyGitRepository({ root: join(caseRoot, 'git',), },);
  /**
   Previous log folder override, restored after the run.
   */
  const previous = process.env.MVM_SPOT_MACHINE_LOG_DIR;
  process.env.MVM_SPOT_MACHINE_LOG_DIR = logDir;
  using _restore = {
    [Symbol.dispose](): void {
      if (previous === undefined)
        delete process.env.MVM_SPOT_MACHINE_LOG_DIR;
      else
        process.env.MVM_SPOT_MACHINE_LOG_DIR = previous;
    },
  };
  return await runCommitWithPorts({
    args: {
      quietReport: true,
      words: ['true',],
    },
    attemptsFor: () => [{
      create: {},
      port,
      provider: PROVIDER,
    },],
    root: work,
    validateName: () => {},
  },);
}

//endregion Fixtures

await describe({
  name: '',
  concurrency: 1,
  children: [

    describe({
      name: 'spot machine log',
      children: [
        it({
          name: 'appends one JSON line with provider, both moments, kept or taken-away and the reason',
          fn: async () => {
            /**
             This case's log folder.
             */
            const dir = await caseFolder();
            /**
             Taken-away line written first.
             */
            const taken = {
              endedAt: TAKEN_AT,
              end: 'taken-away' as const,
              provider: PROVIDER,
              readyAt: READY_AT,
              reason: 'spot-taken-back',
            };
            /**
             Kept line written second.
             */
            const kept = {
              endedAt: KEPT_AT,
              end: 'kept' as const,
              provider: PROVIDER,
              readyAt: READY_AT,
            };
            await appendSpotMachineEnd({
              dir,
              line: taken,
            },);
            await appendSpotMachineEnd({
              dir,
              line: kept,
            },);
            expect(await currentLines(dir,),).toEqual([
              taken,
              kept,
            ],);
          },
        },),
        it({
          name: 'reads an old line without a machine name and a new line with one',
          fn: async () => {
            /**
             This case's log folder.
             */
            const dir = await caseFolder();
            await appendSpotMachineEnd({
              dir,
              line: {
                endedAt: TAKEN_AT,
                end: 'taken-away',
                provider: 'beam',
                readyAt: READY_AT,
                reason: 'spot-taken-back',
              },
            },);
            /**
             Newer line naming its machine.
             */
            const named = {
              endedAt: KEPT_AT,
              end: 'taken-away' as const,
              machineName: 'mvm-dev-01',
              provider: 'gcloud',
              readyAt: READY_AT,
              reason: 'spot-taken-back',
            };
            await appendSpotMachineEnd({
              dir,
              line: named,
            },);
            expect(await spotProviderVerdictAt({
              at: new Date(KEPT_AT,),
              dir,
              provider: 'beam',
            },),).toEqual({
              lastEnd: {
                endedAt: TAKEN_AT,
                end: 'taken-away',
                provider: 'beam',
                readyAt: READY_AT,
                reason: 'spot-taken-back',
              },
              naughty: true,
            },);
            expect(await spotProviderVerdictAt({
              at: new Date(KEPT_AT,),
              dir,
              provider: 'gcloud',
            },),).toEqual({
              lastEnd: named,
              naughty: true,
            },);
          },
        },),
        it({
          name: 'answers another provider as not naughty',
          fn: async () => {
            /**
             This case's log folder.
             */
            const dir = await caseFolder();
            await appendSpotMachineEnd({
              dir,
              line: {
                endedAt: TAKEN_AT,
                end: 'taken-away',
                provider: PROVIDER,
                readyAt: READY_AT,
                reason: 'spot-taken-back',
              },
            },);
            /**
             Verdict for a provider no line names.
             */
            const verdict = await spotProviderVerdictAt({
              at: new Date(TAKEN_AT,),
              dir,
              provider: 'aws',
            },);
            expect(verdict,).toEqual({ naughty: false, },);
          },
        },),
        it({
          name: 'skips torn and unknown lines without failing and rests on the newest valid line',
          fn: async ctx => {
            /**
             This case's log folder.
             */
            const dir = await caseFolder();
            await mkdir(dir, { recursive: true, },);
            /**
             Valid line newer than the torn and unknown lines.
             */
            const newest = {
              endedAt: KEPT_AT,
              end: 'kept',
              provider: PROVIDER,
              readyAt: READY_AT,
            };
            await writeFile(
              join(
                dir,
                SPOT_MACHINE_LOG_FILE_NAME,
              ),
              [
                JSON.stringify({
                  endedAt: TAKEN_AT,
                  end: 'taken-away',
                  provider: PROVIDER,
                  readyAt: READY_AT,
                  reason: 'spot-taken-back',
                },),
                '{"provider":"beam",',
                JSON.stringify({ nonsense: true, },),
                JSON.stringify(newest,),
                '',
              ].join('\n',),
            );
            /**
             Spies on warnings and errors so a skipped line shows it raised none.
             */
            const warn = ctx.sinon.spy(console, 'warn',);
            /**
             Spies on errors too.
             */
            const error = ctx.sinon.spy(console, 'error',);
            /**
             Verdict after the bad lines.
             */
            const verdict = await spotProviderVerdictAt({
              at: new Date(KEPT_AT,),
              dir,
              provider: PROVIDER,
            },);
            expect(verdict,).toEqual({
              lastEnd: newest,
              naughty: false,
            },);
            expect(warn.called,).toBe(false,);
            expect(error.called,).toBe(false,);
          },
        },),
        it({
          name: 'rotates to the older file when the current passes its bound and replaces that older file',
          fn: async () => {
            /**
             This case's log folder.
             */
            const dir = await caseFolder();
            await mkdir(dir, { recursive: true, },);
            /**
             Current log path.
             */
            const current = join(
              dir,
              SPOT_MACHINE_LOG_FILE_NAME,
            );
            /**
             Older log path.
             */
            const older = join(
              dir,
              SPOT_MACHINE_LOG_OLDER_FILE_NAME,
            );
            /**
             Sparse length past the bound, one byte past it.
             */
            const pastBound = SPOT_MACHINE_LOG_MAX_BYTES + 1;
            await writeFile(older, 'older text\n',);
            await writeFile(current, '',);
            await truncate(
              current,
              pastBound,
            );
            await appendSpotMachineEnd({
              dir,
              line: {
                endedAt: TAKEN_AT,
                end: 'taken-away',
                provider: PROVIDER,
                readyAt: READY_AT,
                reason: 'spot-taken-back',
              },
            },);
            expect((await stat(older,)).size,).toBeGreaterThanOrEqual(pastBound,);
            /**
             Next line after the rotation starts a fresh current log.
             */
            await appendSpotMachineEnd({
              dir,
              line: {
                endedAt: KEPT_AT,
                end: 'kept',
                provider: PROVIDER,
                readyAt: READY_AT,
              },
            },);
            expect(await currentLines(dir,),).toEqual([{
              endedAt: KEPT_AT,
              end: 'kept',
              provider: PROVIDER,
              readyAt: READY_AT,
            },],);
            /**
             Sparse length past the bound by two bytes, so the replacement is told apart.
             */
            const pastBoundTwice = SPOT_MACHINE_LOG_MAX_BYTES + 2;
            await truncate(
              current,
              pastBoundTwice,
            );
            await appendSpotMachineEnd({
              dir,
              line: {
                endedAt: READY_AT,
                end: 'kept',
                provider: PROVIDER,
                readyAt: READY_AT,
              },
            },);
            expect((await stat(older,)).size,).toBeGreaterThanOrEqual(pastBoundTwice,);
            await appendSpotMachineEnd({
              dir,
              line: {
                endedAt: KEPT_AT,
                end: 'kept',
                provider: PROVIDER,
                readyAt: READY_AT,
              },
            },);
            expect(await currentLines(dir,),).toEqual([{
              endedAt: KEPT_AT,
              end: 'kept',
              provider: PROVIDER,
              readyAt: READY_AT,
            },],);
          },
        },),
        it({
          name: 'logs one warning and does not throw when the line cannot be written',
          fn: async ctx => {
            /**
             This case's folder.
             */
            const dir = await caseFolder();
            /**
             Path standing where a folder is wanted, so the write fails.
             */
            const blocked = join(dir, 'not-a-folder',);
            await writeFile(blocked, 'x',);
            /**
             Previous console destination, restored after the call.
             */
            const previousConsole = process.env.MONOCHROMATIC_LOG_CONSOLE;
            process.env.MONOCHROMATIC_LOG_CONSOLE = 'console';
            process.env.MONOCHROMATIC_WARN = 'true';
            /**
             Spies on warnings.
             */
            using _restore = {
              [Symbol.dispose](): void {
                if (previousConsole === undefined)
                  delete process.env.MONOCHROMATIC_LOG_CONSOLE;
                else
                  process.env.MONOCHROMATIC_LOG_CONSOLE = previousConsole;
                delete process.env.MONOCHROMATIC_WARN;
              },
            };
            const warn = ctx.sinon.spy(console, 'warn',);
            await appendSpotMachineEnd({
              dir: blocked,
              line: {
                endedAt: KEPT_AT,
                end: 'kept',
                provider: PROVIDER,
                readyAt: READY_AT,
              },
            },);
            /**
             Warning calls naming this failed path.
             */
            const ours = warn.getCalls()
              .filter(function namesPath(call,) {
                return call.args
                  .some(function holdsPath(argument,) {
                    return String(argument,)
                      .includes(blocked,);
                  },);
              },);
            expect(ours,).toHaveLength(1,);
          },
        },),
      ],
    },),
    describe({
      name: spotProviderVerdictAt.name,
      children: [
        it({
          name: 'calls a provider naughty when its newest end was taken away less than an hour ago and names that end',
          fn: async () => {
            /**
             This case's log folder.
             */
            const dir = await caseFolder();
            /**
             The newest taken-away line.
             */
            const line = {
              endedAt: TAKEN_AT,
              end: 'taken-away' as const,
              provider: PROVIDER,
              readyAt: READY_AT,
              reason: 'spot-taken-back',
            };
            await appendSpotMachineEnd({
              dir,
              line,
            },);
            /**
             Moment short of one hour after the end.
             */
            const at = new Date((new Date(TAKEN_AT,).getTime() + SPOT_PROVIDER_NAUGHTY_WINDOW_MS) - 1,);
            expect(await spotProviderVerdictAt({
              at,
              dir,
              provider: PROVIDER,
            },),).toEqual({
              lastEnd: line,
              naughty: true,
            },);
          },
        },),
        it({
          name: 'does not call a provider naughty at exactly one hour after its newest taken-away end',
          fn: async () => {
            /**
             This case's log folder.
             */
            const dir = await caseFolder();
            await appendSpotMachineEnd({
              dir,
              line: {
                endedAt: TAKEN_AT,
                end: 'taken-away',
                provider: PROVIDER,
                readyAt: READY_AT,
                reason: 'spot-taken-back',
              },
            },);
            /**
             Moment exactly one window after the end.
             */
            const at = new Date(new Date(TAKEN_AT,).getTime() + SPOT_PROVIDER_NAUGHTY_WINDOW_MS,);
            expect(await spotProviderVerdictAt({
              at,
              dir,
              provider: PROVIDER,
            },),).toEqual({
              lastEnd: {
                endedAt: TAKEN_AT,
                end: 'taken-away',
                provider: PROVIDER,
                readyAt: READY_AT,
                reason: 'spot-taken-back',
              },
              naughty: false,
            },);
          },
        },),
        it({
          name: 'rests on the newest end even when an older taken-away end lies inside the hour',
          fn: async () => {
            /**
             This case's log folder.
             */
            const dir = await caseFolder();
            await appendSpotMachineEnd({
              dir,
              line: {
                endedAt: TAKEN_AT,
                end: 'taken-away',
                provider: PROVIDER,
                readyAt: READY_AT,
                reason: 'spot-taken-back',
              },
            },);
            /**
             Newer kept line.
             */
            const kept = {
              endedAt: KEPT_AT,
              end: 'kept' as const,
              provider: PROVIDER,
              readyAt: READY_AT,
            };
            await appendSpotMachineEnd({
              dir,
              line: kept,
            },);
            /**
             Moment shortly after the kept end, which is inside the hour of the older taken-away end.
             */
            const at = new Date(new Date(KEPT_AT,).getTime() + 1_000,);
            expect(await spotProviderVerdictAt({
              at,
              dir,
              provider: PROVIDER,
            },),).toEqual({
              lastEnd: kept,
              naughty: false,
            },);
          },
        },),
      ],
    },),
    describe({
      name: 'run-commit spot end',
      concurrency: 1,
      children: [
        it({
          name: 'writes one kept line for a rented spot machine that lasted to the end',
          fn: async () => {
            /**
             This case's log folder.
             */
            const dir = await caseFolder();
            /**
             Outcome of the run.
             */
            const outcome = await runOnFakePort({
              logDir: dir,
              port: fakeSpotPort({ spot: true, },),
            },);
            expect(outcome.exitCode,).toBe(0,);
            expect(outcome.machineGone,).toBe(true,);
            /**
             Lines this run wrote.
             */
            const lines = await currentLines(dir,);
            expect(lines,).toHaveLength(1,);
            /**
             The one written line.
             */
            const line = lines[0] as {
              readonly endedAt: string;
              readonly end: string;
              readonly machineName?: string;
              readonly provider: string;
              readonly readyAt: string;
              readonly reason?: string;
            };
            expect(line.provider,).toBe(PROVIDER,);
            expect(line.end,).toBe('kept',);
            expect(String(line.machineName,).startsWith('mvm-',),).toBe(true,);
            expect(line.reason,).toBeUndefined();
            expect(Date.parse(line.readyAt,),).toBeLessThanOrEqual(Date.parse(line.endedAt,),);
          },
        },),
        it({
          name: 'writes one taken-away line with Beam preemption as its reason',
          fn: async () => {
            /**
             This case's log folder.
             */
            const dir = await caseFolder();
            /**
             Outcome of the run.
             */
            const outcome = await runOnFakePort({
              logDir: dir,
              port: fakeSpotPort({
                outcome: {
                  code: RUN_COMMIT_MACHINE_GONE_EXIT_STATUS,
                  detail: 'the machine is gone',
                  goneReason: { kind: 'spot-taken-back', },
                  kind: 'connection-lost',
                },
                spot: true,
              },),
            },);
            expect(outcome.exitCode,).toBe(RUN_COMMIT_MACHINE_GONE_EXIT_STATUS,);
            expect(await currentLines(dir,),).toHaveLength(1,);
            /**
             The one written line.
             */
            const line = (await currentLines(dir,))[0] as {
              readonly end: string;
              readonly reason?: string;
            };
            expect(line.end,).toBe('taken-away',);
            expect(line.reason,).toBe('spot-taken-back',);
          },
        },),
        it({
          name: 'writes the provider words as the reason when the provider gave a because reason',
          fn: async () => {
            /**
             This case's log folder.
             */
            const dir = await caseFolder();
            /**
             Reason words a provider gave.
             */
            const words = 'the machine shut itself down from inside';
            await runOnFakePort({
              logDir: dir,
              port: fakeSpotPort({
                outcome: {
                  code: RUN_COMMIT_MACHINE_GONE_EXIT_STATUS,
                  detail: 'the machine is gone',
                  goneReason: {
                    kind: 'because',
                    words,
                  },
                  kind: 'connection-lost',
                },
                spot: true,
              },),
            },);
            expect((await currentLines(dir,))[0],).toMatchObject({
              end: 'taken-away',
              reason: words,
            },);
          },
        },),
        it({
          name: 'writes no line for a machine that is not spot',
          fn: async () => {
            /**
             This case's log folder.
             */
            const dir = await caseFolder();
            /**
             Outcome of the run.
             */
            const outcome = await runOnFakePort({
              logDir: dir,
              port: fakeSpotPort({ spot: false, },),
            },);
            expect(outcome.exitCode,).toBe(0,);
            expect(outcome.machineGone,).toBe(true,);
            expect(
              existsSync(join(
                dir,
                SPOT_MACHINE_LOG_FILE_NAME,
              ),),
            ).toBe(false,);
          },
        },),
        it({
          name: 'keeps the run result and logs one warning when the line cannot be written',
          fn: async ctx => {
            /**
             This case's log folder.
             */
            const dir = await caseFolder();
            /**
             Path standing where the log folder is wanted.
             */
            const blocked = join(dir, 'not-a-folder',);
            await writeFile(blocked, 'x',);
            /**
             Spies on stderr writes, where the core's logger sends warnings.
             */
            const stderr = ctx.sinon.spy(process.stderr, 'write',);
            /**
             Spies on console warnings too, in case the console sink is chosen.
             */
            const warn = ctx.sinon.spy(console, 'warn',);
            /**
             Outcome of the run.
             */
            const outcome = await runOnFakePort({
              logDir: blocked,
              port: fakeSpotPort({ spot: true, },),
            },);
            expect(outcome.exitCode,).toBe(0,);
            expect(outcome.machineGone,).toBe(true,);
            /**
             Warning calls naming this failed path.
             */
            const ours = [
              ...stderr.getCalls()
                .map(function calledText(call,) {
                  return String(call.args[0],);
                },),
              ...warn.getCalls()
                .map(function calledText(call,) {
                  return call.args
                    .map(String,)
                    .join(' ',);
                },),
            ].filter(function namesPath(text,) {
              return text.includes(blocked,);
            },);
            expect(ours,).toHaveLength(1,);
          },
        },),
      ],
    },),
  ],
},);
