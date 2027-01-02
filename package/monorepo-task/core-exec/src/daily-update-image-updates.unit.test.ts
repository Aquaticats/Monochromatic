/**
 Controls for the daily update's mvm image renewal: which backends this machine
 can use, how each update unit is started at the lowest priority, and how a
 failure is kept as a problem without failing the update.

 @module
 */

import {
  describe,
  expect,
  it,
} from '@monochromatic-dev/test-harness-core/ts';

import {
  fixture,
  FIXTURE_REPOSITORY,
} from './daily-update-checks-fixture.ts';
import { answerLikeAnEmptyTracker, } from './daily-update-checks-fixture-replies.ts';
import {
  type CommandOutcome,
  type DailyUpdateEffects,
  FILE_NOT_THERE,
  type FileText,
  IMAGE_UPDATE_PASSED_ENVIRONMENT_KEYS,
  IMAGE_UPDATE_START_TIMEOUT_MS,
  IMAGE_UPDATE_UNIT_PREFIX,
  IMAGE_UPDATE_UNIT_RUNTIME_MAX_SEC,
  type ImageBackendProbe,
  imageBackendUsability,
  imageUpdateFailureFile,
  imageUpdateFailureProblem,
  imageUpdateUnitCommand,
  imageUpdateUnitName,
  LOWEST_PRIORITY_OF_AN_IMAGE_UPDATE_UNIT,
  type UpdateCommand,
  runUpdateWithChecks,
  updateMvmImages,
} from '../dist/final/node/testing.mjs';

/**
 Stand-in failure lines in the shape `reportCliFailure` in
 `package/mvm/cli/src/cli-failure-report.ts` prints them; the reasons are made
 up.
 */
const FIRST_FAILURE_LINE = 'mvm: renewing the cachyos template failed: stand-in reason one';
const SECOND_FAILURE_LINE = 'mvm: renewing alpine failed: stand-in reason two';

/**
 A daily update world holding one backend's failure record with two failure
 lines.

 @param lines - failure lines the record holds

 @param gh - stand-in answers to `gh`, absent for an empty tracker

 @returns the effects, check effects and world
 */
function worldWithImageFailure({
  gh,
  lines,
}: {
  readonly gh?: Parameters<typeof fixture>[0]['gh'];
  readonly lines: readonly string[];
},): ReturnType<typeof fixture> {
  const built = fixture({
    tracked: { 'pnpm-lock.yaml': "lockfileVersion: '9.0'\n", },
    ...(gh === undefined ? {} : { gh, }),
  },);
  built.world.files.set(
    imageUpdateFailureFile({ backend: 'libvirt', repository: FIXTURE_REPOSITORY, },),
    JSON.stringify({
      backend: 'libvirt',
      endedAt: '2027-01-03T05:36:12.000Z',
      exitCode: 1,
      failureLines: [...lines,],
      signal: '',
      startedAt: '2027-01-03T05:10:00.000Z',
    },),
  );
  return built;
}

/**
 Runs one daily update over a world whose images step reads the failure record.

 @param built - daily update world

 @returns what the update did
 */
async function runImageNight(built: ReturnType<typeof fixture>,): Promise<Awaited<ReturnType<typeof runUpdateWithChecks>>> {
  return await runUpdateWithChecks({
    effects: built.effects,
    checkEffects: built.checkEffects,
    groups: [],
    updateImages: function images({
      checkEffects,
      effects,
      problems,
    },) {
      return updateMvmImages({
        checkEffects,
        effects,
        probe: usableProbe({},),
        problems,
        repository: FIXTURE_REPOSITORY,
      },);
    },
  },);
}

/**
 Overrides a test passes to the machine probe.
 */
type ProbeOverrides = {
  readonly env?: Readonly<Record<string, string>>;
  readonly executable?: (word: string,) => Promise<boolean>;
  readonly fileExists?: (path: string,) => Promise<boolean>;
  readonly kvmUsable?: () => Promise<boolean>;
  readonly platform?: NodeJS.Platform;
  readonly readText?: (path: string,) => Promise<FileText>;
};

/**
 A machine probe that can use every image-keeping backend.
 */
function usableProbe({
  env = {},
  executable = async function returnsTrue() { return true; },
  fileExists = async function fileIsAlwaysThere() { return true; },
  kvmUsable = async function kvmIsUsable() { return true; },
  platform = 'linux' as NodeJS.Platform,
  readText = async function readConfigured(path: string,): Promise<FileText> {
    return path.endsWith('config_default',) ? '[core]\nproject = fixture\n' : '';
  },
}: ProbeOverrides,): ImageBackendProbe {
  return {
    env: {
      HOME: '/home/fixture',
      ...env,
    },
    executable,
    fileExists,
    kvmUsable,
    platform,
    readText,
  };
}

/**
 Two digits of a date or time part.

 @param value - number from 0 to 99

 @returns the number as two digits
 */
function twoDigits(value: number,): string {
  return String(value,)
    .padStart(
    2,
    '0',
    );
}

/**
 An outcome for a command that succeeded.
 */
const SUCCESS: CommandOutcome = {
  exitCode: 0,
  outputScan: '',
  outputScanStandardOutput: '',
  outputTail: '',
  timedOut: false,
};

await describe({
  name: '',
  children: [
    describe({
      name: imageBackendUsability.name,
      children: [
        it({
          name: 'bases every backend on this machine on the commands, KVM and credential stores it can read',
          fn: async () => {
            const probe = usableProbe({},);
            const answers = await imageBackendUsability(probe,);
            expect(answers.map(function summary(answer,) {
              return [answer.backend, answer.usable, answer.reason,];
            },),).toEqual([
              ['libvirt', true, '',],
              ['podman', true, '',],
              ['gcloud', true, '',],
              ['beam', true, '',],
            ],);
          },
        },),
        it({
          name: 'leaves out a backend whose command is missing, such as virsh, with one reason and no throw',
          fn: async () => {
            const probe = usableProbe({
              executable: async function executable(word,) {
                return word !== 'virsh';
              },
            },);
            const answers = await imageBackendUsability(probe,);
            const libvirt = answers.find((answer,) => answer.backend === 'libvirt',);
            expect(libvirt?.usable,).toBe(false,);
            expect(libvirt?.reason,).toContain('virsh is not found',);
            for (const other of ['podman', 'gcloud', 'beam',]) {
              expect(answers.find((answer,) => answer.backend === other,)?.usable,).toBe(true,);
            }
          },
        },),
        it({
          name: 'leaves out both local backends on a platform that is not Linux',
          fn: async () => {
            const answers = await imageBackendUsability(usableProbe({ platform: 'darwin', },),);
            for (const backend of ['libvirt', 'podman',]) {
              const answer = answers.find((entry,) => entry.backend === backend,);
              expect(answer?.usable,).toBe(false,);
              expect(answer?.reason,).toContain('runs only on Linux',);
            }
            expect(answers.find((entry,) => entry.backend === 'gcloud',)?.usable,).toBe(true,);
          },
        },),
        it({
          name: 'leaves out libvirt when qemu-img or /dev/kvm is unusable, and reports the reason',
          fn: async () => {
            const noQemu = await imageBackendUsability(usableProbe({
              executable: async function executable(word,) {
                return word !== 'qemu-img';
              },
            },),);
            expect(noQemu.find((entry,) => entry.backend === 'libvirt',)?.reason,).toContain('qemu-img is not found',);
            const noKvm = await imageBackendUsability(usableProbe({
              kvmUsable: async function kvmUsable() { return false; },
            },),);
            const libvirt = noKvm.find((entry,) => entry.backend === 'libvirt',);
            expect(libvirt?.usable,).toBe(false,);
            expect(libvirt?.reason,).toContain('/dev/kvm',);
          },
        },),
        it({
          name: 'leaves out cloud backends with no stored credentials, and accepts a project named in the environment',
          fn: async () => {
            const noCredentialFiles = usableProbe({
              fileExists: async function fileExists() { return false; },
            },);
            const answers = await imageBackendUsability(noCredentialFiles,);
            for (const backend of ['gcloud', 'beam',]) {
              const answer = answers.find((entry,) => entry.backend === backend,);
              expect(answer?.usable,).toBe(false,);
              expect(answer?.reason,).toContain('no ',);
            }
            const withProject = usableProbe({
              env: {
                MVM_GCLOUD_PROJECT: 'fixture-project',
              },
              fileExists: async function fileExists(path,) {
                return path.endsWith('credentials.db',);
              },
              readText: async function readAbsent() { return FILE_NOT_THERE; },
            },);
            const gcloud = (await imageBackendUsability(withProject,)).find((entry,) => entry.backend === 'gcloud',);
            expect(gcloud?.usable,).toBe(true,);
          },
        },),
        it({
          name: 'reads the command variables mvm reads, and refuses a malformed command variable with a reason',
          fn: async () => {
            const configured = usableProbe({
              env: {
                MVM_VIRSH_COMMAND: '["/opt/fixture/virsh"]',
              },
              executable: async function executable(word,) {
                return (word === '/opt/fixture/virsh') || (word === 'qemu-img');
              },
            },);
            expect((await imageBackendUsability(configured,)).find((entry,) => entry.backend === 'libvirt',)?.usable,).toBe(true,);
            const malformed = usableProbe({
              env: {
                MVM_VIRSH_COMMAND: 'not json',
              },
            },);
            const libvirt = (await imageBackendUsability(malformed,)).find((entry,) => entry.backend === 'libvirt',);
            expect(libvirt?.usable,).toBe(false,);
            expect(libvirt?.reason,).toContain('MVM_VIRSH_COMMAND',);
          },
        },),
      ],
    },),
    describe({
      name: imageUpdateUnitCommand.name,
      children: [
        it({
          name: 'starts each backend in its fixed unit at the lowest bake priority with the checkout and its environment',
          fn: async () => {
            const command = imageUpdateUnitCommand({
              backend: 'libvirt',
              environment: {
                HOME: '/home/fixture',
                MVM_VIRSH_COMMAND: '["virsh"]',
                PATH: '/bin',
              },
              repository: '/repo',
            },);
            expect(command.label,).toBe('mvm --backend libvirt update --only-what-changed',);
            expect(command.timeoutMs,).toBe(IMAGE_UPDATE_START_TIMEOUT_MS,);
            expect(command.argv.slice(0, 3,),).toEqual([
              'systemd-run',
              '--user',
              `--unit=${IMAGE_UPDATE_UNIT_PREFIX}-libvirt`,
            ],);
            expect(command.argv,).toContain('--collect',);
            expect(command.argv,).toContain('--working-directory=/repo',);
            expect(command.argv,).toContain('--expand-environment=no',);
            for (const property of LOWEST_PRIORITY_OF_AN_IMAGE_UPDATE_UNIT)
              expect(command.argv,).toContain(property,);
            expect(command.argv,).toContain(`--property=RuntimeMaxSec=${IMAGE_UPDATE_UNIT_RUNTIME_MAX_SEC}`,);
            expect(command.argv,).not.toContain('--wait',);
            const programAt = command.argv.indexOf(process.execPath,);
            expect(programAt,).toBeGreaterThan(-1,);
            /**
             The helper program argument after the node path.
             */
            const helperProgram = command.argv[programAt + 1] ?? '';
            expect(
              helperProgram.endsWith('/daily-update-image-unit.ts',)
                || helperProgram.endsWith('/daily-update-image-unit.mjs',),
            ).toBe(true,);
            expect(command.argv.slice(programAt + 2,),).toEqual([
              '--backend',
              'libvirt',
              '--failure-file',
              imageUpdateFailureFile({
                backend: 'libvirt',
                repository: '/repo',
              },),
            ],);
            expect(command.argv,).toContain('--setenv=HOME=/home/fixture',);
            expect(command.argv,).toContain('--setenv=PATH=/bin',);
            expect(command.argv,).not.toContain('--setenv=XDG_CACHE_HOME=undefined',);
            expect(IMAGE_UPDATE_PASSED_ENVIRONMENT_KEYS.length,).toBeGreaterThan(0,);
            expect(imageUpdateUnitName('podman',),).toContain(IMAGE_UPDATE_UNIT_PREFIX,);
          },
        },),
      ],
    },),
    describe({
      name: imageUpdateFailureProblem.name,
      children: [
        it({
          name: 'names when the run started and ended, the last standard-error line of that run as its reason, and the command that shows its journal',
          fn: async () => {
            const startedAt = '2027-01-01T05:10:00.000Z';
            const endedAt = '2027-01-01T05:36:12.000Z';
            const reason = 'mvm: no ReactOS guest was made, because the newest builds of master failed';
            const started = new Date(startedAt,);
            const localStarted = `${String(started.getFullYear(),)}-${twoDigits(started.getMonth() + 1,)}-${twoDigits(started.getDate(),)} ${twoDigits(started.getHours(),)}:${twoDigits(started.getMinutes(),)}:${twoDigits(started.getSeconds(),)}`;
            const ended = new Date(endedAt,);
            const localEnded = `${String(ended.getFullYear(),)}-${twoDigits(ended.getMonth() + 1,)}-${twoDigits(ended.getDate(),)} ${twoDigits(ended.getHours(),)}:${twoDigits(ended.getMinutes(),)}:${twoDigits(ended.getSeconds(),)}`;
            const problem = imageUpdateFailureProblem({
              backend: 'libvirt',
              record: {
                backend: 'libvirt',
                endedAt,
                exitCode: 1,
                failureLines: [reason,],
                signal: '',
                startedAt,
              },
            },);
            expect(problem,).toContain(`it started at ${localStarted} local time and ended at ${localEnded} local time`,);
            expect(problem,).toContain(`last standard-error line from that run was: ${reason}`,);
            expect(problem,).toContain(`journalctl --user --unit mvm-daily-image-update-libvirt.service --since ${startedAt} --until ${endedAt}`,);
          },
        },),
      ],
    },),
    describe({
      name: updateMvmImages.name,
      children: [
        it({
          name: 'releases the run lock before starting every usable backend in order, and leaves an unusable one out with one line',
          fn: async () => {
            const order: string[] = [];
            const commands: UpdateCommand[] = [];
            const logLines: string[] = [];
            const effects: DailyUpdateEffects = {
              commit: async function commit() {},
              dirtyPaths: async function dirtyPaths() { return []; },
              headCommit: async function headCommit() { return 'c0'; },
              log: function log(line,) { logLines.push(line,); },
              notify: async function notify() {},
              readText: async function readText() { return ''; },
              removeFile: async function removeFile() {},
              repository: '/repo',
              runCommand: async function runCommand(command,) {
                order.push(`run:${command.label}`,);
                commands.push(command,);
                return SUCCESS;
              },
              trackedPaths: async function trackedPaths() { return []; },
              writeText: async function writeText() {},
            };
            const probe = usableProbe({
              fileExists: async function fileExists(path,) {
                return !path.endsWith('.beam/config.ini',);
              },
            },);
            const problems: string[] = [];
            await updateMvmImages({
              effects,
              probe,
              problems,
              releaseRunLock: async function release() { order.push('release',); },
              repository: '/repo',
            },);
            expect(order[0],).toBe('release',);
            expect(commands.map((command,) => command.label,),).toEqual([
              'mvm --backend libvirt update --only-what-changed',
              'mvm --backend podman update --only-what-changed',
              'mvm --backend gcloud update --only-what-changed',
            ],);
            expect(problems,).toEqual([],);
            expect(logLines.some((line,) => line.includes('beam is left out',)),).toBe(true,);
            expect(logLines.some((line,) => line.includes('no Beam credentials are configured',)),).toBe(true,);
          },
        },),
        it({
          name: 'keeps a failed backend as a problem, continues with the later backends, and never throws',
          fn: async () => {
            const logLines: string[] = [];
            const ran: string[] = [];
            const effects: DailyUpdateEffects = {
              commit: async function commit() {},
              dirtyPaths: async function dirtyPaths() { return []; },
              headCommit: async function headCommit() { return 'c0'; },
              log: function log(line,) { logLines.push(line,); },
              notify: async function notify() {},
              readText: async function readText() { return ''; },
              removeFile: async function removeFile() {},
              repository: '/repo',
              runCommand: async function runCommand(command,) {
                ran.push(command.label,);
                if (command.label.includes('podman',))
                  return {
                    exitCode: 1,
                    outputScan: '',
                    outputScanStandardOutput: '',
                    outputTail: 'podman: the bake failed\n',
                    timedOut: false,
                  };
                return SUCCESS;
              },
              trackedPaths: async function trackedPaths() { return []; },
              writeText: async function writeText() {},
            };
            const problems: string[] = [];
            await updateMvmImages({
              effects,
              probe: usableProbe({},),
              problems,
              repository: '/repo',
            },);
            expect(ran,).toEqual([
              'mvm --backend libvirt update --only-what-changed',
              'mvm --backend podman update --only-what-changed',
              'mvm --backend gcloud update --only-what-changed',
              'mvm --backend beam update --only-what-changed',
            ],);
            expect(problems.length,).toBe(1,);
            expect(problems[0],).toContain('mvm --backend podman update --only-what-changed',);
            expect(problems[0],).toContain('exited with status 1',);
            expect(problems[0],).toContain('podman: the bake failed',);
            expect(logLines.some((line,) => line.includes('podman: the bake failed',)),).toBe(true,);
          },
        },),
        it({
          name: 'reports a failure record an earlier unit left, reports one a synchronously run unit writes, and clears both',
          fn: async () => {
            const podmanStartedAt = '2027-01-01T05:10:00.000Z';
            const podmanEndedAt = '2027-01-01T05:36:12.000Z';
            const podmanReason = 'mvm: the podman bake failed';
            /**
             Failure files the fake world holds.
             */
            const files = new Map<string, string>([[
              imageUpdateFailureFile({ backend: 'beam', repository: '/repo', }),
              JSON.stringify({ backend: 'beam', exitCode: 2, signal: '', },),
            ],],);
            const problems: string[] = [];
            const effects: DailyUpdateEffects = {
              commit: async function commit() {},
              dirtyPaths: async function dirtyPaths() { return []; },
              headCommit: async function headCommit() { return 'c0'; },
              log: function log() {},
              notify: async function notify() {},
              readText: async function readText(path,) {
                return files.get(path,) ?? FILE_NOT_THERE;
              },
              removeFile: async function removeFile(path,) {
                files.delete(path,);
              },
              repository: '/repo',
              runCommand: async function runCommand(command,) {
                if (command.label.includes('podman',)) {
                  files.set(
                    imageUpdateFailureFile({ backend: 'podman', repository: '/repo', }),
                    JSON.stringify({
                      backend: 'podman',
                      endedAt: podmanEndedAt,
                      exitCode: 3,
                      lastStderrLine: podmanReason,
                      signal: '',
                      startedAt: podmanStartedAt,
                    },),
                  );
                }
                return SUCCESS;
              },
              trackedPaths: async function trackedPaths() { return []; },
              writeText: async function writeText() {},
            };
            await updateMvmImages({
              effects,
              probe: usableProbe({},),
              problems,
              repository: '/repo',
            },);
            expect(problems.length,).toBe(2,);
            expect(problems.some((line,) => line.includes('mvm --backend beam update failed in its unit')),).toBe(true,);
            expect(problems.some((line,) => line.includes('mvm --backend podman update failed in its unit')),).toBe(true,);
            expect(problems.some((line,) => line.includes('exit status 2')),).toBe(true,);
            expect(problems.some((line,) => line.includes('exit status 3')),).toBe(true,);
            expect(problems.some((line,) => line.includes('--backend beam update failed') && line.includes("its output is in that unit's journal")),).toBe(true,);
            expect(problems.some((line,) => line.includes(`last standard-error line from that run was: ${podmanReason}`)),).toBe(true,);
            expect(problems.some((line,) => line.includes(`journalctl --user --unit mvm-daily-image-update-podman.service --since ${podmanStartedAt} --until ${podmanEndedAt}`)),).toBe(true,);
            expect([...files.keys(),],).toEqual([],);
          },
        },),
        it({
          name: 'opens an issue holding every failure line the earlier image update recorded',
          fn: async () => {
            const built = worldWithImageFailure({ lines: [FIRST_FAILURE_LINE, SECOND_FAILURE_LINE,], },);
            const result = await runImageNight(built,);
            const create = built.world.ghCalls
              .find(function isCreate(call,) {
                return call.args[1] === 'create';
              },);
            expect(create,).toBeDefined();
            expect(create?.args,).toContain('daily update failed to renew mvm images: libvirt',);
            expect(create?.stdin,).toContain(FIRST_FAILURE_LINE,);
            expect(create?.stdin,).toContain(SECOND_FAILURE_LINE,);
            expect(create?.stdin,).toContain('<!-- toolchain-daily-update mvm-image-update backend=libvirt -->',);
            expect(result.exitCode,).toBe(0,);
          },
        },),
        it({
          name: 'comments on the open issue of the same backend instead of opening a second one',
          fn: async () => {
            const first = worldWithImageFailure({ lines: [FIRST_FAILURE_LINE,], },);
            await runImageNight(first,);
            const firstBody = first.world.ghCalls
              .find(function isCreate(call,) {
                return call.args[1] === 'create';
              },)
              ?.stdin ?? '';
            const second = worldWithImageFailure({
              gh: function openIssue(request,) {
                if (request.args[1] === 'list') {
                  return {
                    exitCode: 0,
                    stderr: '',
                    stdout: JSON.stringify([{ body: firstBody, number: 502, },],),
                  };
                }
                if (request.args[1] === 'comment') {
                  return {
                    exitCode: 0,
                    stderr: '',
                    stdout: '',
                  };
                }
                return answerLikeAnEmptyTracker(request,);
              },
              lines: [FIRST_FAILURE_LINE, SECOND_FAILURE_LINE,],
            },);
            await runImageNight(second,);
            const comment = second.world.ghCalls
              .find(function isComment(call,) {
                return call.args[1] === 'comment';
              },);
            expect(comment,).toBeDefined();
            expect(comment?.args,).toContain('502',);
            expect(comment?.stdin,).toContain(FIRST_FAILURE_LINE,);
            expect(comment?.stdin,).toContain(SECOND_FAILURE_LINE,);
            expect(second.world.ghCalls
              .filter(function isCreate(call,) {
                return call.args[1] === 'create';
              },),).toEqual([],);
          },
        },),
      ],
    },),
  ],
},);
