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
import type { RunCommitLockHolder, } from './run-commit-locks.ts';
import { nameLimitsOfProvider, } from './place-name-limits.ts';
import { runCommitExhaustedMessage, } from './run-commit-refusal-message.ts';
import { RunCommitNoMachineError, } from './no-machine-error.ts';
import type { RunCommitAttempt, } from './port.ts';
import type { CreatedMachine, } from '../types.ts';

//region Constants

/**
 Tries at a name a provider says already stands before the refusal ends the
 attempt: each try draws fresh random digits from that place's own count.
 */
const MACHINE_NAME_TAKEN_TRIES = 4;

//endregion Constants

/**
 Holds this attempt's template lock names and lists the provider's templates,
 returning the names a named chain already recorded its machine with.

 @param attempt - attempt whose provider is listed

 @param derivedTemplateName - new template name for this attempt's place

 @param legacyTemplateName - optional legacy template name to lock beside it

 @param lockHolder - holder receiving the lock names

 @param named - names a chain already made its machine under, when it did

 @returns template names the provider lists
 */
async function listedTemplatesOf({
  attempt,
  derivedTemplateName,
  legacyTemplateName,
  lockHolder,
  named,
}: {
  readonly attempt: RunCommitAttempt;
  readonly derivedTemplateName: string;
  readonly legacyTemplateName?: string;
  readonly lockHolder: RunCommitLockHolder;
  readonly named?: RunCommitAttempt['named'];
},): Promise<readonly string[]> {
  if (named !== undefined)
    return (named.templatePresent) ? [named.templateName,] : [];
  await lockHolder.hold({
    ...((legacyTemplateName === undefined) ? {} : { legacyTemplateName, }),
    provider: attempt.provider,
    templateName: derivedTemplateName,
  },);
  return await attempt.port
    .listTemplates();
}

//region Choosing a provider

/**
 Tries provider attempts in order, logging the template choice, and returns the
 first that creates its machine.

 @param attempts - ordered provider attempts

 @param digest - worktree digest, twelve lowercase hexadecimal characters

 @param explicitTemplateName - caller's `--name`, used at every place instead of the derived name

 @param legacyTemplateName - template name an older mvm gave this worktree, used when it stands and the new one does not

 @param lockHolder - holder of the lock names this run holds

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
  lockHolder,
  passovers,
  rl,
  words,
}: {
  readonly attempts: readonly RunCommitAttempt[];
  readonly digest: string;
  readonly explicitTemplateName?: string;
  readonly legacyTemplateName?: string;
  readonly lockHolder: RunCommitLockHolder;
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
     Names a chain already made its machine under, when it did.
     */
    const { named, } = attempt;
    /**
     Template name this place derives, or the caller's explicit name.
     */
    let derivedTemplateName = '';
    if (named !== undefined) {
      derivedTemplateName = named.templateName;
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
    const listed = await listedTemplatesOf({
      attempt,
      derivedTemplateName,
      ...((legacyTemplateName === undefined) ? {} : { legacyTemplateName, }),
      lockHolder,
      ...((named === undefined) ? {} : { named, }),
    },);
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
    let chosenMachineName = '';
    if (named !== undefined) {
      chosenMachineName = named.machineName;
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
    if ((named === undefined)
      && (explicitTemplateName !== undefined)
      && (derivedTemplateName !== explicitTemplateName)
      && (nameState.templateName === derivedTemplateName)) {
      rl.info(
        `the template name ${explicitTemplateName} is too long for ${attempt.provider}, so it is kept as ${derivedTemplateName}`,
      );
    }
    if (named === undefined) {
      /**
       Port of this attempt.
       */
      const { port, } = attempt;
      /**
       Template validator of this port, falling back to its name validator.
       */
      const validateTemplate = port.validateTemplateName ?? port.validateName;
      validateTemplate(nameState.templateName,);
      port.validateName(chosenMachineName,);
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
        const created = (named === undefined) ? await attempt.port
          .createMachine({
            ...attempt.create,
            name: chosenMachineName,
            templateName: nameState.templateName,
            templatePresent,
            worktree: words,
          },) : named
            .created;
        return {
          attempt,
          created,
          machineName: chosenMachineName,
          templateName: nameState.templateName,
          templatePresent: created.templatePresent ?? templatePresent,
        };
      }
      catch (error: unknown) {
        /**
         Whether the provider refused because another machine holds this name.
         */
        const nameTaken = (named === undefined) && (attempt.port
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
        /**
         The judgement of a refusal. It knows every provider's refusals, so it is
         loaded only here: a command of one provider loads no other provider
         before a create was refused.
         */
        // oxlint-disable-next-line no-await-in-loop -- this refusal ends the run
        const { runCommitRefusedForNoMachine, } = await import('./no-machine-refusal.ts');
        /**
         Whether the refusal that ends the run says no machine could be rented.
         */
        const noMachine = runCommitRefusedForNoMachine({
          error,
          provider: attempt.provider,
        },);
        if ((refusals.length === 0) && (passovers.length === 0)) {
          if (noMachine)
            throw new RunCommitNoMachineError({
              cause: error,
              message: reason,
            },);
          throw error;
        }
        /**
         Sentence naming every refusal and passed-over offer of the run.
         */
        const message = runCommitExhaustedMessage({
          fullName,
          passovers,
          refusals: [
            ...refusals,
            `${attempt.provider}: ${reason}`,
          ],
        },);
        throw noMachine
          ? new RunCommitNoMachineError({
            cause: error,
            message,
          },)
          : new Error(
            message,
            { cause: error, },
          );
      }
    }
  }
  throw new Error('mvm run-commit: every provider attempt refused',);
}

//endregion Choosing a provider
