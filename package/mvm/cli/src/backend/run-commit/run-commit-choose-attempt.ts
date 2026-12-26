/**
 Trying one provider attempt after another until one creates its machine,
 collecting each recoverable refusal and naming every offer passed over when
 none takes the job.

 @module
 */

import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';

import { worktreeWordsOfTemplateName, } from './run-commit-machine-name.ts';
import { runCommitExhaustedMessage, } from './run-commit-refusal-message.ts';
import type { RunCommitAttempt, } from './port.ts';
import type { CreatedMachine, } from '../types.ts';

//region Choosing a provider

/**
 Tries provider attempts in order, logging the template choice, and returns the
 first that creates its machine.

 @param attempts - ordered provider attempts

 @param machineName - ephemeral machine name without mvm's prefix

 @param passovers - offers passed over before any create, with why each could not run

 @param rl - logger
 
 @param legacyTemplateName - template name an older mvm gave this worktree, used when it stands and the new one does not
 
 @param templateName - worktree template name

 @returns the attempt that created the machine and whether its template existed

 @throws Error when every attempt refuses, or the first non-recoverable refusal ends the chain

 @example
 ```ts
 const chosen = await chooseAttempt({ attempts, machineName: 'wt-dev', passovers: [], rl, templateName: 'wt' });
 ```
 */
export async function chooseAttempt({
  attempts,
  legacyTemplateName,
  machineName,
  passovers,
  rl,
  templateName,
}: {
  readonly attempts: readonly RunCommitAttempt[];
  readonly legacyTemplateName?: string;
  readonly machineName: string;
  readonly passovers: readonly string[];
  readonly rl: { readonly info: (message: string,) => void; };
  readonly templateName: string;
},): Promise<{
  readonly attempt: RunCommitAttempt;
  readonly templatePresent: boolean;
  readonly created: CreatedMachine;
  readonly templateName: string;
}> {
  /**
   Refusals collected so far, naming each provider tried.
   */
  const refusals: string[] = [];
  for (const attempt of attempts) {
    /**
     Whether this provider already holds the worktree template.
     */
    // oxlint-disable-next-line no-await-in-loop -- attempts are tried one provider at a time, stopping at the first that answers
    const listed = await attempt.port
      .listTemplates();
    /**
     Template name used for this attempt: the new name, or yesterday's name when that one stands and the new one does not.
     */
    const chosenTemplateName = ((!listed.includes(templateName,))
      && (legacyTemplateName !== undefined)
      && listed.includes(legacyTemplateName,))
      ? legacyTemplateName
      : templateName;
    /**
     Whether this provider already holds the worktree template.
     */
    const templatePresent = listed.includes(chosenTemplateName,);
    /**
     Full provider machine name.
     */
    const fullName = attempt.port
      .fullNameOf(machineName,);
    rl.info(
      (templatePresent)
        ? `making ${fullName} from the prepared template ${chosenTemplateName}`
        : `making ${fullName} without a prepared template`,
    );
    try {
      /**
       What the provider create answered.
       */
      // oxlint-disable-next-line no-await-in-loop -- one create attempt at a time
      const created = await attempt.port
        .createMachine({
          ...attempt.create,
          name: machineName,
          templateName: chosenTemplateName,
          templatePresent,
          worktree: worktreeWordsOfTemplateName(chosenTemplateName,),
        },);
      return {
        attempt,
        created,
        templateName: chosenTemplateName,
        templatePresent,
      };
    }
    catch (error: unknown) {
      /**
       What this refusal said, in words a person reads.
       */
      const reason = caughtValueText(error,);
      /**
       Whether another priced attempt follows this one.
       */
      const hasNext = attempts.indexOf(attempt,) < (attempts.length - 1);
      if (hasNext
        && attempt.port
          .isRecoverableCreateFailure(error,)) {
        refusals.push(`${attempt.provider}: ${reason}`,);
        rl.info(
          `the ${attempt.provider} create did not take ${fullName}: ${reason}; trying the next offer`,
        );
        continue;
      }
      if ((refusals.length === 0) && (passovers.length === 0))
        throw error;
      throw new Error(
        runCommitExhaustedMessage({
          fullName,
          passovers,
          refusals: [
            ...refusals,
            `${attempt.provider}: ${reason}`,
          ],
        },),
        { cause: error, },
      );
    }
  }
  throw new Error('mvm run-commit: every provider attempt refused',);
}

//endregion Choosing a provider
