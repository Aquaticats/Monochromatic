/**
 The Beam port of the provider-neutral `run-commit` core: Beam templates, the
 streaming `beam vm exec`, Beam file pull, and a destroy that waits for the
 listing to let the machine go.

 The commands and answers this port produces are the ones `beamRunCommit` used
 before the core moved out of this backend.

 @module
 */

import { machineMayStillStandSentence, } from '../../machine-may-still-stand.ts';
import type {
  RunCommitAttempt,
  RunCommitCreateRequest,
  RunCommitPort,
} from '../run-commit/port.ts';
import {
  guestCommandOutcomeOf,
  type GuestCommandOutcome,
} from '../run-commit/connection-lost.ts';
import { runCommitCommandWasLost, } from '../run-commit/command-was-lost.ts';
import {
  MACHINE_STILL_STANDS,
  RUN_COMMIT_MACHINE_GONE_EXIT_STATUS,
  type RunCommitMachineGoneReason,
} from '../run-commit/machine-gone.ts';
import { fullBeamNameOf, } from '../run-commit/commit-source.ts';
import {
  validateBeamName,
  validateBeamTemplateName,
} from './config.ts';
import { beamCreate, } from './create.ts';
import { beamDestroy, } from './destroy-and-list.ts';
import {
  beamPull,
  beamPush,
} from './exec.ts';
import {
  EXEC_TIMEOUT_MS,
  execResultOf,
} from './beam-exec-answer.ts';
import { beamScriptWithEndMarker, } from './beam-client-end.ts';
import {
  maskBeamText,
  runBeam,
} from './runner.ts';
import { kindOfBeamCreateFailure, } from './failure.ts';
import { resolveBeamMachineAfterClientGone, } from './machine-after-client-gone.ts';
import {
  createBeamTemplate,
  listBeamTemplates,
  removeBeamTemplate,
} from './run-commit-template.ts';
import {
  BEAM_RUN_COMMIT_TEMPLATE_DESCRIPTION_PREFIX,
  startBeamRunCommitTemplateSweep,
} from './run-commit-template-sweep.ts';
import { streamBeamCommand, } from './stream-beam-command.ts';

export {
  COMMAND_START_WAIT_ENV,
  MACHINE_QUESTION_TIMEOUT_ENV,
  streamBeamCommand,
} from './stream-beam-command.ts';

//region Running one file's command

/**
 Runs one command on the machine through `beam vm exec`, with bytes on its
 standard input when given, and throws when the command failed.

 @param content - bytes written to the command's standard input, when any

 @param name - machine name without mvm's prefix

 @param words - guest command words
 */
async function runBeamFileCommand({
  content,
  name,
  words,
}: {
  readonly content?: string;
  readonly name: string;
  readonly words: readonly string[];
},): Promise<void> {
  /**
   What the guest command answered.
   */
  const answer = await runBeam({
    args: [
      'vm',
      'exec',
      '--cwd',
      '/root',
      fullBeamNameOf(name,),
      '--',
      ...words,
    ],
    deadlineMs: EXEC_TIMEOUT_MS,
    ...(content === undefined ? {} : { input: Buffer.from(
      content,
      'utf8',
    ), }),
  },);
  /**
   The guest command's exit code.
   */
  const result = execResultOf({
    answer,
    command: words.join(' ',),
  },);
  if (result.exitCode !== 0) {
    throw new Error(
      `beam vm exec exited ${String(result.exitCode,)}: ${
        maskBeamText(result.stderr
          .trim(),)
      }`,
    );
  }
}

//endregion Running one file's command

//region Port

/**
 The Beam implementation of {@link RunCommitPort}, wrapping the existing Beam
 create, template, pull and destroy functions.

 @example
 ```ts
 const port: RunCommitPort = beamRunCommitPort;
 ```
 */
export const beamRunCommitPort: RunCommitPort = {
  kind: 'beam',
  runsCommandsAsRoot: true,
  claimsGuestPhaseStart: true,
  nameIsTaken(error: unknown,) {
    return kindOfBeamCreateFailure(error,) === 'name-taken';
  },
  async createMachine(request: RunCommitCreateRequest,) {
    // Every run at Beam makes a machine, also one that keeps nothing and so never asks for stored templates.
    await startBeamRunCommitTemplateSweep();
    return await beamCreate({
      ...(request.cpuTier === undefined ? {} : { cpuTier: request.cpuTier, }),
      ...(request.memoryGiB === undefined ? {} : { memoryGiB: request.memoryGiB, }),
      name: request.name,
      ...((request.worktree === undefined) ? {} : { metadata: [`mvm-worktree=${request.worktree}`,], }),
      ...(request.quotaWaitSeconds === undefined ? {} : { quotaWaitSeconds: request.quotaWaitSeconds, }),
      ...(request.rental === undefined ? {} : { rental: request.rental, }),
      ...((request.templatePresent) ? { template: request.templateName, } : {}),
      ...(request.vcpus === undefined ? {} : { vcpus: request.vcpus, }),
    },);
  },
  async createTemplate({
    machineName,
    templateName,
    worktree,
  },) {
    await createBeamTemplate({
      ...((worktree === undefined)
        ? {}
        : { description: `${BEAM_RUN_COMMIT_TEMPLATE_DESCRIPTION_PREFIX}${worktree}`, }),
      machineName,
      templateName,
    },);
  },
  async destroyMachine({ name, },) {
    await beamDestroy({
      allowAbsent: true,
      word: name,
    },);
  },
  fullNameOf(name: string,) {
    return fullBeamNameOf(name,);
  },
  isRecoverableCreateFailure(error: unknown,) {
    /**
     Kind of refusal this Beam create ended with.
     */
    const kind = kindOfBeamCreateFailure(error,);
    return (kind === 'capacity') || (kind === 'account-quota')
      || (kind === 'outage')
      || (kind === 'shared-size');
  },
  keptTemplateLifetimeOf(templateName: string,) {
    return `the template expires 24 hours after it was made, or remove it sooner with \`mvm --backend beam remove-template ${templateName}\``;
  },
  async listTemplates() {
    return await listBeamTemplates();
  },
  mayStillStandSentence(name: string,) {
    return machineMayStillStandSentence({
      kind: 'beam',
      name,
    },);
  },
  async pullFile({
    guestPath,
    name,
  },) {
    return await beamPull({
      guestPath,
      name,
    },);
  },
  async pushFile({
    guestPath,
    hostPath,
    name,
  },) {
    return await beamPush({
      guestPath,
      hostPath,
      name,
    },);
  },
  scriptFile: {
    async write({
      content,
      guestPath,
      name,
    },) {
      await runBeamFileCommand({
        content,
        name,
        words: [
          'sh',
          '-c',
          'umask 077; cat > "$1"',
          'sh',
          guestPath,
        ],
      },);
    },
    async remove({
      guestPath,
      name,
    },) {
      await runBeamFileCommand({
        name,
        words: [
          'rm',
          '--force',
          '--',
          guestPath,
        ],
      },);
    },
    textOf(script: string,) {
      return beamScriptWithEndMarker({ script, },);
    },
  },
  async machineGoneAfterPull(name,): Promise<RunCommitMachineGoneReason | typeof MACHINE_STILL_STANDS> {
    /**
     What asking Beam's listing about the machine came to.
     */
    const resolution = await resolveBeamMachineAfterClientGone({
      fullName: fullBeamNameOf(name,),
    },);
    return resolution.machineGone
      ? (resolution.reason ?? { kind: 'unknown' as const, })
      : MACHINE_STILL_STANDS;
  },
  async removeTemplate({ templateName, },) {
    await removeBeamTemplate({ name: templateName, },);
  },
  async streamCommand({
    name,
    signal,
    startClaimPath,
    words,
  },) {
    return await streamBeamCommand({
      name,
      ...(signal === undefined ? {} : { signal, }),
      ...(startClaimPath === undefined ? {} : { startClaimPath, }),
      words,
    },);
  },
  async streamCommandOutcome({
    name,
    signal,
    startClaimPath,
    words,
  },): Promise<GuestCommandOutcome> {
    /**
     Holder of the reason Beam gave when its client ended with gone words.
     */
    const gone: { reason?: RunCommitMachineGoneReason; } = {};
    /**
     Exit status the streamed command reported.
     */
    const code = await streamBeamCommand({
      name,
      onMachineGone: function keepReason(reason,) {
        gone.reason = reason;
      },
      ...(signal === undefined ? {} : { signal, }),
      ...(startClaimPath === undefined ? {} : { startClaimPath, }),
      words,
    },);
    if (runCommitCommandWasLost(code,)) {
      return {
        code,
        detail: `the command stream ended with status ${String(code,)}`,
        kind: 'connection-lost',
        ...((gone.reason === undefined)
          ? ((code === RUN_COMMIT_MACHINE_GONE_EXIT_STATUS)
            ? { goneReason: { kind: 'unknown' as const, }, }
            : {})
          : { goneReason: gone.reason, }),
      };
    }
    return guestCommandOutcomeOf({
      code,
      detail: `beam vm exec exited ${String(code,)}`,
    },);
  },
  templateBeforeCommand: true,
  templateIsSnapshotOfRunningMachine: true,
  validateName(name: string,) {
    validateBeamName(name,);
  },
  validateTemplateName(name: string,) {
    validateBeamTemplateName(name,);
  },
};

/**
 One ordered Beam attempt of the core.

 @param create - create arguments from the run-commit command

 @returns the single Beam attempt

 @example
 ```ts
 const attempt = beamRunCommitAttempt({ vcpus: 4 });
 ```
 */
export function beamRunCommitAttempt(create: RunCommitAttempt['create'] = {},): RunCommitAttempt {
  return {
    create,
    port: beamRunCommitPort,
    provider: 'beam',
  };
}

//endregion Port
