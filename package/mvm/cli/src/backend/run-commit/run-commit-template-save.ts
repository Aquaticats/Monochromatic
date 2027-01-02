/**
 Saves one run's prepared machine as the worktree's template after its command,
 replacing a template that stood before it and leaving the command's own status
 and output alone when the save fails.

 @module
 */

import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';

import { RUN_COMMIT_COMMAND_NOT_STARTED_EXIT_STATUS, } from './command-not-started.ts';
import type { RunCommitTemplateState, } from './run-commit-kept-template-line.ts';
import type { RunCommitPort, } from './port.ts';

/**
 Logger surface the template save reports through.
 */
type TemplateSaveLogger = {
  readonly info: (message: string,) => void;
};

/**
 Saves this run's prepared root as the worktree's template after the command,
 for a provider that keeps the one-script flow, replacing the one it booted from;
 a failure leaves the command's own status and output alone.
 A provider that saved its template before the command saves none here, and a
 run whose guest ended before its command started keeps none.

 @param commandExitCode - status the command ended with

 @param earlyTemplateCreated - whether this run staged its template before the command

 @param machineName - ephemeral machine name without mvm's prefix

 @param port - chosen provider port

 @param rl - logger

 @param savingLate - whether the save follows the pull of pushed files

 @param signal - abort signal stopping an interrupted save

 @param templateName - worktree template name

 @param templatePresent - whether a template existed before this run

 @param templateState - flag destroy reads to decide whether to keep the template

 @param worktree - words naming the worktree, for a provider field that holds a description

 @example
 ```ts
 await saveRunCommitTemplateAfterCommand({ commandExitCode: 0, machineName, port, rl, signal, templateName, templatePresent, templateState });
 ```
 */
export async function saveRunCommitTemplateAfterCommand({
  commandExitCode,
  earlyTemplateCreated = false,
  machineName,
  port,
  rl,
  savingLate = false,
  signal,
  templateName,
  templatePresent,
  templateState,
  worktree,
}: {
  readonly commandExitCode: number;
  readonly earlyTemplateCreated?: boolean;
  readonly machineName: string;
  readonly port: RunCommitPort;
  readonly rl: TemplateSaveLogger;
  readonly savingLate?: boolean;
  readonly signal: AbortSignal;
  readonly templateName: string;
  readonly templatePresent: boolean;
  readonly templateState: RunCommitTemplateState;
  readonly worktree?: string;
},): Promise<void> {
  if ((port.templateBeforeCommand === true) && (!savingLate))
    return;
  if ((!templatePresent) && (port.keepsNoNewTemplate === true))
    return;
  if (commandExitCode === RUN_COMMIT_COMMAND_NOT_STARTED_EXIT_STATUS) {
    templateState.saved = false;
    templateState.noKeepReason = 'setup failed before the command started';
    return;
  }
  /**
   Whether a template stands before this save, staged before the command or from an earlier run.
   */
  const earlierTemplate = templatePresent || earlyTemplateCreated;
  try {
    if (port.templateIsStaged !== true) {
      /**
       Whether this provider removes the old template before saving the new one.
       */
      const removesOldFirst = (port.templateIsTheMachineDisk !== true)
        && (port.templateIsReplacedAtomically !== true)
        && earlierTemplate;
      if (removesOldFirst)
        await port.removeTemplate({ templateName, },);
    }
    await port.createTemplate({
      machineName,
      signal,
      templateName,
      templatePresent: earlierTemplate,
      ...((worktree === undefined) ? {} : { worktree, }),
    },);
    templateState.saved = true;
  }
  catch (error: unknown) {
    rl.info(`could not update the template ${templateName}: ${caughtValueText(error,)}`,);
    if (earlyTemplateCreated)
      templateState.saved = true;
    else {
      templateState.saved = false;
      templateState.noKeepReason = `the template could not be saved: ${caughtValueText(error,)}`;
    }
  }
}
