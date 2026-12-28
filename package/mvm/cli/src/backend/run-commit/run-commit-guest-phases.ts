/**
 The two guest phases of a `run-commit` run whose provider saves the template
 after setup and before the caller's command starts, including what happens when
 setup fails or the connection to the machine goes away.

 @module
 */

/* oxlint-disable eslint/max-lines -- the two guest phases and their claim paths stay in one flow */
import { randomUUID, } from 'node:crypto';

import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';

import { commandStartClaimLines, } from './command-start-claim.ts';
import { RUN_COMMIT_COMMAND_NOT_STARTED_EXIT_STATUS, } from './command-not-started.ts';
import type { GuestCommandOutcome, } from './connection-lost.ts';
import { RUN_COMMIT_MARK_PATH, } from '../run-report/guest-metrics.ts';
import { runCommitTwoPhaseGuestScripts, } from '../run-report/run-commit-two-phase-metrics.ts';
import type { RunCommitPort, } from './port.ts';

//region Shapes

/**
 What running the setup phase, saving the template and running the command
 came to.
 */
export type GuestPhasesResult = {
  /**
   Exit status of the command, or the setup phase's own status; for a lost
   connection the status its transport names for that loss, or 1.
   */
  readonly code: number;
  /**
   Whether the connection to the machine went away.
   */
  readonly lost: boolean;
};

/**
 The logger surface the phases report through.
 */
type PhaseLogger = {
  readonly info: (message: string,) => void;
  readonly error: (message: string,) => void;
};

//endregion Shapes

//region Phases

/**
 Streams one guest script and tells a command's own exit from a lost connection.

 @param port - chosen provider port

 @param machineName - ephemeral machine name without mvm's prefix

 @param guestScript - shell script to run in the guest

 @param signal - abort signal that stops the stream

 @returns the streamed outcome
 */
async function streamGuest({
  guestScript,
  machineName,
  phase,
  port,
  signal,
  startClaimPath,
}: {
  readonly guestScript: string;
  readonly machineName: string;
  readonly phase: 'setup' | 'command';
  readonly port: RunCommitPort;
  readonly signal: AbortSignal;
  readonly startClaimPath?: string;
},): Promise<GuestCommandOutcome> {
  /**
   Words this port uses to run one guest script.
   */
  const words = port.guestScriptWordsOf?.(guestScript,)
    ?? [
      'sh',
      '-c',
      guestScript,
    ];
  if (port.streamCommandOutcome !== undefined) {
    return await port.streamCommandOutcome({
      name: machineName,
      phase,
      signal,
      ...((startClaimPath === undefined) ? {} : { startClaimPath, }),
      words,
    },);
  }
  return {
    code: await port.streamCommand({
      name: machineName,
      phase,
      signal,
      ...((startClaimPath === undefined) ? {} : { startClaimPath, }),
      words,
    },),
    kind: 'exited',
  };
}

/**
 Runs the setup phase, saves or stages the worktree template when setup
 succeeded, then runs the caller's command phase, discarding a template saved
 from a run whose connection went away or that was interrupted.

 @param interrupted - flag set when a signal interrupts this run

 @param machineName - ephemeral machine name without mvm's prefix

 @param port - chosen provider port

 @param rl - logger

 @param setupScript - guest script checking out the commit and preparing tools

 @param commandScript - guest script running the caller's command line

 @param templateName - worktree template name

 @param templatePresent - whether a template existed before this run

 @param templateState - flag destroy reads to decide whether to keep a template

 @param signal - abort signal that stops the streams

 @returns the command's status and whether the connection was lost

 @example
 ```ts
 const result = await runRunCommitGuestPhases({ commandScript, interrupted, machineName, port, rl, setupScript, signal, templateName, templatePresent, templateState });
 ```
 */
export async function runRunCommitGuestPhases({
  commandClaimPath,
  commandScript,
  interrupted,
  machineName,
  port,
  rl,
  setupClaimPath,
  setupScript,
  signal,
  templateName,
  templatePresent,
  templateState,
  worktree,
}: {
  readonly commandClaimPath?: string;
  readonly commandScript: string;
  readonly interrupted: { readonly flag: boolean; };
  readonly machineName: string;
  readonly port: RunCommitPort;
  readonly rl: PhaseLogger;
  readonly setupClaimPath?: string;
  readonly setupScript: string;
  readonly signal: AbortSignal;
  readonly templateName: string;
  readonly templatePresent: boolean;
  readonly templateState: { saved: boolean; };
  readonly worktree?: string;
},): Promise<GuestPhasesResult> {
  /**
   Whether a template was created before the command started.
   */
  const earlyTemplate: { created: boolean; } = { created: false, };
  /**
   Whether the connection to the machine went away.
   */
  const lost: { happened: boolean; } = { happened: false, };
  /**
   What setup came to.
   */
  const setup = await streamGuest({
    guestScript: setupScript,
    machineName,
    phase: 'setup',
    port,
    signal,
    ...((setupClaimPath === undefined) ? {} : { startClaimPath: setupClaimPath, }),
  },);
  if (setup.kind === 'connection-lost') {
    rl.error(`the connection to the machine was lost during setup (${setup.detail}), so no template is saved from this run`,);
    return {
      code: setup.code ?? 1,
      lost: true,
    };
  }
  if (setup.code !== 0) {
    return {
      code: setup.code,
      lost: false,
    };
  }
  /**
   Whether this run may save its state: a port that keeps no new template takes a save only over one that stood.
   */
  const savesATemplate = templatePresent || (port.keepsNoNewTemplate !== true);
  // A staged template needs its candidate disk marked before the command, while
  // a snapshot save of a running machine freezes it, so a snapshot template waits
  // until the command has ended and the template is saved once, after the command.
  if (savesATemplate
    && (port.templateIsStaged === true)
    && (!templatePresent)
    && (!interrupted.flag)) {
    try {
      await port.createTemplate({
        machineName,
        signal,
        templateName,
        templatePresent: false,
        ...((worktree === undefined) ? {} : { worktree, }),
      },);
      earlyTemplate.created = true;
      if (!port.templateIsStaged)
        templateState.saved = true;
    }
    catch (error: unknown) {
      rl.info(`could not update the template ${templateName}: ${caughtValueText(error,)}`,);
    }
  }
  /**
   What the command phase came to.
   */
  const ran = await streamGuest({
    guestScript: commandScript,
    machineName,
    phase: 'command',
    port,
    signal,
    ...((commandClaimPath === undefined) ? {} : { startClaimPath: commandClaimPath, }),
  },);
  if (ran.kind === 'connection-lost') {
    lost.happened = true;
    rl.error(`the connection to the machine was lost (${ran.detail}), so no template is saved from this run`,);
  }
  if (lost.happened || interrupted.flag) {
    templateState.saved = false;
    if (earlyTemplate.created && (port.templateIsStaged !== true)) {
      try {
        await port.removeTemplate({ templateName, },);
      }
      catch (error: unknown) {
        rl.info(`could not remove the template ${templateName} of a run without a finished command: ${caughtValueText(error,)}`,);
      }
    }
  }
  else if (savesATemplate) {
    try {
      if (port.templateIsStaged !== true) {
        /**
         Whether this provider removes the old template before saving the new one.
         */
        const removesOldFirst = (port.templateIsTheMachineDisk !== true)
          && (port.templateIsReplacedAtomically !== true)
          && (templatePresent || earlyTemplate.created);
        if (removesOldFirst)
          await port.removeTemplate({ templateName, },);
      }
      await port.createTemplate({
        machineName,
        signal,
        templateName,
        templatePresent: templatePresent || earlyTemplate.created,
        ...((worktree === undefined) ? {} : { worktree, }),
      },);
      templateState.saved = true;
    }
    catch (error: unknown) {
      rl.info(`could not update the template ${templateName}: ${caughtValueText(error,)}`,);
      if (earlyTemplate.created)
        templateState.saved = true;
    }
  }
  return {
    code: ran.code ?? 1,
    lost: lost.happened,
  };
}

/**
 Saves this run's prepared root as the worktree's template after the command, for a
 provider that keeps the one-script flow, replacing the one it booted from; a
 failure leaves the command's own status and output alone. A provider that saved
 its template before the command saves none here, and a run whose guest ended
 before its command started keeps none.

 @param commandExitCode - status the command ended with

 @param machineName - ephemeral machine name without mvm's prefix

 @param port - chosen provider port

 @param rl - logger

 @param signal - abort signal stopping an interrupted save

 @param templateName - worktree template name

 @param templatePresent - whether a template existed before this run

 @param templateState - flag destroy reads to decide whether to keep the template

 @example
 ```ts
 await saveRunCommitTemplateAfterCommand({ commandExitCode: 0, machineName, port, rl, signal, templateName, templatePresent, templateState });
 ```
 */
export async function saveRunCommitTemplateAfterCommand({
  commandExitCode,
  machineName,
  port,
  rl,
  signal,
  templateName,
  templatePresent,
  templateState,
  worktree,
}: {
  readonly commandExitCode: number;
  readonly machineName: string;
  readonly port: RunCommitPort;
  readonly rl: PhaseLogger;
  readonly signal: AbortSignal;
  readonly templateName: string;
  readonly templatePresent: boolean;
  readonly templateState: { saved: boolean; };
  readonly worktree?: string;
},): Promise<void> {
  if ((port.templateBeforeCommand === true) || (commandExitCode === RUN_COMMIT_COMMAND_NOT_STARTED_EXIT_STATUS))
    return;
  try {
    /**
     Whether this provider removes the old template before saving the new one.
     */
    const removesOldFirst = (port.templateIsTheMachineDisk !== true)
      && (port.templateIsReplacedAtomically !== true)
      && templatePresent;
    if (removesOldFirst)
      await port.removeTemplate({ templateName, },);
    await port.createTemplate({
      machineName,
      signal,
      templateName,
      templatePresent,
      ...((worktree === undefined) ? {} : { worktree, }),
    },);
    templateState.saved = true;
  }
  catch (error: unknown) {
    rl.info(`could not update the template ${templateName}: ${caughtValueText(error,)}`,);
  }
}


/**
 Runs the command of one chosen provider port, measuring both guest phases
 unless the report is off.

 @param commandScript - plain command phase script

 @param interrupted - flag set when a signal interrupts this run

 @param machineName - ephemeral machine name without mvm's prefix

 @param port - chosen provider port

 @param quietReport - whether the caller asked for no report

 @param rl - logger

 @param script - one-script guest script for providers without two phases

 @param setupScript - plain setup phase script

 @param signal - abort signal that stops the streams

 @param templateName - worktree template name

 @param templatePresent - whether a template existed before this run

 @param templateState - flag destroy reads to decide whether to keep a template

 @returns the command's exit status

 @example
 ```ts
 const code = await runChosenPortCommand({ commandScript, interrupted, machineName, port, quietReport: false, rl, script, setupScript, signal, templateName, templatePresent, templateState });
 ```
 */
export async function runChosenPortCommand({
  commandScript,
  interrupted,
  machineName,
  port,
  quietReport,
  rl,
  script,
  setupScript,
  signal,
  templateName,
  templatePresent,
  templateState,
  worktree,
}: {
  readonly commandScript: string;
  readonly interrupted: { readonly flag: boolean; };
  readonly machineName: string;
  readonly port: RunCommitPort;
  readonly quietReport: boolean;
  readonly rl: PhaseLogger;
  readonly script: string;
  readonly setupScript: string;
  readonly signal: AbortSignal;
  readonly templateName: string;
  readonly templatePresent: boolean;
  readonly templateState: { saved: boolean; };
  readonly worktree?: string;
},): Promise<number> {
  if (port.templateBeforeCommand !== true) {
    return await port.streamCommand({
      name: machineName,
      phase: 'single',
      signal,
      words: port.guestScriptWordsOf?.(script,)
        ?? [
          'sh',
          '-c',
          script,
        ],
    },);
  }
  /**
   Claim files this port's setup and command phases create exclusively, or none
   when the port does not claim its phase starts.
   */
  const claimPaths = (port.claimsGuestPhaseStart === true)
    ? {
      command: `${RUN_COMMIT_MARK_PATH}.command-claim.${randomUUID()}`,
      setup: `${RUN_COMMIT_MARK_PATH}.setup-claim.${randomUUID()}`,
    }
    : undefined;
  /**
   Plain scripts with each port claim prepended before anything else, or the
   scripts themselves when the port claims nothing.
   */
  const claimed = (claimPaths === undefined)
    ? {
      commandScript,
      setupScript,
    }
    : {
      commandScript: [
        ...commandStartClaimLines({ claimPath: claimPaths.command, }),
        commandScript,
      ].join('\n',),
      setupScript: [
        ...commandStartClaimLines({ claimPath: claimPaths.setup, }),
        setupScript,
      ].join('\n',),
    };
  /**
   Measured scripts for a two-phase provider, spanning both guest phases.
   */
  const measured = (quietReport || (port.writesGuestMetrics === false))
    ? {
      commandScript: claimed.commandScript,
      setupScript: claimed.setupScript,
      ...((claimPaths === undefined) ? {} : {
        commandClaimPath: claimPaths.command,
        setupClaimPath: claimPaths.setup,
      }),
    }
    : {
      ...runCommitTwoPhaseGuestScripts({
        ...((claimPaths === undefined) ? {} : {
          commandClaimPath: claimPaths.command,
          setupClaimPath: claimPaths.setup,
        }),
        commandScript,
        setupScript,
      },),
      ...((claimPaths === undefined) ? {} : {
        commandClaimPath: claimPaths.command,
        setupClaimPath: claimPaths.setup,
      }),
    };
  return (await runRunCommitGuestPhases({
    ...((measured.commandClaimPath === undefined) ? {} : { commandClaimPath: measured.commandClaimPath, }),
    commandScript: measured.commandScript,
    interrupted,
    machineName,
    port,
    rl,
    ...((measured.setupClaimPath === undefined) ? {} : { setupClaimPath: measured.setupClaimPath, }),
    setupScript: measured.setupScript,
    signal,
    templateName,
    templatePresent,
    templateState,
    ...((worktree === undefined) ? {} : { worktree, }),
  },)).code;
}

//endregion Phases
