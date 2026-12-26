/**
 Trying one provider attempt after another until one creates its machine,
 building each attempt's machine and template name for that provider's own
 name limit, collecting each recoverable refusal and naming every offer passed
 over when none takes the job.

 @module
 */

import { caughtValueText, } from '@monochromatic-dev/caught-value-core/ts';

import {
  machineNameFor,
  namedTemplateNameFor,
  templateNameFor,
} from './run-commit-name-words.ts';
import { nameLimitsOfProvider, } from './place-name-limits.ts';
import { runCommitExhaustedMessage, } from './run-commit-refusal-message.ts';
import type { RunCommitAttempt, } from './port.ts';
import type { CreatedMachine, } from '../types.ts';

//region Constants

/**
 Tries at a name a provider says already stands before the refusal ends the
 attempt: each try draws fresh random digits from that place's own count.
 */
const MACHINE_NAME_TAKEN_TRIES = 4;

//endregion Constants

//region Choosing a provider

/**
 Tries provider attempts in order, logging the template choice, and returns the
 first that creates its machine.

 @param attempts - ordered provider attempts

 @param digest - worktree digest, twelve lowercase hexadecimal characters

 @param explicitTemplateName - caller's `--name`, used at every place instead of the derived name

 @param legacyTemplateName - template name an older mvm gave this worktree, used when it stands and the new one does not

 @param passovers - offers passed over before any create, with why each could not run

 @param rl - logger

 @param words - folded words the worktree or `--prefix` gives

 @returns the attempt that created the machine, its names and whether its template existed

 @throws Error when every attempt refuses, or the first non-recoverable refusal ends the chain

 @example
 ```ts
 const chosen = await chooseAttempt({ attempts, digest: '0123456789ab', passovers: [], rl, words: 'memory-rented' });
 ```
 */
export async function chooseAttempt({
  attempts,
  digest,
  explicitTemplateName,
  legacyTemplateName,
  passovers,
  rl,
  words,
}: {
  readonly attempts: readonly RunCommitAttempt[];
  readonly digest: string;
  readonly explicitTemplateName?: string;
  readonly legacyTemplateName?: string;
  readonly passovers: readonly string[];
  readonly rl: { readonly info: (message: string,) => void; };
  readonly words: string;
},): Promise<{
  readonly attempt: RunCommitAttempt;
  readonly machineName: string;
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
     Limits of the place this attempt goes to.
     */
    const limits = nameLimitsOfProvider(attempt.provider,);
    /**
     Template name this place derives, or the caller's explicit name.
     */
    let derivedTemplateName: string;
    if (attempt.named !== undefined) {
      derivedTemplateName = attempt.named.templateName;
    }
    else if (explicitTemplateName !== undefined) {
      derivedTemplateName = namedTemplateNameFor({
        limits,
        name: explicitTemplateName,
      },);
    }
    else {
      derivedTemplateName = templateNameFor({
        digest,
        limits,
        words,
      },);
    }
    /**
     Template name this attempt tries, changed if an older name stands.
     */
    const nameState = { templateName: derivedTemplateName, };
    /**
     Whether this provider already holds the worktree template.
     */
    // oxlint-disable-next-line no-await-in-loop -- attempts are tried one provider at a time, stopping at the first that answers
    const listed = (attempt.named === undefined) ? await attempt.port
      .listTemplates() : (attempt.named
        .templatePresent ? [attempt.named
          .templateName,] : []);
    if ((!listed.includes(derivedTemplateName,))
      && (legacyTemplateName !== undefined)
      && listed.includes(legacyTemplateName,))
      nameState.templateName = legacyTemplateName;
    /**
     Whether this provider already holds the worktree template.
     */
    const templatePresent = listed.includes(nameState.templateName,);
    /**
     Machine name this attempt uses: the chain's own when it made the machine, else fresh from this place's limit.
     */
    let chosenMachineName: string;
    if (attempt.named !== undefined) {
      chosenMachineName = attempt.named.machineName;
    }
    else if (attempt.machineName !== undefined) {
      chosenMachineName = attempt.machineName;
    }
    else {
      chosenMachineName = machineNameFor({
        limits,
        words,
      },);
    }
    if ((attempt.named === undefined) && (explicitTemplateName !== undefined)
      && (derivedTemplateName !== explicitTemplateName) && (nameState.templateName === derivedTemplateName)) {
      rl.info(
        `the template name ${explicitTemplateName} is too long for ${attempt.provider}, so it is kept as ${derivedTemplateName}`,
      );
    }
    if (attempt.named === undefined) {
      if (attempt.port.validateTemplateName === undefined)
        attempt.port.validateName(nameState.templateName,);
      else
        attempt.port.validateTemplateName(nameState.templateName,);
      attempt.port
        .validateName(chosenMachineName,);
    }
    /**
     Full provider machine name.
     */
    let fullName = attempt.port
      .fullNameOf(chosenMachineName,);
    rl.info(
      (templatePresent)
        ? `making ${fullName} from the prepared template ${nameState.templateName}`
        : `making ${fullName} without a prepared template`,
    );
    for (let tryIndex = 0; tryIndex < MACHINE_NAME_TAKEN_TRIES; tryIndex += 1) {
      try {
        /**
         What the provider create answered.
         */
        // oxlint-disable-next-line no-await-in-loop -- a name-taken refusal is retried with another random suffix
        const created = (attempt.named === undefined) ? await attempt.port
          .createMachine({
            ...attempt.create,
            name: chosenMachineName,
            templateName: nameState.templateName,
            templatePresent,
            worktree: words,
          },) : attempt.named
            .created;
        return {
          attempt,
          created,
          machineName: chosenMachineName,
          templateName: nameState.templateName,
          templatePresent,
        };
      }
      catch (error: unknown) {
        /**
         Whether the provider refused because another machine holds this name.
         */
        const nameTaken = (attempt.named === undefined) && (attempt.port
          .nameIsTaken?.(error,)
          === true);
        if (nameTaken && (tryIndex < (MACHINE_NAME_TAKEN_TRIES - 1))) {
          chosenMachineName = machineNameFor({
            limits,
            words,
          },);
          fullName = attempt.port
            .fullNameOf(chosenMachineName,);
          rl.info(`the name was taken; trying ${fullName}`,);
          continue;
        }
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
          break;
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
  }
  throw new Error('mvm run-commit: every provider attempt refused',);
}

//endregion Choosing a provider
